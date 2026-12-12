//! Rich text editing commands: range edits and range styling (what the Type tool and the
//! Character panel use while editing), creating area / on-path type from a path, and Fit Headline.

use serde_json::{Value, json};
use vectnor_color::Paint;
use vectnor_doc::{Appearance, CharStyle, Node, NodeId, NodeKind, TextKind, TextObject, TextRun};
use vectnor_geom::Affine;
use vectnor_text::edit;

use super::stroke::StrokeChange;
use super::typecmd::refresh_bounds;
use super::*;

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "text.editRange",
            "Edit Text",
            [],
            None,
            "{id, start: byte, end: byte, insert?: string, runs?: [{text, style}]} replace bytes start..end of the plain text (inserted text takes the replaced text's style unless styled `runs` are given) → {id, caret}",
            has_doc,
            edit_range
        ),
        cmd!(
            "text.setRangeStyle",
            "Character",
            [],
            None,
            "{id? (default: the one selected type object), start?: byte, end?: byte (default: all text), font?, style?, size?: pt, leading?: pt|\"auto\", tracking?, kerning?: 1/1000 em|\"auto\", baselineShift?: pt, hScale?: %, vScale?: %, rotation?: deg, fill?: colour|\"none\", stroke?: colour|\"none\", strokeWidth?: pt, strokeOptions?: {weight?, cap?, join?, miterLimit?, dash?, dashOffset?, alignDashes?} (as stroke.set: the character stroke), underline?, strikethrough?, allCaps?: bool, smallCaps?: bool, tateChuYoko?: bool (manual horizontal block within vertical point/area type), standardVerticalRoman?: bool (upright individual half-width characters), tcyUpDown?: pt (positive up), tcyLeftRight?: pt (positive right; manual block uses its first character; offsets clamped to ±1296 pt), position?: \"normal\"|\"superscript\"|\"subscript\" (sizes from Document Setup), language?: name|BCP47 tag (document-text shaping language, such as Telugu or te; English: USA resets), features?: [\"dlig\", \"-liga\", \"salt=2\", …], featureChanges?: [tags] (change these features, keep the others), glyphAlternate?: null (clear a glyph choice), charAlign?: \"romanBaseline\"|\"emBoxTop\"|\"emBoxCenter\"|\"emBoxBottom\"|\"icfTop\"|\"icfBottom\"} style a character range (runs are split at the range ends) → {id, runs}",
            has_doc,
            set_range_style
        ),
        cmd!(
            "text.setGlyphAlternate",
            "Glyphs",
            [],
            None,
            "{id, start: byte (a character of it), gid: glyph id|null} draw that one character with another glyph of its font as one undo step, what a double-click in the Glyphs panel's Show › Alternates for Current Selection does: gid is one of the glyphs text.glyphAlternates lists for it, a glyph no character maps and no feature reaches whose name is not another letter's (`a.salt` for a), its own default glyph, or null, puts the default glyph back. The text keeps the character, and its other attributes do not change. The choice is saved with the character's style and names the face it was made in (PostScript name and version): set in another font or version, or after the font goes missing, the character takes its default glyph; typed characters take their default glyphs. Choosing the glyph the character already draws is not an edit. An error when the character's font is not available, the glyph is not one of those, or the character's style does not draw it (All Caps, Small Caps, another numeral system) → {id, start, end (the character's bytes), gid (the glyph drawn)}",
            has_doc,
            set_glyph_alternate
        ),
        cmd!(
            query "text.glyphAlternates",
            "Glyphs",
            [],
            None,
            "{id, start: byte (a character of it)} the alternate glyphs of that character in its font, what the Glyphs panel's Show › Alternates for Current Selection lists: from the font's OpenType GSUB table, the glyphs that single and alternate substitutions put in place of the character's default glyph, `aalt` first, then `salt`, `ss01` to `ss20`, `swsh`, `cv01` to `cv99`, `hist`, `jalt`, `nalt`, `ornm` and `titl`, each glyph once, the default glyph only when `aalt` lists it → {char, font: family, style: style, default: glyph id, chosen: glyph id (the glyph drawn now), alternates: [{gid, feature}]} (empty when the font has none for it; an error when the character's font is not available)",
            has_doc,
            glyph_alternates
        ),
        cmd!(
            query "text.getRange",
            "Get Text Range",
            [],
            None,
            "{id, start?, end?} → {text, runs: [{text, style}], length}",
            has_doc,
            get_range
        ),
        cmd!(
            "text.createInPath",
            "Area / Path Type",
            [],
            None,
            "{path: id, mode: \"area\"|\"onPath\", text?: \"\", vertical?: bool = false, at?: [x, y] (on-path start: nearest point), size?, font?, style?, color? (as text.create), fit?: none|autoHeight|shrinkText, fitMinPercent? (area: as text.areaOptions; default autoHeight when the autoSizeAreaType preference is on), placeholder?: bool (placeholder text instead, as text.create), leadingModel?, charAlign? (as text.create)} turn a path into an area-type frame or a type-on-a-path baseline (the path's paint is dropped) → {id}",
            has_doc,
            create_in_path
        ),
        cmd!(
            "type.fitHeadline",
            "Fit Headline",
            ["Type"],
            None,
            "{ids?} track the first line of area type so it fills the frame width → {ids, tracking}",
            has_selection,
            fit_headline
        ),
        cmd!(
            "type.step",
            "Step Type",
            [],
            None,
            "{attribute: \"size\"|\"leading\"|\"tracking\"|\"kerning\"|\"baselineShift\", by?: steps (1; negative steps down), id?, start?: byte, end?: byte} step type by the Preferences › Type increments (size and leading: typeSizeIncrement, pt; tracking and kerning: trackingIncrement, 1/1000 em; baseline shift: baselineShiftIncrement, pt), what the Type tool's Alt+arrows do (Cmd/Ctrl too: five steps; ←/→ kerning at the caret or tracking of the selection, ↑/↓ leading, Shift+↑/↓ baseline shift). The range of `id`, else the text the Type tool has selected (at a caret: kerning steps the character before it, leading its paragraph), else every selected type object → {ids}",
            has_doc,
            type_step
        ),
        cmd!(
            "type.size.increase",
            "Increase Font Size",
            [],
            Some("Cmd+Shift+."),
            "{by?: steps (1)} type.step {attribute: size}",
            has_selection,
            |s, p| type_step(s, &json!({"attribute": "size", "by": f64_or(p, "by", 1.0)}))
        ),
        cmd!(
            "type.size.decrease",
            "Decrease Font Size",
            [],
            Some("Cmd+Shift+,"),
            "{by?: steps (1)} type.step {attribute: size, by: -by}",
            has_selection,
            |s, p| type_step(s, &json!({"attribute": "size", "by": -f64_or(p, "by", 1.0)}))
        ),
        cmd!(
            "text.discardEmpty",
            "Discard Empty Type",
            [],
            None,
            "{id} remove text object `id` if it has no characters (what the Type tool does with point type it placed when editing ends). When nothing but that text changed since the step that created it, the steps since are dropped instead, leaving no trace in the history → {removed}",
            has_doc,
            discard_empty
        ),
    ]
}

