//! Tool options that persist across tool switches, documents and launches (`Prefs::tool_settings`).

use serde_json::json;

use super::*;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 800, "height": 600})).unwrap();
    s
}

fn select(s: &mut Session, tool: &str) {
    s.select_tool(tool, ViewInfo::default()).unwrap();
}

#[test]
fn options_survive_a_tool_switch() {
    let mut s = session();
    select(&mut s, "mirrorCut");
    s.set_tool_option("axis", &json!("horizontal"));
    s.set_tool_option("keep", &json!("bottom"));
    select(&mut s, "selection");
    select(&mut s, "mirrorCut");
    assert_eq!(s.tool_options(), json!({"axis": "horizontal", "keep": "bottom"}));
    // Interaction state isn't kept: the Rotate tool's reference point starts afresh.
    select(&mut s, "rotate");
    s.set_tool_option("origin", &json!([10, 20]));
    select(&mut s, "selection");
    select(&mut s, "rotate");
    assert_eq!(s.tool_options(), json!({"origin": null}));
}

#[test]
fn liquify_tools_share_the_global_brush_but_not_their_own_options() {
    let mut s = session();
    select(&mut s, "warp");
    s.set_tool_option("width", &json!(60));
    s.set_tool_option("intensity", &json!(80));
    s.set_tool_option("detail", &json!(7));
    select(&mut s, "twirl");
    let o = s.tool_options();
    assert_eq!((o["width"].as_f64(), o["intensity"].as_f64(), o["detail"].as_f64()), (Some(60.0), Some(0.8), Some(2.0)));
    s.set_tool_option("rate", &json!(-90));
    select(&mut s, "warp");
    assert_eq!(s.tool_options()["detail"], json!(7.0));
    select(&mut s, "twirl");
    assert_eq!(s.tool_options()["rate"], json!(-90.0));
}

#[test]
fn another_tools_options_are_stored_and_shared_ones_reach_the_active_tool() {
    let mut s = session();
    select(&mut s, "warp");
    let o = s.set_tool_option_cmd(&json!({"tool": "pucker", "values": {"width": 40, "height": 30, "detail": 5}})).unwrap();
    assert_eq!((o["tool"].as_str(), o["detail"].as_f64()), (Some("pucker"), Some(5.0)));
    assert_eq!((s.tool_id(), s.tool_options()["width"].as_f64(), s.tool_options()["detail"].as_f64()), ("warp", Some(40.0), Some(2.0)));
    assert_eq!(s.tool_options_of("pucker")["height"], json!(30.0));
    select(&mut s, "pucker");
    assert_eq!(s.tool_options()["detail"], json!(5.0));
    // `{}` reads the options; an unknown tool is an error.
    assert_eq!(s.set_tool_option_cmd(&json!({})).unwrap(), s.tool_options());
    assert!(s.set_tool_option_cmd(&json!({"tool": "nope", "key": "width", "value": 1})).is_err());
}

#[test]
fn a_gesture_keeps_what_it_changed_and_a_document_switch_keeps_options() {
    let mut s = session();
    select(&mut s, "spiral");
    s.set_tool_option("segments", &json!(14));
    s.execute("file.new", &json!({"width": 300, "height": 300})).unwrap();
    assert_eq!(s.tool_id(), "spiral");
    assert_eq!(s.tool_options()["segments"], json!(14));
    s.set_active(0);
    assert_eq!(s.tool_options()["segments"], json!(14));
}

#[test]
fn alt_smooth_setting_is_shared_by_freehand_tools_and_saved() {
    let mut s = session();
    select(&mut s, "paintbrush");
    assert_eq!(s.tool_options()["altToSmooth"], json!(false));
    s.set_tool_option_cmd(&json!({"tool":"pencil","key":"altToSmooth","value":true})).unwrap();
    assert_eq!(s.tool_options()["altToSmooth"], json!(true), "setting Pencil also updates active Paintbrush");
    select(&mut s, "pencil");
    assert_eq!(s.tool_options()["altToSmooth"], json!(true));
    let saved = serde_json::to_string(&s.prefs).unwrap();
    let mut next = session();
    next.apply_prefs(serde_json::from_str(&saved).unwrap());
    assert_eq!(next.tool_options_of("pencil")["altToSmooth"], json!(true));
    assert_eq!(next.tool_options_of("paintbrush")["altToSmooth"], json!(true));
    select(&mut next, "paintbrush");
    next.set_tool_option("altToSmooth", &json!(false));
    assert_eq!(next.tool_options_of("pencil")["altToSmooth"], json!(false));
}

#[test]
fn keep_selected_is_saved_separately_for_pencil_and_paintbrush() {
    let mut s = session();
    select(&mut s, "pencil");
    assert_eq!(s.tool_options()["keepSelected"], json!(true));
    s.set_tool_option("keepSelected", &json!(false));
    select(&mut s, "paintbrush");
    assert_eq!(s.tool_options()["keepSelected"], json!(true));
    select(&mut s, "pencil");
    assert_eq!(s.tool_options()["keepSelected"], json!(false));
    let saved = serde_json::to_string(&s.prefs).unwrap();
    let mut next = session();
    next.apply_prefs(serde_json::from_str(&saved).unwrap());
    assert_eq!(next.tool_options_of("pencil")["keepSelected"], json!(false));
    assert_eq!(next.tool_options_of("paintbrush")["keepSelected"], json!(true));
}

