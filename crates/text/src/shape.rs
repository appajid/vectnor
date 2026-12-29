//! Shaping: text runs -> positioned glyphs in points (before line breaking).

use std::ops::Range;
use std::sync::Arc;

use unicode_bidi::Level;
use unicode_script::{Script, UnicodeScript};
use unicode_segmentation::UnicodeSegmentation;

use harfrust::{Direction, Feature, ShapeOptions, Tag, UnicodeBuffer};
use skrifa::MetadataProvider;
use skrifa::charmap::Charmap;
use skrifa::instance::Size;
use vectnor_doc::text::INLINE_CHAR;
use vectnor_doc::{CharStyle, InlineArt};

use crate::features::OtFeatures;
use crate::fontdb::{FontDb, FontFace};

/// A shaped glyph with all character-style effects resolved, in points (y down).
#[derive(Clone, Debug)]
pub(crate) struct SGlyph {
    pub face: Arc<FontFace>,
    pub gid: u32,
    /// Byte offset of the cluster in the plain text, and its length in bytes.
    pub byte: usize,
    pub len: usize,
    pub run: usize,
    /// Advance in points (tracking, manual kerning and horizontal scale applied).
    pub adv: f64,
    /// Offset from the pen position, y down.
    /// RTL manual kerning moves the ink right, leaving spacing on the left.
    pub kern_shift: f64,
    pub dx: f64,
    pub dy: f64,
    /// Outline scale (font units -> points).
    pub sx: f64,
    pub sy: f64,
    /// Baseline shift in points (positive = up).
    pub bshift: f64,
    /// Character rotation in degrees (counter-clockwise).
    pub rotation: f64,
    pub ascent: f64,
    pub descent: f64,
    pub leading: f64,
    /// Cap height and x height in points.
    pub cap: f64,
    pub xh: f64,
    /// First source character of the cluster.
    pub ch: char,
    /// Vertical type: part of a tate-chu-yoko block (set across the column, upright).
    pub tcy: Option<Tcy>,
    pub vertical_roman: bool,
    /// Japanese composition: the space taken off before the glyph (an opening bracket after
    /// another, see [`crate::layout`]); the glyph is drawn that much earlier on the line.
    pub lead: f64,
    /// Resolved Unicode bidi embedding level (logical source order).
    pub level: Level,
    /// An inline graphic ([`vectnor_doc::TextRun::inline`]) standing in for a glyph.
    pub inline: Option<InlineBox>,
    pub hyphen_language: crate::hyphen::Language,
}

/// Placement of an inline graphic's art, glyph space being points with the pen at the origin on
/// the baseline (y down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InlineBox {
    /// The art's bounds in symbol space; `None` when the symbol is missing (the box only takes
    /// up room).
    pub art: Option<kurbo::Rect>,
    /// Art -> glyph space.
    pub xf: kurbo::Affine,
}

/// A glyph's place in a tate-chu-yoko block: the block takes one em of the column, its glyphs side
/// by side across it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Tcy {
    /// Laid-out distance from the block's start to this glyph's pen position.
    pub pen: f64,
    /// Distance from the block's start to the glyph in the block's own (horizontal) setting.
    pub ink: f64,
    /// Width of the block's own setting.
    pub width: f64,
    /// Horizontal scale that fits the block into one em (1 when it fits as it is).
    pub squeeze: f64,
    /// First character's cell size and offsets in points.
    pub em: f64,
    pub up: f64,
    pub right: f64,
}

impl SGlyph {
    pub fn is_space(&self) -> bool {
        self.inline.is_none() && matches!(self.ch, ' ' | '\t' | '\u{3000}' | '\u{2002}'..='\u{200B}')
    }
    /// A line may break after this glyph.
    pub fn break_after(&self) -> bool {
        self.is_space() || matches!(self.ch, '-' | '\u{2010}' | '\u{2013}' | '\u{2014}' | '/' | SOFT_HYPHEN) || is_cjk(self.ch)
    }
    /// A soft (discretionary) hyphen: invisible unless a line breaks after it.
    pub fn is_soft_hyphen(&self) -> bool {
        self.ch == SOFT_HYPHEN
    }
    /// Part of a word that may be hyphenated (letters and apostrophes).
    pub fn is_letter(&self) -> bool {
        crate::hyphen::is_word_char(self.ch)
    }
    /// Vertical type: a tate-chu-yoko glyph after its block's first, sharing that glyph's cell.
    pub fn continues_tcy(&self) -> bool {
        self.tcy.is_some_and(|t| t.pen > 0.0)
    }
}

