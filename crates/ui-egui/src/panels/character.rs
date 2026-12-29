//! Character panel: font family / style, size, leading, kerning, tracking, vertical and horizontal
//! scale, baseline shift, character rotation and the caps / underline / strikethrough toggles.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

use egui::{Key, Ui, vec2};
use serde_json::{Value, json};
use vectnor_doc::setup::{LANGUAGES, char_language_name};
use vectnor_doc::{CharStyle, Node, NodeId, NodeKind, TextKind, TextObject};
use vectnor_tools::{Mods, ToolKey};

use super::{first_selected, pstate, set_pstate};
use crate::VectnorApp;
use crate::theme::Tokens;
use crate::widgets::{self, SpinPick, menu_item};

/// The Font Size and Leading dropdowns' presets in points (Leading's after its Auto entry), shown
/// in the type unit.
pub const SIZE_PRESETS: [f64; 15] = [6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 18.0, 21.0, 24.0, 36.0, 48.0, 60.0, 72.0];
/// The Kerning and Tracking dropdowns' presets in 1/1000 em.
pub const TRACKING_PRESETS: [f64; 14] = [-100.0, -75.0, -50.0, -25.0, -10.0, -5.0, 0.0, 5.0, 10.0, 25.0, 50.0, 75.0, 100.0, 200.0];
pub const SCALE_PRESETS: [f64; 8] = [25.0, 50.0, 75.0, 90.0, 100.0, 110.0, 125.0, 150.0];

/// The character style shown by the panel: the selected range's (or the caret's) while the Type
/// tool edits text, else the first selected text object's first run. With it, the paragraph
/// attributes of the paragraph the selection starts in (else of the first paragraph).
pub(crate) fn text_style(app: &VectnorApp) -> Option<(CharStyle, vectnor_doc::ParaStyle)> {
    let doc = font_picker_document(app)?;
    if let Some((id, a, b)) = editing_in(app, doc)
        && let Some(NodeKind::Text(t)) = doc.node(id).map(|n| &n.kind)
    {
        return Some((vectnor_text::edit::insertion_style(&t.runs, a, b), t.para_at(t.paragraphs_in(a, a).start).clone()));
    }
    if let Some(n) = first_selected(app).and_then(|n| doc.node(n.id))
        && let NodeKind::Text(t) = &n.kind
    {
        return Some((t.first_style(), t.para_at(0).clone()));
    }
    let scope = selected_scope_in(app, doc);
    let Some(NodeKind::Text(t)) = scope.frames.first().and_then(|id| scope.nodes.get(id)).map(|n| &n.kind) else { return None };
    Some((t.first_style(), t.para_at(0).clone()))
}

/// Font rows compare against the committed family while their hover preview is on screen.
fn font_picker_document(app: &VectnorApp) -> Option<&vectnor_doc::Document> {
    let st = app.session.active()?;
    Some(st.interaction.as_ref().filter(|it| it.label == crate::font_menu::PREVIEW_LABEL).map_or(&*st.doc, |it| &*it.doc))
}

/// `f` of the character styles the panels act on: the runs the Type tool's selection covers (the
/// caret's style at a caret), else every run of the selected stories, groups' included. `None` (a
/// blank field) where they differ, or with no type.
pub(crate) fn shared<T: PartialEq>(app: &VectnorApp, f: impl Fn(&CharStyle) -> T) -> Option<T> {
    shared_in(app, &app.session.active()?.doc, f)
}

/// Preserve mixed font fields over the original range, even after all of it reflows away.
pub(crate) fn font_picker_shared<T: PartialEq>(app: &VectnorApp, f: impl Fn(&CharStyle) -> T) -> Option<T> {
    shared_in(app, font_picker_document(app)?, f)
}

fn shared_in<T: PartialEq>(app: &VectnorApp, doc: &vectnor_doc::Document, f: impl Fn(&CharStyle) -> T) -> Option<T> {
    let text = |id: NodeId| match doc.node(id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => Some(t),
        _ => None,
    };
    let mut acc = Shared::None;
    if let Some((id, a, b)) = editing_in(app, doc) {
        let t = text(id)?;
        if b <= a {
            return Some(f(&vectnor_text::edit::insertion_style(&t.runs, a, b)));
        }
        let mut end = 0;
        for r in &t.runs {
            let start = end;
            end += r.text.len();
            if start < b && end > a {
                acc.add(f(&r.style));
            }
        }
    } else {
        let scope = selected_scope_in(app, doc);
        for id in &scope.frames {
            if let Some(NodeKind::Text(t)) = scope.nodes.get(id).map(|n| &n.kind) {
                t.runs.iter().for_each(|r| acc.add(f(&r.style)));
            }
        }
    }
    acc.value()
}

/// One snapshot's selected stories. No cache survives a document edit or thread change.
#[derive(Default)]
struct StoryScope<'a> {
    frames: Vec<NodeId>,
    nodes: HashMap<NodeId, &'a Node>,
}

fn selected_scope(app: &VectnorApp) -> StoryScope<'_> {
    let Some(st) = app.session.active() else { return StoryScope::default() };
    selected_scope_in(app, &st.doc)
}

