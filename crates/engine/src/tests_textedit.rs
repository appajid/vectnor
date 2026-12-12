//! Rich text editing: range edit/style commands, the Type tools through the session, area and
//! on-path type from paths, Fit Headline, Convert To Area/Point Type.

use serde_json::{Value, json};
use vectnor_doc::{NodeId, NodeKind, TextKind, TextObject};
use vectnor_geom::Point;
use vectnor_tools::{Mods, PointerEvent, PointerKind, ToolKey};

use super::*;

fn session() -> Session {
    // Type placed by the Type tools starts empty (Fill New Type Objects With Placeholder Text off).
    let mut s = Session::new();
    s.prefs.placeholder_text = false;
    s.execute("file.new", &json!({"width": 800, "height": 600})).unwrap();
    s
}

fn text(s: &mut Session, t: &str) -> NodeId {
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": t, "size": 20})).unwrap();
    NodeId(r["id"].as_u64().unwrap())
}

fn obj(s: &Session, id: NodeId) -> TextObject {
    match &s.doc().unwrap().doc.node(id).unwrap().kind {
        NodeKind::Text(t) => (**t).clone(),
        _ => panic!("not text"),
    }
}

#[test]
fn vertical_controls_split_ranges_undo_and_native_roundtrip() {
    let mut s = session();
    let id = text(&mut s, "AB fi క్\u{200d}ష");
    let original = obj(&s, id);
    s.execute(
        "text.setRangeStyle",
        &json!({"id":id.0,"start":0,"end":2,"tateChuYoko":true,"standardVerticalRoman":true,"tcyUpDown":4,"tcyLeftRight":-7}),
    )
    .unwrap();
    let changed = obj(&s, id);
    assert_eq!(changed.plain_text(), original.plain_text());
    assert_eq!(changed.runs.len(), 2);
    let st = &changed.runs[0].style;
    assert!(st.tate_chu_yoko && st.standard_vertical_roman);
    assert_eq!((st.tcy_up_down, st.tcy_left_right), (4.0, -7.0));
    assert!(!changed.runs[1].style.tate_chu_yoko);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).runs, original.runs);
    s.execute("edit.redo", &json!({})).unwrap();
    s.execute("type.orientation.vertical", &json!({"id":id.0})).unwrap();
    let changed = obj(&s, id);
    let bytes = vectnor_format::save_file(&s.doc().unwrap().doc);
    let reopened = vectnor_format::load(&bytes).unwrap();
    let NodeKind::Text(back) = &reopened.node(id).unwrap().kind else { panic!("text") };
    assert_eq!(back.runs, changed.runs);
    assert!(back.vertical);
    let db = vectnor_text::FontDb::global();
    let before = vectnor_text::layout(db, &changed);
    let after = vectnor_text::layout(db, back);
    assert_eq!(before.bounds, after.bounds);
    assert_eq!(before.glyphs.iter().map(|g| g.xf).collect::<Vec<_>>(), after.glyphs.iter().map(|g| g.xf).collect::<Vec<_>>());
}

#[test]
fn vertical_control_commands_reject_wrong_types_and_bound_offsets() {
    let mut s = session();
    let id = text(&mut s, "AB");
    let before = obj(&s, id);
    for key in ["tateChuYoko", "standardVerticalRoman", "tcyUpDown", "tcyLeftRight"] {
        for value in [json!(null), json!("wrong"), json!([])] {
            let mut p = json!({"id":id.0});
            p[key] = value;
            assert!(s.execute("text.setFormat", &p).is_err(), "{p}");
            assert_eq!(obj(&s, id).runs, before.runs);
        }
    }
    s.execute("text.setStyle", &json!({"id":id.0,"tcyUpDown":1e99,"tcyLeftRight":-1e99,"tateChuYoko":true})).unwrap();
    let t = obj(&s, id);
    assert_eq!(t.first_style().tcy_offsets(), (1296.0, -1296.0));
    assert!(t.first_style().tate_chu_yoko);
    let created = s.execute("text.create", &json!({"x":20,"y":200,"text":"CD","standardVerticalRoman":true,"tcyUpDown":3})).unwrap();
    let created = obj(&s, NodeId(created["id"].as_u64().unwrap()));
    assert!(created.first_style().standard_vertical_roman);
    assert_eq!(created.first_style().tcy_up_down, 3.0);
}

fn click(s: &mut Session, x: f64, y: f64) {
    let v = ViewInfo::default();
    for k in [PointerKind::Down, PointerKind::Up] {
        s.pointer(&PointerEvent::new(k, x, y), v).unwrap();
    }
}

fn key(s: &mut Session, k: ToolKey, m: Mods) {
    s.tool_key(k, m, ViewInfo::default()).unwrap();
}

fn undo_labels(s: &Session) -> Vec<String> {
    s.doc().unwrap().history.undo.iter().map(|e| e.label.clone()).collect()
}

#[test]
fn edit_range_replaces_and_undoes() {
    let mut s = session();
    let id = text(&mut s, "Hello world");
    let r = s.execute("text.editRange", &json!({"id": id.0, "start": 6, "end": 11, "insert": "there"})).unwrap();
    assert_eq!(r["caret"], json!(11));
    assert_eq!(obj(&s, id).plain_text(), "Hello there");
    // Out-of-range and reversed offsets are clamped.
    s.execute("text.editRange", &json!({"id": id.0, "start": 99, "end": 5, "insert": "!"})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "Hello!");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "Hello there");
    assert!(s.execute("text.editRange", &json!({"start": 0})).is_err(), "id required");
    let rect = s.execute("shape.rectangle", &json!({"x": 0, "y": 0, "width": 10, "height": 10})).unwrap();
    assert!(s.execute("text.editRange", &json!({"id": rect["id"], "insert": "x"})).is_err(), "not text");
}

#[test]
fn set_range_style_splits_runs() {
    let mut s = session();
    let id = text(&mut s, "Hello brave world");
    let w0 = obj(&s, id).cached_bounds.unwrap().width();
    let r = s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 6, "end": 11, "size": 40, "fill": "#ff0000", "tracking": 50})).unwrap();
    assert_eq!(r["runs"], json!(3));
    let t = obj(&s, id);
    assert_eq!(t.runs[1].text, "brave");
    assert_eq!((t.runs[0].style.size, t.runs[1].style.size, t.runs[2].style.size), (20.0, 40.0, 20.0));
    assert_eq!(t.runs[1].style.tracking, 50.0);
    assert!(t.cached_bounds.unwrap().width() > w0 * 1.2, "bounds refreshed");
    // Kerning / scales / baseline / caps on another range; "auto" leading.
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 0, "end": 5, "kerning": 20, "hScale": 80, "vScale": 120, "baselineShift": 3, "rotation": 370, "allCaps": true, "leading": "auto", "font": "Inter", "strokeWidth": 1})).unwrap();
    let st = obj(&s, id).runs[0].style.clone();
    assert_eq!((st.kerning, st.h_scale, st.v_scale, st.baseline_shift, st.all_caps), (Some(20.0), 80.0, 120.0, 3.0, true));
    assert!((st.rotation - 10.0).abs() < 1e-9);
    assert_eq!(st.font_family, "Inter");
    // One undo step per command.
    assert_eq!(undo_labels(&s).iter().filter(|l| *l == "Character").count(), 2);
    assert!(s.execute("text.setRangeStyle", &json!({"id": id.0})).is_err(), "nothing to change");
    assert!(s.execute("text.setRangeStyle", &json!({"id": id.0, "size": -1})).is_err());
}