pub(crate) const SOFT_HYPHEN: char = '\u{00AD}';

/// A visible hyphen in the face and size of `g`, placed at the end of `g`'s cluster (zero source
/// length) for a line broken inside a word.
pub(crate) fn hyphen_glyph(g: &SGlyph) -> SGlyph {
    let gid = ['-', '\u{2010}', SOFT_HYPHEN].into_iter().map(|c| g.face.glyph_for(c)).find(|&id| id != 0).unwrap_or(0);
    let mut h = g.clone();
    h.gid = gid;
    h.adv = g.face.advance(gid) * g.sx;
    h.dx = 0.0;
    h.dy = 0.0;
    h.byte = g.byte + g.len;
    h.len = 0;
    h.ch = '-';
    h.inline = None;
    h
}

/// Kinsoku (Japanese line breaking, the strict set): a character that can't start a line —
/// closing brackets, the Japanese comma and full stop, middle dots, colons, ! and ?, the long
/// vowel mark, iteration marks and small kana.
pub(crate) fn no_line_start(c: char) -> bool {
    matches!(c,
        ')' | ']' | '}' | ',' | '.' | ':' | ';' | '!' | '?' | '»' | '’' | '”' | '‐' | '–' | '‼' | '⁇' | '⁈' | '⁉'
        | '、' | '。' | '〉' | '》' | '」' | '』' | '】' | '〕' | '〗' | '〙' | '〛' | '〟' | '〜' | '゠' | '・' | '｠'
        | 'ー' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | '々' | '〻'
        | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ'
        | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ' | 'ㇰ'..='ㇿ'
        | '！' | '）' | '，' | '．' | '：' | '；' | '？' | '］' | '｝' | '～' | '｡' | '｣' | '､' | '･' | 'ｰ' | 'ｧ'..='ｯ')
}

/// Soft kinsoku: a character of [`no_line_start`] that may start a line all the same: 々, the
/// prolonged sound mark ー (JLREQ cl-10) and small kana (cl-11), as JLREQ's level 3 rules allow
/// (Appendix C.3, https://www.w3.org/TR/jlreq/#addendum_a3).
pub(crate) fn soft_line_start(c: char) -> bool {
    matches!(
        c,
        '々' | 'ー'
            | '\u{3041}'
            | '\u{3043}'
            | '\u{3045}'
            | '\u{3047}'
            | '\u{3049}'
            | '\u{3063}'
            | '\u{3083}'
            | '\u{3085}'
            | '\u{3087}'
            | '\u{308E}'
            | '\u{3095}'
            | '\u{3096}'
            | '\u{30A1}'
            | '\u{30A3}'
            | '\u{30A5}'
            | '\u{30A7}'
            | '\u{30A9}'
            | '\u{30C3}'
            | '\u{30E3}'
            | '\u{30E5}'
            | '\u{30E7}'
            | '\u{30EE}'
            | '\u{30F5}'
            | '\u{30F6}'
            | '\u{31F0}'..='\u{31FF}'
    )
}

/// Kinsoku: a character that can't end a line (opening brackets).
pub(crate) fn no_line_end(c: char) -> bool {
    matches!(
        c,
        '(' | '['
            | '{'
            | '«'
            | '‘'
            | '“'
            | '〈'
            | '《'
            | '「'
            | '『'
            | '【'
            | '〔'
            | '〖'
            | '〘'
            | '〚'
            | '〝'
            | '（'
            | '［'
            | '｛'
            | '｟'
            | '｢'
    )
}

/// Full-width punctuation for Japanese composition (JLREQ cl-01, cl-02, cl-06, cl-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Punct {
    /// An opening bracket: its half-em space is before the mark.
    Opening,
    /// A closing bracket, comma or full stop: its half-em space is after the mark.
    Closing,
}