fn selected_scope_in<'a>(app: &VectnorApp, doc: &'a vectnor_doc::Document) -> StoryScope<'a> {
    let Some(st) = app.session.active() else { return StoryScope::default() };
    let mut nodes = HashMap::new();
    doc.walk(|node| {
        nodes.insert(node.id, node);
    });
    let area = |id: &NodeId| matches!(nodes.get(id).map(|n| &n.kind), Some(NodeKind::Text(t)) if matches!(t.kind, TextKind::Area { .. }));
    let mut threads = HashMap::new();
    for thread in &doc.text_threads {
        for id in thread.iter().filter(|id| area(id)) {
            threads.entry(*id).or_insert(thread);
        }
    }
    let mut frames = Vec::new();
    let mut taken = HashSet::new();
    for selected in st.selection.objects.iter().filter_map(|id| nodes.get(id)) {
        selected.walk(&mut |child| {
            if !matches!(child.kind, NodeKind::Text(_)) || taken.contains(&child.id) {
                return;
            }
            if let Some(thread) = threads.get(&child.id) {
                for id in thread.iter().filter(|id| area(id)) {
                    if taken.insert(*id) {
                        frames.push(*id);
                    }
                }
            } else if taken.insert(child.id) {
                frames.push(child.id);
            }
        });
    }
    StoryScope { frames, nodes }
}

/// Selection-tool formatting includes each selected text object's whole story, once and in
/// thread order. Locked/hidden frames are included; groups expand to their contained type.
pub(crate) fn selected_stories(app: &VectnorApp) -> Vec<NodeId> {
    selected_scope(app).frames
}

pub(crate) fn selected_story_texts(app: &VectnorApp) -> Vec<&TextObject> {
    let scope = selected_scope(app);
    scope
        .frames
        .into_iter()
        .filter_map(|id| match scope.nodes.get(&id).copied().map(|n| &n.kind) {
            Some(NodeKind::Text(t)) => Some(t.as_ref()),
            _ => None,
        })
        .collect()
}

/// Explicit targets retain the command's existing meaning; symbol definitions are never traversed.
pub(crate) fn target_selected_stories(app: &VectnorApp, params: &mut Value) {
    if params.get("ids").is_some() || params.get("id").is_some() || app.session.active().is_none() {
        return;
    }
    let ids = selected_stories(app);
    if let Some(p) = params.as_object_mut()
        && !ids.is_empty()
    {
        p.insert("ids".into(), json!(ids));
    }
}

/// The value a run of styles share so far ([`shared`]).
enum Shared<T> {
    None,
    Same(T),
    Differ,
}

impl<T: PartialEq> Shared<T> {
    fn add(&mut self, v: T) {
        match self {
            Shared::None => *self = Shared::Same(v),
            Shared::Same(x) if *x != v => *self = Shared::Differ,
            _ => {}
        }
    }
    fn value(self) -> Option<T> {
        match self {
            Shared::Same(v) => Some(v),
            _ => None,
        }
    }
}

fn style(app: &mut VectnorApp, p: Value) {
    char_cmd(app, "text.setStyle", p);
}
fn format(app: &mut VectnorApp, p: Value) {
    char_cmd(app, "text.setFormat", p);
}

/// Apply character attributes: to the selected range while the Type tool edits text (the whole
/// object when nothing is selected), else to the selected text objects.
fn char_cmd(app: &mut VectnorApp, cmd: &str, mut p: Value) {
    if text_editing(app).is_none() {
        target_selected_stories(app, &mut p);
        app.run(cmd, p).ok();
        return;
    }
    range_style(app, p);
}

/// The faces Type › Bold and Type › Italic switch to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Bold,
    Italic,
}

/// Words of a style name that set its weight: a style without any is the family's regular weight.
const WEIGHTS: [&str; 16] = [
    "thin",
    "hairline",
    "extralight",
    "ultralight",
    "light",
    "book",
    "medium",
    "semibold",
    "demibold",
    "demi",
    "bold",
    "extrabold",
    "ultrabold",
    "heavy",
    "black",
    "ultra",
];

/// Words that name the regular weight, upright: not part of what Bold and Italic keep.
const PLAIN: [&str; 5] = ["regular", "normal", "roman", "plain", "upright"];

/// A style name's (bold, regular weight, italic, the other words): `Bold Italic` is (true, false,
/// true, []), `Narrow Italic` (false, true, true, ["narrow"]), `SemiBold` (false, false, false, []).
fn face_of(style: &str) -> (bool, bool, bool, Vec<String>) {
    let words: Vec<String> = style.split([' ', '-', '_']).filter(|w| !w.is_empty()).map(str::to_ascii_lowercase).collect();
    let italic = words.iter().any(|w| w == "italic" || w == "oblique");
    let bold = words.iter().any(|w| w == "bold");
    let regular = !words.iter().any(|w| WEIGHTS.contains(&w.as_str()));
    let mut rest: Vec<String> =
        words.into_iter().filter(|w| !WEIGHTS.contains(&w.as_str()) && !PLAIN.contains(&w.as_str()) && w != "italic" && w != "oblique").collect();
    rest.sort();
    (bold, regular, italic, rest)
}