#[test]
fn set_range_style_defaults_to_all_text_and_get_range() {
    let mut s = session();
    let id = text(&mut s, "abc");
    s.execute("text.setRangeStyle", &json!({"id": id.0, "size": 30})).unwrap();
    assert_eq!(obj(&s, id).runs.len(), 1);
    assert_eq!(obj(&s, id).runs[0].style.size, 30.0);
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 1, "end": 2, "size": 10})).unwrap();
    let r = s.execute("text.getRange", &json!({"id": id.0, "start": 0, "end": 2})).unwrap();
    assert_eq!(r["text"], json!("ab"));
    assert_eq!(r["runs"].as_array().unwrap().len(), 2);
    assert_eq!(r["length"], json!(3));
}

#[test]
fn type_tool_typing_is_one_undo_step() {
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 200.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_text("Hello", v).unwrap();
    s.tool_text(" world", v).unwrap();
    assert!(s.tool_wants_text());
    assert_eq!(obj(&s, id).plain_text(), "Hello world");
    key(&mut s, ToolKey::Left, Mods::default());
    assert!(!s.in_interaction(), "moving the caret commits");
    assert_eq!(undo_labels(&s).last().map(String::as_str), Some("Typing"));
    s.tool_text("!", v).unwrap();
    key(&mut s, ToolKey::Escape, Mods::default());
    assert_eq!(obj(&s, id).plain_text(), "Hello worl!d");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "Hello world");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "");
}

#[test]
fn undo_while_typing_takes_back_only_the_typing_and_redo_returns_it() {
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 200.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_text("abc", v).unwrap();
    key(&mut s, ToolKey::Left, Mods::default());
    key(&mut s, ToolKey::Right, Mods::default());
    s.tool_text("def", v).unwrap();
    assert!(s.in_interaction(), "still typing");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "abc", "only the typing in progress is undone");
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "abcdef", "and Redo brings it back");
    // Typing on after an undo starts a new session from the restored text.
    s.execute("edit.undo", &json!({})).unwrap();
    s.tool_text("!", v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "abc!");
}

#[test]
fn undo_during_a_drag_takes_back_only_the_drag() {
    let mut s = session();
    let v = ViewInfo::default();
    let r = s.execute("shape.rectangle", &json!({"x": 100, "y": 100, "width": 50, "height": 50})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.select_tool("selection", v).unwrap();
    s.pointer(&PointerEvent::new(PointerKind::Down, 125.0, 125.0), v).unwrap();
    s.pointer(&PointerEvent::new(PointerKind::Drag, 225.0, 125.0), v).unwrap();
    assert!(s.in_interaction(), "dragging");
    s.execute("edit.undo", &json!({})).unwrap();
    let doc = &s.doc().unwrap().doc;
    let b = doc.bounds_of(&[id], false).expect("the rectangle is still there");
    assert_eq!(b.x0, 100.0, "back where it was: {b:?}");
}

#[test]
fn ime_composition_shows_in_place_and_commits_as_one_step() {
    // Romaji → kana → conversion → commit, as the macOS Japanese IME sends it.
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 200.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    let created = undo_labels(&s).len();
    s.tool_text("曲:", v).unwrap();
    for (t, r) in [("g", 1..1), ("が", 1..1), ("がg", 2..2), ("ががく", 3..3)] {
        s.tool_preedit(t, Some(r), v).unwrap();
        assert_eq!(obj(&s, id).plain_text(), format!("曲:{t}"), "marked text lays out in place");
        assert!(s.tool_composing());
    }
    // Conversion: the active clause is the whole word.
    s.tool_preedit("雅楽", Some(0..2), v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "曲:雅楽");
    assert_eq!(s.tool_options()["composing"], json!(true));
    // macOS clears the marked text, then commits.
    s.tool_preedit("", None, v).unwrap();
    s.tool_text("雅楽", v).unwrap();
    assert!(!s.tool_composing());
    assert_eq!(obj(&s, id).plain_text(), "曲:雅楽");
    assert_eq!(s.tool_options()["caret"], json!("曲:雅楽".len()));
    // Typing goes on after the commit, in the same session.
    s.tool_text("。", v).unwrap();
    key(&mut s, ToolKey::Escape, Mods::default());
    assert_eq!(obj(&s, id).plain_text(), "曲:雅楽。");
    assert_eq!(undo_labels(&s).len(), created + 1, "one undo step for the session");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "");
}

#[test]
fn ime_cancel_leaves_no_undo_step_and_keeps_the_text() {
    let mut s = session();
    let v = ViewInfo::default();
    let id = text(&mut s, "雅楽");
    s.select_tool("type", v).unwrap();
    let t = obj(&s, id);
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    let (a, b) = vectnor_text::caret_position(&lay, "雅楽".len());
    let p = t.xf * a.midpoint(b);
    click(&mut s, p.x - 0.1, p.y);
    assert!(s.tool_wants_text());
    s.set_tool_option("select", &json!({"start": 6, "end": 6}));
    let before = undo_labels(&s).len();
    s.tool_preedit("えんそう", Some(4..4), v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "雅楽えんそう");
    // Escape in the IME: the marked text goes, nothing else changes.
    s.tool_preedit("", None, v).unwrap();
    assert!(!s.tool_composing());
    assert!(!s.in_interaction(), "a cancelled composition leaves no typing session");
    assert_eq!(obj(&s, id).plain_text(), "雅楽");
    assert_eq!(undo_labels(&s).len(), before);
    // A stray clear (no composition) never deletes the selection.
    s.set_tool_option("select", &json!({"start": 0, "end": 3}));
    s.tool_preedit("", None, v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "雅楽");
    // A composition over a selection replaces it.
    s.tool_preedit("が", Some(1..1), v).unwrap();
    s.tool_preedit("", None, v).unwrap();
    s.tool_text("我", v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "我楽");
}

#[test]
fn clicking_away_keeps_marked_text_as_typed_and_undo_mid_composition_is_safe() {
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 200.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_preedit("しょうこ", Some(4..4), v).unwrap();
    // Keys belong to the IME while it composes.
    key(&mut s, ToolKey::Backspace, Mods::default());
    assert_eq!(obj(&s, id).plain_text(), "しょうこ");
    click(&mut s, 600.0, 500.0);
    assert!(!s.tool_composing());
    assert_eq!(obj(&s, id).plain_text(), "しょうこ", "the marked text stays, committed");
    // The UI holds Undo back while composing; if it comes anyway, the session is committed first.
    click(&mut s, 50.0, 50.0);
    let id2 = s.doc().unwrap().selection.objects[0];
    s.tool_preedit("ひちりき", Some(4..4), v).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(!s.tool_composing());
    assert_eq!(obj(&s, id2).plain_text(), "");
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(obj(&s, id2).plain_text(), "ひちりき");
}

#[test]
fn type_tool_selection_replace_and_delete() {
    let mut s = session();
    let v = ViewInfo::default();
    let id = text(&mut s, "Hello brave world");
    s.select_tool("type", v).unwrap();
    // Click at the start of the text to edit it.
    let t = obj(&s, id);
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    let (a, b) = vectnor_text::caret_position(&lay, 6);
    let p = t.xf * a.midpoint(b);
    click(&mut s, p.x + 0.1, p.y);
    assert!(s.tool_wants_text());
    assert_eq!(s.tool_options()["caret"], json!(6));
    let shift_word = Mods { shift: true, alt: true, ..Default::default() };
    key(&mut s, ToolKey::Right, shift_word);
    assert_eq!((s.tool_options()["start"].as_u64(), s.tool_options()["end"].as_u64()), (Some(6), Some(11)));
    s.tool_text("bold", v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "Hello bold world");
    key(&mut s, ToolKey::Home, Mods { shift: true, ..Default::default() });
    key(&mut s, ToolKey::Delete, Mods::default());
    assert_eq!(obj(&s, id).plain_text(), " world");
    key(&mut s, ToolKey::End, Mods::default());
    key(&mut s, ToolKey::Backspace, Mods { alt: true, ..Default::default() });
    assert_eq!(obj(&s, id).plain_text(), " ");
}