pub(crate) fn punct(c: char) -> Option<Punct> {
    match c {
        '（' | '「' | '『' | '【' | '〔' | '〈' | '《' | '［' | '｛' | '〘' | '〖' | '｟' | '〝' => Some(Punct::Opening),
        '）' | '」' | '』' | '】' | '〕' | '〉' | '》' | '］' | '｝' | '〙' | '〗' | '｠' | '〟' | '、' | '。' | '，' | '．' => {
            Some(Punct::Closing)
        }
        _ => None,
    }
}

pub(crate) fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xAC00..=0xD7AF | 0xF900..=0xFAFF | 0xFF00..=0xFFEF | 0x20000..=0x2FFFF)
}

/// Vertical metrics (points) of a style's resolved face: (ascent, descent, leading).
pub(crate) fn style_metrics(db: &FontDb, st: &CharStyle) -> (f64, f64, f64) {
    let vs = st.v_scale / 100.0;
    let Some(face) = db.style_face(st) else {
        return (st.size * 0.8 * vs, st.size * 0.2 * vs, st.effective_leading());
    };
    let k = st.size / face.upem;
    (face.ascent * k * vs, face.descent * k * vs, st.effective_leading())
}

/// Cap height and x height (points) of a style's resolved face.
pub(crate) fn cap_x_heights(db: &FontDb, st: &CharStyle) -> (f64, f64) {
    let vs = st.v_scale / 100.0;
    let Some(face) = db.style_face(st) else {
        return (st.size * 0.7 * vs, st.size * 0.5 * vs);
    };
    let k = st.size / face.upem * vs;
    (face.cap_height * k, face.x_height * k)
}