/// The style of `styles` that is bold (else of regular weight) and italic (else upright), with the
/// same other words as style `like` (a Narrow face stays Narrow, a plain one plain).
fn pick_face<'a>(styles: &'a [String], bold: bool, italic: bool, like: &str) -> Option<&'a str> {
    let (.., keep) = face_of(like);
    styles
        .iter()
        .map(String::as_str)
        .filter(|s| {
            let (b, r, i, rest) = face_of(s);
            i == italic && (if bold { b } else { r }) && rest == keep
        })
        // `Regular` before `Regular Text`-like doubles: the plainest name is the family's own face.
        .min_by_key(|s| s.len())
}

/// Type › Bold and Type › Italic (Cmd+Shift+B / Cmd+Shift+I while the Type tool edits text, as in
/// page layout apps): the family's own Bold or Italic face for the text the panels act on, or back
/// to its regular weight (upright) when it already is bold (italic). No fake bold or slant: a family
/// without that face is left as it is, and the message says so (#724).
pub(crate) fn toggle_face(app: &mut VectnorApp, face: Face) -> Result<Value, String> {
    let (s, _) = text_style(app).ok_or("select some type first")?;
    let styles = vectnor_text::FontDb::global().styles(&s.font_family);
    let (bold, _, italic, _) = face_of(&s.font_style);
    let (want_bold, want_italic) = match face {
        Face::Bold => (!bold, italic),
        Face::Italic => (bold, !italic),
    };
    let Some(name) = pick_face(&styles, want_bold, want_italic, &s.font_style) else {
        let wanted = match (want_bold, want_italic) {
            (true, true) => "Bold Italic",
            (true, false) => "Bold",
            (false, true) => "Italic",
            (false, false) => "Regular",
        };
        return Err(format!("{} has no {} style", s.font_family, wanted));
    };
    let name = name.to_string();
    style(app, json!({ "style": name }));
    Ok(json!({ "style": name }))
}

/// `text.setRangeStyle` with `p` on the range the Type tool has selected (the whole text when
/// nothing is selected). Does nothing unless the Type tool edits text.
pub(crate) fn range_style(app: &mut VectnorApp, p: Value) {
    let Some((id, a, b)) = text_editing(app) else { return };
    end_typing(app);
    let mut q = p;
    q["id"] = json!(id.0);
    if b > a {
        q["start"] = json!(a);
        q["end"] = json!(b);
    }
    app.run("text.setRangeStyle", q).ok();
}

// ---------- Type tool editing glue (selection, clipboard, keys) ----------

/// The text object the Type tool is editing and its selection (clamped to the text).
pub(crate) fn text_editing(app: &VectnorApp) -> Option<(NodeId, usize, usize)> {
    editing_in(app, &app.session.active()?.doc)
}

/// The range in the document the next live font preview will edit.
pub(crate) fn text_editing_for_preview(app: &VectnorApp) -> Option<(NodeId, usize, usize)> {
    editing_in(app, preview_base(app)?)
}

/// Previews restart on their interaction snapshot. Typing itself still reads the live text;
/// the font picker commits typing before it begins its own interaction.
pub(crate) fn preview_base(app: &VectnorApp) -> Option<&vectnor_doc::Document> {
    let st = app.session.active()?;
    Some(st.interaction.as_ref().filter(|it| it.label != "Typing").map_or(&*st.doc, |it| &*it.doc))
}

fn editing_in(app: &VectnorApp, doc: &vectnor_doc::Document) -> Option<(NodeId, usize, usize)> {
    let o = app.session.tool_options();
    let id = NodeId(o.get("editing")?.as_u64()?);
    let len = match &doc.node(id)?.kind {
        NodeKind::Text(t) => t.plain_text().len(),
        _ => return None,
    };
    let g = |k: &str| o.get(k).and_then(Value::as_u64).map_or(0, |v| (v as usize).min(len));
    Some((id, g("start"), g("end")))
}

/// Close the Type tool's typing session (one undo step) before another command edits the text.
pub(crate) fn end_typing(app: &mut VectnorApp) {
    if app.session.tool_options().get("typing").and_then(Value::as_bool) == Some(true) {
        app.session.set_tool_option("commitTyping", &json!(true));
        app.session.commit_interaction().ok();
        app.sync_views();
    }
}

static CTX: OnceLock<egui::Context> = OnceLock::new();
/// Plain text of the last text copied inside the Type tool (paste from the native menu, which
/// can't read the system clipboard).
static CLIP: Mutex<String> = Mutex::new(String::new());

fn text_copy(app: &mut VectnorApp) -> bool {
    let Some((id, a, b)) = text_editing(app) else { return false };
    if a == b {
        return false;
    }
    let Ok(r) = app.session.execute("text.getRange", &json!({"id": id.0, "start": a, "end": b})) else { return false };
    app.session.set_tool_option("copy", &r["runs"]);
    let text = r["text"].as_str().unwrap_or("").to_string();
    if let Some(ctx) = CTX.get() {
        ctx.copy_text(text.clone());
    }
    *CLIP.lock().unwrap_or_else(|e| e.into_inner()) = text;
    true
}

fn text_key(app: &mut VectnorApp, k: ToolKey, m: Mods) {
    let v = app.view_info();
    if let Err(e) = app.session.tool_key(k, m, v) {
        app.status(e.to_string());
    }
}

fn text_paste(app: &mut VectnorApp, s: Option<String>) {
    let s = s.unwrap_or_else(|| CLIP.lock().unwrap_or_else(|e| e.into_inner()).clone());
    if !s.is_empty() {
        let v = app.view_info();
        if let Err(e) = app.session.tool_text(&s, v) {
            app.status(e.to_string());
        }
    }
}