#[test]
fn character_panel_flow_styles_the_selected_range_while_editing() {
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 50.0, 300.0);
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_text("Make this big", v).unwrap();
    // Select "this" (still inside the typing session).
    s.set_tool_option("select", &json!({"start": 5, "end": 9}));
    // What the panel does: end the typing session, then style the range.
    s.set_tool_option("commitTyping", &json!(true));
    s.commit_interaction().unwrap();
    let o = s.tool_options();
    s.execute("text.setRangeStyle", &json!({"id": o["editing"], "start": o["start"], "end": o["end"], "size": 48})).unwrap();
    let t = obj(&s, id);
    assert_eq!(t.runs.len(), 3);
    assert_eq!(t.runs[1].text, "this");
    assert_eq!(t.runs[1].style.size, 48.0);
    // Typing continues in a new session, over the styled selection (keeps its style).
    s.tool_text("THAT", v).unwrap();
    key(&mut s, ToolKey::Escape, Mods::default());
    let t = obj(&s, id);
    assert_eq!(t.plain_text(), "Make THAT big");
    assert_eq!(t.runs[1].text, "THAT");
    assert_eq!(t.runs[1].style.size, 48.0);
    let labels = undo_labels(&s);
    assert_eq!(&labels[labels.len() - 3..], ["Typing", "Character", "Typing"]);
}

#[test]
fn select_all_and_cut_like_ui() {
    let mut s = session();
    let v = ViewInfo::default();
    s.execute("shape.rectangle", &json!({"x": 300, "y": 300, "width": 10, "height": 10})).unwrap();
    let id = text(&mut s, "abc def");
    s.select_tool("type", v).unwrap();
    let t = obj(&s, id);
    let p = t.xf * Point::new(2.0, -5.0);
    click(&mut s, p.x, p.y);
    // Select All while editing takes the text, not the art (the rectangle stays unselected).
    assert!(s.tool_wants_text());
    let o = s.execute("select.all", &json!({})).unwrap();
    assert_eq!(o, json!({"editing": id.0, "start": 0, "end": 7}));
    assert_eq!(s.doc().unwrap().selection.objects, [id]);
    let r = s.execute("text.getRange", &json!({"id": o["editing"], "start": o["start"], "end": o["end"]})).unwrap();
    assert_eq!(r["text"], json!("abc def"));
    s.set_tool_option("copy", &r["runs"]);
    key(&mut s, ToolKey::Delete, Mods::default());
    assert_eq!(obj(&s, id).plain_text(), "");
    s.tool_text("abc def", v).unwrap();
    s.tool_text("abc def", v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "abc defabc def");
    // Not editing: Select All selects the art again.
    key(&mut s, ToolKey::Escape, Mods::default());
    assert!(!s.tool_wants_text());
    assert_eq!(s.execute("select.all", &json!({})).unwrap(), json!({"count": 2}));
}

#[test]
fn a_frame_dragged_with_the_type_tools_is_the_dragged_rectangle() {
    for tool in ["type", "verticalType"] {
        let mut s = session();
        let v = ViewInfo::default();
        s.select_tool(tool, v).unwrap();
        for (k, x, y) in [(PointerKind::Down, 100.0, 100.0), (PointerKind::Drag, 300.0, 180.0), (PointerKind::Up, 300.0, 180.0)] {
            s.pointer(&PointerEvent::new(k, x, y), v).unwrap();
        }
        let t = obj(&s, s.doc().unwrap().selection.objects[0]);
        let TextKind::Area { frame } = &t.kind else { panic!("{tool}: not area type") };
        let b = frame.bounds().unwrap();
        let (a, z) = (t.xf * Point::new(b.x0, b.y0), t.xf * Point::new(b.x1, b.y1));
        assert!((a - Point::new(100.0, 100.0)).hypot() < 1e-9 && (z - Point::new(300.0, 180.0)).hypot() < 1e-9, "{tool}: {a:?} {z:?}");
    }
}

#[test]
fn area_type_from_a_circle_keeps_glyphs_inside() {
    let mut s = session();
    let e = s.execute("shape.ellipse", &json!({"x": 100, "y": 100, "width": 240, "height": 240})).unwrap();
    let pid = e["id"].as_u64().unwrap();
    let r = s.execute("text.createInPath", &json!({"path": pid, "mode": "area", "text": vectnor_engine_placeholder()})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    assert!(s.doc().unwrap().doc.node(NodeId(pid)).is_none(), "the path became the frame");
    let t = obj(&s, id);
    assert!(matches!(t.kind, TextKind::Area { .. }));
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    assert!(lay.lines.len() > 5);
    let c = Point::new(220.0, 220.0);
    for g in lay.glyphs.iter().filter(|g| !g.outline.elements().is_empty()) {
        let l = &lay.lines[g.line];
        for q in [Point::new(g.origin.x, l.baseline - l.ascent), Point::new(g.origin.x + g.advance, l.baseline + l.descent)] {
            assert!((t.xf * q - c).hypot() <= 120.5, "{q:?}");
        }
    }
    assert_eq!(s.doc().unwrap().selection.objects, vec![id]);
    assert!(s.execute("text.createInPath", &json!({"path": 9999})).is_err());
}

fn vectnor_engine_placeholder() -> String {
    "Type flows inside any closed shape, line by line, trimmed to the shape's edges at each band. ".repeat(4)
}

#[test]
fn type_on_path_starts_where_clicked() {
    let mut s = session();
    let r = s
        .execute("shape.line", &json!({"x1": 100, "y1": 300, "x2": 500, "y2": 300}))
        .or_else(|_| s.execute("path.create", &json!({"points": [[100, 300], [500, 300]], "closed": false})));
    let pid = r.unwrap()["id"].as_u64().unwrap();
    let r = s.execute("text.createInPath", &json!({"path": pid, "mode": "onPath", "text": "On the line", "at": [200, 310]})).unwrap();
    let t = obj(&s, NodeId(r["id"].as_u64().unwrap()));
    let TextKind::OnPath { start, .. } = t.kind else { panic!() };
    assert!((start - 0.25).abs() < 0.01, "{start}");
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    let g0 = &lay.glyphs[0];
    assert!((g0.origin.y - 300.0).abs() < 1e-6 && (g0.origin.x - 200.0).abs() < 1.0, "{:?}", g0.origin);
}

#[test]
fn type_on_path_tool_through_session() {
    let mut s = session();
    let v = ViewInfo::default();
    let e = s.execute("shape.ellipse", &json!({"x": 100, "y": 100, "width": 200, "height": 200})).unwrap();
    s.select_tool("typeOnPath", v).unwrap();
    assert_eq!(s.tool_id(), "typeOnPath");
    click(&mut s, 300.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    assert_ne!(id.0, e["id"].as_u64().unwrap());
    s.tool_text("Around", v).unwrap();
    key(&mut s, ToolKey::Escape, Mods::default());
    let t = obj(&s, id);
    assert!(matches!(t.kind, TextKind::OnPath { .. }));
    assert_eq!(t.plain_text(), "Around");
}

#[test]
fn fit_headline_fills_the_frame_width() {
    let mut s = session();
    let r = s
        .execute(
            "text.create",
            &json!({"x": 50, "y": 50, "text": "Headline\nBody copy follows here", "size": 24, "area": {"width": 400, "height": 200}}),
        )
        .unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let r = s.execute("type.fitHeadline", &json!({"ids": [id.0]})).unwrap();
    assert!(r["tracking"][0].as_f64().unwrap() > 100.0, "{r}");
    let t = obj(&s, id);
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    let l0 = &lay.lines[0];
    assert_eq!(&t.plain_text()[l0.start..l0.end], "Headline", "still one line");
    assert!((l0.x1 - l0.x0 - 400.0).abs() < 1.0, "{}", l0.x1 - l0.x0);
    // The body keeps its tracking.
    assert_eq!(t.runs.last().unwrap().style.tracking, 0.0);
    let p = s.execute("text.create", &json!({"x": 1, "y": 1, "text": "point"})).unwrap();
    assert!(s.execute("type.fitHeadline", &json!({"ids": [p["id"]]})).is_err(), "area type only");
}

fn first_glyph_doc_pos(t: &TextObject) -> Point {
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), t);
    t.xf * lay.glyphs[0].origin
}