/// Shape `text[range]`, where `runs` gives each run's byte range in `text` and style, `inlines`
/// (parallel to `runs`) the inline graphic of each run that is one, and `levels` each byte's bidi
/// embedding level from `range.start` (empty: all left to right). Glyphs come out in logical
/// order, right-to-left ones shaped right to left.
#[allow(clippy::too_many_arguments)]
pub(crate) fn shape_range(
    db: &FontDb,
    text: &str,
    range: Range<usize>,
    runs: &[(Range<usize>, &CharStyle)],
    inlines: &[Option<&InlineArt>],
    feats: &OtFeatures,
    levels: &[Level],
    out: &mut Vec<SGlyph>,
) {
    if text.get(range.clone()).is_none() || range.is_empty() {
        return;
    }
    let level_at = |i: usize| levels.get(i - range.start).copied().unwrap_or_else(Level::ltr);
    let output_start = out.len();
    // A style or kerning run can end inside an Indic syllable or a combining sequence. Shape
    // that grapheme with the style at its start; a mid-grapheme run takes effect at the next
    // boundary. Otherwise a detached mark can choose the wrong fallback face and become .notdef.
    // Source runs remain intact for editing and glyph attribution below.
    let boundaries: Vec<usize> = text[range.clone()].grapheme_indices(true).map(|(i, _)| range.start + i).chain([range.end]).collect();
    let boundary = |byte| boundaries.get(boundaries.partition_point(|b| *b < byte)).copied().unwrap_or(range.end);

    // Text runs also carry non-shaping attributes (fill, stroke, etc.). Coalesce adjacent equal
    // styles so an editor split does not become an accidental OpenType shaping boundary. Keep
    // original run spans: each emitted cluster is attributed by its source byte below.
    /// A run of text shaped together: its byte range, style and source runs, or one inline graphic.
    struct ShapeSpan<'a> {
        bytes: Range<usize>,
        st: &'a CharStyle,
        source_runs: Range<usize>,
        art: Option<&'a InlineArt>,
    }
    let mut spans: Vec<ShapeSpan<'_>> = Vec::new();
    for (ri, (rr, st)) in runs.iter().enumerate() {
        let a = boundary(rr.start.max(range.start));
        let b = boundary(rr.end.min(range.end));
        if a >= b || text.get(a..b).is_none() {
            continue;
        }
        let art = inlines.get(ri).copied().flatten();
        // An inline graphic is a span of its own: never merged with its neighbours.
        if art.is_none()
            && let Some(previous) = spans.last_mut()
            && previous.art.is_none()
            && previous.bytes.end == a
            && shapes_alike(previous.st, st, feats.vertical)
        {
            previous.bytes.end = b;
            previous.source_runs.end = ri + 1;
            continue;
        }
        spans.push(ShapeSpan { bytes: a..b, st, source_runs: ri..ri + 1, art });
    }

    for ShapeSpan { bytes, st, source_runs, art } in spans {
        let a = bytes.start;
        let b = bytes.end;
        if let Some(art) = art {
            if let Some(face) = db.style_face(st).or_else(|| db.face_covering('a')) {
                out.push(inline_glyph(&face, st, art, source_runs.start, a..b, text, level_at(a)));
            }
            continue;
        }
        let Some(primary) = db.style_face(st) else { continue };
        let pmap = primary.skrifa().map(|f| f.charmap());
        // Synthesized Small Caps shape lowercase letters separately (as smaller capitals).
        let small_caps = st.small_caps.is_some() && !st.all_caps;
        // Split into segments by font coverage (and case, for Small Caps).
        let group_output_start = out.len();
        let mut seg = Segment { range: a..a, run: source_runs.start, st, face: primary.clone(), small: false, level: level_at(a) };
        let mut cache: std::collections::HashMap<&str, Arc<FontFace>> = std::collections::HashMap::new();
        let mut script = Script::Common;
        for (i, cluster) in text[a..b].grapheme_indices(true) {
            let i = a + i;
            let Some(c) = cluster.chars().next() else { continue };
            let level = level_at(i);
            let face = if drawn_chars(cluster).all(|c| in_face(pmap.as_ref(), c)) {
                primary.clone()
            } else if let Some(face) = cache.get(cluster) {
                face.clone()
            } else {
                let face = fallback_face(db, &primary, pmap.as_ref(), cluster);
                cache.insert(cluster, face.clone());
                face
            };
            let small = small_caps && c.is_lowercase();
            let next_script = shaping_script(c);
            let strong_script = !matches!(next_script, Script::Common | Script::Inherited);
            let script_change = strong_script && script != Script::Common && script != next_script;
            // Combining marks, zero width joiners and non-joiners, and variation selectors stay
            // with the character before them.
            if (face.id() != seg.face.id() || small != seg.small || level != seg.level || script_change) && !is_mark(c) {
                if i > seg.range.start {
                    seg.range.end = i;
                    shape_segment(text, &range, &seg, runs, &source_runs, feats, out);
                }
                seg = Segment { range: i..i, face, small, level, ..seg };
            }
            if strong_script {
                script = next_script;
            }
        }
        if b > seg.range.start {
            seg.range.end = b;
            shape_segment(text, &range, &seg, runs, &source_runs, feats, out);
        }
        for glyph in &mut out[group_output_start..] {
            glyph.run = source_run_at(runs, &source_runs, glyph.byte).unwrap_or(source_runs.start);
        }
    }
    // Font clusters can subdivide a Unicode editing grapheme (for example an Indic half form
    // followed by its base consonant). Keep every glyph and its placement, but map all parts to
    // the complete grapheme so wrapping, hit testing and selection cannot cut the syllable.
    for glyph in out.get_mut(output_start..).unwrap_or_default() {
        if glyph.byte < range.start || glyph.byte >= range.end {
            continue;
        }
        let first = boundaries.partition_point(|b| *b <= glyph.byte).saturating_sub(1);
        let start = boundaries.get(first).copied().unwrap_or(glyph.byte);
        let end = boundary(glyph.byte.saturating_add(glyph.len));
        glyph.byte = start;
        glyph.len = end.saturating_sub(start);
    }
    // Right-to-left segments come out of the shaper in visual order: back to logical order for
    // line breaking (the lines are put in visual order once broken).
    if levels.iter().any(|l| l.is_rtl())
        && let Some(o) = out.get_mut(output_start..)
    {
        o.sort_by_key(|g| g.byte);
    }
}