fn text_mut(d: &mut vectnor_doc::Document, id: NodeId) -> Option<&mut TextObject> {
    match d.node_mut(id).map(|n| &mut n.kind) {
        Some(NodeKind::Text(t)) => Some(t),
        _ => None,
    }
}

fn text_ref(s: &Session, id: NodeId) -> Result<TextObject> {
    match s.doc()?.doc.node(id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => Ok((**t).clone()),
        Some(_) => Err(EngineError::Other(format!("node {} is not text", id.0))),
        None => Err(EngineError::NoNode(id)),
    }
}

/// Replace a type object's whole content: the new text takes the replaced text's
/// style and paragraph styles follow, exactly as `text.editRange` over the full
/// range does. Dataset apply and friends share this so Variables edits behave
/// like Type tool edits.
pub(crate) fn set_plain_text(d: &mut vectnor_doc::Document, id: NodeId, text: &str) -> Result<()> {
    let len = match d.node(id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => edit::runs_len(&t.runs),
        Some(_) => return Err(EngineError::Other(format!("node {} is not text", id.0))),
        None => return Err(EngineError::NoNode(id)),
    };
    let t = text_mut(d, id).ok_or(EngineError::NoNode(id))?;
    t.splice_paras(0, len, text);
    edit::replace_range(&mut t.runs, 0, len, text);
    refresh_bounds(t);
    Ok(())
}

fn byte_param(p: &Value, k: &str) -> Option<usize> {
    p.get(k).and_then(Value::as_u64).and_then(|v| usize::try_from(v).ok())
}

fn range_of(p: &Value, len: usize) -> (usize, usize) {
    let a = byte_param(p, "start").unwrap_or(0).min(len);
    let b = byte_param(p, "end").unwrap_or(len).min(len);
    (a.min(b), a.max(b))
}

fn edit_range(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.editRange";
    let id = id_param(p, "id").ok_or_else(|| bad(C, "missing `id`"))?;
    let t = text_ref(s, id)?;
    let len = edit::runs_len(&t.runs);
    let (a, b) = range_of(p, len);
    let styled: Option<Vec<TextRun>> = match p.get("runs") {
        None | Some(Value::Null) => None,
        Some(v) => Some(serde_json::from_value(v.clone()).map_err(|e| bad(C, format!("bad `runs`: {e}")))?),
    };
    let insert = str_param(p, "insert").unwrap_or("").to_string();
    let caret = s.edit("Typing", |d, _| {
        let t = text_mut(d, id).ok_or(EngineError::NoNode(id))?;
        // Paragraph styles follow the edit: a split paragraph's new one continues its style, a
        // merge keeps the first paragraph's.
        let inserted: String = match &styled {
            Some(r) => r.iter().map(|r| r.text.as_str()).collect(),
            None => insert.clone(),
        };
        t.splice_paras(a, b, &inserted);
        let caret = match &styled {
            Some(r) => edit::replace_range_styled(&mut t.runs, a, b, r),
            None => edit::replace_range(&mut t.runs, a, b, &insert),
        };
        refresh_bounds(t);
        Ok(caret)
    })?;
    Ok(json!({"id": id.0, "caret": caret}))
}

fn get_range(s: &mut Session, p: &Value) -> Result<Value> {
    let id = id_param(p, "id").ok_or_else(|| bad("text.getRange", "missing `id`"))?;
    let t = text_ref(s, id)?;
    let len = edit::runs_len(&t.runs);
    let (a, b) = range_of(p, len);
    let runs = edit::slice_runs(&t.runs, a, b);
    let text: String = runs.iter().map(|r| r.text.as_str()).collect();
    Ok(json!({"text": text, "runs": runs, "length": len}))
}

/// Keep `st`'s font style when its family has it, else take the family's closest one: a family
/// whose styles are numbered (W3, W6) has no Regular (#4128). A family that isn't installed keeps
/// the style as it is.
pub(crate) fn fit_font_style(st: &mut CharStyle) {
    let db = vectnor_text::FontDb::global();
    let styles = db.styles(&st.font_family);
    if !styles.is_empty()
        && !styles.iter().any(|s| s.eq_ignore_ascii_case(&st.font_style))
        && let Some(face) = db.face(&st.font_family, &st.font_style)
    {
        st.font_style = face.style.clone();
    }
}

/// Character attribute changes parsed from params (shared by range and whole-object styling).
#[derive(Default)]
pub(crate) struct CharChange {
    font: Option<String>,
    style: Option<String>,
    size: Option<f64>,
    leading: Option<Option<f64>>,
    tracking: Option<f64>,
    kerning: Option<Option<f64>>,
    baseline_shift: Option<f64>,
    h_scale: Option<f64>,
    v_scale: Option<f64>,
    rotation: Option<f64>,
    fill: Option<Paint>,
    stroke: Option<Paint>,
    /// Weight (`strokeWidth`), cap, join, miter limit and dashes of the character stroke.
    stroke_opts: StrokeChange,
    underline: Option<bool>,
    strikethrough: Option<bool>,
    all_caps: Option<bool>,
    features: Option<Vec<String>>,
    feature_changes: Option<Vec<String>>,
    clear_glyph_alternate: bool,
    position: Option<vectnor_doc::CharPosition>,
    small_caps: Option<Option<f64>>,
    char_align: Option<vectnor_doc::CharAlign>,
    language: Option<Option<String>>,
    tate_chu_yoko: Option<bool>,
    standard_vertical_roman: Option<bool>,
    tcy_up_down: Option<f64>,
    tcy_left_right: Option<f64>,
}