#[test]
fn convert_area_point_keeps_text_in_place_for_every_alignment() {
    for j in ["left", "center", "right"] {
        let mut s = session();
        let r = s
            .execute(
                "text.create",
                &json!({"x": 100, "y": 100, "text": "Centered words wrap in a frame", "size": 18, "area": {"width": 150, "height": 200}}),
            )
            .unwrap();
        let id = NodeId(r["id"].as_u64().unwrap());
        s.execute("text.setStyle", &json!({"ids": [id.0], "justify": j})).unwrap();
        let before = first_glyph_doc_pos(&obj(&s, id));
        s.execute("type.convertToPointType", &json!({"ids": [id.0]})).unwrap();
        let t = obj(&s, id);
        assert!(matches!(t.kind, TextKind::Point));
        let after = first_glyph_doc_pos(&t);
        assert!((after - before).hypot() < 0.01, "{j}: {before:?} → {after:?}");
        s.execute("type.convertToAreaType", &json!({"ids": [id.0]})).unwrap();
        let t = obj(&s, id);
        let back = first_glyph_doc_pos(&t);
        assert!((back - before).hypot() < 0.01, "{j} (area again): {before:?} → {back:?}");
        let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
        assert!(!lay.overflow);
    }
}

#[test]
fn commands_are_listed_with_params() {
    let s = session();
    let cmds: Vec<Value> = s.commands().iter().map(|c| serde_json::to_value(c).unwrap()).collect();
    for id in ["text.editRange", "text.setRangeStyle", "text.getRange", "text.createInPath", "type.fitHeadline"] {
        assert!(cmds.iter().any(|c| c["id"] == id), "{id}");
    }
}

#[test]
fn type_tool_state_does_not_leak_across_documents() {
    let mut s = session();
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    click(&mut s, 200.0, 200.0);
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_text("First", v).unwrap();
    // A second document whose first object reuses the same id.
    s.execute("file.new", &json!({"width": 800, "height": 600})).unwrap();
    let id2 = text(&mut s, "Other");
    assert!(!s.tool_wants_text(), "switching documents ends the edit");
    s.tool_text("XYZ", v).unwrap();
    assert_eq!(obj(&s, id2).plain_text(), "Other");
    s.set_active(0);
    assert_eq!(obj(&s, id).plain_text(), "First");
    assert!(!s.in_interaction());
}

#[test]
fn vertical_text_creation_orientation_and_persistence() {
    let mut s = session();
    let r = s.execute("text.create", &json!({"x":100,"y":100,"text":"日本語", "vertical":true})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let t = obj(&s, id);
    assert!(t.vertical);
    let round: TextObject = serde_json::from_value(serde_json::to_value(&t).unwrap()).unwrap();
    assert!(round.vertical);
    s.execute("type.orientation.horizontal", &json!({"id":id.0})).unwrap();
    assert!(!obj(&s, id).vertical);
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(obj(&s, id).vertical);
    let old = serde_json::to_value(TextObject::point(Point::ZERO, "old", Default::default())).unwrap();
    assert!(old.get("vertical").is_none());
    let old: TextObject = serde_json::from_value(old).unwrap();
    assert!(!old.vertical);
}

#[test]
fn rtl_edit_commands_and_undo_preserve_logical_source_and_style_ranges() {
    let mut s = session();
    let id = text(&mut s, "שלום Rust 123");
    s.execute("text.editRange", &json!({"id": id.0, "start": 0, "end": 8, "insert": "مرحبا"})).unwrap();
    let t = obj(&s, id);
    assert_eq!(t.plain_text(), "مرحبا Rust 123");
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    assert!(lay.glyphs.iter().any(|g| g.rtl));
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 0, "end": 10, "size": 30})).unwrap();
    assert_eq!(obj(&s, id).runs[0].text, "مرحبا");
    s.execute("edit.undo", &json!({})).unwrap();
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "שלום Rust 123");
}

#[test]
fn automatic_alignment_updates_during_edits_and_can_be_overridden() {
    let mut s = session();
    let id = text(&mut s, "English");
    let db = vectnor_text::FontDb::global();
    assert_eq!(obj(&s, id).para.justify, vectnor_doc::Justify::Auto);
    for content in ["שלום", "مرحبا", "English"] {
        let len = obj(&s, id).plain_text().len();
        s.execute("text.editRange", &json!({"id": id.0, "start": 0, "end": len, "insert": content})).unwrap();
        let t = obj(&s, id);
        let l = vectnor_text::layout(db, &t);
        if content == "English" {
            assert_eq!(l.lines[0].x0, 0.0);
        } else {
            assert!(l.lines[0].x1.abs() < 1e-6);
        }
    }
    s.execute("text.setStyle", &json!({"id": id.0, "justify": "center"})).unwrap();
    s.execute("text.editRange", &json!({"id": id.0, "start": 0, "end": 7, "insert": "שלום"})).unwrap();
    assert_eq!(obj(&s, id).para.justify, vectnor_doc::Justify::Center);
    s.execute("text.setStyle", &json!({"id": id.0, "justify": "auto"})).unwrap();
    let t = obj(&s, id);
    assert!(vectnor_text::layout(db, &t).lines[0].x1.abs() < 1e-6);
    let restored: TextObject = serde_json::from_value(serde_json::to_value(&t).unwrap()).unwrap();
    assert_eq!(restored.para.justify, vectnor_doc::Justify::Auto);
    // Legacy documents with explicit alignment retain that choice.
    let mut legacy = serde_json::to_value(t).unwrap();
    legacy["para"].as_object_mut().unwrap().remove("justify_auto");
    legacy["para"]["justify"] = json!("Left");
    assert_eq!(serde_json::from_value::<TextObject>(legacy).unwrap().para.justify, vectnor_doc::Justify::Left);
}

/// Given a family without a style, text.create, text.createInPath and text.setStyle keep the style
/// when the family has it, else take the family's closest one, as text.setRangeStyle does: a family
/// whose styles are numbered has no Regular to store (#4128). A style given is kept as given.
#[test]
fn a_family_without_its_style_takes_its_closest_style() {
    use vectnor_text::test_fonts::{NUMBERED_FAMILY as FAMILY, numbered_font};
    let db = vectnor_text::FontDb::global();
    db.add_font(numbered_font("W3").unwrap());
    db.add_font(numbered_font("W6").unwrap());
    let numbered = ["W3", "W6"];
    let style = |s: &Session, id: NodeId| obj(s, id).runs[0].style.font_style.clone();
    let create = |s: &mut Session, p: Value| NodeId(s.execute("text.create", &p).unwrap()["id"].as_u64().unwrap());
    let mut s = session();
    let created = create(&mut s, json!({"x": 10, "y": 50, "text": "a", "font": FAMILY}));
    assert!(numbered.contains(&style(&s, created).as_str()), "text.create: {}", style(&s, created));
    let pid = s.execute("path.create", &json!({"d": "M100 400 L400 100"})).unwrap()["id"].as_u64().unwrap();
    let on_path = s.execute("text.createInPath", &json!({"path": pid, "mode": "onPath", "text": "a", "font": FAMILY})).unwrap();
    let on_path = NodeId(on_path["id"].as_u64().unwrap());
    assert!(numbered.contains(&style(&s, on_path).as_str()), "text.createInPath: {}", style(&s, on_path));
    let given = create(&mut s, json!({"x": 10, "y": 90, "text": "a", "font": FAMILY, "style": "Medium"}));
    assert_eq!(style(&s, given), "Medium", "a style given is kept");
    let set = text(&mut s, "a");
    s.execute("text.setStyle", &json!({"ids": [set.0], "font": FAMILY})).unwrap();
    assert!(numbered.contains(&style(&s, set).as_str()), "text.setStyle: {}", style(&s, set));
    s.execute("text.setStyle", &json!({"ids": [set.0], "style": "W6"})).unwrap();
    s.execute("text.setStyle", &json!({"ids": [set.0], "font": FAMILY})).unwrap();
    assert_eq!(style(&s, set), "W6", "a style the family has is kept");
}

