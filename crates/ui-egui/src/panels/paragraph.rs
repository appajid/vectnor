//! Paragraph panel: seven alignment buttons, Paragraph Direction (with the Indic options), indents,
//! space before/after, Hyphenate, Mojikumi Set and Kinsoku Set (with the East Asian options); the panel menu
//! picks the Single-line or Every-line Composer.

use egui::{Ui, vec2};
use serde_json::{Value, json};
use vectnor_doc::{Composer, Justify, NodeKind, ParaStyle, TextObject};

use super::character::text_style;
use super::{pstate, set_pstate};
use crate::VectnorApp;
use crate::theme::Tokens;
use crate::widgets::{self, menu_item};

pub const ALIGNMENTS: [(Justify, &str, &str, &str); 7] = [
    (Justify::Left, "dc-para-left", "Align left", "left"),
    (Justify::Center, "dc-para-center", "Align center", "center"),
    (Justify::Right, "dc-para-right", "Align right", "right"),
    (Justify::JustifyLeft, "dc-para-justify-left", "Justify with last line aligned left", "justifyLeft"),
    (Justify::JustifyCenter, "dc-para-justify-center", "Justify with last line aligned center", "justifyCenter"),
    (Justify::JustifyRight, "dc-para-justify-right", "Justify with last line aligned right", "justifyRight"),
    (Justify::JustifyAll, "dc-para-justify-all", "Justify all lines", "justifyAll"),
];

/// Paragraph attributes apply to the selected text objects' paragraphs or, while the Type tool
/// edits text, to the paragraphs its selection (or caret) touches (ending its typing session).
fn format(app: &mut VectnorApp, p: Value) {
    para_cmd(app, "text.setFormat", p);
}

fn para_cmd(app: &mut VectnorApp, cmd: &str, p: Value) {
    run_on_paragraphs(app, cmd, p).ok();
}

pub(crate) fn run_on_paragraphs(app: &mut VectnorApp, cmd: &str, mut p: Value) -> Result<Value, String> {
    if let Some((id, a, b)) = super::character::text_editing(app) {
        super::character::end_typing(app);
        p["ids"] = json!([id.0]);
        p["start"] = json!(a);
        p["end"] = json!(b);
    } else {
        super::character::target_selected_stories(app, &mut p);
    }
    app.run(cmd, p)
}

/// Visit exactly the paragraphs the panel edits; an empty frame still has its insertion
/// paragraph. Text is split once per frame, rather than once for each paragraph's direction.
fn visit_paragraphs(app: &VectnorApp, mut f: impl FnMut(&ParaStyle, &str)) {
    let visit = |t: &TextObject, range: std::ops::Range<usize>, f: &mut dyn FnMut(&ParaStyle, &str)| {
        let text = t.plain_text();
        for (i, text) in text.split('\n').enumerate().filter(|(i, _)| range.contains(i)) {
            f(t.para_at(i), text);
        }
    };
    if let Some((id, a, b)) = super::character::text_editing(app) {
        if let Some(NodeKind::Text(t)) = app.session.active().and_then(|s| s.doc.node(id)).map(|n| &n.kind) {
            visit(t, t.paragraphs_in(a, b), &mut f);
        }
    } else {
        for t in super::character::selected_story_texts(app) {
            visit(t, 0..t.paragraph_count(), &mut f);
        }
    }
}

fn shared_value<T: PartialEq>(app: &VectnorApp, mut f: impl FnMut(&ParaStyle, &str) -> T) -> Option<T> {
    let mut value = None;
    let mut mixed = false;
    visit_paragraphs(app, |p, text| {
        let next = f(p, text);
        if value.as_ref().is_some_and(|old| old != &next) {
            mixed = true;
        }
        if value.is_none() {
            value = Some(next);
        }
    });
    if mixed { None } else { value }
}

pub(crate) fn shared<T: PartialEq>(app: &VectnorApp, f: impl Fn(&ParaStyle) -> T) -> Option<T> {
    shared_value(app, |p, _| f(p))
}