/// Edit-menu commands while the Type tool edits text act on the text (Cut/Copy/Paste/Clear;
/// Select All is the engine's `select.all`). `None` = not intercepted.
pub(crate) fn intercept_text_command(app: &mut VectnorApp, id: &str) -> Option<Result<Value, String>> {
    if !app.session.tool_wants_text() {
        return None;
    }
    match id {
        "edit.copy" => {
            text_copy(app);
        }
        "edit.cut" => {
            if text_copy(app) {
                text_key(app, ToolKey::Delete, Mods::default());
            }
        }
        "edit.paste" | "edit.pasteWithoutFormatting" => text_paste(app, None),
        "edit.clear" => text_key(app, ToolKey::Delete, Mods::default()),
        _ => return None,
    }
    app.sync_views();
    Some(Ok(Value::Null))
}

enum TextInput {
    Typed(egui::Event),
    Enter,
    Key(ToolKey, Mods),
    Copy,
    Cut,
    Paste(Option<String>),
    Face(Face),
}

/// Route editing keys (with modifiers), clipboard events and Cmd+C/X/V to the Type tool (Cmd+A is
/// left to the Select All shortcut, which selects the text being edited).
pub(crate) fn route_type_input(app: &mut VectnorApp, ctx: &egui::Context, composing: bool) {
    CTX.get_or_init(|| ctx.clone());
    let shortcut_mods = ctx.input(|i| crate::shortcuts::is_shortcut_chord(i.modifiers));
    let mut todo = vec![];
    ctx.input_mut(|i| {
        i.events.retain(|e| match e {
            egui::Event::Text(_) | egui::Event::Ime(_) => {
                todo.push(TextInput::Typed(e.clone()));
                true
            }
            // Enter types a line break. The event stays in the input for the shortcuts: a command
            // bound to its chord (Cmd+Enter) runs instead of the line break.
            egui::Event::Key { key: Key::Enter, pressed, modifiers: m, .. } => {
                let bound = || {
                    let all = crate::shortcuts::all_shortcuts();
                    all.iter().any(|(sc, ..)| sc.modifiers.command && sc.logical_key == Key::Enter && m.matches_logically(sc.modifiers))
                };
                if *pressed && !(m.command && bound()) {
                    todo.push(TextInput::Enter);
                }
                true
            }
            egui::Event::Copy => {
                todo.push(TextInput::Copy);
                false
            }
            egui::Event::Cut => {
                todo.push(TextInput::Cut);
                false
            }
            egui::Event::Paste(s) => {
                todo.push(TextInput::Paste(Some(s.clone())));
                false
            }
            egui::Event::Key { key, pressed, modifiers: m, .. } => {
                let mods = Mods { shift: m.shift, alt: m.alt, cmd: m.command, ctrl: m.ctrl && !m.command, space: false };
                let tk = match key {
                    Key::ArrowLeft => Some(ToolKey::Left),
                    Key::ArrowRight => Some(ToolKey::Right),
                    Key::ArrowUp => Some(ToolKey::Up),
                    Key::ArrowDown => Some(ToolKey::Down),
                    Key::Home => Some(ToolKey::Home),
                    Key::End => Some(ToolKey::End),
                    Key::Backspace => Some(ToolKey::Backspace),
                    Key::Delete => Some(ToolKey::Delete),
                    Key::Tab if !m.command => Some(ToolKey::Tab),
                    _ => None,
                };
                if let Some(tk) = tk {
                    if *pressed {
                        todo.push(TextInput::Key(tk, mods));
                    }
                    return false;
                }
                // Type › Bold and Italic, as page layout apps have them while text is edited.
                if m.command && m.shift && !m.alt && matches!(key, Key::B | Key::I) {
                    if *pressed {
                        todo.push(TextInput::Face(if *key == Key::B { Face::Bold } else { Face::Italic }));
                    }
                    return false;
                }
                if m.command && !m.shift && !m.alt && matches!(key, Key::C | Key::X | Key::V) {
                    if *pressed {
                        todo.push(match key {
                            Key::C => TextInput::Copy,
                            Key::X => TextInput::Cut,
                            _ => TextInput::Paste(None),
                        });
                    }
                    return false;
                }
                true
            }
            _ => true,
        })
    });
    for t in todo {
        let ime = composing || app.session.tool_composing();
        match t {
            TextInput::Typed(e) => crate::shortcuts::type_event(app, e, shortcut_mods),
            _ if ime => {}
            TextInput::Enter => {
                let v = app.view_info();
                let r = app.session.tool_key(ToolKey::Enter, Mods::default(), v);
                crate::canvas::apply_requests(app, r);
            }
            TextInput::Key(k, m) => text_key(app, k, m),
            TextInput::Copy => {
                text_copy(app);
            }
            TextInput::Cut => {
                if text_copy(app) {
                    text_key(app, ToolKey::Delete, Mods::default());
                }
            }
            TextInput::Paste(s) => text_paste(app, s),
            TextInput::Face(f) => {
                if let Err(e) = toggle_face(app, f) {
                    app.status(e);
                }
            }
        }
    }
}
/// A compact labelled cell: short glyph label + spinner field.
fn cell(ui: &mut Ui, label: &str, tip: &str, add: impl FnOnce(&mut Ui)) {
    let t = Tokens::get(ui.ctx());
    ui.horizontal(|ui| {
        let l =
            ui.add_sized(vec2(22.0, 24.0), egui::Label::new(egui::RichText::new(label).size(11.5).strong().color(t.text))).on_hover_text(tl!(tip));
        crate::scrub::note_label(ui, l.rect);
        add(ui);
    });
}