#[test]
fn doubly_signed_feature_tags_leave_text_and_history_unchanged() {
    let mut s = session();
    let id = text(&mut s, "Text");
    let before = obj(&s, id);
    let history = undo_labels(&s);
    for cmd in ["text.setStyle", "text.setRangeStyle"] {
        for tag in ["--liga", "+-dnom", "-+liga", "++liga"] {
            assert!(s.execute(cmd, &json!({"id": id.0, "start": 0, "end": 4, "features": [tag]})).is_err(), "{cmd}: {tag}");
        }
    }
    assert_eq!(obj(&s, id), before);
    assert_eq!(undo_labels(&s), history);
}

#[test]
fn language_is_a_character_attribute_saved_only_when_set() {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 400, "height": 400})).unwrap();
    let id = s.execute("text.create", &json!({"x": 10, "y": 50, "text": "fi i fikir"})).unwrap()["id"].as_u64().unwrap();
    let runs = |s: &Session| match &s.doc().unwrap().doc.node(NodeId(id)).unwrap().kind {
        NodeKind::Text(t) => t.runs.clone(),
        _ => panic!("text"),
    };
    let set = |s: &Session| runs(s).iter().map(|r| (r.text.clone(), r.style.language.clone())).collect::<Vec<_>>();
    assert_eq!(runs(&s)[0].style.language, None);
    assert!(serde_json::to_value(&runs(&s)[0].style).unwrap().get("language").is_none());
    s.execute("select.set", &json!({"ids": [id]})).unwrap();
    s.execute("text.setFormat", &json!({"language": "Turkish"})).unwrap();
    assert_eq!(set(&s), [("fi i fikir".to_string(), Some("tr".to_string()))]);
    assert_eq!(serde_json::to_value(&runs(&s)[0].style).unwrap()["language"], "tr");
    for wrong in [json!("Klingon"), json!(5)] {
        let err = s.execute("text.setFormat", &json!({ "language": wrong })).unwrap_err().to_string();
        assert!(err.contains("language"), "{err}");
    }
    // Characters selected with the Type tool: only the range takes it; the default is none.
    s.execute("text.setRangeStyle", &json!({"id": id, "start": 0, "end": 2, "language": "en-US"})).unwrap();
    assert_eq!(set(&s), [("fi".to_string(), None), (" i fikir".to_string(), Some("tr".to_string()))]);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(set(&s), [("fi i fikir".to_string(), Some("tr".to_string()))]);
    s.execute("edit.redo", &json!({})).unwrap();
    // Saved and reopened as it was.
    let back = vectnor_format::load(&vectnor_format::save(&s.doc().unwrap().doc, false)).unwrap();
    let NodeKind::Text(t) = &back.node(NodeId(id)).unwrap().kind else { panic!("text") };
    let reopened: Vec<_> = t.runs.iter().map(|r| (r.text.clone(), r.style.language.clone())).collect();
    assert_eq!(reopened, set(&s));
    // A character style captured from the characters carries it, the default included; one given
    // a language by name stores its tag.
    assert_eq!(crate::cmd::textstyles::char_attrs(&runs(&s)[1].style)["language"], "tr");
    assert_eq!(crate::cmd::textstyles::char_attrs(&runs(&s)[0].style).get("language"), Some(&serde_json::Value::Null));
    s.execute("charStyle.new", &json!({"name": "Marathi", "attrs": {"language": "Marathi"}})).unwrap();
    let listed = s.execute("charStyle.list", &json!({})).unwrap();
    let marathi = listed["styles"].as_array().unwrap().iter().find(|st| st["name"] == "Marathi").unwrap();
    assert_eq!(marathi["attrs"]["language"], "mr");
    assert!(s.execute("charStyle.new", &json!({"name": "Bad", "attrs": {"language": "Klingon"}})).is_err());
    // New type in a Turkish document is in Turkish.
    s.execute("document.setup", &json!({"language": "Turkish"})).unwrap();
    let id2 = s.execute("text.create", &json!({"x": 10, "y": 150, "text": "fikir"})).unwrap()["id"].as_u64().unwrap();
    let NodeKind::Text(t) = &s.doc().unwrap().doc.node(NodeId(id2)).unwrap().kind else { panic!("text") };
    assert_eq!(t.runs[0].style.language.as_deref(), Some("tr"));
}

static ALTERNATE_FONT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn feature_values_are_set_replaced_and_saved() {
    let mut s = session();
    let id = text(&mut s, "abcd");
    let features = |s: &Session| obj(s, id).runs.iter().map(|r| (r.text.clone(), r.style.features.clone())).collect::<Vec<_>>();
    let range = |s: &mut Session, p: Value| {
        let mut p = p;
        p["id"] = json!(id.0);
        p["start"] = json!(1);
        p["end"] = json!(2);
        s.execute("text.setRangeStyle", &p).map(|_| ())
    };
    let undo = s.doc().unwrap().history.undo.len();
    range(&mut s, json!({"features": ["salt=2"]})).unwrap();
    assert_eq!(s.doc().unwrap().history.undo.len(), undo + 1, "one undo step");
    assert_eq!(features(&s), [("a".into(), vec![]), ("b".into(), vec!["salt=2".to_string()]), ("cd".into(), vec![])]);
    range(&mut s, json!({"features": ["salt=3"]})).unwrap();
    assert_eq!(features(&s)[1].1, ["salt=3"], "the next value replaces it");
    range(&mut s, json!({"featureChanges": ["salt=2", "ss01"]})).unwrap();
    assert_eq!(features(&s)[1].1, ["ss01", "salt=2"], "written in the canonical order");
    range(&mut s, json!({"featureChanges": ["salt=1"]})).unwrap();
    assert_eq!(features(&s)[1].1, ["ss01", "salt"], "salt=1 is a plain salt");
    range(&mut s, json!({"featureChanges": ["salt=2"]})).unwrap();
    let saved = vectnor_format::save(&s.doc().unwrap().doc, false);
    let back = vectnor_format::load(&saved).unwrap();
    let Some(NodeKind::Text(t)) = back.node(id).map(|n| &n.kind) else { panic!("the text survives") };
    assert_eq!(t.runs[1].style.features, ["ss01", "salt=2"], "the native format keeps the string");
    assert!(String::from_utf8_lossy(&saved).contains("\"salt=2\""));
    range(&mut s, json!({"featureChanges": ["-salt"]})).unwrap();
    assert_eq!(features(&s)[1].1, ["ss01"], "-salt turns it off");
    range(&mut s, json!({"featureChanges": ["salt=2"], "features": null})).unwrap();
    range(&mut s, json!({"featureChanges": ["salt=0"]})).unwrap();
    assert_eq!(features(&s)[1].1, ["ss01"], "salt=0 turns it off");
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(features(&s)[1].1, ["ss01", "salt=2"], "undo takes it back");
    let before = features(&s);
    for tag in ["salt=", "salt=x", "salt=65536", "-salt=2", "liga=2", "salt=2=3", "zzzz=2"] {
        for key in ["features", "featureChanges"] {
            let e = range(&mut s, json!({ key: [tag] })).unwrap_err().to_string();
            assert!(e.contains(&format!("`{tag}`")), "{key} {tag}: {e}");
        }
    }
    assert_eq!(features(&s), before, "the refused commands change nothing");
}