/// `features: ["dlig", "-liga", …]` → the canonical tag list (differences from the defaults).
pub(crate) fn features_param(p: &Value, cmd: &str) -> Result<Option<Vec<String>>> {
    let Some(v) = p.get("features").filter(|v| !v.is_null()) else { return Ok(None) };
    let not_tags = || bad(cmd, "features must be a list of tags");
    if v.as_array().is_some_and(|tags| tags.len() > MAX_FEATURE_CHANGES) {
        return Err(bad(cmd, "features lists at most 256 tags"));
    }
    let tags: Vec<&str> = v.as_array().ok_or_else(not_tags)?.iter().map(|t| t.as_str().ok_or_else(not_tags)).collect::<Result<_>>()?;
    if let Some(t) = tags.iter().find(|t| !vectnor_text::OtFeatures::known_tag(t)) {
        return Err(bad(
            cmd,
            format!(
                "unknown OpenType feature `{t}` (liga, calt, dlig, smcp, frac, onum, tnum, ordn, swsh, ss01–ss20, salt, titl, pnum, lnum, sups, subs, numr, dnom, aalt; prefix - to turn off; swsh, ss01–ss20, salt, titl, pnum, lnum, sups, subs, numr, dnom and aalt take an alternate's number as `tag=N` with N from 0 to {}, as `salt=2`)",
                vectnor_text::MAX_FEATURE_VALUE
            ),
        ));
    }
    Ok(Some(vectnor_text::OtFeatures::default().with_tags(tags).to_tags()))
}

/// `charAlign: "romanBaseline"|"emBoxTop"|"emBoxCenter"|"emBoxBottom"|"icfTop"|"icfBottom"` (Character Alignment).
pub(crate) fn char_align_param(p: &Value, cmd: &str) -> Result<Option<vectnor_doc::CharAlign>> {
    use vectnor_doc::CharAlign;
    let Some(v) = p.get("charAlign").filter(|v| !v.is_null()) else { return Ok(None) };
    Ok(Some(match v.as_str() {
        Some("romanBaseline") => CharAlign::RomanBaseline,
        Some("emBoxTop") => CharAlign::EmBoxTop,
        Some("emBoxCenter") => CharAlign::EmBoxCenter,
        Some("emBoxBottom") => CharAlign::EmBoxBottom,
        Some("icfTop") => CharAlign::IcfTop,
        Some("icfBottom") => CharAlign::IcfBottom,
        _ => {
            return Err(bad(
                cmd,
                "`charAlign` must be \"romanBaseline\", \"emBoxTop\", \"emBoxCenter\", \"emBoxBottom\", \"icfTop\" or \"icfBottom\"",
            ));
        }
    }))
}

/// Canonical character language, with an inner None for the default English: USA.
pub(crate) fn language_param(p: &Value, cmd: &str) -> Result<Option<Option<String>>> {
    let Some(v) = p.get("language").filter(|v| !v.is_null()) else { return Ok(None) };
    let language = v.as_str().ok_or_else(|| bad(cmd, "language must be a language name or tag"))?;
    Ok(Some(vectnor_doc::setup::char_language(language).map_err(|e| bad(cmd, e))?.map(str::to_string)))
}

fn paint_param(p: &Value, k: &str, cmd: &str) -> Result<Option<Paint>> {
    match p.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(n)) if n.eq_ignore_ascii_case("none") => Ok(Some(Paint::None)),
        Some(v) => Ok(Some(Paint::solid(color_value(v).ok_or_else(|| bad(cmd, format!("bad {k} colour")))?))),
    }
}

fn auto_or_num(p: &Value, k: &str, cmd: &str) -> Result<Option<Option<f64>>> {
    match p.get(k) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(a)) if a.eq_ignore_ascii_case("auto") => Ok(Some(None)),
        Some(v) => Ok(Some(Some(v.as_f64().ok_or_else(|| bad(cmd, format!("{k} must be a number or \"auto\"")))?))),
    }
}

const MAX_FEATURE_CHANGES: usize = 256;
fn feature_name(tag: &str) -> &str {
    vectnor_text::OtFeatures::tag_name(tag)
}

pub(crate) fn feature_changes_param(p: &Value, cmd: &str) -> Result<Option<Vec<String>>> {
    let Some(v) = p.get("featureChanges").filter(|v| !v.is_null()) else { return Ok(None) };
    let not_tags = || bad(cmd, "featureChanges must be a list of tags");
    let list = v.as_array().ok_or_else(not_tags)?;
    if list.len() > MAX_FEATURE_CHANGES {
        return Err(bad(cmd, format!("featureChanges lists at most {MAX_FEATURE_CHANGES} tags")));
    }
    let mut tags: Vec<String> = Vec::new();
    for t in list {
        let t = t.as_str().ok_or_else(not_tags)?;
        if !vectnor_text::OtFeatures::known_tag(t) || feature_name(t).starts_with(['-', '+']) {
            return Err(bad(cmd, format!("unknown OpenType feature `{t}` in featureChanges (the tags `features` takes)")));
        }
        tags.retain(|o| feature_name(o) != feature_name(t));
        tags.push(t.to_string());
    }
    Ok(Some(tags))
}

pub(crate) fn change_features(features: &[String], changes: &[String]) -> Vec<String> {
    let named = |t: &String| changes.iter().any(|c| feature_name(c) == feature_name(t));
    let mut made = vectnor_text::OtFeatures::from_tags(changes.iter().map(String::as_str)).to_tags();
    if changes.iter().any(|c| c == "liga" || c == "+liga") {
        made.push("liga".into());
    }
    let mut kept: Vec<String> = features.iter().filter(|t| !named(t)).cloned().collect();
    if kept.len() + made.len() > vectnor_text::MAX_STYLE_FEATURES {
        let read = features.get(..vectnor_text::MAX_STYLE_FEATURES).unwrap_or(features);
        let shaped = |t: &String| vectnor_text::OtFeatures::known_tag(t) || feature_name(t) == "clig";
        kept = read
            .iter()
            .enumerate()
            .filter(|(i, t)| !named(t) && shaped(t) && !read.iter().skip(i + 1).any(|l| feature_name(l) == feature_name(t)))
            .map(|(_, t)| t.clone())
            .collect();
    }
    kept.extend(made);
    kept
}

/// Vertical controls reject wrong types rather than silently ignoring an edit.
fn vertical_flag(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    p.get(key).map(|v| v.as_bool().ok_or_else(|| bad(cmd, format!("{key} must be a boolean")))).transpose()
}

fn vertical_offset(p: &Value, key: &str, cmd: &str) -> Result<Option<f64>> {
    p.get(key)
        .map(|v| {
            v.as_f64()
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(-CharStyle::MAX_TCY_OFFSET, CharStyle::MAX_TCY_OFFSET))
                .ok_or_else(|| bad(cmd, format!("{key} must be finite points")))
        })
        .transpose()
}

impl CharChange {
    /// Shared by the older whole-object/create setters without changing their other attributes.
    pub(crate) fn vertical_controls(p: &Value, cmd: &str) -> Result<Self> {
        Ok(Self {
            tate_chu_yoko: vertical_flag(p, "tateChuYoko", cmd)?,
            standard_vertical_roman: vertical_flag(p, "standardVerticalRoman", cmd)?,
            tcy_up_down: vertical_offset(p, "tcyUpDown", cmd)?,
            tcy_left_right: vertical_offset(p, "tcyLeftRight", cmd)?,
            ..Self::default()
        })
    }