/// The Character panel's grid of numeric fields, `w` wide: Font Size, Leading, Kerning and
/// Tracking, then with `more` the scales, Baseline Shift and Character Rotation (`s`: the style
/// shown). The Properties panel shows its first rows.
pub(crate) fn metrics_grid(app: &mut VectnorApp, ui: &mut Ui, id: &str, _s: &CharStyle, w: f32, more: bool) {
    let fw = ((w - 66.0) / 2.0).clamp(60.0, 100.0);
    let unit = app.session.type_unit();
    egui::Grid::new(id).num_columns(2).spacing([6.0, 4.0]).show(ui, |ui| {
        cell(ui, "T", tl!("Font Size"), |ui| size_field(app, ui, "ch-size", fw));
        cell(ui, "A↕", tl!("Leading"), |ui| {
            let leading = shared(app, CharStyle::effective_leading);
            let auto = shared(app, |s| s.leading.is_none()) == Some(true);
            match widgets::spin_field_auto(ui, "ch-lead", leading, Some(auto), unit, fw, 1.0, 0.1, &SIZE_PRESETS) {
                Some(SpinPick::Value(v)) => style(app, json!({"leading": v})),
                Some(SpinPick::Auto) => style(app, json!({"leading": "auto"})),
                None => {}
            }
        });
        ui.end_row();
        cell(ui, "VA", tl!("Kerning (0 = Auto)"), |ui| {
            let kerning = shared(app, |s| s.kerning.unwrap_or(0.0));
            if let Some(v) = widgets::spin_plain(ui, "ch-kern", kerning, "", 0, fw, 10.0, -1000.0, &TRACKING_PRESETS) {
                format(app, if v == 0.0 { json!({"kerning": "auto"}) } else { json!({"kerning": v}) });
            }
        });
        cell(ui, "VA↔", tl!("Tracking"), |ui| {
            if let Some(v) = widgets::spin_plain(ui, "ch-track", shared(app, |s| s.tracking), "", 0, fw, 10.0, -1000.0, &TRACKING_PRESETS) {
                style(app, json!({"tracking": v}));
            }
        });
        ui.end_row();
        if !more {
            return;
        }
        cell(ui, "IT", tl!("Vertical Scale %"), |ui| {
            if let Some(v) = widgets::spin_plain(ui, "ch-vs", shared(app, |s| s.v_scale), "%", 1, fw, 1.0, 1.0, &SCALE_PRESETS) {
                format(app, json!({"vScale": v}));
            }
        });
        cell(ui, "T↔", tl!("Horizontal Scale %"), |ui| {
            if let Some(v) = widgets::spin_plain(ui, "ch-hs", shared(app, |s| s.h_scale), "%", 1, fw, 1.0, 1.0, &SCALE_PRESETS) {
                format(app, json!({"hScale": v}));
            }
        });
        ui.end_row();
        cell(ui, "Aª", tl!("Baseline Shift"), |ui| {
            if let Some(v) = widgets::spin_field(ui, "ch-bs", shared(app, |s| s.baseline_shift), unit, fw, 1.0, -1296.0, &[]) {
                format(app, json!({"baselineShift": v}));
            }
        });
        cell(ui, "⟲T", tl!("Character Rotation"), |ui| {
            if let Some(v) =
                widgets::spin_plain(ui, "ch-rot", shared(app, |s| s.rotation), "°", 1, fw, 15.0, -360.0, &super::transform::ANGLE_PRESETS)
            {
                format(app, json!({"rotation": v}));
            }
        });
        ui.end_row();
    });
}

/// The Font Size combo (Character and Properties panels, Control bar): typed, stepped, scrubbed or
/// picked from the presets, in the type unit, blank where the selected text's sizes differ.
pub(crate) fn size_field(app: &mut VectnorApp, ui: &mut Ui, id: &str, width: f32) {
    let size = shared(app, |s| s.size);
    if let Some(v) = widgets::spin_field(ui, id, size, app.session.type_unit(), width, 1.0, 0.1, &SIZE_PRESETS) {
        style(app, json!({"size": v}));
    }
}

/// The font family menu and the font style dropdown of style `s` (Character and Properties panels,
/// Control bar), with their `ids` and `widths`.
pub(crate) fn font_pickers(app: &mut VectnorApp, ui: &mut Ui, s: &CharStyle, ids: (&str, &str), widths: (f32, f32)) {
    let sample = crate::font_menu::sample_text(app);
    let family = font_picker_shared(app, |s| s.font_family.clone()).unwrap_or_default();
    let font_style = font_picker_shared(app, |s| s.font_style.clone()).unwrap_or_default();
    if let Some(pick) = crate::font_menu::font_menu(ui, ids.0, &family, widths.0, sample.as_deref(), crate::font_menu::MenuLook::of(app)) {
        crate::font_menu::apply(app, ui.ctx(), pick);
    }
    let styles = vectnor_text::FontDb::global().styles(&s.font_family);
    let names: Vec<&str> = styles.iter().map(String::as_str).collect();
    if let Some(name) = widgets::dropdown_names(ui, ids.1, &font_style, &names, widths.1).and_then(|i| names.get(i)) {
        style(app, json!({"style": name}));
    }
}