#[test]
fn a_glyph_alternate_replaces_one_character_through_undo_and_reopen() {
    use vectnor_text::test_fonts::{alternates_family, alternates_font, unencoded_glyphs};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the test font builds"));
    let [u1, ..] = unencoded_glyphs().expect("unencoded glyphs");
    let face = db.face(alternates_family(true), "Regular").expect("the test face");
    let g = |c| face.glyph_for(c);
    let mut s = session();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "xaay", "size": 20, "font": alternates_family(true)})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 0, "end": 4, "underline": true})).unwrap();
    let gids = |t: &TextObject| vectnor_text::layout(db, t).glyphs.iter().map(|g| g.gid).collect::<Vec<_>>();
    assert_eq!(gids(&obj(&s, id)), [g('x'), g('a'), g('a'), g('y')]);

    let listed = s.execute("text.glyphAlternates", &json!({"id": id.0, "start": 2})).unwrap();
    assert_eq!((listed["char"].clone(), listed["default"].clone(), listed["chosen"].clone()), (json!("a"), json!(g('a')), json!(g('a'))));
    assert_eq!(listed["alternates"][1], json!({"gid": u1, "feature": "aalt"}));
    assert_eq!(listed["font"], json!(alternates_family(true)));

    // Create Outlines, undone at once: the bounds of the outlines.
    let outlines = |s: &mut Session| {
        s.execute("select.set", &json!({"ids": [id.0]})).unwrap();
        let group = s.execute("type.createOutlines", &json!({})).unwrap()["ids"][0].as_u64().unwrap();
        let d = &s.doc().unwrap().doc;
        let bounds: Vec<kurbo::Rect> = d.node(NodeId(group)).unwrap().children().unwrap().iter().filter_map(|c| c.geometric_bounds()).collect();
        s.execute("edit.undo", &json!({})).unwrap();
        bounds
    };
    let default = outlines(&mut s);

    let undo = s.doc().unwrap().history.undo.len();
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 2, "gid": u1})).unwrap();
    assert_eq!(r, json!({"id": id.0, "start": 2, "end": 3, "gid": u1}));
    assert_eq!(s.doc().unwrap().history.undo.len(), undo + 1, "one undo step");
    assert_eq!(undo_labels(&s).last().map(String::as_str), Some("Glyphs"));
    let t = obj(&s, id);
    assert_eq!(t.plain_text(), "xaay", "the text keeps the character");
    assert!(t.runs.iter().all(|r| r.style.underline), "its other attributes are kept");
    assert_eq!(gids(&t), [g('x'), g('a'), u1, g('y')], "the second a alone");
    assert_eq!(s.execute("text.glyphAlternates", &json!({"id": id.0, "start": 2})).unwrap()["chosen"], json!(u1));

    assert_ne!(outlines(&mut s), default, "Create Outlines draws the chosen glyph");

    // Native files keep the choice.
    let bytes = vectnor_format::save_file(&s.doc().unwrap().doc);
    let opened = vectnor_format::load(&bytes).unwrap();
    let NodeKind::Text(reopened) = &opened.node(id).unwrap().kind else { panic!("text missing") };
    assert_eq!(gids(reopened), [g('x'), g('a'), u1, g('y')], "reopened");
    // A font that is not installed draws the fallback font's default glyph.
    let mut missing = (**reopened).clone();
    for r in &mut missing.runs {
        r.style.font_family = "No Such Font Family".into();
    }
    let fallback = db.face("No Such Font Family", "Regular").expect("the fallback face");
    assert_eq!(gids(&missing)[2], fallback.glyph_for('a'), "a missing font: the default glyph");

    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(gids(&obj(&s, id)), [g('x'), g('a'), g('a'), g('y')], "undone");
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(gids(&obj(&s, id)), [g('x'), g('a'), u1, g('y')], "redone");

    // The default glyph puts the character back, as null does.
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 2, "gid": g('a')})).unwrap();
    assert_eq!(r["gid"], json!(g('a')));
    assert!(obj(&s, id).runs.iter().all(|r| r.style.glyph_alternate.is_none()));
    s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": u1})).unwrap();
    s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": null})).unwrap();
    assert_eq!(gids(&obj(&s, id)), [g('x'), g('a'), g('a'), g('y')]);

    let err = |s: &mut Session, p: Value| s.execute("text.setGlyphAlternate", &p).unwrap_err().to_string();
    assert!(err(&mut s, json!({"id": id.0, "start": 2, "gid": g('z')})).contains("is not an alternate"));
    assert!(err(&mut s, json!({"id": id.0, "start": 3, "gid": u1})).contains("is not an alternate"), "y has none");
    assert!(err(&mut s, json!({"id": id.0, "start": 4, "gid": u1})).contains("no character at byte 4"));
    assert!(err(&mut s, json!({"id": id.0, "start": 2})).contains("missing `gid`"));
    assert!(err(&mut s, json!({"id": id.0, "start": 2, "gid": -1})).contains("must be a glyph id"));
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 2, "end": 3, "font": "No Such Font Family"})).unwrap();
    assert!(err(&mut s, json!({"id": id.0, "start": 2, "gid": u1})).contains("is not available"));
    assert!(s.execute("text.glyphAlternates", &json!({"id": id.0, "start": 2})).unwrap_err().to_string().contains("is not available"));
}

#[test]
fn set_range_style_takes_a_glyph_choice_away_with_a_feature() {
    use vectnor_text::test_fonts::{alternates_family, alternates_font, unencoded_glyphs};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the test font builds"));
    let [u1, ..] = unencoded_glyphs().expect("unencoded glyphs");
    let face = db.face(alternates_family(true), "Regular").expect("the test face");
    let mut s = session();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "xay", "size": 20, "font": alternates_family(true)})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": u1})).unwrap();
    let gids = |s: &Session| vectnor_text::layout(db, &obj(s, id)).glyphs.iter().map(|g| g.gid).collect::<Vec<_>>();
    assert_eq!(gids(&s)[1], u1);
    let undo = s.doc().unwrap().history.undo.len();
    let e = s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 1, "end": 2, "glyphAlternate": 5})).unwrap_err().to_string();
    assert!(e.contains("takes only null"), "{e}");
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 1, "end": 2, "glyphAlternate": null, "featureChanges": ["ss01"]})).unwrap();
    assert_eq!(s.doc().unwrap().history.undo.len(), undo + 1, "one undo step");
    assert!(obj(&s, id).runs.iter().all(|r| r.style.glyph_alternate.is_none()), "the choice is gone");
    assert_eq!(
        gids(&s)[1],
        face.substitutions(face.glyph_for('a')).iter().find(|x| &x.feature == b"ss01").map(|x| x.glyphs[0]).unwrap(),
        "ss01 draws its glyph"
    );
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(gids(&s)[1], u1, "undone: the choice again");
    // With nothing else to set it is still a change.
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 1, "end": 2, "glyphAlternate": null})).unwrap();
    assert_eq!(gids(&s)[1], face.glyph_for('a'));
}