fn shared_direction(app: &VectnorApp) -> Option<bool> {
    shared_value(app, |p, text| vectnor_text::paragraph_is_rtl(text, p.direction))
}

fn shared_alignment(app: &VectnorApp) -> Option<Justify> {
    shared_value(app, |p, text| shown_alignment(p.justify, vectnor_text::paragraph_is_rtl(text, p.direction)))
}

pub(crate) fn any_tabs(app: &VectnorApp) -> bool {
    let mut any = false;
    visit_paragraphs(app, |p, _| {
        any |= !p.tabs.is_empty();
    });
    any
}

/// The alignment button that shows `justify` in a paragraph running right to left (`rtl`) or not:
/// Auto aligns to the start of its direction.
fn shown_alignment(justify: Justify, rtl: bool) -> Justify {
    match justify {
        Justify::Auto if rtl => Justify::Right,
        Justify::Auto => Justify::Left,
        j => j,
    }
}

/// The seven alignment buttons, `size` points square, the one of `para`'s alignment on (the
/// Paragraph panel's and the Properties panel's).
pub fn alignment_buttons(app: &mut VectnorApp, ui: &mut Ui, _para: &ParaStyle, size: f32) {
    let shown = shared_alignment(app);
    for (j, icon, tip, id) in ALIGNMENTS {
        if widgets::icon_button(ui, icon, tip, shown == Some(j), size).clicked() {
            para_cmd(app, "text.setStyle", json!({"justify": id}));
        }
    }
}

/// The Hyphenate checkbox of `para`'s paragraphs.
pub fn hyphenate_check(app: &mut VectnorApp, ui: &mut Ui, _para: &ParaStyle) {
    let on = shared(app, |p| p.hyphenate) == Some(true);
    if widgets::check(ui, tl!("Hyphenate"), on, true) {
        format(app, json!({"hyphenate": !on}));
    }
}