    /// `setup` gives the superscript, subscript and small caps proportions.
    pub(crate) fn parse(p: &Value, cmd: &str, setup: &vectnor_doc::DocSetup) -> Result<Self> {
        let num = |k: &str| p.get(k).and_then(Value::as_f64);
        let (position, small_caps) = super::docsetup::script_params(p, setup, cmd)?;
        let flag = |k: &str| p.get(k).and_then(Value::as_bool);
        let mut stroke_opts = match p.get("strokeOptions") {
            None | Some(Value::Null) => StrokeChange::default(),
            Some(o) if o.is_object() => StrokeChange::parse(o, cmd)?,
            Some(_) => return Err(bad(cmd, "strokeOptions must be an object of stroke.set options")),
        };
        if let Some(w) = num("strokeWidth") {
            stroke_opts.weight = Some(w.clamp(0.0, 1000.0));
        }
        let c = Self {
            font: str_param(p, "font").map(str::to_string),
            style: str_param(p, "style").map(str::to_string),
            size: num("size"),
            leading: auto_or_num(p, "leading", cmd)?,
            tracking: num("tracking"),
            kerning: auto_or_num(p, "kerning", cmd)?,
            baseline_shift: num("baselineShift"),
            h_scale: num("hScale"),
            v_scale: num("vScale"),
            rotation: num("rotation"),
            fill: paint_param(p, "fill", cmd)?,
            stroke: paint_param(p, "stroke", cmd)?,
            stroke_opts,
            underline: flag("underline"),
            strikethrough: flag("strikethrough"),
            all_caps: flag("allCaps"),
            features: features_param(p, cmd)?,
            feature_changes: feature_changes_param(p, cmd)?,
            clear_glyph_alternate: match p.get("glyphAlternate") {
                None => false,
                Some(Value::Null) => true,
                Some(_) => return Err(bad(cmd, "glyphAlternate takes only null; choose glyphs using text.setGlyphAlternate")),
            },
            position,
            small_caps,
            char_align: char_align_param(p, cmd)?,
            language: language_param(p, cmd)?,
            tate_chu_yoko: vertical_flag(p, "tateChuYoko", cmd)?,
            standard_vertical_roman: vertical_flag(p, "standardVerticalRoman", cmd)?,
            tcy_up_down: vertical_offset(p, "tcyUpDown", cmd)?,
            tcy_left_right: vertical_offset(p, "tcyLeftRight", cmd)?,
        };
        if c.size.is_some_and(|v| v <= 0.0) {
            return Err(bad(cmd, "size must be positive"));
        }
        Ok(c)
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.font.is_none()
            && self.style.is_none()
            && self.size.is_none()
            && self.leading.is_none()
            && self.tracking.is_none()
            && self.kerning.is_none()
            && self.baseline_shift.is_none()
            && self.h_scale.is_none()
            && self.v_scale.is_none()
            && self.rotation.is_none()
            && self.fill.is_none()
            && self.stroke.is_none()
            && self.stroke_opts.is_empty()
            && self.underline.is_none()
            && self.strikethrough.is_none()
            && self.all_caps.is_none()
            && self.features.is_none()
            && self.feature_changes.is_none()
            && !self.clear_glyph_alternate
            && self.position.is_none()
            && self.small_caps.is_none()
            && self.char_align.is_none()
            && self.language.is_none()
            && self.tate_chu_yoko.is_none()
            && self.standard_vertical_roman.is_none()
            && self.tcy_up_down.is_none()
            && self.tcy_left_right.is_none()
    }

    pub(crate) fn apply(&self, st: &mut CharStyle) {
        if let Some(f) = &self.font {
            st.font_family = f.clone();
            // Keep the style when the new family has it, else its closest match.
            if self.style.is_none() {
                fit_font_style(st);
            }
        }
        if let Some(v) = &self.style {
            st.font_style = v.clone();
        }
        // Another font: none of the old one's versions.
        if self.font.is_some() || self.style.is_some() {
            st.font_version = None;
        }
        if let Some(v) = self.size {
            st.size = v.clamp(0.1, 1296.0);
        }
        if let Some(v) = self.leading {
            st.leading = v.map(|l| l.clamp(0.1, 5000.0));
        }
        if let Some(v) = self.tracking {
            st.tracking = v.clamp(-1000.0, 10000.0);
        }
        if let Some(v) = self.kerning {
            st.kerning = v.map(|k| k.clamp(-1000.0, 10000.0));
        }
        if let Some(v) = self.baseline_shift {
            st.baseline_shift = v.clamp(-1296.0, 1296.0);
        }
        if let Some(v) = self.h_scale {
            st.h_scale = v.clamp(1.0, 10000.0);
        }
        if let Some(v) = self.v_scale {
            st.v_scale = v.clamp(1.0, 10000.0);
        }
        if let Some(v) = self.rotation {
            st.rotation = (v + 180.0).rem_euclid(360.0) - 180.0;
        }
        if let Some(v) = &self.fill {
            st.fill = v.clone();
        }
        if let Some(v) = &self.stroke {
            st.stroke = v.clone();
        }
        if !self.stroke_opts.is_empty() {
            self.stroke_opts.apply_char(st);
        }
        if let Some(v) = self.underline {
            st.underline = v;
        }
        if let Some(v) = self.strikethrough {
            st.strikethrough = v;
        }
        if let Some(v) = self.all_caps {
            st.all_caps = v;
        }
        if let Some(v) = &self.features {
            st.features = v.clone();
        }
        if let Some(changes) = &self.feature_changes {
            st.features = change_features(&st.features, changes);
        }
        if self.clear_glyph_alternate || self.font.is_some() || self.style.is_some() {
            st.glyph_alternate = None;
        }
        if let Some(v) = self.position {
            st.position = v;
        }
        if let Some(v) = self.small_caps {
            st.small_caps = v;
        }
        if let Some(v) = self.char_align {
            st.char_align = v;
        }
        if let Some(v) = self.tate_chu_yoko {
            st.tate_chu_yoko = v;
        }
        if let Some(v) = self.standard_vertical_roman {
            st.standard_vertical_roman = v;
        }
        if let Some(v) = self.tcy_up_down {
            st.tcy_up_down = v;
        }
        if let Some(v) = self.tcy_left_right {
            st.tcy_left_right = v;
        }
        if let Some(v) = &self.language {
            st.language.clone_from(v);
        }
    }
}