/// Feature changes apply to byte ranges of one shaping buffer. Other drawing attributes
/// still split spans; exhaustiveness makes new model fields an explicit decision.
fn shapes_alike(a: &CharStyle, b: &CharStyle, vertical: bool) -> bool {
    let CharStyle {
        font_family,
        font_style,
        file_font_id,
        font_version,
        size,
        leading,
        tracking,
        kerning,
        baseline_shift,
        h_scale,
        v_scale,
        rotation,
        fill,
        stroke,
        stroke_width,
        underline,
        strikethrough,
        all_caps,
        style_name,
        overprint_fill,
        overprint_stroke,
        stroke_cap,
        stroke_join,
        stroke_miter_limit,
        stroke_dash,
        position,
        small_caps,
        char_align,
        tate_chu_yoko,
        tcy_up_down,
        tcy_left_right,
        standard_vertical_roman,
        language,
        features: _,
        glyph_alternate: _,
    } = a;
    a.glyph_alternate.is_none()
        && b.glyph_alternate.is_none()
        && font_family == &b.font_family
        && font_style == &b.font_style
        && file_font_id == &b.file_font_id
        && font_version == &b.font_version
        && size == &b.size
        && leading == &b.leading
        && tracking == &b.tracking
        && kerning == &b.kerning
        && baseline_shift == &b.baseline_shift
        && h_scale == &b.h_scale
        && v_scale == &b.v_scale
        && rotation == &b.rotation
        && fill == &b.fill
        && stroke == &b.stroke
        && stroke_width == &b.stroke_width
        && underline == &b.underline
        && strikethrough == &b.strikethrough
        && all_caps == &b.all_caps
        && style_name == &b.style_name
        && overprint_fill == &b.overprint_fill
        && overprint_stroke == &b.overprint_stroke
        && stroke_cap == &b.stroke_cap
        && stroke_join == &b.stroke_join
        && stroke_miter_limit == &b.stroke_miter_limit
        && stroke_dash == &b.stroke_dash
        && position == &b.position
        && small_caps == &b.small_caps
        && char_align == &b.char_align
        && language == &b.language
        // #6480: these attributes do not draw differently in horizontal text, so they must
        // not introduce a shaping boundary through a ligature or an Indic syllable.
        && (!vertical
            || (tate_chu_yoko == &b.tate_chu_yoko
                && tcy_up_down == &b.tcy_up_down
                && tcy_left_right == &b.tcy_left_right
                && standard_vertical_roman == &b.standard_vertical_roman))
}

/// Index in the original run list containing `byte`, limited to one coalesced shaping span.
/// Source runs are ordered and non-overlapping; partitioning keeps attribution bounded when a
/// document contains many adjacent style runs.
fn source_run_at(runs: &[(Range<usize>, &CharStyle)], span: &Range<usize>, byte: usize) -> Option<usize> {
    let source = runs.get(span.clone())?;
    let i = source.partition_point(|(range, _)| range.end <= byte);
    source.get(i).filter(|(range, _)| range.contains(&byte)).map(|_| span.start + i)
}

/// Characters needing glyphs: layout controls, joiners and variation selectors need none.
fn drawn_chars(cluster: &str) -> impl Iterator<Item = char> + '_ {
    cluster.chars().filter(|&c| !(c.is_control() || matches!(c, '\u{200C}' | '\u{200D}' | '\u{FE00}'..='\u{FE0F}' | '\u{E0100}'..='\u{E01EF}')))
}

fn in_face(map: Option<&Charmap<'_>>, c: char) -> bool {
    map.is_none_or(|m| m.map(c).is_some())
}

/// Prefer one fallback for the whole grapheme, so combining marks stay with their base.
/// Check at most 64 distinct characters' candidates: malformed giant clusters must not
/// cause quadratic fallback work. Ordinary clusters retain the existing fallback order.
fn fallback_face(db: &FontDb, primary: &Arc<FontFace>, pmap: Option<&Charmap<'_>>, cluster: &str) -> Arc<FontFace> {
    let fallback = |c| db.fallback_for(c, primary.id());
    let mut seen = std::collections::HashSet::new();
    drawn_chars(cluster)
        .filter(|c| seen.insert(*c))
        .take(64)
        .find_map(|c| fallback(c).filter(|f| drawn_chars(cluster).all(|c| f.covers(c))))
        .or_else(|| drawn_chars(cluster).next().filter(|&c| !in_face(pmap, c)).and_then(fallback))
        .unwrap_or_else(|| primary.clone())
}