#[test]
fn a_glyph_alternate_already_drawn_is_not_an_edit() {
    use vectnor_text::test_fonts::{alternates_family, alternates_font, unencoded_glyphs};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the test font builds"));
    let [u1, ..] = unencoded_glyphs().expect("unencoded glyphs");
    let face = db.face(alternates_family(true), "Regular").expect("the test face");
    let mut s = session();
    let create = |s: &mut Session, y: f64| {
        let r = s.execute("text.create", &json!({"x": 100, "y": y, "text": "xaay", "size": 20, "font": alternates_family(true)})).unwrap();
        NodeId(r["id"].as_u64().unwrap())
    };
    let id = create(&mut s, 100.0);
    s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 2, "gid": u1})).unwrap();
    let state = |s: &Session| (s.doc().unwrap().history.undo.len(), s.doc().unwrap().revision);
    let before = state(&s);
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 2, "gid": u1})).unwrap();
    assert_eq!(r, json!({"id": id.0, "start": 2, "end": 3, "gid": u1}));
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": null})).unwrap();
    assert_eq!(r, json!({"id": id.0, "start": 1, "end": 2, "gid": face.glyph_for('a')}));
    assert_eq!(state(&s), before, "no edit");

    // An empty run that holds the choice, as a file may have, right before the first a.
    let other = create(&mut s, 150.0);
    let mut runs = obj(&s, other).runs;
    let mut empty = vectnor_doc::TextRun { text: String::new(), ..runs[0].clone() };
    empty.style.glyph_alternate = Some(face.choice('a', u1));
    runs = vec![vectnor_doc::TextRun { text: "x".into(), ..runs[0].clone() }, empty, vectnor_doc::TextRun { text: "aay".into(), ..runs[0].clone() }];
    let doc = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().doc);
    let Some(NodeKind::Text(text)) = doc.node_mut(other).map(|n| &mut n.kind) else { panic!("text") };
    text.runs = runs;
    s.execute("text.setGlyphAlternate", &json!({"id": other.0, "start": 1, "gid": u1})).unwrap();
    let gids: Vec<u32> = vectnor_text::layout(db, &obj(&s, other)).glyphs.iter().map(|g| g.gid).collect();
    assert_eq!(gids[1], u1, "the a takes the choice: {gids:?}");

    // A run that holds the choice and goes on past its first character, as a file may have: the
    // request splits it, so the character is shaped alone.
    let shared = create(&mut s, 200.0);
    let mut runs = obj(&s, shared).runs;
    let mut chosen = vectnor_doc::TextRun { text: "aay".into(), ..runs[0].clone() };
    chosen.style.glyph_alternate = Some(face.choice('a', u1));
    runs = vec![vectnor_doc::TextRun { text: "x".into(), ..runs[0].clone() }, chosen];
    let doc = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().doc);
    let Some(NodeKind::Text(text)) = doc.node_mut(shared).map(|n| &mut n.kind) else { panic!("text") };
    text.runs = runs;
    let before = state(&s);
    s.execute("text.setGlyphAlternate", &json!({"id": shared.0, "start": 1, "gid": u1})).unwrap();
    assert_eq!(state(&s).0, before.0 + 1, "an edit");
    let texts: Vec<String> = obj(&s, shared).runs.iter().map(|r| r.text.clone()).collect();
    assert_eq!(texts, ["x", "a", "ay"]);
}

#[test]
fn a_glyph_alternate_that_the_style_does_not_draw_is_an_error() {
    use vectnor_text::test_fonts::{alternates_family, alternates_font, unencoded_glyphs};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    vectnor_text::FontDb::global().add_font(alternates_font(true).expect("the test font builds"));
    let [u1, ..] = unencoded_glyphs().expect("unencoded glyphs");
    let mut s = session();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "xaay", "size": 20, "font": alternates_family(true)})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 0, "end": 4, "allCaps": true})).unwrap();
    let state = |s: &Session| (s.doc().unwrap().history.undo.len(), s.doc().unwrap().revision);
    let before = state(&s);
    let err = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": u1})).unwrap_err();
    assert!(err.to_string().contains("is not drawn"), "{err}");
    assert_eq!(state(&s), before, "no edit");
    assert!(obj(&s, id).runs.iter().all(|r| r.style.glyph_alternate.is_none()));
}

#[test]
fn the_default_glyph_chosen_under_a_substituting_feature_is_drawn() {
    use vectnor_text::test_fonts::{alternates_family, alternates_font};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the test font builds"));
    let face = db.face(alternates_family(true), "Regular").expect("the test face");
    let g = |c| face.glyph_for(c);
    let mut s = session();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "xaay", "size": 20, "font": alternates_family(true)})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("text.setRangeStyle", &json!({"id": id.0, "start": 0, "end": 4, "features": ["salt"]})).unwrap();
    let gids = |s: &Session| vectnor_text::layout(db, &obj(s, id)).glyphs.iter().map(|g| g.gid).collect::<Vec<_>>();
    assert_eq!(gids(&s), [g('x'), g('b'), g('b'), g('y')], "salt draws each a as b");

    let undo = s.doc().unwrap().history.undo.len();
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": g('a')})).unwrap();
    assert_eq!(r["gid"], json!(g('a')));
    assert_eq!(s.doc().unwrap().history.undo.len(), undo + 1, "one undo step");
    assert_eq!(gids(&s), [g('x'), g('a'), g('b'), g('y')], "the first a draws its default glyph");
    assert_eq!(s.execute("text.glyphAlternates", &json!({"id": id.0, "start": 1})).unwrap()["chosen"], json!(g('a')));

    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 1, "gid": null})).unwrap();
    assert_eq!(r["gid"], json!(g('b')), "the glyph salt draws");
    assert_eq!(gids(&s), [g('x'), g('b'), g('b'), g('y')]);

    // A character that overflows its area is not laid out: the choice is kept for when it is.
    let area = json!({"x": 0, "y": 300, "text": "xa", "size": 20, "font": alternates_family(true), "area": {"width": 200, "height": 4}});
    let boxed = NodeId(s.execute("text.create", &area).unwrap()["id"].as_u64().unwrap());
    s.execute("text.setRangeStyle", &json!({"id": boxed.0, "start": 0, "end": 2, "features": ["salt"]})).unwrap();
    assert!(vectnor_text::layout(db, &obj(&s, boxed)).glyphs.is_empty(), "the text overflows");
    s.execute("text.setGlyphAlternate", &json!({"id": boxed.0, "start": 1, "gid": g('a')})).unwrap();
    let held: Vec<_> = obj(&s, boxed).runs.iter().filter_map(|r| r.style.glyph_alternate.as_ref().map(|c| c.gid)).collect();
    assert_eq!(held, [g('a')], "the default glyph is kept as the choice");
}

#[test]
fn the_glyph_query_shapes_an_overflowing_character() {
    use vectnor_text::test_fonts::{VERTICAL_PUNCTUATION_FAMILY, alternates_family, alternates_font, vertical_punctuation_font};
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the test font builds"));
    db.add_font(vertical_punctuation_font(true).expect("the test font builds"));
    let face = db.face(alternates_family(true), "Regular").expect("the test face");
    let g = |c| face.glyph_for(c);
    let mut s = session();
    let chosen = |s: &mut Session, id: NodeId, start: usize| {
        s.execute("text.glyphAlternates", &json!({"id": id.0, "start": start})).unwrap()["chosen"].clone()
    };

    let area = json!({"x": 0, "y": 300, "text": "xa", "size": 20, "font": alternates_family(true), "area": {"width": 200, "height": 4}});
    let boxed = NodeId(s.execute("text.create", &area).unwrap()["id"].as_u64().unwrap());
    s.execute("text.setRangeStyle", &json!({"id": boxed.0, "start": 0, "end": 2, "features": ["salt"]})).unwrap();
    assert!(vectnor_text::layout(db, &obj(&s, boxed)).glyphs.is_empty(), "the text overflows");
    assert_eq!(chosen(&mut s, boxed, 1), json!(g('b')), "the glyph salt draws");
    s.execute("text.setGlyphAlternate", &json!({"id": boxed.0, "start": 1, "gid": g('a')})).unwrap();
    assert_eq!(chosen(&mut s, boxed, 1), json!(g('a')), "the chosen default glyph");

    let vface = db.face(VERTICAL_PUNCTUATION_FAMILY, "Regular").expect("the test face");
    let text =
        json!({"x": 0, "y": 0, "text": "！！", "size": 20, "font": VERTICAL_PUNCTUATION_FAMILY, "vertical": true, "area": {"width": 4, "height": 4}});
    let vertical = NodeId(s.execute("text.create", &text).unwrap()["id"].as_u64().unwrap());
    assert!(vectnor_text::layout(db, &obj(&s, vertical)).glyphs.is_empty(), "the text overflows");
    assert_eq!(chosen(&mut s, vertical, 0), json!(vface.glyph_for('I')), "vert draws ！ as I");
}

