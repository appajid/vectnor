use super::*;
use crate::panels::{paragraph, tabs};
use vectnor_doc::{Justify, TabStop};
use vectnor_engine::Session;

fn fixture() -> (VectnorApp, Vec<NodeId>, NodeId) {
    let mut app = VectnorApp::new(Session::new(), Default::default());
    app.run("file.new", json!({"width":800,"height":500})).unwrap();
    let mut ids = vec![];
    for i in 0..3 {
        let id=app.run("text.create",json!({"x":20+i*180,"y":20,"size":12,"text":if i==0 {"A linked story keeps flowing through all of its original frames. ".repeat(8)} else {String::new()},"area":{"width":150,"height":45,"fit":"none"}})).unwrap()["id"].as_u64().unwrap();
        ids.push(NodeId(id));
    }
    app.run("select.set", json!({"ids":ids})).unwrap();
    app.run("text.thread.create", json!({})).unwrap();
    let frames = app.session.active().unwrap().doc.text_threads[0].clone();
    let other = NodeId(app.run("text.create", json!({"x":20,"y":250,"text":"Other type","size":12})).unwrap()["id"].as_u64().unwrap());
    app.run("select.set", json!({"ids":[frames[1]]})).unwrap();
    app.run("object.lock", json!({})).unwrap();
    app.run("select.set", json!({"ids":[frames[2]]})).unwrap();
    app.run("object.hide", json!({})).unwrap();
    app.run("select.set", json!({"ids":[frames[0]]})).unwrap();
    (app, frames, other)
}

fn text(app: &VectnorApp, id: NodeId) -> &TextObject {
    let NodeKind::Text(t) = &app.session.active().unwrap().doc.node(id).unwrap().kind else { panic!("text") };
    t
}
fn joined(app: &VectnorApp, ids: &[NodeId]) -> String {
    ids.iter().map(|id| text(app, *id).plain_text()).collect()
}
fn history(app: &VectnorApp) -> usize {
    app.session.active().unwrap().history.undo.len()
}

#[test]
fn selection_character_changes_include_locked_hidden_frames_in_one_step() {
    let (mut app, frames, other) = fixture();
    let source = joined(&app, &frames);
    let other_before = text(&app, other).clone();
    let selection = app.session.active().unwrap().selection.objects.clone();
    assert_eq!(selected_stories(&app), frames);
    let undo = history(&app);
    style(&mut app, json!({"size":9}));
    assert_eq!(history(&app), undo + 1);
    for id in &frames {
        assert!(text(&app, *id).runs.iter().all(|r| r.style.size == 9.0));
    }
    assert_eq!(joined(&app, &frames), source);
    assert_eq!(text(&app, other).runs, other_before.runs);
    assert_eq!(app.session.active().unwrap().selection.objects, selection);
    app.run("edit.undo", json!({})).unwrap();
    assert!(frames.iter().all(|id| text(&app, *id).first_style().size == 12.0));
    format(&mut app, json!({"tateChuYoko":true,"standardVerticalRoman":true,"tcyUpDown":4,"tcyLeftRight":7}));
    for id in &frames {
        let s = text(&app, *id).first_style();
        assert!(s.tate_chu_yoko && s.standard_vertical_roman);
        assert_eq!(s.tcy_offsets(), (4.0, 7.0));
    }
    assert!(!text(&app, other).first_style().tate_chu_yoko);
}

#[test]
fn story_fields_include_mixed_values_and_empty_frame_insertion_styles() {
    let (mut app, frames, _) = fixture();
    let doc = std::sync::Arc::make_mut(&mut app.session.active_mut().unwrap().doc);
    let NodeKind::Text(t) = &mut doc.node_mut(frames[1]).unwrap().kind else { panic!("text") };
    for r in &mut t.runs {
        r.style.size = 18.0;
        r.style.rotation = 20.0;
    }
    // Empty linked frames retain an insertion run; its style participates too.
    t.runs.truncate(1);
    t.runs[0].text.clear();
    let mut p = t.para.clone();
    p.justify = Justify::Right;
    p.left_indent = 8.0;
    t.set_all_paras(p);
    assert_eq!(shared(&app, |s| s.size), None);
    assert_eq!(shared(&app, |s| s.rotation), None);
    assert_eq!(paragraph::shared(&app, |p| p.justify), None);
    assert_eq!(paragraph::shared(&app, |p| p.left_indent), None);
    // Reading has no dependency on a retained scope/revision cache.
    app.run("select.set", json!({"ids":[]})).unwrap();
    assert!(selected_stories(&app).is_empty());
    assert_eq!(shared(&app, |s| s.size), None);
}

#[test]
fn selected_groups_and_duplicate_frames_expand_once_in_thread_order() {
    let (mut app, frames, other) = fixture();
    app.run("select.set", json!({"ids":[frames[0],other]})).unwrap();
    let group = NodeId(app.run("object.group", json!({})).unwrap()["id"].as_u64().unwrap());
    app.session.active_mut().unwrap().selection.objects = vec![frames[1], group, frames[0]];
    let mut expected = frames.clone();
    expected.push(other);
    assert_eq!(selected_stories(&app), expected);
    assert!(text_style(&app).is_some());
}

#[test]
fn explicit_targets_are_preserved_and_unrelated_type_is_not_expanded() {
    let (mut app, frames, other) = fixture();
    for original in [json!({"id":other,"size":14}), json!({"ids":[other],"size":14}), json!({"id":null}), json!({"ids":null})] {
        let mut p = original.clone();
        target_selected_stories(&app, &mut p);
        assert_eq!(p, original);
    }
    char_cmd(&mut app, "text.setStyle", json!({"id":other,"size":14}));
    assert_eq!(text(&app, other).first_style().size, 14.0);
    assert!(frames.iter().all(|id| text(&app, *id).first_style().size == 12.0));
}