/// Type › Enable Missing Glyph Protection: after a font change, the characters of `runs` their new
/// font has no glyph for, but their font `before` the change had, keep that font.
pub(crate) fn protect_missing_glyphs(before: &[TextRun], runs: &mut Vec<TextRun>) {
    fn chars(runs: &[TextRun]) -> impl Iterator<Item = (usize, char, &CharStyle)> {
        runs.iter()
            .scan(0, |at, r| {
                let start = *at;
                *at += r.text.len();
                Some(r.text.char_indices().map(move |(i, c)| (start + i, c, &r.style)))
            })
            .flatten()
    }
    let db = vectnor_text::FontDb::global();
    let mut faces = std::collections::HashMap::new();
    let mut covers = |st: &CharStyle, c: char| {
        let face = faces
            .entry((st.font_family.clone(), st.font_style.clone(), st.font_version.clone()))
            .or_insert_with(|| db.face_version(&st.font_family, &st.font_style, st.font_version.as_deref()));
        face.as_ref().map(|f| f.covers(c))
    };
    // Byte ranges that keep a font (family, style).
    let mut keep: Vec<(usize, usize, &CharStyle)> = vec![];
    for ((at, c, old), (_, _, new)) in chars(before).zip(chars(runs)) {
        let changed = (&old.font_family, &old.font_style) != (&new.font_family, &new.font_style);
        if !changed || c.is_whitespace() || c.is_control() || covers(new, c) != Some(false) || covers(old, c) != Some(true) {
            continue;
        }
        let end = at + c.len_utf8();
        match keep.last_mut() {
            Some((_, e, st)) if *e == at && (&st.font_family, &st.font_style) == (&old.font_family, &old.font_style) => *e = end,
            _ => keep.push((at, end, old)),
        }
    }
    for (a, b, old) in keep {
        edit::style_range(runs, a, b, |st| {
            st.font_family.clone_from(&old.font_family);
            st.font_style.clone_from(&old.font_style);
        });
    }
}

fn set_range_style(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.setRangeStyle";
    // The type object given, else the one selected (#785).
    let id = match p.get("id").filter(|v| !v.is_null()) {
        Some(v) => v.as_u64().map(NodeId).ok_or_else(|| bad(C, format!("`id` must be an object id, not {v}")))?,
        None => match super::typecmd::text_targets(s, &json!({}), C)?.as_slice() {
            [one] => *one,
            _ => return Err(bad(C, "missing `id`: give one, or select one type object")),
        },
    };
    let change = CharChange::parse(p, C, &s.doc()?.doc.setup)?;
    if change.is_empty() {
        return Err(bad(C, "nothing to change"));
    }
    let protect = s.prefs.missing_glyph_protection && (change.font.is_some() || change.style.is_some());
    let t = text_ref(s, id)?;
    let (a, b) = range_of(p, edit::runs_len(&t.runs));
    let n = s.edit("Character", |d, _| {
        let t = text_mut(d, id).ok_or(EngineError::NoNode(id))?;
        if a == b && !t.plain_text().is_empty() {
            // An empty range inside text styles nothing (Illustrator keeps it for the next typing).
            return Ok(t.runs.len());
        }
        let before = protect.then(|| t.runs.clone());
        edit::style_range(&mut t.runs, a, b, |st| change.apply(st));
        if let Some(before) = before {
            protect_missing_glyphs(&before, &mut t.runs);
        }
        refresh_bounds(t);
        Ok(t.runs.len())
    })?;
    Ok(json!({"id": id.0, "runs": n}))
}

fn create_in_path(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.createInPath";
    let pid = id_param(p, "path").ok_or_else(|| bad(C, "missing `path` (a path object id)"))?;
    let on_path = match str_param(p, "mode").unwrap_or("area") {
        "area" => false,
        "onPath" | "path" => true,
        o => return Err(bad(C, format!("mode must be area|onPath, got {o}"))),
    };
    let node = s.doc()?.doc.node(pid).cloned().ok_or(EngineError::NoNode(pid))?;
    let NodeKind::Path { path, .. } = &node.kind else { return Err(bad(C, "`path` must be a path object")) };
    if path.is_empty() {
        return Err(bad(C, "the path is empty"));
    }
    if !on_path && !path.is_closed() && path.bounds().is_none_or(|b| b.width() < 1.0 || b.height() < 1.0) {
        return Err(bad(C, "area type needs a path that encloses an area"));
    }
    let style = super::create::new_type_style(s, p);
    let text = str_param(p, "text").unwrap_or("").to_string();
    let start = match point_param(p, "at") {
        Some(at) if on_path => vectnor_geom::ArcPath::new(path).fraction_at(at).unwrap_or(0.0),
        _ => 0.0,
    };
    let kind = if on_path { TextKind::OnPath { path: path.clone(), start, end: None } } else { TextKind::Area { frame: path.clone() } };
    let mut t = TextObject {
        vertical: p.get("vertical").and_then(Value::as_bool).unwrap_or(false),
        kind,
        xf: Affine::IDENTITY,
        runs: vec![TextRun { text, style, inline: None }],
        para: super::create::new_type_para(),
        paras: Vec::new(),
        area: Default::default(),
        path_effect: Default::default(),
        path_align: Default::default(),
        path_spacing: 0.0,
        wrap: Vec::new(),
        file_fonts: None,
        cached_bounds: None,
        cached_baselines: Vec::new(),
    };
    super::create::new_type_alignment(s, p, C, &mut t)?;
    if !on_path {
        t.area.fit = super::create::new_area_fit(s, p, C)?;
    }
    if bool_or(p, "placeholder", false) {
        super::typemenu::fill_with_placeholder(&mut t);
    } else {
        refresh_bounds(&mut t);
    }
    let id = s.edit(if on_path { "Type on a Path" } else { "Area Type" }, |d, sel| {
        let (par, idx, _) = d.position(pid).ok_or(EngineError::NoNode(pid))?;
        d.remove(pid)?;
        let id = d.alloc_id();
        let mut n = Node::new(id, NodeKind::Text(Box::new(t)));
        n.appearance = Appearance::default();
        n.opacity = node.opacity;
        n.name = node.name.clone();
        d.insert(par, idx, n)?;
        sel.set([id]);
        Ok(id)
    })?;
    Ok(json!({"id": id.0}))
}

/// What `type.step` changes.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    Size,
    Leading,
    Tracking,
    Kerning,
    BaselineShift,
}

/// The Type tool's selected text while it edits (its typing session ends first: one undo step).
fn editing_range(s: &mut Session) -> Result<Option<(NodeId, usize, usize)>> {
    let o = s.tool_options();
    let Some(id) = o.get("editing").and_then(Value::as_u64).map(NodeId) else { return Ok(None) };
    if super::edit::typing_in_progress(s) {
        s.set_tool_option("commitTyping", &Value::Bool(true));
        s.commit_interaction()?;
    }
    let at = |k: &str| byte_param(&o, k).unwrap_or(0);
    Ok(Some((id, at("start"), at("end"))))
}