/// The script `c` is shaped in: Japanese and Chinese text mixes Han, Hiragana, Katakana and
/// Bopomofo, shaped together (splitting them would cost a shaper call per change of script).
fn shaping_script(c: char) -> Script {
    match c.script() {
        Script::Hiragana | Script::Katakana | Script::Bopomofo => Script::Han,
        s => s,
    }
}

/// The synthetic glyph of an inline graphic run (`range` = its one character).
///
/// The art is scaled uniformly to `scale` x the font size tall, its left edge on the pen and its
/// vertical centre on the middle of the cap height raised by the inline's shift (see
/// [`InlineArt`]). Its advance is the scaled art width plus tracking; the glyph's ascent and
/// descent grow to the art's extent so a tall graphic opens up its line. A missing symbol takes a
/// square of the same height and draws nothing.
fn inline_glyph(face: &Arc<FontFace>, st: &CharStyle, art: &InlineArt, run: usize, range: Range<usize>, text: &str, level: Level) -> SGlyph {
    let size = if st.size.is_finite() { st.size.max(0.0) } else { 0.0 };
    let vs = if st.v_scale.is_finite() { st.v_scale / 100.0 } else { 1.0 };
    let km = size / face.upem;
    let (ascent, descent, cap, xh) = (face.ascent * km * vs, face.descent * km * vs, face.cap_height * km * vs, face.x_height * km * vs);
    let h = art.safe_scale() * size;
    let mid = cap * 0.5 + art.safe_shift();
    let art_bounds = art.bounds.filter(|b| b.height() > 1e-9 && b.width().is_finite() && b.height().is_finite());
    let (xf, width, drawn) = match art_bounds {
        Some(b) if h > 0.0 => {
            let k = h / b.height();
            let xf = kurbo::Affine::translate((0.0, -mid)) * kurbo::Affine::scale(k) * kurbo::Affine::translate((-b.x0, -(b.y0 + b.y1) * 0.5));
            (xf, b.width() * k, Some(b))
        }
        _ => (kurbo::Affine::IDENTITY, h, None),
    };
    let tracking = st.tracking / 1000.0 * size;
    let adv = width + if tracking.is_finite() { tracking } else { 0.0 };
    SGlyph {
        face: face.clone(),
        gid: 0,
        byte: range.start,
        len: range.len().max(1),
        run,
        adv: if adv.is_finite() { adv } else { 0.0 },
        kern_shift: 0.0,
        dx: 0.0,
        dy: 0.0,
        // Not used to draw (the art has its own transform), but they make the glyph's em box
        // its run's em: Character Alignment and Top-to-Top leading treat an inline graphic as a
        // character of its run's size, whatever its scale (see `layout::glyph_em`).
        sx: if km.is_finite() { km * vs } else { 0.0 },
        sy: if km.is_finite() { km * vs } else { 0.0 },
        bshift: if st.baseline_shift.is_finite() { st.baseline_shift } else { 0.0 },
        rotation: 0.0,
        ascent: ascent.max(mid + h * 0.5),
        descent: descent.max(h * 0.5 - mid),
        leading: st.effective_leading(),
        cap,
        xh,
        ch: text.get(range.clone()).and_then(|s| s.chars().next()).unwrap_or(INLINE_CHAR),
        tcy: None,
        vertical_roman: false,
        lead: 0.0,
        // U+FFFC is a bidi neutral (ON): its level, resolved from its neighbours, places it in
        // RTL text like any other glyph once the line is reordered.
        level,
        inline: Some(InlineBox { art: drawn, xf }),
        hyphen_language: crate::hyphen::Language::None,
    }
}

/// A piece of one run shaped in one go: one face and, for Small Caps, one case.
struct Segment<'a> {
    range: Range<usize>,
    run: usize,
    st: &'a CharStyle,
    face: Arc<FontFace>,
    /// Lowercase letters drawn as synthesized small capitals.
    small: bool,
    level: Level,
}