#[test]
fn character_and_paragraph_resets_are_single_undo_steps() {
    let (mut app, frames, _) = fixture();
    style(&mut app, json!({"tracking":90,"leading":20}));
    format(&mut app, json!({"rotation":30,"tcyUpDown":4,"tateChuYoko":true}));
    let before = frames.iter().map(|id| text(&app, *id).runs.clone()).collect::<Vec<_>>();
    let undo = history(&app);
    reset_panel(&mut app);
    assert_eq!(history(&app), undo + 1);
    assert_eq!(shared(&app, |s| s.tracking), Some(0.0));
    assert_eq!(shared(&app, |s| s.tate_chu_yoko), Some(false));
    app.run("edit.undo", json!({})).unwrap();
    assert_eq!(frames.iter().map(|id| text(&app, *id).runs.clone()).collect::<Vec<_>>(), before);
    paragraph::run_on_paragraphs(&mut app, "text.setFormat", json!({"leftIndent":8,"composer":"worldReady","hyphenate":true})).unwrap();
    tabs::apply(&mut app, &[TabStop { position: 36.0, align: Default::default(), leader: String::new(), align_on: '.' }]);
    let before = frames.iter().map(|id| text(&app, *id).paragraph_styles()).collect::<Vec<_>>();
    let undo = history(&app);
    paragraph::reset_panel(&mut app);
    assert_eq!(history(&app), undo + 1);
    assert_eq!(paragraph::shared(&app, |p| p.left_indent), Some(0.0));
    assert!(!paragraph::any_tabs(&app));
    app.run("edit.undo", json!({})).unwrap();
    assert_eq!(frames.iter().map(|id| text(&app, *id).paragraph_styles()).collect::<Vec<_>>(), before);
}

#[test]
fn font_preview_cancel_and_choice_cover_the_story() {
    let (mut app, frames, other) = fixture();
    let ctx = egui::Context::default();
    let original = frames.iter().map(|id| text(&app, *id).runs.clone()).collect::<Vec<_>>();
    crate::font_menu::apply(&mut app, &ctx, crate::font_menu::FontPick::Preview("Source Serif 4".into(), None));
    for id in &frames {
        assert!(text(&app, *id).runs.iter().all(|r| r.style.font_family == "Source Serif 4"));
    }
    crate::font_menu::apply(&mut app, &ctx, crate::font_menu::FontPick::EndPreview);
    assert_eq!(frames.iter().map(|id| text(&app, *id).runs.clone()).collect::<Vec<_>>(), original);
    let undo = history(&app);
    crate::font_menu::apply(&mut app, &ctx, crate::font_menu::FontPick::Chosen("Source Serif 4".into(), None));
    assert_eq!(history(&app), undo + 1);
    assert_eq!(shared(&app, |s| s.font_family.clone()), Some("Source Serif 4".into()));
    assert_eq!(text(&app, other).first_style().font_family, "Source Sans 3");
}

#[test]
fn clear_tabs_is_enabled_for_later_frames_when_the_selected_frame_has_none() {
    let (mut app, frames, _) = fixture();
    let doc = std::sync::Arc::make_mut(&mut app.session.active_mut().unwrap().doc);
    let NodeKind::Text(t) = &mut doc.node_mut(frames[1]).unwrap().kind else { panic!("text") };
    let mut p = t.para.clone();
    p.tabs = vec![TabStop { position: 48.0, align: Default::default(), leader: String::new(), align_on: '.' }];
    t.set_all_paras(p);
    assert!(paragraph::any_tabs(&app));
    assert_eq!(paragraph::shared(&app, |p| p.tabs.clone()), None);
    let ctx = egui::Context::default();
    crate::theme::install_fonts(&ctx);
    use crate::panels::tests_appearance::{click, frame_events, text_rect};
    let labels = frame_events(&ctx, &mut app, vec![], tabs::menu);
    let clear = text_rect(&labels, "   Clear All Tabs").center();
    let undo = history(&app);
    click(&ctx, &mut app, clear, tabs::menu);
    assert!(!paragraph::any_tabs(&app));
    assert_eq!(history(&app), undo + 1);
    app.run("edit.undo", json!({})).unwrap();
    assert!(paragraph::any_tabs(&app));
}

#[test]
fn type_tool_range_is_not_promoted_to_a_whole_story() {
    let (mut app, frames, _) = fixture();
    app.select_tool("type");
    use vectnor_tools::{PointerEvent, PointerKind};
    for kind in [PointerKind::Down, PointerKind::Up] {
        app.session.pointer(&PointerEvent::new(kind, 24.0, 30.0), Default::default()).unwrap();
    }
    assert_eq!(text_editing(&app).map(|v| v.0), Some(frames[0]));
    app.session.set_tool_option("select", &json!({"start":0,"end":1}));
    let source = joined(&app, &frames);
    let undo = history(&app);
    format(&mut app, json!({"underline":true}));
    assert_eq!(history(&app), undo + 1);
    let flags = frames.iter().flat_map(|id| text(&app, *id).runs.iter().flat_map(|r| r.text.chars().map(|_| r.style.underline))).collect::<Vec<_>>();
    assert!(flags[0]);
    assert!(flags.iter().skip(1).all(|v| !*v));
    assert_eq!(joined(&app, &frames), source);
}