pub fn show(app: &mut VectnorApp, ui: &mut Ui) {
    let t = Tokens::get(ui.ctx());
    let Some((_, para)) = text_style(app) else {
        super::empty_state(ui, "pilcrow", tl!("No text selected"), tl!("Select a text object to edit its paragraph attributes."));
        return;
    };
    let rtl = shared_direction(app);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        alignment_buttons(app, ui, &para, 28.0);
        // Paragraph direction, with the Middle Eastern (Indic) options.
        if app.session.prefs.show_indic_options {
            ui.add_space(6.0);
            for (to_rtl, icon, tip, id) in [
                (false, "dc-para-ltr", tl!("Left-to-Right Paragraph Direction"), "leftToRight"),
                (true, "dc-para-rtl", tl!("Right-to-Left Paragraph Direction"), "rightToLeft"),
            ] {
                if widgets::icon_button(ui, icon, tip, rtl == Some(to_rtl), 28.0).clicked() {
                    format(app, json!({"direction": id}));
                }
            }
        }
    });
    ui.add_space(4.0);
    let fw = ((ui.available_width() - 66.0) / 2.0).clamp(60.0, 100.0);
    // Indents and paragraph spacing are distances (General); type sizes follow Units ▸ Type.
    let unit = app.session.general_unit();
    let label = |ui: &mut Ui, s: &str, tip: &str| {
        let l = ui.add_sized(vec2(22.0, 24.0), egui::Label::new(egui::RichText::new(s).size(11.5).strong().color(t.text))).on_hover_text(tip);
        crate::scrub::note_label(ui, l.rect);
    };
    egui::Grid::new("para-grid").num_columns(4).spacing([4.0, 4.0]).show(ui, |ui| {
        label(ui, "→|", tl!("Left Indent"));
        if let Some(v) = widgets::spin_field(ui, "pa-li", shared(app, |p| p.left_indent), unit, fw, 1.0, -1296.0, &[]) {
            format(app, json!({"leftIndent": v}));
        }
        label(ui, "|←", tl!("Right Indent"));
        if let Some(v) = widgets::spin_field(ui, "pa-ri", shared(app, |p| p.right_indent), unit, fw, 1.0, -1296.0, &[]) {
            format(app, json!({"rightIndent": v}));
        }
        ui.end_row();
        label(ui, "1→", tl!("First-line Left Indent"));
        if let Some(v) = widgets::spin_field(ui, "pa-fi", shared(app, |p| p.first_line_indent), unit, fw, 1.0, -1296.0, &[]) {
            format(app, json!({"firstLineIndent": v}));
        }
        ui.label("");
        ui.label("");
        ui.end_row();
        label(ui, "↑¶", tl!("Space Before Paragraph"));
        if let Some(v) = widgets::spin_field(ui, "pa-sb", shared(app, |p| p.space_before), unit, fw, 1.0, 0.0, &[]) {
            format(app, json!({"spaceBefore": v}));
        }
        label(ui, "↓¶", tl!("Space After Paragraph"));
        if let Some(v) = widgets::spin_field(ui, "pa-sa", shared(app, |p| p.space_after), unit, fw, 1.0, 0.0, &[]) {
            format(app, json!({"spaceAfter": v}));
        }
        ui.end_row();
    });
    ui.add_space(4.0);
    if pstate::<bool>(ui.ctx(), "pa-hide-options") {
        return;
    }
    hyphenate_check(app, ui, &para);
    // Japanese composition: how punctuation is spaced (JLREQ 3.1), with the East Asian options.
    if app.session.prefs.show_east_asian_options {
        ui.horizontal(|ui| {
            widgets::dim_label(ui, tl!("Mojikumi Set"));
            let sets = [tl!("None"), tl!("Line-end Punctuation Half Width")];
            let current = match shared(app, |p| p.mojikumi) {
                Some(vectnor_doc::Mojikumi::LineEndHalf) => sets[1],
                Some(_) => sets[0],
                None => "",
            };
            // Already translated: shown as they are.
            if let Some(i) = widgets::dropdown_names(ui, "pa-mojikumi", current, &sets, ui.available_width() - 4.0) {
                format(app, json!({"mojikumi": if i == 1 { "lineEndHalf" } else { "none" }}));
            }
        });
        // Which characters may not start or end a line.
        ui.horizontal(|ui| {
            use vectnor_doc::Kinsoku;
            widgets::dim_label(ui, tl!("Kinsoku Set"));
            let sets = [(tl!("None"), Kinsoku::None, "none"), (tl!("Hard"), Kinsoku::Hard, "hard"), (tl!("Soft"), Kinsoku::Soft, "soft")];
            let names = sets.map(|s| s.0);
            let current = sets.iter().find(|s| Some(s.1) == shared(app, |p| p.kinsoku)).map_or("", |s| s.0);
            // Already translated: shown as they are.
            if let Some(i) = widgets::dropdown_names(ui, "pa-kinsoku", current, &names, ui.available_width() - 4.0)
                && let Some((_, _, key)) = sets.get(i)
            {
                format(app, json!({"kinsoku": key}));
            }
        });
    }
}