fn is_mark(c: char) -> bool {
    use unicode_general_category::{GeneralCategory, get_general_category};
    matches!(get_general_category(c), GeneralCategory::NonspacingMark | GeneralCategory::SpacingMark | GeneralCategory::EnclosingMark)
        || matches!(c, '\u{200C}' | '\u{200D}' | '\u{FE00}'..='\u{FE0F}')
}

fn ranged_features(base: &[Feature], own: &[Feature], range: Range<usize>, out: &mut Vec<Feature>) {
    const ON_BY_DEFAULT: [&[u8; 4]; 7] = [b"kern", b"liga", b"clig", b"calt", b"apkn", b"vkrn", b"vapk"];
    for f in own.iter().filter(|f| !base.iter().any(|b| b.tag == f.tag && b.value == f.value)) {
        out.push(Feature::new(f.tag, f.value, range.start..=range.end));
    }
    for b in base.iter().filter(|b| !own.iter().any(|f| f.tag == b.tag)) {
        let default = ON_BY_DEFAULT.iter().any(|t| Tag::new(t) == b.tag);
        out.push(Feature::new(b.tag, u32::from(default), range.start..=range.end));
    }
}

fn shape_segment(
    text: &str,
    context: &Range<usize>,
    seg: &Segment,
    runs: &[(Range<usize>, &CharStyle)],
    source_runs: &Range<usize>,
    feats: &OtFeatures,
    out: &mut Vec<SGlyph>,
) {
    let Segment { range, run, st, face, small, level } = seg;
    let (range, run, small) = (range.clone(), *run, *small);
    let text_seg = &text[range.clone()];
    let full = st.size.max(0.0);
    // Superscript/subscript and small capitals shrink the glyphs; line metrics keep the full size.
    let (pos_scale, pos_shift) = st.position.scale_shift(full);
    let small_scale = if small { st.small_caps.unwrap_or(100.0) / 100.0 } else { 1.0 };
    let size = full * pos_scale * small_scale;
    let k = size / face.upem;
    let km = full / face.upem;
    let hs = st.h_scale / 100.0;
    let vs = st.v_scale / 100.0;
    let tracking = st.tracking / 1000.0 * size;
    let manual_kern = st.kerning.map(|v| v / 1000.0 * size * hs).unwrap_or(0.0);
    let ascent = face.ascent * km * vs;
    let descent = face.descent * km * vs;
    let leading = st.effective_leading();
    let cap = face.cap_height * km * vs;
    let xh = face.x_height * km * vs;
    let upper = st.all_caps || small;
    let first_char = |byte: usize| text[byte..].chars().next().unwrap_or(' ');

    let boundaries: Vec<usize> = text_seg.grapheme_indices(true).map(|(i, _)| range.start + i).chain(std::iter::once(range.end)).collect();
    let boundary = |byte| boundaries.get(boundaries.partition_point(|b| *b < byte)).copied().unwrap_or(range.end);
    let mut raw: Vec<(u32, u32, i32, i32, i32)> = Vec::with_capacity(text_seg.len()); // gid, cluster, xadv, xoff, yoff
    let shaped = face.hb().map(|hb| {
        let shaper = face.shaper.shaper(&hb).instance(face.instance.as_ref()).build();
        let mut buf = UnicodeBuffer::new();
        for (i, c) in text_seg.char_indices() {
            let cl = (range.start + i) as u32;
            if upper {
                for u in c.to_uppercase() {
                    buf.add(u, cl);
                }
            } else {
                buf.add(c, cl);
            }
        }
        buf.set_direction(if level.is_rtl() { Direction::RightToLeft } else { Direction::LeftToRight });
        buf.guess_segment_properties();
        if let Some(language) = st
            .language
            .as_deref()
            .filter(|l| l.len() <= 35 && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
            .and_then(|l| l.parse::<harfrust::Language>().ok())
        {
            buf.set_language(language);
        }
        // Harfrust keeps this Unicode context for joining/positional shaping, but does not emit
        // glyphs for it. This retains context at real style/font segmentation boundaries without
        // shaping across those boundaries or claiming cross-style ligatures/mark attachment.
        if let Some(pre) = text.get(context.start..range.start) {
            buf.set_pre_context(pre);
        }
        if let Some(post) = text.get(range.end..context.end) {
            buf.set_post_context(post);
        }
        let mut resolved: Vec<Feature> = feats.resolve(st);
        for (rr, own) in runs.get(source_runs.clone()).unwrap_or_default() {
            let (a, b) = (boundary(rr.start.max(range.start)), boundary(rr.end.min(range.end)));
            if a < b && own.features != st.features {
                let values = feats.resolve(own);
                let base = feats.resolve(st);
                ranged_features(&base, &values, a..b, &mut resolved);
            }
        }
        let gb = shaper.shape(buf, ShapeOptions::new().features(&resolved));
        for (info, pos) in gb.glyph_infos().iter().zip(gb.glyph_positions()) {
            raw.push((info.glyph_id, info.cluster, pos.x_advance, pos.x_offset, pos.y_offset));
        }
    });
    if shaped.is_none() {
        // Fallback: nominal glyphs and hmtx advances, no shaping.
        if let Some(f) = face.skrifa() {
            let cmap = f.charmap();
            let gm = f.glyph_metrics(Size::unscaled(), face.location());
            for (i, c) in text_seg.char_indices() {
                let cl = (range.start + i) as u32;
                let chars: Vec<char> = if upper { c.to_uppercase().collect() } else { vec![c] };
                for u in chars {
                    let g = cmap.map(u).unwrap_or_default();
                    let adv = gm.advance_width(g).unwrap_or(face.upem as f32 * 0.5);
                    raw.push((g.to_u32(), cl, adv.round() as i32, 0, 0));
                }
            }
        }
    }
    let mut cluster_starts: Vec<usize> = raw.iter().map(|r| r.1 as usize).collect();
    cluster_starts.sort_unstable();
    cluster_starts.dedup();
    let n = raw.len();
    for (gi, &(gid, cl, xa, xo, yo)) in raw.iter().enumerate() {
        let cl = cl as usize;
        // Cluster end: the next larger cluster value in the segment, else the segment end.
        let end = cluster_starts.get(cluster_starts.partition_point(|&c| c <= cl)).copied().unwrap_or(range.end);
        let last_in_cluster = gi + 1 == n || raw[gi + 1].1 as usize != cl;
        let ch = first_char(cl);
        let own = source_run_at(runs, source_runs, cl).and_then(|i| runs.get(i));
        let choice = own.filter(|(rr, _)| rr.start == cl).and_then(|(_, own)| own.glyph_alternate.as_ref()).filter(|choice| {
            !upper && face.draws(choice, ch) && end == cl + ch.len_utf8() && last_in_cluster && (gi == 0 || raw[gi - 1].1 as usize != cl)
        });
        let source_gid = gid;
        let gid = choice.map_or(gid, |choice| choice.gid);
        let mut adv = (xa as f64 + face.advance(gid) - face.advance(source_gid)) * k * hs;
        if ch == SOFT_HYPHEN {
            adv = 0.0;
        } else if last_in_cluster && boundaries.binary_search(&end).is_ok() {
            // Spacing belongs after the complete editing grapheme, never between an Indic
            // half form and its base, even if the font emitted distinct source clusters.
            adv += tracking + manual_kern;
        }
        out.push(SGlyph {
            face: face.clone(),
            gid,
            byte: cl,
            len: end.saturating_sub(cl).max(1),
            run,
            adv,
            kern_shift: if level.is_rtl() && !feats.vertical { manual_kern } else { 0.0 },
            dx: xo as f64 * k * hs,
            dy: -(yo as f64) * k * vs,
            sx: k * hs,
            sy: k * vs,
            bshift: st.baseline_shift + pos_shift,
            rotation: st.rotation,
            ascent,
            descent,
            leading,
            cap,
            xh,
            ch,
            tcy: None,
            vertical_roman: st.standard_vertical_roman,
            lead: 0.0,
            level: *level,
            inline: None,
            hyphen_language: crate::hyphen::Language::from_tag(st.language.as_deref()),
        });
    }
}
