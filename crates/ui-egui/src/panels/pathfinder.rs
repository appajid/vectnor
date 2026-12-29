//! Pathfinder panel: Shape Modes (+ Expand) and Pathfinders, with icons drawn for Vectnor.

use egui::Ui;
use serde_json::json;

use super::{pstate, selection_len, set_pstate};
use crate::VectnorApp;
use crate::widgets::{self, menu_item};

pub const SHAPE_MODES: [(&str, &str, &str); 4] = [
    ("dc-pf-unite", "Unite", "unite"),
    ("dc-pf-minus-front", "Minus Front", "minusFront"),
    ("dc-pf-intersect", "Intersect", "intersect"),
    ("dc-pf-exclude", "Exclude", "exclude"),
];

pub const PATHFINDERS: [(&str, &str, &str); 6] = [
    ("dc-pf-divide", "Divide", "divide"),
    ("dc-pf-trim", "Trim", "trim"),
    ("dc-pf-merge", "Merge", "merge"),
    ("dc-pf-crop", "Crop", "crop"),
    ("dc-pf-outline", "Outline", "outline"),
    ("dc-pf-minus-back", "Minus Back", "minusBack"),
];

fn run(app: &mut VectnorApp, ui: &Ui, op: &str, label: &str) {
    if app.run(&format!("object.pathfinder.{op}"), json!({})).is_ok() {
        set_pstate(ui.ctx(), "pf-last", Some((op.to_string(), label.to_string())));
    }
}

/// The operations which normalize one path or compound accept one operand.
fn minimum_operands(op: &str) -> usize {
    if matches!(op, "unite" | "outline" | "divide") { 1 } else { 2 }
}

fn selection_hint(minimum: usize) -> &'static str {
    if minimum == 1 { "Select art" } else { "Select two or more objects, or a group" }
}

/// The shapes contributed by a lone object, including nested groups and layers. Guides,
/// clipping paths, images and empty containers do not contribute operands.
fn operands(app: &VectnorApp) -> usize {
    let alone = app.session.active().filter(|d| d.selection.len() == 1).and_then(|d| d.doc.node(*d.selection.objects.first()?));
    alone.map_or_else(|| selection_len(app), vectnor_engine::cmd::shape_count)
}

/// An operation's button, greyed out and saying what it needs unless the selection has `min` operands.
fn button(ui: &mut Ui, icon: &str, tip: &str, n: usize, min: usize) -> bool {
    let resp = widgets::icon_button_enabled(ui, icon, tip, false, n >= min, 34.0);
    if n < min {
        resp.on_hover_text(tl!(selection_hint(min)));
        return false;
    }
    resp.clicked()
}

pub fn show(app: &mut VectnorApp, ui: &mut Ui) {
    let n = operands(app);
    let t = crate::theme::Tokens::get(ui.ctx());
    widgets::subheader(ui, tl!("Shape Modes:"));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (icon, tip, op) in SHAPE_MODES {
            if button(ui, icon, tip, n, minimum_operands(op)) {
                run(app, ui, op, tip);
            }
        }
        ui.add_enabled_ui(false, |ui| {
            let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width().min(90.0), 26.0), egui::Sense::hover());
            ui.painter().rect_filled(r, 2, t.hover.gamma_multiply(0.5));
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, tl!("Expand"), egui::FontId::proportional(12.5), t.text_disabled);
        })
        .response
        .on_disabled_hover_text(tl!("Expand applies to compound shapes (Alt-click a shape mode) — on the roadmap"));
    });
    widgets::subheader(ui, tl!("Pathfinders:"));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for (icon, tip, op) in PATHFINDERS {
            if button(ui, icon, tip, n, minimum_operands(op)) {
                run(app, ui, op, tip);
            }
        }
    });
}