/// The Control bar's type controls while type is selected or edited: the Character link (the
/// Character panel in a popover), the font family and style menus and the Font Size combo.
pub(crate) fn control_bar(app: &mut VectnorApp, ui: &mut Ui) {
    let Some((s, _)) = text_style(app) else { return };
    let link = ui
        .link(egui::RichText::new(tl!("Character:")).size(12.0).color(Tokens::get(ui.ctx()).text).underline())
        .on_hover_text(tl!("Character options"));
    widgets::popover(&link, link.clicked(), |ui| {
        ui.set_width(260.0);
        show(app, ui);
    });
    font_pickers(app, ui, &s, ("cb-font", "cb-font-style"), (150.0, 96.0));
    size_field(app, ui, "cb-font-size", 96.0);
    ui.add_space(4.0);
    ui.separator();
}

pub fn show(app: &mut VectnorApp, ui: &mut Ui) {
    let Some((s, _)) = text_style(app) else {
        super::empty_state(ui, "type", tl!("No text selected"), tl!("Select a text object to edit its character attributes."));
        return;
    };
    let w = ui.available_width();
    font_pickers(app, ui, &s, ("ch-font", "ch-style"), (w - 4.0, w - 4.0));
    ui.add_space(2.0);
    let hidden = pstate::<bool>(ui.ctx(), "ch-hide-options");
    metrics_grid(app, ui, "ch-grid", &s, w, !hidden);
    // Keep editable fields inside the panel/popover that owns them. Nested menu fields can
    // lose their parent popup while taking focus, passing the click through to the canvas.
    if app.session.prefs.show_east_asian_options && pstate::<bool>(ui.ctx(), "ch-tcy-settings") {
        ui.separator();
        ui.strong(tl!("Tate-chu-yoko Settings"));
        tcy_settings(app, ui);
        if ui.button(tl!("Done")).clicked() {
            set_pstate(ui.ctx(), "ch-tcy-settings", false);
        }
        ui.separator();
    }
    if hidden {
        return;
    }
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        for (kind, tip, key, on, enabled) in [
            (Glyph::AllCaps, tl!("All Caps"), "allCaps", shared(app, |s| s.all_caps) == Some(true), true),
            (Glyph::SmallCaps, tl!("Small Caps (on the roadmap)"), "", false, false),
            (Glyph::Super, tl!("Superscript (on the roadmap)"), "", false, false),
            (Glyph::Sub, tl!("Subscript (on the roadmap)"), "", false, false),
            (Glyph::Underline, tl!("Underline"), "underline", shared(app, |s| s.underline) == Some(true), true),
            (Glyph::Strike, tl!("Strikethrough"), "strikethrough", shared(app, |s| s.strikethrough) == Some(true), true),
        ] {
            if style_toggle(ui, kind, tip, on, enabled) && !key.is_empty() {
                format(app, json!({key: !on}));
            }
        }
    });
    ui.add_space(4.0);
    let names: Vec<&str> = LANGUAGES.iter().map(|(name, _, _)| *name).collect();
    let current = shared(app, |s| s.language.clone())
        .map_or_else(String::new, |language| char_language_name(language.as_deref()).map_or_else(|| language.unwrap_or_default(), str::to_string));
    widgets::label_row(ui, tl!("Language:"), 64.0, |ui| {
        if let Some(name) = widgets::dropdown(ui, "ch-language", &current, &names, w - 72.0).and_then(|i| names.get(i)) {
            format(app, json!({"language": name}));
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Glyph {
    AllCaps,
    SmallCaps,
    Super,
    Sub,
    Underline,
    Strike,
}

/// A drawn "T" style toggle (All Caps, Small Caps, Superscript, Subscript, Underline, Strikethrough).
fn style_toggle(ui: &mut Ui, g: Glyph, tip: &str, on: bool, enabled: bool) -> bool {
    let t = Tokens::get(ui.ctx());
    let (r, resp) = ui.allocate_exact_size(vec2(30.0, 26.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if on {
        ui.painter().rect_filled(r, 3, t.tool_active);
    } else if resp.hovered() && enabled {
        ui.painter().rect_filled(r, 3, t.hover);
    }
    let col = if enabled { t.text_strong } else { t.text_disabled };
    let big = egui::FontId::proportional(15.0);
    let small = egui::FontId::proportional(10.5);
    let c = r.center();
    let p = ui.painter();
    match g {
        Glyph::AllCaps => {
            p.text(c - vec2(5.0, 0.0), egui::Align2::CENTER_CENTER, "T", big.clone(), col);
            p.text(c + vec2(5.0, 0.0), egui::Align2::CENTER_CENTER, "T", big, col);
        }
        Glyph::SmallCaps => {
            p.text(c - vec2(4.0, 0.0), egui::Align2::CENTER_CENTER, "T", big, col);
            p.text(c + vec2(6.0, 2.0), egui::Align2::CENTER_CENTER, "T", small, col);
        }
        Glyph::Super => {
            p.text(c - vec2(3.0, 0.0), egui::Align2::CENTER_CENTER, "T", big, col);
            p.text(c + vec2(6.0, -5.0), egui::Align2::CENTER_CENTER, "1", small, col);
        }
        Glyph::Sub => {
            p.text(c - vec2(3.0, 0.0), egui::Align2::CENTER_CENTER, "T", big, col);
            p.text(c + vec2(6.0, 5.0), egui::Align2::CENTER_CENTER, "1", small, col);
        }
        Glyph::Underline => {
            p.text(c - vec2(0.0, 1.0), egui::Align2::CENTER_CENTER, "T", big, col);
            p.line_segment([c + vec2(-5.0, 7.0), c + vec2(5.0, 7.0)], egui::Stroke::new(1.2, col));
        }
        Glyph::Strike => {
            p.text(c, egui::Align2::CENTER_CENTER, "T", big, col);
            p.line_segment([c + vec2(-6.0, 1.0), c + vec2(6.0, 1.0)], egui::Stroke::new(1.2, col));
        }
    }
    let resp = resp.on_hover_text(tl!(tip));
    enabled && resp.clicked()
}

fn tcy_settings(app: &mut VectnorApp, ui: &mut Ui) {
    let unit = app.session.type_unit();
    for (label, key, value) in
        [(tl!("Up/Down"), "tcyUpDown", shared(app, |s| s.tcy_up_down)), (tl!("Left/Right"), "tcyLeftRight", shared(app, |s| s.tcy_left_right))]
    {
        ui.horizontal(|ui| {
            ui.label(label);
            if let Some(v) = widgets::spin_field(ui, key, value, unit, 92.0, 1.0, -CharStyle::MAX_TCY_OFFSET, &[]) {
                format(app, json!({key: v}));
            }
        });
    }
    ui.label(tl!("Positive values move up or right."));
    ui.label(tl!("Manual blocks in vertical point/area text."));
}

pub fn menu(app: &mut VectnorApp, ui: &mut Ui) {
    let st = text_style(app);
    let has = st.is_some();
    let hidden: bool = pstate(ui.ctx(), "ch-hide-options");
    if menu_item(ui, if hidden { tl!("Show Options") } else { tl!("Hide Options") }, true, false) {
        set_pstate(ui.ctx(), "ch-hide-options", !hidden);
    }
    ui.separator();
    for (label, key, on) in [
        (tl!("All Caps"), "allCaps", shared(app, |s| s.all_caps) == Some(true)),
        (tl!("Underline"), "underline", shared(app, |s| s.underline) == Some(true)),
        (tl!("Strikethrough"), "strikethrough", shared(app, |s| s.strikethrough) == Some(true)),
    ] {
        if menu_item(ui, label, has, on) {
            format(app, json!({key: !on}));
        }
    }
    for l in ["Small Caps", "Superscript", "Subscript"] {
        menu_item(ui, tl!(l), false, false);
    }
    ui.separator();
    // Character Alignment: where characters smaller than the largest on their line line up, with
    // the East Asian options.
    if app.session.prefs.show_east_asian_options {
        for (label, key, on) in [
            (tl!("Standard Vertical Roman Alignment"), "standardVerticalRoman", shared(app, |s| s.standard_vertical_roman)),
            (tl!("Tate-chu-yoko"), "tateChuYoko", shared(app, |s| s.tate_chu_yoko)),
        ] {
            if menu_item(ui, label, has, on == Some(true)) {
                format(app, json!({key: on != Some(true)}));
            }
        }
        let settings_open = pstate(ui.ctx(), "ch-tcy-settings");
        if menu_item(ui, tl!("Tate-chu-yoko Settings"), has, settings_open) {
            set_pstate(ui.ctx(), "ch-tcy-settings", true);
        }
        let align = shared(app, |s| s.char_align);
        ui.add_enabled_ui(has, |ui| {
            // Indented like the items beside it (their check column).
            ui.menu_button(format!("   {}", tl!("Character Alignment")), |ui| {
                use vectnor_doc::CharAlign;
                for (label, a, key) in [
                    (tl!("Roman Baseline"), CharAlign::RomanBaseline, "romanBaseline"),
                    (tl!("Em Box Top/Right"), CharAlign::EmBoxTop, "emBoxTop"),
                    (tl!("Em Box Center"), CharAlign::EmBoxCenter, "emBoxCenter"),
                    (tl!("Em Box Bottom/Left"), CharAlign::EmBoxBottom, "emBoxBottom"),
                    (tl!("ICF Top/Right"), CharAlign::IcfTop, "icfTop"),
                    (tl!("ICF Bottom/Left"), CharAlign::IcfBottom, "icfBottom"),
                ] {
                    if menu_item(ui, label, true, align == Some(a)) {
                        format(app, json!({"charAlign": key}));
                    }
                }
            });
        });
        ui.separator();
    }
    for l in ["Fractional Widths", "System Layout", "No Break"] {
        menu_item(ui, tl!(l), false, l == "Fractional Widths");
    }
    ui.separator();
    // The installed fonts are always listed; this picks up fonts installed since the app started.
    #[cfg(not(target_arch = "wasm32"))]
    if menu_item(ui, tl!("Refresh Font List"), true, false)
        && let Ok(r) = app.run("text.rescanFonts", json!({}))
    {
        app.status(format!("{} font families available", r["families"]));
    }
    if menu_item(ui, tl!("Reset Panel"), has, false) {
        reset_panel(app);
    }
}

fn reset_panel(app: &mut VectnorApp) {
    end_typing(app);
    let owns = app.session.active().is_some_and(|s| s.undo_group.is_none());
    if owns {
        app.session.begin_undo_group();
    }
    style(app, json!({"tracking": 0, "leading": "auto"}));
    format(
        app,
        json!({"kerning": "auto", "baselineShift": 0, "hScale": 100, "vScale": 100, "rotation": 0, "underline": false, "strikethrough": false, "allCaps": false, "tateChuYoko": false, "standardVerticalRoman": false, "tcyUpDown": 0, "tcyLeftRight": 0}),
    );
    if owns {
        app.session.end_undo_group(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectnor_engine::Session;

    /// Bold and Italic pick the family's own faces by name, and toggle back (#724).
    #[test]
    fn bold_and_italic_pick_the_familys_own_faces() {
        let styles: Vec<String> =
            ["Light", "Narrow", "Regular", "Italic", "Narrow Italic", "SemiBold", "Bold", "Bold Condensed", "Narrow Bold", "Bold Italic", "Black"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        assert_eq!(pick_face(&styles, true, false, "Regular"), Some("Bold"), "not Bold Condensed, Narrow Bold or SemiBold");
        assert_eq!(pick_face(&styles, true, true, "Italic"), Some("Bold Italic"));
        assert_eq!(pick_face(&styles, false, true, "Regular"), Some("Italic"));
        assert_eq!(pick_face(&styles, false, false, "Italic"), Some("Regular"), "upright again, not Narrow");
        assert_eq!(pick_face(&styles, true, false, "Narrow"), Some("Narrow Bold"), "a Narrow face stays Narrow");
        assert_eq!(pick_face(&styles, false, true, "Narrow"), Some("Narrow Italic"));
        let oblique: Vec<String> = ["Book", "Oblique", "Bold-Oblique"].iter().map(|s| s.to_string()).collect();
        assert_eq!(pick_face(&oblique, true, true, "Oblique"), Some("Bold-Oblique"));
        assert_eq!(pick_face(&oblique, false, false, "Oblique"), None, "Book has a weight word: no regular face");
        assert_eq!(face_of("Bold Italic"), (true, false, true, vec![]));
        assert_eq!(face_of("SemiBold"), (false, false, false, vec![]));
        assert_eq!(face_of("Narrow Italic"), (false, true, true, vec!["narrow".to_string()]));
        // No type selected: a message, nothing changed.
        let mut app = VectnorApp::new(Session::new(), Default::default());
        app.run("file.new", json!({"width": 300, "height": 200})).unwrap();
        assert!(toggle_face(&mut app, Face::Bold).is_err());
        assert!(!crate::menus::enabled(&app, "type.bold"));
    }

    /// Character Alignment is in the panel menu with the East Asian options only (as Mojikumi Set
    /// and Top-to-Top Leading are in the Paragraph panel).
    #[test]
    fn character_alignment_shows_with_the_east_asian_options() {
        let mut app = VectnorApp::new(Session::new(), Default::default());
        app.run("file.new", json!({"width": 300, "height": 200})).unwrap();
        let id = app.session.execute("text.create", &json!({"x": 20, "y": 50, "text": "雅楽"})).unwrap()["id"].clone();
        app.session.execute("select.set", &json!({"ids": [id]})).unwrap();
        let shown = |app: &mut VectnorApp| crate::tests_labels::painted_text(app, menu).contains("Character Alignment");
        assert!(!shown(&mut app));
        app.session.prefs.show_east_asian_options = true;
        assert!(shown(&mut app));
        let labels = crate::tests_labels::painted_text(&mut app, menu);
        for label in ["Standard Vertical Roman Alignment", "Tate-chu-yoko", "Tate-chu-yoko Settings"] {
            assert!(labels.contains(label), "{labels:?}");
        }
    }

    #[test]
    fn vertical_controls_keep_mixed_values_and_use_command_undo() {
        let mut app = VectnorApp::new(Session::new(), Default::default());
        app.run("file.new", json!({"width": 300, "height": 200})).unwrap();
        let id = app.run("text.create", json!({"x":20,"y":50,"text":"AB"})).unwrap()["id"].clone();
        app.run("select.set", json!({"ids":[id]})).unwrap();
        app.run("text.setRangeStyle", json!({"id":id,"start":0,"end":1,"tateChuYoko":true,"tcyUpDown":4})).unwrap();
        assert_eq!(shared(&app, |s| s.tate_chu_yoko), None);
        assert_eq!(shared(&app, |s| s.tcy_up_down), None);
        format(&mut app, json!({"tateChuYoko":true,"tcyUpDown":7}));
        assert_eq!(shared(&app, |s| s.tate_chu_yoko), Some(true));
        assert_eq!(shared(&app, |s| s.tcy_up_down), Some(7.0));
        app.run("edit.undo", json!({})).unwrap();
        assert_eq!(shared(&app, |s| s.tate_chu_yoko), None);
        assert_eq!(shared(&app, |s| s.tcy_up_down), None);
    }
}

#[cfg(test)]
#[path = "character_story_tests.rs"]
mod story_tests;