fn type_step(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "type.step";
    let step = match str_param(p, "attribute") {
        Some("size") => Step::Size,
        Some("leading") => Step::Leading,
        Some("tracking") => Step::Tracking,
        Some("kerning") => Step::Kerning,
        Some("baselineShift") => Step::BaselineShift,
        _ => return Err(bad(C, "attribute must be size|leading|tracking|kerning|baselineShift")),
    };
    let by = f64_or(p, "by", 1.0);
    if !by.is_finite() {
        return Err(bad(C, "by must be a number"));
    }
    let prefs = &s.prefs;
    let inc = by.clamp(-1000.0, 1000.0)
        * match step {
            Step::Size | Step::Leading => prefs.type_size_increment,
            Step::Tracking | Step::Kerning => prefs.tracking_increment,
            Step::BaselineShift => prefs.baseline_shift_increment,
        };
    // (text, its range; None: all of it).
    let targets: Vec<(NodeId, Option<(usize, usize)>)> = match id_param(p, "id") {
        Some(id) => vec![(id, Some(range_of(p, edit::runs_len(&text_ref(s, id)?.runs))))],
        None => match editing_range(s)? {
            Some((id, a, b)) => vec![(id, Some((a.min(b), a.max(b))))],
            None => super::typecmd::text_targets(s, p, C)?.into_iter().map(|id| (id, None)).collect(),
        },
    };
    // The ranges stepped. At a caret: kerning is the space after the character before it, leading
    // the paragraph's; the rest wait for a selection.
    let mut ranges = vec![];
    for (id, range) in targets {
        let text = text_ref(s, id)?.plain_text();
        let (a, b) = range.map_or((0, text.len()), |(a, b)| (a.min(text.len()), b.min(text.len())));
        let (a, b) = match step {
            _ if a < b => (a, b),
            Step::Kerning => (edit::prev_char(&text, a), a),
            Step::Leading => {
                let para = edit::paragraph_at(&text, a);
                (para.start, para.end)
            }
            _ => continue,
        };
        if a < b {
            ranges.push((id, a, b));
        }
    }
    if !ranges.is_empty() {
        s.edit("Character", |d, _| {
            for &(id, a, b) in &ranges {
                let t = text_mut(d, id).ok_or(EngineError::NoNode(id))?;
                edit::style_range(&mut t.runs, a, b, |st| match step {
                    Step::Size => st.size = (st.size + inc).clamp(0.1, 1296.0),
                    Step::Leading => st.leading = Some((st.effective_leading() + inc).clamp(0.1, 5000.0)),
                    Step::Tracking => st.tracking = (st.tracking + inc).clamp(-1000.0, 10000.0),
                    Step::Kerning => st.kerning = Some((st.kerning.unwrap_or(0.0) + inc).clamp(-1000.0, 10000.0)),
                    Step::BaselineShift => st.baseline_shift = (st.baseline_shift + inc).clamp(-1296.0, 1296.0),
                });
                refresh_bounds(t);
            }
            Ok(())
        })?;
    }
    Ok(json!({ "ids": ranges.iter().map(|(id, ..)| id.0).collect::<Vec<_>>() }))
}

/// Tracking (1/1000 em) that makes the first paragraph of `t` exactly `target` wide, if it fits
/// on one line at all.
fn headline_tracking(t: &TextObject, target: f64) -> Option<f64> {
    let plain = t.plain_text();
    let end = plain.find('\n').unwrap_or(plain.len());
    if end == 0 {
        return None;
    }
    let head = edit::slice_runs(&t.runs, 0, end);
    let measure = |tr: f64| {
        let mut h = TextObject {
            vertical: t.vertical,
            kind: TextKind::Point,
            xf: Affine::IDENTITY,
            runs: head.clone(),
            para: Default::default(),
            paras: Vec::new(),
            area: Default::default(),
            path_effect: Default::default(),
            path_align: Default::default(),
            path_spacing: 0.0,
            wrap: Vec::new(),
            file_fonts: None,
            cached_bounds: None,
            cached_baselines: Vec::new(),
        };
        for r in &mut h.runs {
            r.style.tracking = tr;
        }
        let l = vectnor_text::layout(vectnor_text::FontDb::global(), &h);
        l.lines.first().map_or(0.0, |li| li.x1 - li.x0)
    };
    // Width is linear in tracking: w(tr) = w0 + tr * slope.
    let (w0, w1) = (measure(0.0), measure(100.0));
    let slope = (w1 - w0) / 100.0;
    if slope <= 1e-9 {
        return None;
    }
    // A hair under the target so the line doesn't wrap.
    Some(((target - w0) / slope - 0.05).clamp(-1000.0, 10000.0))
}

fn fit_headline(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "type.fitHeadline";
    let ids: Vec<NodeId> = {
        let st = s.doc()?;
        targets(s, p)?
            .into_iter()
            .filter(|id| matches!(st.doc.node(*id).map(|n| &n.kind), Some(NodeKind::Text(t)) if matches!(t.kind, TextKind::Area { .. })))
            .collect()
    };
    if ids.is_empty() {
        return Err(bad(C, "select area type"));
    }
    let mut applied = vec![];
    s.edit("Fit Headline", |d, _| {
        for id in &ids {
            let Some(t) = text_mut(d, *id) else { continue };
            let lay = vectnor_text::layout(vectnor_text::FontDb::global(), t);
            let Some(first) = lay.lines.first() else { continue };
            let target = first.avail.1 - first.avail.0;
            let Some(tr) = headline_tracking(t, target) else { continue };
            let end = t.plain_text().find('\n').unwrap_or(t.plain_text().len());
            edit::style_range(&mut t.runs, 0, end, |st| st.tracking = tr);
            refresh_bounds(t);
            applied.push(tr);
        }
        Ok(())
    })?;
    Ok(json!({"ids": ids.iter().map(|i| i.0).collect::<Vec<_>>(), "tracking": applied}))
}

fn discard_empty(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.discardEmpty";
    let id = id_param(p, "id").ok_or_else(|| bad(C, "missing `id`"))?;
    if edit::runs_len(&text_ref(s, id)?.runs) > 0 {
        return Ok(json!({"removed": false}));
    }
    // The newest step whose document lacks the text created it: when the document now is that one
    // plus the text (and its id), roll back to it without a trace.
    let st = s.doc_mut()?;
    if st.interaction.is_none()
        && let Some(k) = st.history.undo.iter().rposition(|e| e.doc.node(id).is_none())
        && let Some(created) = st.history.undo.get(k)
    {
        let mut now = (*st.doc).clone();
        let mut before = (*created.doc).clone();
        before.alloc_id();
        if now.remove(id).is_ok() && now == before {
            st.doc = created.doc.clone();
            st.history.undo.truncate(k);
            st.selection.prune(&st.doc);
            st.revision += 1;
            return Ok(json!({"removed": true}));
        }
    }
    s.edit("Discard Empty Type", |d, _| d.remove(id).map(|_| ()).map_err(|_| EngineError::NoNode(id)))?;
    Ok(json!({"removed": true}))
}

