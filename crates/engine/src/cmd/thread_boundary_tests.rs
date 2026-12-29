use super::*;

fn fixture(first: &str, height: f64, empty_frames: usize) -> (Session, Vec<NodeId>) {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width":800,"height":400})).unwrap();
    let first = s.execute("text.create", &json!({"x":10,"y":10,"size":12,"text":first,"area":{"width":150,"height":height,"fit":"none"}})).unwrap();
    let mut ids = vec![NodeId(first["id"].as_u64().unwrap())];
    for i in 0..empty_frames {
        let result = s.execute("shape.rectangle", &json!({"x":200*(i+1),"y":10,"width":150,"height":60})).unwrap();
        ids.push(NodeId(result["id"].as_u64().unwrap()));
    }
    s.execute("select.set", &json!({"ids":ids})).unwrap();
    s.execute("text.thread.create", &json!({})).unwrap();
    assert_eq!(s.doc().unwrap().doc.text_threads[0], ids);
    (s, ids)
}

fn object(s: &Session, id: NodeId) -> &TextObject {
    match &s.doc().unwrap().doc.node(id).unwrap().kind {
        NodeKind::Text(t) => t,
        _ => panic!("expected text"),
    }
}
fn indents(s: &Session, ids: &[NodeId]) -> Vec<Vec<f64>> {
    ids.iter().map(|id| object(s, *id).paragraph_styles().iter().map(|p| p.left_indent).collect()).collect()
}
fn source(s: &Session, ids: &[NodeId]) -> String {
    ids.iter().map(|id| object(s, *id).plain_text()).collect()
}
fn snapshot(s: &Session, ids: &[NodeId]) -> Vec<TextObject> {
    ids.iter().map(|id| object(s, *id).clone()).collect()
}
fn history(s: &Session) -> usize {
    s.doc().unwrap().history.undo.len()
}

#[test]
fn formatted_empty_tail_survives_reflow_and_one_undo_redo() {
    let (mut s, ids) = fixture("a\n", 60.0, 1);
    assert_eq!(ids.iter().map(|id| object(&s, *id).plain_text()).collect::<Vec<_>>(), ["a\n", ""]);
    let before = snapshot(&s, &ids);
    let count = history(&s);
    let params = json!({"ids":[ids[0]],"start":2,"end":2,"leftIndent":30});
    s.execute("text.setFormat", &params).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 30.0], vec![30.0]]);
    assert_eq!(history(&s), count + 1);
    let after = snapshot(&s, &ids);
    s.execute("text.setFormat", &params).unwrap();
    assert_eq!(history(&s), count + 1, "repeating the same format is a no-op");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(snapshot(&s, &ids), before);
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(snapshot(&s, &ids), after);
    // Another reflow, with no style edit, retains the agreed paragraph styles.
    s.execute("select.set", &json!({"ids":[ids[0]]})).unwrap();
    s.execute("object.setBounds", &json!({"width":130})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 30.0], vec![30.0]]);
    assert_eq!(source(&s, &ids), "a\n");
}

#[test]
fn tail_style_crosses_empty_frames_and_later_explicit_edits_win() {
    let (mut s, ids) = fixture("a\n", 60.0, 2);
    s.execute("text.setFormat", &json!({"ids":[ids[0]],"start":2,"end":2,"leftIndent":30})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 30.0], vec![30.0], vec![30.0]]);
    s.execute("text.setFormat", &json!({"ids":[ids[2]],"leftIndent":10})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 10.0], vec![10.0], vec![10.0]]);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 30.0], vec![30.0], vec![30.0]]);
    s.execute("text.setFormat", &json!({"ids":[ids[0]],"leftIndent":20})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![20.0, 20.0], vec![20.0], vec![20.0]]);
    s.execute("text.setFormat", &json!({"ids":ids,"leftIndent":40})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![40.0, 40.0], vec![40.0], vec![40.0]]);
    assert_eq!(source(&s, &ids), "a\n");
}

#[test]
fn empty_tail_format_reaches_occupied_successor_without_changing_indic_bytes() {
    let head = "अ\n";
    let tail = "తెలుగు క్ష క్\u{200c}ష క్\u{200d}ష বাংলা ক্ষ";
    let (mut s, ids) = fixture(head, 20.0, 1);
    s.execute("text.editRange", &json!({"id":ids[1],"start":0,"end":0,"insert":tail})).unwrap();
    assert_eq!(object(&s, ids[0]).plain_text(), head);
    assert_eq!(object(&s, ids[1]).plain_text(), tail);
    let frames: Vec<_> = ids.iter().map(|id| object(&s, *id).kind.clone()).collect();
    s.execute("text.setFormat", &json!({"ids":[ids[0]],"start":head.len(),"end":head.len(),"leftIndent":30})).unwrap();
    assert_eq!(indents(&s, &ids), [vec![0.0, 30.0], vec![30.0]]);
    assert_eq!(source(&s, &ids), format!("{head}{tail}"));
    assert_eq!(ids.iter().map(|id| object(&s, *id).kind.clone()).collect::<Vec<_>>(), frames);
    assert_eq!(s.doc().unwrap().doc.text_threads[0], ids);
}

#[test]
fn empty_tail_keeps_composer_direction_spacing_and_tabs() {
    use vectnor_doc::{Composer, ParaDirection};
    let (mut s, ids) = fixture("a\n", 60.0, 2);
    s.execute(
        "text.setFormat",
        &json!({"ids":[ids[0]],"start":2,"end":2,"composer":"worldReadyParagraph","direction":"rightToLeft","hyphenate":true,"spaceBefore":8}),
    )
    .unwrap();
    let p = object(&s, ids[0]).para_at(1);
    assert_eq!(p.composer, Composer::WorldReadyParagraph);
    assert_eq!(p.direction, Some(ParaDirection::RightToLeft));
    assert!(p.hyphenate);
    assert_eq!(p.space_before, 8.0);
    assert_eq!(object(&s, ids[1]).para_at(0), p);
    assert_eq!(object(&s, ids[2]).para_at(0), p);
    let before = snapshot(&s, &ids);
    s.execute("text.tabs.set", &json!({"ids":[ids[0]],"start":2,"end":2,"stops":[{"position":36,"align":"right"}]})).unwrap();
    let p = object(&s, ids[0]).para_at(1);
    assert_eq!(p.tabs.len(), 1);
    assert_eq!(p.tabs[0].position, 36.0);
    assert_eq!(object(&s, ids[1]).para_at(0), p);
    assert_eq!(object(&s, ids[2]).para_at(0), p);
    assert!(object(&s, ids[0]).para_at(0).tabs.is_empty());
    let after = snapshot(&s, &ids);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(snapshot(&s, &ids), before);
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(snapshot(&s, &ids), after);
}