#[test]
fn a_contextual_fallback_glyph_choice_draws_through_undo_and_reopen() {
    use vectnor_text::test_fonts::{
        CONTEXTUAL_FALLBACK_CHAR as CH, CONTEXTUAL_FALLBACK_FAMILY, alternates_family, alternates_font, contextual_fallback_font, source_sans_gid,
    };
    let _fonts = ALTERNATE_FONT_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let db = vectnor_text::FontDb::global();
    db.add_font(alternates_font(true).expect("the primary test font builds"));
    db.add_font(contextual_fallback_font().expect("the fallback test font builds"));
    let primary = db.face(alternates_family(true), "Regular").expect("the primary face");
    let fallback = db.face(CONTEXTUAL_FALLBACK_FAMILY, "Regular").expect("the supplying face");
    let g = |c| u32::from(source_sans_gid(c).expect("a Source Sans glyph"));
    let (default, alternate) = (g('m'), g('d'));
    assert_eq!(primary.glyph_for(CH), 0);
    assert_eq!(db.face_covering(CH).unwrap().id(), fallback.id(), "only the fixture supplies the private-use character");
    assert!(!fallback.alternates(CH).iter().any(|a| a.gid == alternate), "the alternate belongs to its shaped, not nominal, glyph");
    assert!(!fallback.is_unlisted_alternate(CH, alternate), "the contextual validation path is required");
    let text = format!("a{CH}a");
    let start = 1;
    let end = start + CH.len_utf8();
    let drawn = |t: &TextObject| {
        let mut open = t.clone();
        open.kind = TextKind::Point;
        vectnor_text::layout(db, &open).glyphs.into_iter().find(|g| g.byte == start).map(|g| (g.font_id, g.gid))
    };
    let state = |s: &Session| (s.doc().unwrap().history.undo.len(), s.doc().unwrap().revision);

    for overflow in [false, true] {
        let mut s = session();
        let mut spec = json!({"x": 0, "y": 0, "text": text, "size": 20, "font": alternates_family(true)});
        if overflow {
            spec["area"] = json!({"width": 200, "height": 2});
        }
        let id = NodeId(s.execute("text.create", &spec).unwrap()["id"].as_u64().unwrap());
        let before = obj(&s, id);
        assert_eq!(drawn(&before), Some((fallback.id(), default)));
        if overflow {
            assert!(vectnor_text::layout(db, &before).glyphs.is_empty(), "the original frame overflows");
        }
        let contextual = vectnor_text::alternates_in_context(db, &before, start).expect("the panel's contextual alternates");
        assert_eq!((contextual.font_id, contextual.default), (fallback.id(), default));
        assert!(contextual.alternates.iter().any(|a| a.gid == alternate && a.apply.is_none()));

        let unchanged = state(&s);
        for gid in [primary.glyph_for('a'), fallback.glyph_count()] {
            let err = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": start, "gid": gid})).unwrap_err();
            assert!(err.to_string().contains("is not an alternate"), "{err}");
            assert_eq!(state(&s), unchanged, "a refused choice makes no edit");
            assert_eq!(obj(&s, id).runs, before.runs);
        }
        let result = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": start, "gid": alternate})).unwrap();
        assert_eq!(result, json!({"id": id.0, "start": start, "end": end, "gid": alternate}));
        assert_eq!(state(&s).0, unchanged.0 + 1, "one undo step");
        let chosen = obj(&s, id);
        assert_eq!(chosen.plain_text(), text);
        assert_eq!(drawn(&chosen), Some((fallback.id(), alternate)));
        let choice = chosen.runs.iter().find_map(|r| r.style.glyph_alternate.as_ref()).expect("the stored choice");
        assert_eq!(choice, &fallback.choice(CH, alternate), "the choice keeps the supplying face's identity");

        let mut wrong_face = chosen.clone();
        wrong_face.runs.iter_mut().find(|r| r.style.glyph_alternate.is_some()).unwrap().style.glyph_alternate = Some(primary.choice(CH, alternate));
        assert_eq!(drawn(&wrong_face), Some((fallback.id(), default)), "another face's choice is not drawn");

        let bytes = vectnor_format::save_file(&s.doc().unwrap().doc);
        let reopened = vectnor_format::load(&bytes).unwrap();
        let NodeKind::Text(reopened) = &reopened.node(id).unwrap().kind else { panic!("text missing") };
        assert_eq!(drawn(reopened), Some((fallback.id(), alternate)), "native restore retains the face and glyph");
        s.execute("edit.undo", &json!({})).unwrap();
        assert_eq!(obj(&s, id).runs, before.runs, "Undo restores the original runs");
        assert_eq!(drawn(&obj(&s, id)), Some((fallback.id(), default)));
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(drawn(&obj(&s, id)), Some((fallback.id(), alternate)), "Redo restores the choice");

        let result = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": start, "gid": null})).unwrap();
        assert_eq!(result["gid"], json!(default), "clearing reports the fallback's shaped glyph");
        assert_eq!(drawn(&obj(&s, id)), Some((fallback.id(), default)));
        assert!(obj(&s, id).runs.iter().all(|r| r.style.glyph_alternate.is_none()));
    }
}

#[test]
fn type_tool_click_reaches_the_inside_of_a_ligature() {
    let mut s = session();
    let v = ViewInfo::default();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "fin", "size": 40, "font": "Source Serif 4"})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.select_tool("type", v).unwrap();
    let t = obj(&s, id);
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    let g = lay.glyphs.iter().find(|g| g.len == 2).expect("f + i is one glyph");
    let (_, f) = g.carets[0];
    let p = t.xf * (g.origin + vectnor_geom::Vec2::new(g.advance * f + 0.2, -10.0));
    click(&mut s, p.x, p.y);
    assert_eq!(s.tool_options()["caret"], json!(1), "between the f and the i");
    key(&mut s, ToolKey::Right, Mods { shift: true, ..Default::default() });
    assert_eq!((s.tool_options()["start"].as_u64(), s.tool_options()["end"].as_u64()), (Some(1), Some(2)));
    s.tool_text("I", v).unwrap();
    assert_eq!(obj(&s, id).plain_text(), "fIn");
}

#[test]
fn a_glyph_choice_taken_away_inside_a_ligature_reports_the_ligature() {
    let db = vectnor_text::FontDb::global();
    let face = db.face("Source Serif 4", "Regular").expect("the bundled face");
    let mut s = session();
    let r = s.execute("text.create", &json!({"x": 100, "y": 100, "text": "xfin", "size": 40, "font": "Source Serif 4"})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let mut runs = obj(&s, id).runs;
    runs[0].style.glyph_alternate = Some(face.choice('x', face.glyph_for('x')));
    let doc = std::sync::Arc::make_mut(&mut s.doc_mut().unwrap().doc);
    let Some(NodeKind::Text(text)) = doc.node_mut(id).map(|n| &mut n.kind) else { panic!("text") };
    text.runs = runs.clone();
    let ligature = vectnor_text::layout(db, &obj(&s, id)).glyphs.iter().find(|g| g.byte == 1 && g.len == 2).expect("f + i is one glyph").gid;
    let chosen = s.execute("text.glyphAlternates", &json!({"id": id.0, "start": 2})).unwrap()["chosen"].clone();
    assert_eq!(chosen, json!(ligature));
    let undo = s.doc().unwrap().history.undo.len();
    let r = s.execute("text.setGlyphAlternate", &json!({"id": id.0, "start": 2, "gid": null})).unwrap();
    assert_eq!(r["gid"], chosen, "the ligature drawn for the i");
    assert_eq!(s.doc().unwrap().history.undo.len(), undo, "no edit");
    assert_eq!(obj(&s, id).runs, runs, "the runs are kept");
}