#[test]
fn options_are_saved_with_the_preferences() {
    let mut s = session();
    select(&mut s, "polygon");
    s.set_tool_option("sides", &json!(9));
    select(&mut s, "selection");
    let saved = serde_json::to_string(&s.prefs).unwrap();
    assert!(saved.contains("toolSettings"), "{saved}");
    // Next launch.
    let mut t = session();
    t.apply_prefs(serde_json::from_str(&saved).unwrap());
    select(&mut t, "polygon");
    assert_eq!(t.tool_options()["sides"], json!(9));
    // Older preference files have none; none are written until a tool keeps something.
    assert!(Prefs::default().to_json().get("toolSettings").is_none());
    let old: Prefs = serde_json::from_value(json!({"keyboardIncrement": 2})).unwrap();
    assert!(old.tool_settings.is_empty());
    // Resetting the preferences keeps them.
    t.execute("prefs.reset", &json!({})).unwrap();
    assert_eq!(t.prefs.tool_settings["polygon"]["sides"], json!(9));
}

#[test]
fn background_tab_close_preserves_document_identity_and_tool_settings() {
    for (active, closed, remaining_active) in [(0, 2, 0), (2, 0, 2), (1, 1, 2), (2, 2, 1)] {
        let mut s = session();
        for _ in 0..2 {
            s.execute("file.new", &json!({"created":null})).unwrap();
        }
        let uids: Vec<_> = s.documents().iter().map(|d| d.uid).collect();
        s.set_active(active);
        select(&mut s, "spiral");
        s.set_tool_option("segments", &json!(14));
        let documents: Vec<_> = s.documents().iter().map(|d| serde_json::to_value(d.doc.as_ref()).unwrap()).collect();
        s.execute("file.close", &json!({"index":closed})).unwrap();
        assert_eq!(s.active().unwrap().uid, uids[remaining_active]);
        assert_eq!(s.tool_options()["segments"], 14);
        for (i, doc) in s.documents().iter().enumerate() {
            let original = if i >= closed { i + 1 } else { i };
            assert_eq!(doc.uid, uids[original]);
            assert_eq!(serde_json::to_value(doc.doc.as_ref()).unwrap(), documents[original]);
        }
        assert!(!s.close_document(99));
        while !s.documents().is_empty() {
            s.execute("file.close", &json!({})).unwrap();
        }
        assert!(s.active_index().is_none());
    }
}

#[test]
fn background_tab_close_keeps_live_telugu_typing_and_journals_the_close() {
    use vectnor_tools::{Mods, PointerEvent, PointerKind, ToolKey};
    let mut s = Session::new();
    s.prefs.placeholder_text = false;
    for _ in 0..2 {
        s.execute("file.new", &json!({"width":800,"height":600,"created":null})).unwrap();
    }
    let active = s.active().unwrap().uid;
    let v = ViewInfo::default();
    s.select_tool("type", v).unwrap();
    for kind in [PointerKind::Down, PointerKind::Up] {
        s.pointer(&PointerEvent::new(kind, 100.0, 100.0), v).unwrap();
    }
    let id = s.doc().unwrap().selection.objects[0];
    s.tool_text("క్", v).unwrap();
    assert!(s.in_interaction());
    let before = serde_json::to_value(s.doc().unwrap().doc.as_ref()).unwrap();
    let options = s.tool_options();
    let undo = s.doc().unwrap().history.undo.len();
    s.execute("file.close", &json!({"index":0})).unwrap();
    assert_eq!(s.active().unwrap().uid, active);
    assert!(s.in_interaction());
    assert!(s.tool_wants_text());
    assert_eq!(s.tool_options(), options);
    assert_eq!(serde_json::to_value(s.doc().unwrap().doc.as_ref()).unwrap(), before);
    assert_eq!(s.doc().unwrap().history.undo.len(), undo);
    assert_eq!(s.journal.last().unwrap().0, "file.close");
    s.tool_text("ష", v).unwrap();
    s.tool_key(ToolKey::Escape, Mods::default(), v).unwrap();
    let text = |s: &Session| {
        let vectnor_doc::NodeKind::Text(t) = &s.doc().unwrap().doc.node(id).unwrap().kind else { panic!("text") };
        t.plain_text()
    };
    assert_eq!(text(&s), "క్ష");
    let expected = serde_json::to_value(s.doc().unwrap().doc.as_ref()).unwrap();
    let mut replay = Session::new();
    replay.prefs.placeholder_text = false;
    for (command, params) in &s.journal {
        replay.execute(command, params).unwrap();
    }
    assert_eq!(replay.documents().len(), 1);
    assert_eq!(serde_json::to_value(replay.doc().unwrap().doc.as_ref()).unwrap(), expected);
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(text(&s), "");
    s.execute("edit.redo", &json!({})).unwrap();
    assert_eq!(text(&s), "క్ష");
}