fn glyph_target(t: &TextObject, p: &Value, c: &str) -> Result<(char, std::ops::Range<usize>, std::sync::Arc<vectnor_text::FontFace>)> {
    let start = byte_param(p, "start").ok_or_else(|| bad(c, "missing `start` (the byte offset of a character)"))?;
    let mut at = 0;
    for run in &t.runs {
        let end = at + run.text.len();
        if (at..end).contains(&start) {
            let ch = run.text.get(start - at..).and_then(|s| s.chars().next()).ok_or_else(|| bad(c, format!("no character at byte {start}")))?;
            if run.inline.is_some() {
                return Err(bad(c, "an inline graphic has no glyphs"));
            }
            let db = vectnor_text::FontDb::global();
            let face = db
                .face_version(&run.style.font_family, &run.style.font_style, run.style.font_version.as_deref())
                .filter(|_| db.has_family(&run.style.font_family));
            let face = face.ok_or_else(|| bad(c, format!("the font {} is not available", run.style.font_family)))?;
            return Ok((ch, start..start + ch.len_utf8(), face));
        }
        at = end;
    }
    Err(bad(c, format!("no character at byte {start}")))
}

fn own_glyph(
    plain: &str,
    lay: &vectnor_text::TextLayout,
    ch: char,
    bytes: &std::ops::Range<usize>,
    face: &vectnor_text::FontFace,
) -> Option<Option<u32>> {
    lay.glyphs.iter().find(|g| g.byte <= bytes.start && bytes.start < g.byte.saturating_add(g.len))?;
    let grapheme = edit::next_cluster(plain, bytes.start).max(bytes.end) - bytes.start;
    let cluster: Vec<u32> = lay
        .glyphs
        .iter()
        .filter(|g| g.byte == bytes.start && [bytes.len(), grapheme].contains(&g.len) && g.font_id == face.id())
        .map(|g| g.gid)
        .collect();
    Some(match cluster[..] {
        [one] => Some(one),
        _ => {
            // The glyphs of each character are looked up once: a grapheme can repeat a mark.
            let glyphs_of = |c: char| face.alternates(c).iter().map(|a| a.gid).chain([face.glyph_for(c)]).collect::<Vec<u32>>();
            // In cluster order: a conjunct's half form comes before the default glyph of its
            // second consonant, which can be the same character. A glyph drawn for another
            // character (a vowel sign drawn first) is skipped even when the font lists it as an
            // alternate of this one.
            let own = glyphs_of(ch);
            let mut others: Vec<char> = plain.get(bytes.end..bytes.start + grapheme).unwrap_or_default().chars().filter(|&c| c != ch).collect();
            others.sort_unstable();
            others.dedup();
            let their_defaults: Vec<u32> = others.iter().map(|&c| face.glyph_for(c)).collect();
            cluster
                .iter()
                .copied()
                .find(|g| own.contains(g) && !their_defaults.contains(g))
                .or_else(|| cluster.iter().copied().find(|g| own.contains(g)))
                .or_else(|| {
                    let theirs: Vec<u32> = others.iter().flat_map(|&c| glyphs_of(c)).collect();
                    cluster.iter().copied().find(|g| !theirs.contains(g))
                })
        }
    })
}

fn shaped_alone(t: &TextObject, ch: char, bytes: &std::ops::Range<usize>, face: &vectnor_text::FontFace) -> (Option<u32>, Option<u32>) {
    use vectnor_doc::ParaDirection;
    let plain = t.plain_text();
    let end = edit::next_cluster(&plain, bytes.start).max(bytes.end);
    let mut single = TextObject::point(Point::ZERO, "", CharStyle::default());
    single.runs = edit::slice_runs(&t.runs, bytes.start, end);
    single.vertical = t.vertical;
    // The bidi level of the character in its paragraph (a parenthesis is mirrored at an odd one).
    let before = plain.get(..bytes.start).unwrap_or_default();
    let (paragraph, start) = (before.matches('\n').count(), before.rfind('\n').map_or(0, |i| i + 1));
    let stop = plain.get(bytes.start..).and_then(|after| after.find('\n')).map_or(plain.len(), |i| bytes.start + i);
    let rtl = vectnor_text::char_is_rtl(plain.get(start..stop).unwrap_or_default(), t.para_at(paragraph).direction, bytes.start - start);
    single.para.direction = Some(if rtl { ParaDirection::RightToLeft } else { ParaDirection::LeftToRight });
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &single);
    let (alone, at) = (single.plain_text(), 0..bytes.len());
    (own_glyph(&alone, &lay, ch, &at, face).flatten(), drawn_glyph(&alone, &lay, ch, &at, face))
}

fn drawn_glyph(plain: &str, lay: &vectnor_text::TextLayout, ch: char, bytes: &std::ops::Range<usize>, face: &vectnor_text::FontFace) -> Option<u32> {
    if let Some(own) = own_glyph(plain, lay, ch, bytes, face).flatten() {
        return Some(own);
    }
    let first = lay.glyphs.iter().find(|g| g.byte <= bytes.start && bytes.start < g.byte.saturating_add(g.len))?;
    let fallback = (first.font_id != face.id()).then(|| vectnor_text::FontDb::global().face_by_id(first.font_id)).flatten();
    fallback.and_then(|f| own_glyph(plain, lay, ch, bytes, &f).flatten()).or(Some(first.gid))
}