pub fn menu(app: &mut VectnorApp, ui: &mut Ui) {
    let style = text_style(app);
    let has = style.is_some();
    let hidden: bool = pstate(ui.ctx(), "pa-hide-options");
    if menu_item(ui, if hidden { tl!("Show Options") } else { tl!("Hide Options") }, true, false) {
        set_pstate(ui.ctx(), "pa-hide-options", !hidden);
    }
    ui.separator();
    for l in [tl!("Roman Hanging Punctuation"), tl!("Justification…"), tl!("Hyphenation…")] {
        menu_item(ui, l, false, false);
    }
    // How leading is measured (Japanese layout measures it from em box top to em box top), with
    // the East Asian options.
    if app.session.prefs.show_east_asian_options {
        ui.separator();
        let leading = shared(app, |p| p.leading_model);
        let top_to_top = leading == Some(vectnor_doc::LeadingModel::EmBoxTop);
        if menu_item(ui, tl!("Top-to-Top Leading"), has, top_to_top) {
            format(app, json!({"leadingModel": "emBoxTop"}));
        }
        if menu_item(ui, tl!("Bottom-to-Bottom Leading"), has, leading == Some(vectnor_doc::LeadingModel::RomanBaseline)) {
            format(app, json!({"leadingModel": "romanBaseline"}));
        }
        // Hanging punctuation: a comma or full stop ending a line stands outside it.
        let hang = shared(app, |p| p.burasagari);
        ui.add_enabled_ui(has, |ui| {
            // Indented like the items beside it (their check column).
            ui.menu_button(format!("   {}", tl!("Burasagari")), |ui| {
                use vectnor_doc::Burasagari;
                for (label, b, key) in [
                    (tl!("None"), Burasagari::None, "none"),
                    (tl!("Regular"), Burasagari::Standard, "standard"),
                    (tl!("Force"), Burasagari::Forced, "forced"),
                ] {
                    if menu_item(ui, label, true, hang == Some(b)) {
                        format(app, json!({"burasagari": key}));
                    }
                }
            });
        });
    }
    ui.separator();
    let composer = shared(app, |p| p.composer);
    for (c, label, id) in [
        (Composer::SingleLine, tl!("Single-line Composer"), "singleLine"),
        (Composer::EveryLine, tl!("Every-line Composer"), "everyLine"),
        (Composer::WorldReadyParagraph, "World-Ready Paragraph Composer", "worldReadyParagraph"),
    ] {
        if menu_item(ui, label, has, composer == Some(c)) {
            format(app, json!({ "composer": id }));
        }
    }
    ui.separator();
    if menu_item(ui, tl!("Reset Panel"), has, false) {
        reset_panel(app);
    }
}

pub(super) fn reset_panel(app: &mut VectnorApp) {
    super::character::end_typing(app);
    let owns = app.session.active().is_some_and(|s| s.undo_group.is_none());
    if owns {
        app.session.begin_undo_group();
    }
    para_cmd(app, "text.setStyle", json!({"justify": "auto"}));
    format(
        app,
        json!({"leftIndent": 0, "rightIndent": 0, "firstLineIndent": 0, "spaceBefore": 0, "spaceAfter": 0, "hyphenate": false, "direction": "auto", "leadingModel": "romanBaseline", "burasagari": "standard", "kinsoku": "hard", "composer": "everyLine"}),
    );
    run_on_paragraphs(app, "text.tabs.clear", json!({})).ok();
    if owns {
        app.session.end_undo_group(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectnor_engine::Session;

    /// New Hebrew type aligns to the start of its direction (Align Right shows), an explicit
    /// alignment stays as chosen, and Paragraph Direction (with the Indic options) sets the
    /// direction: Auto then follows it.
    #[test]
    fn alignment_buttons_show_the_resolved_alignment_and_direction_sets_it() {
        let mut app = VectnorApp::new(Session::new(), Default::default());
        app.session.execute("file.new", &json!({"width": 400, "height": 200})).unwrap();
        app.session.execute("text.create", &json!({"x": 200, "y": 50, "text": "שלום"})).unwrap();
        let shown = |app: &VectnorApp| shared_alignment(app).unwrap();
        assert_eq!(shown(&app), Justify::Right);
        app.session.execute("text.setStyle", &json!({"justify": "left"})).unwrap();
        assert_eq!(shown(&app), Justify::Left);
        app.session.execute("text.setStyle", &json!({"justify": "auto"})).unwrap();
        app.session.execute("text.setFormat", &json!({"direction": "leftToRight"})).unwrap();
        assert_eq!(shown(&app), Justify::Left);
        // The direction buttons show with the Indic options only.
        let tips = |app: &mut VectnorApp| {
            let ctx = egui::Context::default();
            let mut frame = ctx.run_ui(egui::RawInput::default(), |ui| show(app, ui));
            frame.textures_delta.clear();
            frame.shapes.len()
        };
        let without = tips(&mut app);
        app.session.prefs.show_indic_options = true;
        assert!(tips(&mut app) > without, "two more buttons");
    }
}