pub fn menu(app: &mut VectnorApp, ui: &mut Ui) {
    menu_item(ui, tl!("Trap…"), false, false);
    let last: Option<(String, String)> = pstate(ui.ctx(), "pf-last");
    let label =
        last.as_ref().map(|(_, l)| crate::i18n::fmt(tl!("Repeat {name}"), &[("name", tl!(l))])).unwrap_or_else(|| tl!("Repeat Pathfinder").into());
    if menu_item(ui, &label, last.as_ref().is_some_and(|(op, _)| operands(app) >= minimum_operands(op)), false)
        && let Some((op, l)) = last
    {
        run(app, ui, &op, &l);
    }
    menu_item(ui, tl!("Pathfinder Options…"), false, false);
    ui.separator();
    menu_item(ui, tl!("Make Compound Shape"), false, false);
    menu_item(ui, tl!("Release Compound Shape"), false, false);
    menu_item(ui, tl!("Expand Compound Shape"), false, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectnor_engine::doc::{NodeId, NodeKind};

    /// #1635: a stroked object expanded inside a group leaves a group holding one group (its fill
    /// and its outlined stroke). The Shape Modes take the group's shapes, so they stay enabled, and
    /// Unite merges the fill and the stroke into one path.
    #[test]
    fn shape_modes_take_the_shapes_of_an_expanded_stroke_in_a_group() {
        let mut app = VectnorApp::new(vectnor_engine::Session::new(), Default::default());
        app.run("file.new", json!({"width": 200, "height": 200})).unwrap();
        app.run("shape.rectangle", json!({"x": 10, "y": 10, "width": 50, "height": 50})).unwrap();
        app.run("stroke.set", json!({"weight": 10})).unwrap();
        app.run("object.group", json!({})).unwrap();
        app.run("object.expand", json!({})).unwrap();
        let doc = &app.session.active().unwrap().doc;
        let group = doc.node(*app.session.active().unwrap().selection.objects.first().unwrap()).unwrap();
        let members = group.children().unwrap();
        assert_eq!(members.len(), 1, "one member: the expanded rectangle");
        assert!(matches!(members[0].kind, NodeKind::Group { .. }), "the fill and the outlined stroke, grouped");
        assert_eq!(operands(&app), 2, "the fill and the outlined stroke");
        let id = app.run("object.pathfinder.unite", json!({})).unwrap()["ids"][0].as_u64().unwrap();
        let united = app.session.active().unwrap().doc.node(NodeId(id)).unwrap();
        assert!(matches!(united.kind, NodeKind::Path { .. }), "one path, the stroke's inner edge gone: {:?}", united.kind);
        let b = united.geometric_bounds().unwrap();
        assert_eq!((b.x0, b.y0, b.x1, b.y1), (5.0, 5.0, 65.0, 65.0), "the stroke's outer edge");
    }
}
#[cfg(test)]
mod single_path_unite_tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, Rect, Vec2};
    use vectnor_doc::NodeKind;

    fn app(compound: bool) -> VectnorApp {
        let mut app = VectnorApp::new(vectnor_engine::Session::new(), Default::default());
        app.run("file.new", json!({"width":200,"height":100})).unwrap();
        if compound {
            let a = app.run("path.create", json!({"d":"M 10 10 H 70 V 70 H 10 Z"})).unwrap()["id"].clone();
            let b = app.run("path.create", json!({"d":"M 40 10 H 100 V 70 H 40 Z"})).unwrap()["id"].clone();
            app.run("select.set", json!({"ids":[a,b]})).unwrap();
            app.run("object.compoundPath.make", json!({})).unwrap();
        } else {
            app.run("path.create", json!({"d":"M 10 10 H 70 V 70 H 10 Z M 40 10 H 100 V 70 H 40 Z"})).unwrap();
        }
        app
    }

    fn ctx() -> egui::Context {
        let ctx = egui::Context::default();
        crate::theme::install_fonts(&ctx);
        egui_extras::install_image_loaders(&ctx);
        ctx
    }

    fn frame(app: &mut VectnorApp, ctx: &egui::Context, events: Vec<Event>, menu_frame: bool) -> egui::FullOutput {
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(640.0, 240.0))), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| if menu_frame { menu(app, ui) } else { show(app, ui) });
        out.textures_delta.clear();
        out
    }

    fn click(app: &mut VectnorApp, ctx: &egui::Context, at: Pos2, menu_frame: bool) {
        let press = |pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(app, ctx, vec![Event::PointerMoved(at), press(true)], menu_frame);
        frame(app, ctx, vec![press(false)], menu_frame);
    }

    fn unite_icon(out: &egui::FullOutput) -> Pos2 {
        fn center(shape: &egui::Shape) -> Option<Pos2> {
            match shape {
                egui::Shape::Rect(rect) if rect.brush.is_some() => Some(rect.rect.center()),
                egui::Shape::Mesh(m) if !m.vertices.is_empty() => {
                    Some(Rect::from_points(&m.vertices.iter().map(|v| v.pos).collect::<Vec<_>>()).center())
                }
                egui::Shape::Vec(children) => children.iter().find_map(center),
                _ => None,
            }
        }
        out.shapes.iter().find_map(|s| center(&s.shape)).expect("panel icon")
    }

    fn selected_subpaths(app: &VectnorApp) -> usize {
        let st = app.session.active().unwrap();
        let node = st.doc.node(*st.selection.objects.first().unwrap()).unwrap();
        match &node.kind {
            NodeKind::Path { path, .. } => path.subpaths.len(),
            NodeKind::Compound { children, .. } => children.len(),
            _ => panic!("not a path"),
        }
    }

    #[test]
    fn single_path_unite_button_merges_contours_with_one_undo_step() {
        for compound in [false, true] {
            let mut app = app(compound);
            let ctx = ctx();
            assert_eq!(selected_subpaths(&app), 2);
            let before = serde_json::to_value(app.session.doc().unwrap().doc.as_ref()).unwrap();
            let steps = app.session.doc().unwrap().history.undo.len();
            let at = unite_icon(&frame(&mut app, &ctx, vec![], false));
            click(&mut app, &ctx, at, false);
            assert_eq!(app.session.doc().unwrap().history.undo.len(), steps + 1, "single-path Unite is reachable through the button");
            assert_eq!(selected_subpaths(&app), 1);
            app.run("edit.undo", json!({})).unwrap();
            assert_eq!(serde_json::to_value(app.session.doc().unwrap().doc.as_ref()).unwrap(), before);
        }
    }

    #[test]
    fn single_path_unite_counts_only_contributing_art() {
        let mut app = VectnorApp::new(vectnor_engine::Session::new(), Default::default());
        app.run("file.new", json!({})).unwrap();
        assert_eq!(operands(&app), 0);
        let layer = app.session.doc().unwrap().doc.layers[0].id.0;
        app.run("select.set", json!({"ids":[layer]})).unwrap();
        assert_eq!(operands(&app), 0, "an empty layer contributes no shapes");
        let path = app.run("path.create", json!({"d":"M0 0H10V10Z"})).unwrap()["id"].clone();
        app.run("select.set", json!({"ids":[path]})).unwrap();
        assert_eq!(operands(&app), 1);
    }

    #[test]
    fn single_path_unite_repeats_from_the_panel_menu() {
        let mut app = app(false);
        let ctx = ctx();
        let at = unite_icon(&frame(&mut app, &ctx, vec![], false));
        click(&mut app, &ctx, at, false);
        app.run("path.create", json!({"d":"M 10 10 H 70 V 70 H 10 Z M 40 10 H 100 V 70 H 40 Z"})).unwrap();
        let steps = app.session.doc().unwrap().history.undo.len();
        let out = frame(&mut app, &ctx, vec![], true);
        let at = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text.trim() == "Repeat Unite" => Some(t.visual_bounding_rect().center()),
                _ => None,
            })
            .expect("Repeat Unite menu item");
        click(&mut app, &ctx, at, true);
        assert_eq!(selected_subpaths(&app), 1);
        assert_eq!(app.session.doc().unwrap().history.undo.len(), steps + 1);
    }
    #[test]
    fn single_path_unite_repeat_keeps_two_operand_operations_disabled() {
        let mut app = VectnorApp::new(vectnor_engine::Session::new(), Default::default());
        app.run("file.new", json!({"width":200,"height":100})).unwrap();
        let a = app.run("shape.rectangle", json!({"x":10,"y":10,"width":60,"height":60})).unwrap()["id"].clone();
        let b = app.run("shape.rectangle", json!({"x":40,"y":10,"width":60,"height":60})).unwrap()["id"].clone();
        app.run("select.set", json!({"ids":[a,b]})).unwrap();
        let ctx = ctx();
        let mut apply = true;
        let mut setup = ctx.run_ui(egui::RawInput::default(), |ui| {
            if apply {
                apply = false;
                super::run(&mut app, ui, "minusFront", "Minus Front");
            }
        });
        setup.textures_delta.clear();
        assert_eq!(selected_subpaths(&app), 1);
        let before = serde_json::to_value(app.session.doc().unwrap().doc.as_ref()).unwrap();
        let steps = app.session.doc().unwrap().history.undo.len();
        let status = app.ui.status.clone();
        let out = frame(&mut app, &ctx, vec![], true);
        let at = out
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::Text(t) if t.galley.job.text.trim() == "Repeat Minus Front" => Some(t.visual_bounding_rect().center()),
                _ => None,
            })
            .unwrap();
        click(&mut app, &ctx, at, true);
        assert_eq!(app.session.doc().unwrap().history.undo.len(), steps);
        assert_eq!(serde_json::to_value(app.session.doc().unwrap().doc.as_ref()).unwrap(), before);
        assert_eq!(app.ui.status, status, "disabled Repeat must not dispatch a failing operation");
    }
}