fn set_glyph_alternate(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.setGlyphAlternate";
    let id = id_param(p, "id").ok_or_else(|| bad(C, "missing `id`"))?;
    let gid = match p.get("gid") {
        None => return Err(bad(C, "missing `gid` (a glyph id, or null for the default glyph)")),
        Some(Value::Null) => None,
        Some(v) => Some(v.as_u64().and_then(|g| u32::try_from(g).ok()).ok_or_else(|| bad(C, format!("`gid` must be a glyph id, not {v}")))?),
    };
    let t = text_ref(s, id)?;
    let (ch, bytes, face) = glyph_target(&t, p, C)?;
    let db = vectnor_text::FontDb::global();
    let context = std::cell::OnceCell::new();
    let contextual = || context.get_or_init(|| vectnor_text::alternates_in_context(db, &t, bytes.start));
    let holder = t
        .runs
        .iter()
        .scan(0, |at, r| {
            let start = *at;
            *at += r.text.len();
            Some((start..*at, r))
        })
        .find(|(bytes_of_run, _)| bytes_of_run.contains(&bytes.start));
    let styled = holder.as_ref().is_some_and(|(_, r)| r.style.all_caps || (r.style.small_caps.is_some() && ch.is_lowercase()));
    // The glyph the character is drawn with when it holds no choice, drawn alone in its face: a
    // feature of its style (`salt`, a stylistic set) can draw another glyph than the default one.
    // The default glyph is then kept as a choice, so that it is drawn. A character that is not laid
    // out (overflowing text) is shaped alone in its writing direction, with the rest of its grapheme
    // in the grapheme's own styles.
    let plain = t.plain_text();
    let mut probe = t.clone();
    edit::style_range(&mut probe.runs, bytes.start, bytes.end, |st| st.glyph_alternate = None);
    let probe_lay = vectnor_text::layout(vectnor_text::FontDb::global(), &probe);
    // Choices belong to the supplying face, including fallback for a missing grapheme. When the
    // character overflows, the contextual probe finds that face in an unconstrained frame.
    let face = probe_lay
        .glyphs
        .iter()
        .find(|g| g.byte <= bytes.start && bytes.start < g.byte.saturating_add(g.len))
        .and_then(|g| db.face_by_id(g.font_id))
        .or_else(|| contextual().as_ref().and_then(|f| db.face_by_id(f.font_id)))
        .unwrap_or(face);
    let default = face.glyph_for(ch);
    let unchosen = holder
        .as_ref()
        .filter(|_| !styled)
        .and_then(|_| own_glyph(&plain, &probe_lay, ch, &bytes, &face).unwrap_or_else(|| shaped_alone(&probe, ch, &bytes, &face).0));
    let substituted = unchosen.is_some_and(|g| g != default);
    let choice = match gid.filter(|g| *g != default || substituted) {
        None => None,
        Some(g)
            if g == default
                || face.alternates(ch).iter().any(|a| a.gid == g)
                || face.is_unlisted_alternate(ch, g)
                || contextual().as_ref().is_some_and(|f| f.font_id == face.id() && f.alternates.iter().any(|a| a.gid == g)) =>
        {
            Some(face.choice(ch, g))
        }
        Some(g) => return Err(bad(C, format!("glyph {g} is not an alternate of {ch} in {} {}", face.family, face.style))),
    };
    // Without a choice, the glyph drawn in whatever face draws the character, as
    // `text.glyphAlternates` reports it (a fallback face's glyph, the capital of All Caps).
    let drawn = match &choice {
        Some(c) => c.gid,
        None => drawn_glyph(&plain, &probe_lay, ch, &bytes, &face).or_else(|| shaped_alone(&probe, ch, &bytes, &face).1).unwrap_or(default),
    };
    // The run holding the character. The request changes nothing when the choice is the one the
    // character's run holds and that run holds the character alone; otherwise the edit splits the
    // run, so that the following text does not take the character into a ligature.
    let held = holder.as_ref().filter(|(bytes_of_run, _)| bytes_of_run.start == bytes.start).and_then(|(_, r)| r.style.glyph_alternate.clone());
    let alone = holder.as_ref().is_some_and(|(bytes_of_run, _)| *bytes_of_run == bytes);
    // A choice that the character's style keeps from being drawn (All Caps, Small Caps, another
    // numeral system) is an error, not an edit that leaves the page as it was. The style decides
    // for a character outside its frame too; one that is laid out is checked in the layout.
    if let Some(c) = &choice {
        let shown = || {
            let mut probe = t.clone();
            edit::style_range(&mut probe.runs, bytes.start, bytes.end, |st| st.glyph_alternate = Some(c.clone()));
            own_glyph(&plain, &vectnor_text::layout(vectnor_text::FontDb::global(), &probe), ch, &bytes, &face)
        };
        if styled || shown().is_some_and(|g| g != Some(c.gid)) {
            return Err(bad(
                C,
                format!("glyph {} is not drawn for {ch} with the character's style (such as All Caps, Small Caps or a numeral system)", c.gid),
            ));
        }
    }
    if held == choice && (choice.is_none() || alone) {
        // The text is left as it is, so the glyph is the one the unchanged text draws. The probe
        // splits a run that holds an earlier character's choice, and the split can break a ligature
        // that takes in this character.
        let drawn = match &choice {
            None if probe.runs != t.runs => {
                let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
                drawn_glyph(&plain, &lay, ch, &bytes, &face).or_else(|| shaped_alone(&t, ch, &bytes, &face).1).unwrap_or(default)
            }
            _ => drawn,
        };
        return Ok(json!({"id": id.0, "start": bytes.start, "end": bytes.end, "gid": drawn}));
    }
    s.edit("Glyphs", |d, _| {
        let t = text_mut(d, id).ok_or(EngineError::NoNode(id))?;
        edit::style_range(&mut t.runs, bytes.start, bytes.end, |st| st.glyph_alternate = choice.clone());
        refresh_bounds(t);
        Ok(())
    })?;
    Ok(json!({"id": id.0, "start": bytes.start, "end": bytes.end, "gid": drawn}))
}

fn glyph_alternates(s: &mut Session, p: &Value) -> Result<Value> {
    const C: &str = "text.glyphAlternates";
    let id = id_param(p, "id").ok_or_else(|| bad(C, "missing `id`"))?;
    let t = text_ref(s, id)?;
    let (ch, bytes, face) = glyph_target(&t, p, C)?;
    let default = face.glyph_for(ch);
    let lay = vectnor_text::layout(vectnor_text::FontDb::global(), &t);
    // A character that is not laid out (overflowing text) reports the glyph it is drawn with when
    // it is shaped alone, as `text.setGlyphAlternate` finds it; a fallback face's glyph when it is
    // drawn in one.
    let chosen = drawn_glyph(&t.plain_text(), &lay, ch, &bytes, &face).or_else(|| shaped_alone(&t, ch, &bytes, &face).1).unwrap_or(default);
    let alternates: Vec<Value> = face.alternates(ch).iter().map(|a| json!({"gid": a.gid, "feature": String::from_utf8_lossy(&a.feature)})).collect();
    let context = vectnor_text::alternates_in_context(vectnor_text::FontDb::global(), &t, bytes.start).map(|f| {
        let variants: Vec<Value> =
            f.alternates.into_iter().map(|a| json!({"gid":a.gid,"feature":String::from_utf8_lossy(&a.feature),"apply":a.apply})).collect();
        json!({"fontId":f.font_id,"default":f.default,"current":f.current,"alternates":variants})
    });
    Ok(
        json!({"char": ch.to_string(), "font": face.family, "style": face.style, "default": default, "chosen": chosen, "alternates": alternates,"context":context}),
    )
}
