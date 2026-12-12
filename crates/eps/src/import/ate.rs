//! The text of an Illustrator editing copy.
//!
//! The editing copy of a file keeps the characters of its text objects, with their fonts, sizes,
//! colours and where they sit, in one text document of its own: between `%AI11_BeginTextDocument`
//! and `%AI11_EndTextDocument`, ASCII85 of nested dictionaries with numbers for keys. A text object
//! in a layer is only a stub naming its story in it (`/StoryIndex`).
//!
//! The format isn't documented. What is read here was worked out from the files of the project's
//! users, used locally and never committed, by comparing it with the type their pages draw: the
//! meaning of each key below was checked against the page's own type in more than a thousand text
//! objects, and it is only used for the keys that matched. A story the reader doesn't recognise (area
//! type, type on a path, anything with a frame that has more than a point and a matrix) is left
//! alone: it has no text, and the importer says so.
//!
//! Where type sits: a story lays its lines out round a point `F` (the anchor: the start of a line of
//! left-aligned type, the middle of a centred one, the end of a right-aligned one), each line with an
//! offset from it. The frame of the story gives a matrix that carries that layout onto the canvas of
//! the app, which is 16383 points a side; the canvas's centre, 8191.5, is the centre of the file's
//! `%AI3_TemplateBox`. See [`Story::place`].

mod names;

use std::collections::{BTreeMap, HashMap};

use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveArclen};
use vectnor_color::{Color, Paint};
use vectnor_doc::{
    CharPosition, CharStyle, FirstBaseline, Justify, LineCap, LineJoin, Node, NodeId, NodeKind, ParaStyle, ScriptMetrics, TabAlign, TabStop,
    TextKind, TextObject, TextRun, TextStyleDef,
};
use vectnor_geom::{Affine, PathData, Point, Rect};

/// The unique names of paragraph sheets. Names have a per-sheet byte bound; `MAX_SHEETS` also
/// bounds the total retained name bytes. The first sheet is always the stable built-in Normal.
fn paragraph_style_names(sheets: &[Val]) -> Vec<Option<String>> {
    let names: Vec<Option<String>> = sheets
        .iter()
        .enumerate()
        .map(|(index, sheet)| {
            if index == 0 {
                Some(NORMAL_PARA_STYLE.to_string())
            } else {
                sheet.get("0").and_then(Val::str).filter(|name| !name.is_empty() && name.len() <= MAX_PARA_STYLE_NAME_BYTES).map(str::to_string)
            }
        })
        .collect();
    let mut counts = HashMap::<String, usize>::new();
    for name in names.iter().skip(1).flatten().filter(|name| name.as_str() != NORMAL_PARA_STYLE) {
        *counts.entry(name.clone()).or_default() += 1;
    }
    names
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            if index == 0 {
                Some(NORMAL_PARA_STYLE.to_string())
            } else {
                name.filter(|name| name != NORMAL_PARA_STYLE && counts.get(name) == Some(&1))
            }
        })
        .collect()
}

/// Longest story read (bytes).
const MAX_STORY: usize = 1 << 20;
/// Most manual kerning runs read per story. Later characters keep automatic kerning.
const MAX_KERN_RUNS: usize = 1 << 16;
/// Font names are copied into each imported style run, including manual-kerning splits.
const MAX_FONT_NAME: usize = 1024;
/// Biggest text document read (bytes, decoded).
const MAX_BYTES: usize = 64 << 20;
/// Deepest nesting read.
const MAX_DEPTH: usize = 64;
/// Most values read.
const MAX_VALUES: usize = 4_000_000;
/// The centre of the app's canvas, in the units of its text document.
const CANVAS_CENTRE: f64 = 8191.5;

/// A value of the text document.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Val {
    Num(f64),
    Str(String),
    Name(String),
    Bool(bool),
    List(Vec<Val>),
    Dict(BTreeMap<String, Val>),
}

impl Val {
    fn get(&self, key: &str) -> Option<&Val> {
        match self {
            Val::Dict(d) => d.get(key),
            _ => None,
        }
    }

    /// Remove a dictionary entry without copying its value.
    fn take(&mut self, key: &str) -> Option<Val> {
        match self {
            Val::Dict(d) => d.remove(key),
            _ => None,
        }
    }

    /// Move a list's storage out; other values behave like `list().to_vec()`.
    fn into_list(self) -> Vec<Val> {
        match self {
            Val::List(items) => items,
            _ => Vec::new(),
        }
    }

    fn num(&self) -> Option<f64> {
        match self {
            Val::Num(n) if n.is_finite() => Some(*n),
            _ => None,
        }
    }

    fn str(&self) -> Option<&str> {
        match self {
            Val::Str(s) => Some(s),
            _ => None,
        }
    }

    fn list(&self) -> &[Val] {
        match self {
            Val::List(l) => l,
            _ => &[],
        }
    }

    fn nums(&self) -> Option<Vec<f64>> {
        self.list().iter().map(Val::num).collect()
    }

    /// The `name` entry of a dictionary that is a typed node (`/99 /name`).
    fn is_node(&self, name: &str) -> bool {
        matches!(self.get("99"), Some(Val::Name(n)) if n == name)
    }
}

struct Reader<'a> {
    b: &'a [u8],
    at: usize,
    budget: usize,
}

impl Reader<'_> {
    fn skip_space(&mut self) {
        while self.b.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn value(&mut self, depth: usize) -> Option<Val> {
        self.skip_space();
        self.budget = self.budget.checked_sub(1)?;
        let c = *self.b.get(self.at)?;
        match c {
            b'<' if self.b.get(self.at + 1) == Some(&b'<') => {
                if depth > MAX_DEPTH {
                    return None;
                }
                self.at += 2;
                let mut d = BTreeMap::new();
                loop {
                    self.skip_space();
                    if self.b.get(self.at..self.at + 2) == Some(b">>") {
                        self.at += 2;
                        return Some(Val::Dict(d));
                    }
                    let key = self.key()?;
                    let v = self.value(depth + 1)?;
                    d.insert(key, v);
                }
            }
            b'[' => {
                if depth > MAX_DEPTH {
                    return None;
                }
                self.at += 1;
                let mut l = vec![];
                loop {
                    self.skip_space();
                    if self.b.get(self.at) == Some(&b']') {
                        self.at += 1;
                        return Some(Val::List(l));
                    }
                    l.push(self.value(depth + 1)?);
                }
            }
            b'(' => self.string(),
            b'/' => Some(Val::Name(self.key()?)),
            _ => {
                let start = self.at;
                while self.b.get(self.at).is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b'<' | b'>' | b'[' | b']' | b'(' | b')' | b'/')) {
                    self.at += 1;
                }
                let word = std::str::from_utf8(self.b.get(start..self.at)?).ok()?;
                match word {
                    "true" => Some(Val::Bool(true)),
                    "false" => Some(Val::Bool(false)),
                    "" => None,
                    w => Some(Val::Num(w.parse().ok()?)),
                }
            }
        }
    }

    /// A `/name`, without its slash.
    fn key(&mut self) -> Option<String> {
        self.skip_space();
        if self.b.get(self.at) != Some(&b'/') {
            return None;
        }
        self.at += 1;
        let start = self.at;
        while self.b.get(self.at).is_some_and(|c| !c.is_ascii_whitespace() && !matches!(c, b'<' | b'>' | b'[' | b']' | b'(' | b')' | b'/')) {
            self.at += 1;
        }
        Some(String::from_utf8_lossy(self.b.get(start..self.at)?).into_owned())
    }

    /// A string: up to the first `)` that isn't escaped; UTF-16 when it starts with a byte order mark.
    fn string(&mut self) -> Option<Val> {
        self.at += 1;
        let mut bytes = vec![];
        loop {
            let c = *self.b.get(self.at)?;
            self.at += 1;
            match c {
                b')' => break,
                b'\\' => {
                    let e = *self.b.get(self.at)?;
                    self.at += 1;
                    bytes.push(match e {
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'b' => 8,
                        b'f' => 12,
                        b'0'..=b'7' => {
                            let mut v = u32::from(e - b'0');
                            for _ in 0..2 {
                                match self.b.get(self.at) {
                                    Some(d @ b'0'..=b'7') => {
                                        v = v * 8 + u32::from(d - b'0');
                                        self.at += 1;
                                    }
                                    _ => break,
                                }
                            }
                            (v & 0xff) as u8
                        }
                        other => other,
                    });
                }
                c => bytes.push(c),
            }
            if bytes.len() > MAX_BYTES {
                return None;
            }
        }
        Some(Val::Str(match bytes.strip_prefix(&[0xfe, 0xff]) {
            Some(rest) => {
                let units: Vec<u16> = rest.as_chunks::<2>().0.iter().map(|p| u16::from_be_bytes(*p)).collect();
                String::from_utf16_lossy(&units)
            }
            None => bytes.iter().map(|b| char::from(*b)).collect(),
        }))
    }
}

/// The values of a text document: its top-level `/key value` pairs.
fn read(bytes: &[u8]) -> Option<Val> {
    let mut r = Reader { b: bytes, at: 0, budget: MAX_VALUES };
    let mut d = BTreeMap::new();
    loop {
        r.skip_space();
        if r.at >= bytes.len() {
            return Some(Val::Dict(d));
        }
        let key = r.key()?;
        let v = r.value(0)?;
        d.insert(key, v);
    }
}

/// Most character styles read of a text document, and most styles a run's style is followed
/// through to the ones they are based on.
const MAX_SHEETS: usize = 4096;
const MAX_SHEETS_BASED_ON: usize = 16;
const MAX_PARA_STYLE_NAME_BYTES: usize = 256;
const MAX_PARA_STYLE_TABS: usize = 1 << 16;
const NORMAL_PARA_STYLE: &str = "[Normal Paragraph Style]";

const MAX_TABS: usize = 1024;
const MAX_STORY_TABS: usize = 1 << 20;
pub(crate) const TABS_LEFT_OUT: &str = "tab stops past Vectnor's limits were left out";

/// Most frames read of one story, and most path segments of a frame.
const MAX_FRAMES: usize = 4096;
const MAX_SEGMENTS: usize = 1 << 16;

/// Where a frame puts its story's text.
#[derive(Debug, Clone)]
enum FrameKind {
    /// Point type: the matrix carries the layout (its anchor at the origin of its lines) onto the
    /// canvas.
    Point([f64; 6]),
    /// Area type flowed inside a path: its cubic segments on the canvas, four points each.
    Area { segments: Vec<[f64; 8]>, offset: (f64, f64), scale: f64 },
    /// Type on a path, from `start` to `end` (segment index and the place in that segment).
    OnPath { segments: Vec<[f64; 8]>, start: f64, end: f64, scale: f64 },
}

/// Frame geometry placed on the source canvas, its translation and uniform scale.
type PlacedSegments = (Vec<[f64; 8]>, (f64, f64), f64);

/// A paragraph's attributes, as the text document keeps them.
#[derive(Clone, Debug, Default, PartialEq)]
struct Para {
    style_name: Option<String>,
    justify: u8,
    first_indent: f64,
    left_indent: f64,
    right_indent: f64,
    space_before: f64,
    space_after: f64,
    hyphenate: bool,
    tabs: Vec<TabStop>,
    tabs_truncated: bool,
}

/// The text of one story, in the units of the text document.
#[derive(Debug)]
pub(super) struct Story {
    /// The characters, with `\r` ending paragraphs and `\x03` ending lines.
    text: String,
    /// The anchor of the first frame's layout.
    anchor: (f64, f64),
    /// Where each of the first frame's lines starts, from the anchor.
    lines: Vec<(f64, f64)>,
    /// First printed baseline of each frame, in its untranslated layout space.
    frame_starts: Vec<Option<(f64, f64)>>,
    /// The frames the story flows through, in order.
    frames: Vec<FrameKind>,
    /// `(characters, paragraph)` in order.
    paras: Vec<(usize, Para)>,
    /// `(characters, style)` in order.
    runs: Vec<(usize, Style)>,
    /// Character counts and manual kerning in thousandths of an em.
    kerns: Vec<(usize, Option<f64>)>,
    names_left_out: std::sync::atomic::AtomicBool,
    tabs_left_out: std::sync::atomic::AtomicBool,
}

#[derive(Clone, Debug)]
struct Style {
    font: Option<String>,
    size: f64,
    /// `None`: auto.
    leading: Option<f64>,
    tracking: f64,
    baseline_shift: f64,
    position: CharPosition,
    h_scale: f64,
    v_scale: f64,
    fill: Option<Color>,
    stroke: Option<Color>,
    stroke_width: f64,
    stroke_cap: LineCap,
    stroke_join: LineJoin,
    stroke_miter_limit: f64,
    /// Key 12, the case: 1 Small Caps, 2 All Caps.
    caps: u8,
}

#[cfg(test)]
thread_local! {
    pub(super) static TEXTS_READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The text document of an editing copy.
#[derive(Debug, PartialEq)]
pub(super) struct Texts {
    stories: Vec<Val>,
    fonts: Vec<String>,
    /// The character and paragraph styles a story starts from.
    defaults: Val,
    para_defaults: Val,
    /// The document's character styles (`[Normal Character Style]` first), each a name, the
    /// character style it is based on (key 5, an index into these) and its attributes (key 6).
    char_sheets: Vec<Val>,
    para_sheets: Vec<Val>,
    para_style_names: Vec<Option<String>>,
    frames: Vec<Val>,
}

impl Texts {
    /// The text document in the editing copy `data`, if it has one that can be read.
    pub(super) fn read(data: &[u8]) -> Option<Texts> {
        #[cfg(test)]
        TEXTS_READS.set(TEXTS_READS.get() + 1);
        fn find(h: &[u8], n: &[u8], from: usize) -> Option<usize> {
            h.get(from..)?.windows(n.len()).position(|w| w == n).map(|p| p + from)
        }
        let start = find(data, b"%AI11_BeginTextDocument", 0)?;
        let from = find(data, b"/ASCII85Decode", start)? + b"/ASCII85Decode".len();
        let end = find(data, b"~>", from)? + 2;
        // Each line after the first starts with a `%`.
        // ASCII85 makes at most four bytes of a character (`z`): more than this would be over `MAX_BYTES`.
        if end - from > MAX_BYTES / 4 {
            return None;
        }
        let packed: String = String::from_utf8_lossy(data.get(from..end)?)
            .split(['\r', '\n'])
            .enumerate()
            .map(|(i, l)| if i > 0 { l.strip_prefix('%').unwrap_or(l) } else { l })
            .collect::<String>()
            .trim_start_matches([' ', ','])
            .to_string();
        let bytes = crate::ps::ascii85_decode(&packed)?;
        if bytes.len() > MAX_BYTES {
            return None;
        }
        Self::from_document(names::numbered(read(&bytes)?))
    }

    fn from_document(mut doc: Val) -> Option<Texts> {
        let fonts = doc
            .get("0")?
            .get("1")?
            .get("0")?
            .list()
            .iter()
            .map(|f| {
                f.get("0")
                    .and_then(|f| f.get("0"))
                    .and_then(|f| f.get("0"))
                    .and_then(Val::str)
                    .filter(|name| name.len() <= MAX_FONT_NAME)
                    .unwrap_or_default()
                    .to_string()
            })
            .collect();
        let main = doc.get("1")?;
        main.get("1")?;
        main.get("2")?;
        doc.get("0")?.get("8")?.get("0")?;
        let sheets = |key: &str| -> Vec<Val> {
            let list = doc.get("0").and_then(|d| d.get(key)).and_then(|s| s.get("0")).map(Val::list).unwrap_or_default();
            list.iter().take(MAX_SHEETS).map(|s| s.get("0").cloned().unwrap_or(Val::Dict(BTreeMap::new()))).collect()
        };
        let char_sheets = sheets("5");
        let para_sheets = sheets("6");
        let para_style_names = paragraph_style_names(&para_sheets);
        let mut main = doc.take("1")?;
        let mut texts = Texts {
            stories: main.take("1")?.into_list(),
            fonts,
            defaults: main.take("2")?,
            para_defaults: main.take("3").unwrap_or(Val::Dict(BTreeMap::new())),
            char_sheets,
            para_sheets,
            para_style_names,
            frames: doc.take("0")?.take("8")?.take("0")?.into_list(),
        };
        texts.bound_named_paragraph_tabs(MAX_PARA_STYLE_TABS);
        Some(texts)
    }

    /// Flatten inherited attributes into the same units as the retained linked text.
    pub(super) fn paragraph_style_defs(&self, scale: f64, own_scales: &HashMap<String, f64>) -> Vec<TextStyleDef> {
        self.para_sheets
            .iter()
            .zip(&self.para_style_names)
            .filter_map(|(sheet, name)| {
                let name = name.as_ref()?;
                let style = para_style(&self.para(Some(sheet)), scale * own_scales.get(name).copied().unwrap_or(1.0));
                Some(TextStyleDef { name: name.clone(), attrs: style.style_attrs() })
            })
            .collect()
    }

    /// JSON catalog tabs have their own total bound. Unsafe definitions remain local formatting.
    fn bound_named_paragraph_tabs(&mut self, mut budget: usize) {
        for index in 0..self.para_sheets.len() {
            if self.para_style_names.get(index).is_none_or(Option::is_none) {
                continue;
            }
            let para = self.para(self.para_sheets.get(index));
            if para.tabs_truncated || para.tabs.len() > budget {
                if let Some(name) = self.para_style_names.get_mut(index) {
                    *name = None;
                }
            } else {
                budget -= para.tabs.len();
            }
        }
    }

    /// Frame `i` of the document, if it is of a kind this reads.
    fn frame(&self, i: usize) -> Option<FrameKind> {
        let f = self.frames.get(i)?.get("0")?;
        let carries = f.get("2")?;
        let segments = || -> Option<Vec<[f64; 8]>> {
            let n = f.get("1")?.get("0")?.nums()?;
            let (chunks, rest) = n.as_chunks::<8>();
            (rest.is_empty() && !chunks.is_empty() && chunks.len() <= MAX_SEGMENTS).then(|| chunks.to_vec())
        };
        let scaled_segments = || -> Option<PlacedSegments> {
            let [a, b, c, d, x, y] = match carries.get("2") {
                Some(m) => m.nums()?.try_into().ok()?,
                None => Affine::IDENTITY.as_coeffs(),
            };
            // Preserve the older reader's fallback for rotation, shear, nonuniform scale and mirrors.
            if !(a > 1e-6 && a.is_finite()) || (a - d).abs() > 1e-9 || b.abs() > 1e-9 || c.abs() > 1e-9 {
                return None;
            }
            let mut segments = segments()?;
            for segment in &mut segments {
                for [px, py] in segment.as_chunks_mut::<2>().0 {
                    *px = a * *px + x;
                    *py = a * *py + y;
                }
            }
            if segments.iter().flatten().any(|v| !v.is_finite() || v.abs() > 1e7) {
                return None;
            }
            Some((segments, (x, y), a))
        };
        match carries.get("0").and_then(Val::num).unwrap_or(0.0) as i64 {
            0 => Some(FrameKind::Point(match carries.get("2") {
                Some(m) => m.nums()?.try_into().ok()?,
                None => Affine::IDENTITY.as_coeffs(),
            })),
            1 => {
                let (segments, offset, scale) = scaled_segments()?;
                Some(FrameKind::Area { segments, offset, scale })
            }
            2 => {
                let range = carries.get("6").and_then(Val::nums).unwrap_or_default();
                let (segments, _, scale) = scaled_segments()?;
                let n = segments.len() as f64;
                let finite = |v: Option<&f64>| v.copied().filter(|v| v.is_finite());
                let (start, end) = if closed(&segments) {
                    // Round a closed path the end is written unwrapped (the start plus the run, so
                    // past the last segment), or wrapped the other way: both brackets are places on
                    // the loop.
                    let start = finite(range.first()).unwrap_or(0.0).rem_euclid(n);
                    (start, finite(range.get(1)).map_or(start, |e| e.rem_euclid(n)))
                } else {
                    let start = finite(range.first()).unwrap_or(0.0).clamp(0.0, n);
                    (start, finite(range.get(1)).unwrap_or(n).clamp(start, n))
                };
                Some(FrameKind::OnPath { segments, start, end, scale })
            }
            _ => None,
        }
    }

    /// Story `i`, if its frames are of kinds this reads.
    pub(super) fn story(&self, i: usize) -> Option<Story> {
        let s = self.stories.get(i)?;
        let text = s.get("0")?.get("0")?.str().filter(|t| t.len() <= MAX_STORY)?.to_string();
        let view = s.get("1")?;
        let frame_ids: Vec<usize> =
            view.get("0")?.list().iter().take(MAX_FRAMES).map(|f| f.get("0").and_then(Val::num).map(|n| n as usize)).collect::<Option<_>>()?;
        let frames: Vec<FrameKind> = frame_ids.iter().map(|i| self.frame(*i)).collect::<Option<_>>()?;
        if frames.is_empty() {
            return None;
        }
        // The first frame's layout, when the file keeps one: where its lines start.
        let (mut anchor, mut lines) = ((0.0, 0.0), vec![]);
        if let Some(f) = view.get("2").and_then(|l| find_node(l, "F")) {
            if let Some(a) = f.get("0").and_then(|a| a.get("0")).and_then(Val::nums)
                && let [x, y, ..] = a.as_slice()
            {
                anchor = (*x, *y);
            }
            let mut found = vec![];
            find_nodes(f, "L", &mut found);
            for l in found {
                let off = l.get("0").and_then(|o| o.get("0")).and_then(Val::nums).unwrap_or_else(|| vec![0.0, 0.0]);
                let Some(seg) = l.get("6").map(Val::list).and_then(|c| c.iter().find(|c| c.is_node("S"))) else { continue };
                let so = seg.get("0").and_then(|o| o.get("0")).and_then(Val::nums).unwrap_or_else(|| vec![0.0, 0.0]);
                if let (Some(ox), Some(oy), Some(sx)) = (off.first(), off.get(1), so.first()) {
                    lines.push((ox + sx, *oy));
                }
            }
        }
        let mut layout_frames = vec![];
        if let Some(layout) = view.get("2") {
            find_nodes(layout, "F", &mut layout_frames);
        }
        // Bound the identity lookup even in a hostile layout containing many frame nodes.
        if frame_ids.len().saturating_mul(layout_frames.len()) > 1_000_000 {
            return None;
        }
        let frame_starts = frame_ids
            .iter()
            .map(|id| {
                let mut matching = layout_frames.iter().filter(|f| f.get("10").and_then(Val::num) == Some(*id as f64));
                let f = match matching.next() {
                    Some(f) if matching.next().is_none() => *f,
                    None if frame_ids.len() == 1 && layout_frames.len() == 1 && layout_frames.first()?.get("10").is_none() => {
                        *layout_frames.first()?
                    }
                    _ => return None,
                };
                let anchor = f.get("0")?.get("0")?.nums()?;
                let l = find_node(f, "L")?;
                let off = l.get("0").and_then(|o| o.get("0")).and_then(Val::nums).unwrap_or_else(|| vec![0.0, 0.0]);
                let segment = l.get("6")?.list().iter().find(|c| c.is_node("S"))?;
                let so = segment.get("0").and_then(|o| o.get("0")).and_then(Val::nums).unwrap_or_else(|| vec![0.0, 0.0]);
                Some((anchor.first()? + off.first()? + so.first()?, anchor.get(1)? + off.get(1)?))
            })
            .collect();
        let mut budget = MAX_STORY_TABS;
        let mut left_out = false;
        let mut names_left_out = false;
        let mut name_budget = MAX_STORY;
        let mut bounded_para = |run| {
            let mut para = self.para(run);
            names_left_out |= bound_style_name(&mut para.style_name, &mut name_budget);
            left_out |= para.tabs_truncated;
            if para.tabs.len() > budget {
                para.tabs.clear();
                left_out = true;
            } else {
                budget -= para.tabs.len();
            }
            para
        };
        let mut paras = vec![];
        for run in s.get("0")?.get("5").map(|p| p.get("0").map(Val::list).unwrap_or_default()).unwrap_or_default() {
            let n = run.get("1").and_then(Val::num)? as usize;
            paras.push((n, bounded_para(run.get("0").and_then(|r| r.get("0")))));
        }
        if paras.is_empty() {
            paras.push((text.chars().count(), bounded_para(None)));
        }
        let mut runs = vec![];
        for run in s.get("0")?.get("6").map(|p| p.get("0").map(Val::list).unwrap_or_default()).unwrap_or_default() {
            let n = run.get("1").and_then(Val::num)? as usize;
            runs.push((n, self.style(run.get("0").and_then(|r| r.get("0")))));
        }
        if runs.is_empty() {
            runs.push((text.chars().count(), self.style(None)));
        }
        let kerns = manual_kerning(s.get("0")?.get("8"));
        Some(Story {
            text,
            anchor,
            lines,
            frame_starts,
            frames,
            paras,
            runs,
            kerns,
            names_left_out: names_left_out.into(),
            tabs_left_out: left_out.into(),
        })
    }

    /// Run overrides, based-on paragraph sheets, Normal Paragraph Style, then document defaults.
    fn para(&self, run: Option<&Val>) -> Para {
        let sheet_index = |n: f64| (n.is_finite() && n >= 0.0 && n.fract() == 0.0).then_some(n as usize);
        let direct_sheet = run.and_then(Val::num).and_then(sheet_index);
        let mut chain = vec![];
        let mut at = direct_sheet.and_then(|i| self.para_sheets.get(i)).or(run);
        for _ in 0..=MAX_SHEETS_BASED_ON {
            let Some(style) = at else { break };
            chain.extend(style.get("5"));
            at = style.get("6").and_then(Val::num).and_then(sheet_index).and_then(|i| self.para_sheets.get(i));
        }
        chain.extend(self.para_sheets.first().and_then(|s| s.get("5")));
        let pick = |k: &str| chain.iter().find_map(|s| s.get(k)).or_else(|| self.para_defaults.get(k));
        let num = |k: &str| pick(k).and_then(Val::num).filter(|v| v.abs() < 1e5).unwrap_or(0.0);
        Para {
            style_name: direct_sheet
                .or_else(|| run.and_then(|r| r.get("6")).and_then(Val::num).and_then(sheet_index))
                .and_then(|i| self.para_style_names.get(i))
                .and_then(Clone::clone)
                .filter(|name| name != NORMAL_PARA_STYLE),
            justify: pick("0").and_then(Val::num).map_or(0, |v| v.clamp(0.0, 6.0) as u8),
            first_indent: num("1"),
            left_indent: num("2"),
            right_indent: num("3"),
            space_before: num("4"),
            space_after: num("5"),
            hyphenate: !matches!(pick("9"), Some(Val::Bool(false))),
            tabs_truncated: pick("30").and_then(|t| t.get("0")).map(Val::list).is_some_and(|list| list.len() > MAX_TABS),
            tabs: {
                let list = pick("30").and_then(|t| t.get("0")).map(Val::list).unwrap_or_default();
                let mut tabs: Vec<TabStop> = list
                    .iter()
                    .take(MAX_TABS)
                    .filter_map(|t| {
                        let position = t.get("0").and_then(Val::num).filter(|p| (0.0..=100_000.0).contains(p))?;
                        let align = match t.get("1").map(Val::num) {
                            None | Some(Some(0.0)) => TabAlign::Left,
                            Some(Some(1.0)) => TabAlign::Center,
                            Some(Some(2.0)) => TabAlign::Right,
                            Some(Some(3.0)) => TabAlign::Decimal,
                            _ => return None,
                        };
                        Some(TabStop { position, align, leader: String::new(), align_on: '.' })
                    })
                    .collect();
                tabs.sort_by(|a, b| a.position.total_cmp(&b.position));
                tabs.dedup_by(|a, b| (a.position - b.position).abs() < 1e-6);
                tabs
            },
        }
    }

    /// A run's character style (`run`: its attributes, key 6, and the character style it is based
    /// on, key 5): its own keys, else those of its character style and the ones that is based on,
    /// else the document's.
    fn style(&self, run: Option<&Val>) -> Style {
        // The run's attributes, then its character style's, then the styles each is based on.
        let mut chain = vec![];
        let mut at = run;
        for _ in 0..=MAX_SHEETS_BASED_ON {
            let Some(style) = at else { break };
            chain.extend(style.get("6"));
            at = style.get("5").and_then(Val::num).filter(|i| i.is_finite() && *i >= 0.0).and_then(|i| self.char_sheets.get(i as usize));
        }
        chain.extend(self.char_sheets.first().and_then(|s| s.get("6")));
        let pick = |k: &str| chain.iter().find_map(|s| s.get(k)).or_else(|| self.defaults.get(k));
        let num = |k: &str| pick(k).and_then(Val::num);
        let on = |k: &str| !matches!(pick(k), Some(Val::Bool(false)));
        let font = num("0").and_then(|i| self.fonts.get(i as usize)).filter(|f| !f.is_empty()).cloned();
        let size = num("1").filter(|v| *v > 0.0 && *v < 1e5).unwrap_or(12.0);
        Style {
            font,
            size,
            leading: if on("4") { None } else { num("5").filter(|v| *v > 0.0 && *v < 1e5) },
            tracking: num("8").filter(|v| v.abs() < 1e5).unwrap_or(0.0),
            baseline_shift: num("9").filter(|v| v.abs() < 1e5).unwrap_or(0.0),
            position: match num("13") {
                Some(1.0) => CharPosition::Superscript(ScriptMetrics::DEFAULT),
                Some(2.0) => CharPosition::Subscript(ScriptMetrics::DEFAULT),
                _ => CharPosition::Normal,
            },
            h_scale: num("6").filter(|v| *v > 0.0 && *v < 100.0).unwrap_or(1.0),
            v_scale: num("7").filter(|v| *v > 0.0 && *v < 100.0).unwrap_or(1.0),
            fill: if on("56") { Some(pick("53").and_then(paint).unwrap_or(Color::BLACK)) } else { None },
            stroke: if matches!(pick("57"), Some(Val::Bool(true))) { pick("54").and_then(paint) } else { None },
            stroke_width: num("63").filter(|v| *v >= 0.0 && *v < 1e4).unwrap_or(1.0),
            stroke_cap: match num("61") {
                Some(1.0) => LineCap::Round,
                Some(2.0) => LineCap::Square,
                _ => LineCap::Butt,
            },
            stroke_join: match num("62") {
                Some(1.0) => LineJoin::Round,
                Some(2.0) => LineJoin::Bevel,
                _ => LineJoin::Miter,
            },
            stroke_miter_limit: num("64").filter(|v| *v >= 1.0).unwrap_or(10.0).min(500.0),
            caps: num("12").filter(|v| *v == 1.0 || *v == 2.0).map_or(0, |v| v as u8),
        }
    }
}

/// Drop an association past the name-storage budget, retaining its effective formatting.
fn bound_style_name(name: &mut Option<String>, budget: &mut usize) -> bool {
    let bytes = name.as_ref().map_or(0, String::len);
    if bytes > *budget {
        *name = None;
        true
    } else {
        *budget -= bytes;
        false
    }
}

/// Number of document points per art-space unit; the current reader normally supplies a y flip.
pub(super) fn art_scale(to_doc: Affine) -> f64 {
    let [a, b, ..] = to_doc.as_coeffs();
    a.hypot(b).max(1e-9)
}

/// A style's own scale is the one used by most retained text objects linking it, once per
/// object/name. Ties prefer the scale nearest 1, then the smaller scale, independent of order.
/// Empty linked frames and discarded/replaced nodes do not vote. The caller bounds objects;
/// this additional bound limits paragraph links and sorting storage.
pub(super) fn linked_own_scales<'a>(objects: impl IntoIterator<Item = (f64, &'a TextObject)>) -> Option<HashMap<String, f64>> {
    linked_scales_with_budget(objects, 4_000_000)
}

fn linked_scales_with_budget<'a>(objects: impl IntoIterator<Item = (f64, &'a TextObject)>, mut budget: usize) -> Option<HashMap<String, f64>> {
    let mut votes: HashMap<&str, Vec<f64>> = HashMap::new();
    for (scale, text) in objects {
        if !scale.is_finite() || scale <= 0.0 || text.runs.iter().all(|r| r.text.is_empty()) {
            continue;
        }
        let mut names: Vec<&str> = text.para_styles().filter_map(|p| p.style_name.as_deref()).collect();
        names.sort_unstable();
        names.dedup();
        budget = budget.checked_sub(names.len())?;
        for name in names {
            votes.entry(name).or_default().push(scale);
        }
    }
    Some(
        votes
            .into_iter()
            .filter_map(|(name, mut scales)| {
                scales.sort_unstable_by(f64::total_cmp);
                let mut groups: Vec<(f64, usize)> = Vec::new();
                for scale in scales {
                    match groups.last_mut() {
                        Some((previous, count)) if (scale - *previous).abs() <= 1e-9 * scale.max(*previous) => *count += 1,
                        _ => groups.push((scale, 1)),
                    }
                }
                let (scale, _) = groups
                    .into_iter()
                    .max_by(|(a, m), (b, n)| m.cmp(n).then_with(|| b.ln().abs().total_cmp(&a.ln().abs())).then_with(|| b.total_cmp(a)))?;
                Some((name.to_string(), scale))
            })
            .collect(),
    )
}

/// The colour of a paint of the text document: kind 0 grey (`[alpha, level]`, 1 is white), 1 RGB
/// (`[alpha, r, g, b]`), 2 CMYK (`[alpha, c, m, y, k]`).
fn paint(p: &Val) -> Option<Color> {
    let p = p.get("0")?;
    let v = p.get("1")?.nums()?;
    let unit = |i: usize| v.get(i).map(|c| c.clamp(0.0, 1.0) as f32);
    match p.get("0")?.num()? as i64 {
        0 => Some(Color::gray(1.0 - unit(1)?)),
        1 => Some(Color::rgb(unit(1)?, unit(2)?, unit(3)?)),
        2 => Some(Color::cmyk(unit(1)?, unit(2)?, unit(3)?, unit(4)?)),
        _ => None,
    }
}

fn find_node<'a>(v: &'a Val, name: &str) -> Option<&'a Val> {
    let mut out = vec![];
    find_nodes(v, name, &mut out);
    out.into_iter().next()
}

/// The typed nodes called `name` in `v`, in order, outermost first.
fn find_nodes<'a>(v: &'a Val, name: &str, out: &mut Vec<&'a Val>) {
    match v {
        Val::Dict(d) => {
            if v.is_node(name) {
                out.push(v);
            }
            for x in d.values() {
                find_nodes(x, name, out);
            }
        }
        Val::List(l) => {
            for x in l {
                find_nodes(x, name, out);
            }
        }
        _ => {}
    }
}

/// A point of the canvas (y down) in the units of the art (y up), given the centre `template` of
/// the file's template box.
fn to_art((x, y): (f64, f64), template: (f64, f64)) -> (f64, f64) {
    (x - CANVAS_CENTRE + template.0, CANVAS_CENTRE + template.1 - y)
}

/// Segments of the canvas as a path of the document.
fn path_of(segments: &[[f64; 8]], template: (f64, f64), to_doc: Affine) -> PathData {
    let at = |x: f64, y: f64| {
        let (x, y) = to_art((x, y), template);
        to_doc * Point::new(x, y)
    };
    let mut bp = BezPath::new();
    for (i, [x0, y0, x1, y1, x2, y2, x3, y3]) in segments.iter().enumerate() {
        if i == 0 {
            bp.move_to(at(*x0, *y0));
        }
        bp.curve_to(at(*x1, *y1), at(*x2, *y2), at(*x3, *y3));
    }
    let closed = closed(segments);
    if closed {
        bp.close_path();
    }
    PathData::from_bezpath(&bp)
}

/// Do `segments` end where they start (a closed path)?
fn closed(segments: &[[f64; 8]]) -> bool {
    matches!((segments.first(), segments.last()), (Some(f), Some(l)) if (f[0] - l[6]).abs() < 1e-3 && (f[1] - l[7]).abs() < 1e-3)
}

/// Where on `segments` the place `t` (segment index and the place in it) is, as a fraction of their
/// length.
fn length_fraction(segments: &[[f64; 8]], t: f64) -> f64 {
    let cubic = |s: &[f64; 8]| CubicBez::new((s[0], s[1]), (s[2], s[3]), (s[4], s[5]), (s[6], s[7]));
    let lengths: Vec<f64> = segments.iter().map(|s| cubic(s).arclen(0.01)).collect();
    let total: f64 = lengths.iter().sum();
    if !total.is_finite() || total <= 1e-9 {
        return 0.0;
    }
    let whole = t.floor().max(0.0) as usize;
    let before: f64 = lengths.iter().take(whole).sum();
    let within = match segments.get(whole) {
        Some(s) => cubic(s).subsegment(0.0..t.fract().clamp(0.0, 1.0)).arclen(0.01),
        None => 0.0,
    };
    ((before + within) / total).clamp(0.0, 1.0)
}

impl Story {
    /// The scale represented by a frame's own matrix, shared by node and catalog construction.
    pub(super) fn own_scale(&self, frame: usize) -> Option<f64> {
        match self.frames.get(frame)? {
            FrameKind::Point(m) => {
                let [a, b, c, d, ..] = *m;
                let det = a * d - b * c;
                let scale = det.abs().sqrt();
                (frame == 0 && det > 0.0 && scale.is_finite() && scale > 1e-6).then_some(scale)
            }
            FrameKind::Area { scale, .. } | FrameKind::OnPath { scale, .. } => Some(*scale),
        }
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    pub(super) fn names_left_out(&self) -> bool {
        self.names_left_out.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub(crate) fn tabs_left_out(&self) -> bool {
        self.tabs_left_out.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// How many bytes of text the story has.
    pub(super) fn len(&self) -> usize {
        self.text.len()
    }

    /// The point frame's matrix (the first frame's, when it is one), else the identity.
    fn matrix(&self) -> [f64; 6] {
        match self.frames.first() {
            Some(FrameKind::Point(m)) => *m,
            _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        }
    }

    /// The anchor of the story on the file's canvas: `(x, y)` in the units of the art, y up, given
    /// the centre `(tx, ty)` of the file's template box.
    pub(super) fn place(&self, template: (f64, f64)) -> (f64, f64) {
        let [a, b, c, d, e, f] = self.matrix();
        to_art((a * self.anchor.0 + c * self.anchor.1 + e, b * self.anchor.0 + d * self.anchor.1 + f), template)
    }

    /// Each line's characters and where it starts (in the units of the art, y up): where the page
    /// draws the line when the type is shown.
    pub(super) fn line_starts(&self, template: (f64, f64)) -> Vec<(String, (f64, f64))> {
        let [a, b, c, d, e, f] = self.matrix();
        let text: Vec<&str> = self.text.split(['\r', '\x03']).collect();
        self.lines
            .iter()
            .enumerate()
            .map(|(i, (lx, ly))| {
                let (x, y) = (self.anchor.0 + lx, self.anchor.1 + ly);
                (text.get(i).copied().unwrap_or_default().to_string(), to_art((a * x + c * y + e, b * x + d * y + f), template))
            })
            .collect()
    }

    /// Roughly where the story's type lies on the document: its frame's box, or round its lines
    /// for point type (what the page draws of it lies there).
    pub(super) fn region(&self, frame: usize, template: (f64, f64), to_doc: Affine) -> Option<Rect> {
        let size = self.runs.iter().map(|(_, s)| s.size).fold(0.0, f64::max) * self.own_scale(frame)? * art_scale(to_doc);
        let bounds = |segments: &[[f64; 8]]| path_of(segments, template, to_doc).bounds();
        let r = match self.frames.get(frame)? {
            FrameKind::Area { segments, .. } => bounds(segments)?,
            FrameKind::OnPath { segments, .. } => bounds(segments)?.inflate(size * 1.5, size * 1.5),
            FrameKind::Point(_) => {
                let longest = self.text.split(['\r', '\x03']).map(|l| l.chars().count()).max().unwrap_or(0) as f64;
                let reach = longest * size + size;
                let points: Vec<Point> = self.line_starts(template).into_iter().map(|(_, (x, y))| to_doc * Point::new(x, y)).collect();
                let first = points.first().copied().unwrap_or_else(|| {
                    let (x, y) = self.place(template);
                    to_doc * Point::new(x, y)
                });
                points.iter().fold(Rect::from_points(first, first), |r, p| r.union_pt(*p)).inflate(reach, size * 1.5)
            }
        };
        r.is_finite().then_some(r)
    }

    /// The story as the text object of its frame `frame` (`to_doc` takes the art's units onto the
    /// document), or `None` for type that is mirrored, has no size, or a frame past the first of
    /// threaded type (the first frame holds the whole story).
    pub(super) fn node(&self, id: NodeId, frame: usize, template: (f64, f64), to_doc: Affine) -> Option<Node> {
        let kind = self.frames.get(frame)?;
        let threaded = frame > 0;
        let own_scale = self.own_scale(frame)?;
        let (scale, xf, kind) = match kind {
            FrameKind::Point(m) => {
                let [a, b, c, d, ..] = *m;
                let scale = own_scale;
                let (x, y) = self.place(template);
                let at = to_doc * Point::new(x, y);
                (scale, Affine::new([a / scale, b / scale, c / scale, d / scale, at.x, at.y]), TextKind::Point)
            }
            FrameKind::Area { segments, .. } => (own_scale, Affine::IDENTITY, TextKind::Area { frame: path_of(segments, template, to_doc) }),
            FrameKind::OnPath { segments, start, end, .. } => {
                let n = segments.len() as f64;
                // A closed path keeps its end bracket wherever it is (the same place as the start: a
                // full turn, see `TextKind::path_span`); an open one's end at its end is none.
                let end = (closed(segments) || *end < n - 0.02).then(|| length_fraction(segments, *end));
                (
                    own_scale,
                    Affine::IDENTITY,
                    TextKind::OnPath { path: path_of(segments, template, to_doc), start: length_fraction(segments, *start), end },
                )
            }
        };
        let scale = scale * art_scale(to_doc);
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        let text: String = if threaded {
            String::new()
        } else {
            self.text.trim_end_matches('\r').chars().map(|c| if matches!(c, '\r' | '\x03') { '\n' } else { c }).collect()
        };
        if text.trim().is_empty() && !threaded {
            return None;
        }
        // Area layout already applies paragraph spacing. Its printed baseline gaps include
        // that spacing and wrapping, so treating a gap as character leading counts it twice.
        let leading = if matches!(self.frames.get(frame), Some(FrameKind::Point(_))) {
            self.lines.windows(2).map(|w| (w[1].1 - w[0].1) * scale).find(|l| l.is_finite() && *l > 0.0)
        } else {
            None
        };
        let chars: Vec<char> = text.chars().collect();
        let mut runs = vec![];
        let mut kerns = Kerns::new(&self.kerns);
        let mut from = 0usize;
        for (n, st) in &self.runs {
            let to = from.saturating_add(*n).min(chars.len());
            kerns.split(&chars, from, to, &char_style(st, scale, leading), &mut runs);
            from = to;
        }
        if from < chars.len() {
            let last = self.runs.last().map(|r| &r.1)?;
            kerns.split(&chars, from, chars.len(), &char_style(last, scale, leading), &mut runs);
        }
        let first = self.runs.first().map(|r| char_style(&r.1, scale, leading))?;
        let mut t = TextObject::point(Point::ZERO, "", first);
        if !runs.is_empty() {
            t.runs = runs;
        }
        let paras: Vec<ParaStyle> = self.paragraph_styles(&text, scale);
        t.para = paras.first().cloned().unwrap_or_default();
        if paras.len() > 1 && paras.iter().any(|p| *p != t.para) {
            t.paras = paras;
        }
        t.kind = kind;
        if let (TextKind::Area { frame: path }, FrameKind::Area { offset, scale: own_scale, .. }) = (&t.kind, self.frames.get(frame)?)
            && let Some(Some((x, y))) = self.frame_starts.get(frame)
            && let Some(bounds) = path.bounds()
        {
            let (x, y) = to_art((x * own_scale + offset.0, y * own_scale + offset.1), template);
            let baseline = (to_doc * Point::new(x, y)).y - bounds.y0;
            if baseline.is_finite() && (0.0..=bounds.height()).contains(&baseline) {
                t.area.first_baseline = FirstBaseline::Fixed;
                t.area.first_baseline_min = baseline;
            }
        }
        t.xf = xf;
        Some(Node::new(id, NodeKind::Text(Box::new(t))))
    }

    /// The style of each paragraph of `text` (paragraphs split at `\n`).
    fn paragraph_styles(&self, text: &str, scale: f64) -> Vec<ParaStyle> {
        // A common paragraph style is already represented once by TextObject::para. Avoid
        // copying the same large tab vector for each source paragraph before collapsing it.
        if let Some((_, first)) = self.paras.first()
            && self.paras.iter().all(|(_, p)| p == first)
            && self.paras.iter().fold(0usize, |n, (count, _)| n.saturating_add(*count)) >= text.chars().count()
        {
            return vec![para_style(first, scale)];
        }
        let mut budget = MAX_STORY_TABS;
        let mut name_budget = MAX_STORY;
        let count = text.split('\n').count();
        let mut out = Vec::with_capacity(count);
        let mut runs = self.paras.iter();
        let mut current = runs.next();
        let mut left = current.map_or(usize::MAX, |r| r.0);
        for p in text.split('\n') {
            let default = Para::default();
            let para = current.map(|r| &r.1).unwrap_or(&default);
            let keep_tabs = para.tabs.len() <= budget;
            if keep_tabs {
                budget -= para.tabs.len();
            } else {
                self.tabs_left_out.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            let mut style = para_style_with_tabs(para, scale, keep_tabs);
            if bound_style_name(&mut style.style_name, &mut name_budget) {
                self.names_left_out.store(true, std::sync::atomic::Ordering::Relaxed);
            }
            out.push(style);
            // Each paragraph and its ending `\r` count.
            let mut used = p.chars().count() + 1;
            while used > 0 {
                if left > used {
                    left -= used;
                    used = 0;
                } else {
                    used -= left;
                    current = runs.next();
                    left = current.map_or(usize::MAX, |r| r.0);
                    if current.is_none() {
                        break;
                    }
                }
            }
        }
        out
    }
}

/// The manual kerning of a story (`list`: key 8 of its text): each run's characters and value
/// (thousandths of an em), `None` for a run without one (the automatic kerning) or with a value
/// that can't be read. Neighbouring runs of one value are one run. Empty without the key, and past
/// [`MAX_KERN_RUNS`] runs the characters keep the automatic kerning.
fn manual_kerning(list: Option<&Val>) -> Vec<(usize, Option<f64>)> {
    let mut kerns: Vec<(usize, Option<f64>)> = vec![];
    for run in list.and_then(|k| k.get("0")).map(Val::list).unwrap_or_default().iter().take(MAX_KERN_RUNS) {
        let Some(n) = run.get("1").and_then(Val::num).filter(|n| *n >= 0.0 && n.fract() == 0.0) else { break };
        let value = run.get("0").and_then(|v| v.get("0")).and_then(Val::num).filter(|v| v.abs() < 1e5);
        match kerns.last_mut() {
            Some((count, last)) if *last == value => *count = count.saturating_add(n as usize),
            _ => kerns.push((n as usize, value)),
        }
    }
    if kerns.iter().all(|(_, v)| v.is_none()) {
        kerns.clear();
    }
    kerns
}

/// A walk along a story's manual kerning runs ([`Story::kerns`]), as its style runs are made into
/// text runs.
struct Kerns<'a> {
    runs: &'a [(usize, Option<f64>)],
    /// The run at the walk and the character it starts at.
    at: usize,
    start: usize,
}

impl<'a> Kerns<'a> {
    fn new(runs: &'a [(usize, Option<f64>)]) -> Self {
        Self { runs, at: 0, start: 0 }
    }

    /// Push the characters `from..to` of `chars` (`from` no earlier than any before) onto `out`,
    /// in style `style`, as a text run for each manual kerning they have.
    fn split(&mut self, chars: &[char], from: usize, to: usize, style: &CharStyle, out: &mut Vec<TextRun>) {
        let mut at = from;
        while at < to {
            while let Some((n, _)) = self.runs.get(self.at)
                && self.start.saturating_add(*n) <= at
            {
                self.start = self.start.saturating_add(*n);
                self.at += 1;
            }
            let (end, kerning) = match self.runs.get(self.at) {
                Some((n, kerning)) => (self.start.saturating_add(*n).min(to), *kerning),
                None => (to, None),
            };
            let piece: String = chars.get(at..end).unwrap_or_default().iter().collect();
            if !piece.is_empty() {
                out.push(TextRun::new(piece, CharStyle { kerning, ..style.clone() }));
            }
            at = end;
        }
    }
}

fn para_style(p: &Para, scale: f64) -> ParaStyle {
    para_style_with_tabs(p, scale, true)
}

fn para_style_with_tabs(p: &Para, scale: f64, keep_tabs: bool) -> ParaStyle {
    ParaStyle {
        justify: match p.justify {
            1 => Justify::Right,
            2 => Justify::Center,
            3 => Justify::JustifyLeft,
            4 => Justify::JustifyRight,
            5 => Justify::JustifyCenter,
            6 => Justify::JustifyAll,
            _ => Justify::Left,
        },
        left_indent: p.left_indent * scale,
        right_indent: p.right_indent * scale,
        first_line_indent: p.first_indent * scale,
        space_before: p.space_before * scale,
        space_after: p.space_after * scale,
        hyphenate: p.hyphenate,
        style_name: keep_tabs.then(|| p.style_name.clone()).flatten(),
        tabs: if keep_tabs { p.tabs.iter().map(|t| TabStop { position: t.position * scale, ..t.clone() }).collect() } else { vec![] },
        ..ParaStyle::default()
    }
}

fn char_style(s: &Style, scale: f64, leading: Option<f64>) -> CharStyle {
    let (family, style) = s.font.as_deref().map_or_else(|| (CharStyle::default().font_family, "Regular".to_string()), crate::family_style);
    let family = vectnor_text::FontDb::global().find_family(&family).unwrap_or(family);
    CharStyle {
        font_family: family,
        font_style: style,
        size: s.size * scale,
        leading: s.leading.map(|l| l * scale).or(leading),
        tracking: s.tracking,
        baseline_shift: s.baseline_shift * scale,
        position: s.position,
        h_scale: s.h_scale * 100.0,
        v_scale: s.v_scale * 100.0,
        fill: s.fill.map_or(Paint::None, Paint::solid),
        stroke: s.stroke.map_or(Paint::None, Paint::solid),
        stroke_width: if s.stroke.is_some() { s.stroke_width * scale } else { 0.0 },
        stroke_cap: if s.stroke.is_some() { s.stroke_cap } else { LineCap::Butt },
        stroke_join: if s.stroke.is_some() { s.stroke_join } else { LineJoin::Miter },
        stroke_miter_limit: if s.stroke.is_some() { s.stroke_miter_limit } else { 10.0 },
        all_caps: s.caps == 2,
        // At the default Small Caps size of Document Setup: the file's own isn't read.
        small_caps: (s.caps == 1).then(|| vectnor_doc::DocSetup::default().small_caps_size),
        ..CharStyle::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_nested_dictionaries_lists_and_utf16_strings() {
        let v = read(b" /1 << /0 [ 1 2.5 -3 ] /2 (\xfe\xff\x00h\x00i) /3 true /99 /Name >> /0 (a\\)b\\n)").unwrap();
        let one = v.get("1").unwrap();
        assert_eq!(one.get("0").unwrap().nums(), Some(vec![1.0, 2.5, -3.0]));
        assert_eq!(one.get("2").unwrap().str(), Some("hi"));
        assert_eq!(one.get("3"), Some(&Val::Bool(true)));
        assert!(one.is_node("Name"));
        assert_eq!(v.get("0").unwrap().str(), Some("a)b\n"));
    }

    #[test]
    fn damaged_documents_are_not_read() {
        for bad in [&b"/0 << /1"[..], b"/0 [ 1 2", b"/0 (abc", b"/0 nope", b"0 1"] {
            assert!(read(bad).is_none(), "{}", String::from_utf8_lossy(bad));
        }
        let deep = format!("/0 {}", "[".repeat(200));
        assert!(read(deep.as_bytes()).is_none());
    }
    /// A text document's frame on a path of `segments` (each `x0 y0 x1 y1 x2 y2 x3 y3`) with the
    /// range `range`, written by hand.
    fn on_path_frame(segments: &[[f64; 8]], range: [f64; 2]) -> Option<FrameKind> {
        let nums = |v: &[f64]| v.iter().map(|n| format!("{n}")).collect::<Vec<_>>().join(" ");
        let all: Vec<f64> = segments.iter().flatten().copied().collect();
        let doc = format!("/0 << /1 << /0 [ {} ] >> /2 << /0 2 /6 [ {} ] >> >>", nums(&all), nums(&range));
        let texts = Texts {
            stories: vec![],
            fonts: vec![],
            defaults: Val::Dict(BTreeMap::new()),
            para_defaults: Val::Dict(BTreeMap::new()),
            char_sheets: vec![],
            para_sheets: vec![],
            para_style_names: vec![],
            frames: vec![read(doc.as_bytes()).unwrap()],
        };
        texts.frame(0)
    }

    /// A circle of radius 100 round the origin in four cubics, from its right, closed.
    fn circle() -> Vec<[f64; 8]> {
        let k = 55.228475;
        vec![
            [100.0, 0.0, 100.0, k, k, 100.0, 0.0, 100.0],
            [0.0, 100.0, -k, 100.0, -100.0, k, -100.0, 0.0],
            [-100.0, 0.0, -100.0, -k, -k, -100.0, 0.0, -100.0],
            [0.0, -100.0, k, -100.0, 100.0, -k, 100.0, 0.0],
        ]
    }

    /// The text object of type `text` on `frame`, and how much of its path its brackets span.
    fn on_path(text: &str, frame: FrameKind) -> (TextObject, f64) {
        let reader = frame_reader(b"/0 << >>");
        let st = Story {
            text: text.into(),
            anchor: (0.0, 0.0),
            lines: vec![],
            frame_starts: vec![None],
            frames: vec![frame],
            paras: vec![],
            runs: vec![(text.chars().count(), reader.style(None))],
            kerns: vec![],
            names_left_out: false.into(),
            tabs_left_out: false.into(),
        };
        let node = st.node(NodeId(1), 0, (0.0, 0.0), Affine::IDENTITY).unwrap();
        let NodeKind::Text(t) = node.kind else { panic!("not type") };
        let (a, b) = t.kind.path_span().unwrap();
        (*t, b - a)
    }

    /// Round a closed path the file writes the end bracket unwrapped, past the last segment (the
    /// start plus the run): the type keeps that run, nearly the whole circle here, not the bit
    /// from the start to the path's end.
    #[test]
    fn type_on_a_closed_path_keeps_its_unwrapped_end() {
        let Some(FrameKind::OnPath { start, end, .. }) = on_path_frame(&circle(), [3.86426, 7.85426]) else { panic!("on a path") };
        assert!((start - 3.86426).abs() < 1e-9 && (end - 3.85426).abs() < 1e-9, "{start} {end}");
        let (t, span) = on_path("type", on_path_frame(&circle(), [3.86426, 7.85426]).unwrap());
        assert!((span - 0.9975).abs() < 1e-3, "{span}");
        assert_eq!(t.plain_text(), "type");
        // Wrapped the other way, or below zero, the brackets are the same places.
        for range in [[3.86426, 3.85426], [-0.13574, 3.85426]] {
            let (_, other) = on_path("type", on_path_frame(&circle(), range).unwrap());
            assert!((other - span).abs() < 1e-6, "{range:?}: {other}");
        }
        // Values that aren't numbers fall back to the start of the path, a full turn.
        let Some(FrameKind::OnPath { start, end, .. }) = on_path_frame(&circle(), [f64::NAN, f64::INFINITY]) else { panic!("on a path") };
        assert!(start.is_finite() && end.is_finite());
    }

    /// A range inside the loop is kept as it is, and a run of exactly the loop is a full turn,
    /// where a short line of type doesn't overflow.
    #[test]
    fn type_on_a_closed_path_keeps_a_range_inside_it_and_a_full_turn() {
        let (_, half) = on_path("type", on_path_frame(&circle(), [0.5, 2.5]).unwrap());
        assert!((half - 0.5).abs() < 1e-3, "{half}");
        let (t, full) = on_path("type", on_path_frame(&circle(), [1.0, 5.0]).unwrap());
        assert!((full - 1.0).abs() < 1e-9, "{full}");
        assert!(!vectnor_text::layout(vectnor_text::FontDb::global(), &t).overflow, "a short line fits a full turn");
    }

    /// An open path keeps clamping: a range past its end stops at it.
    #[test]
    fn type_on_an_open_path_clamps_its_range() {
        let open: Vec<[f64; 8]> = circle().into_iter().take(2).collect();
        let Some(FrameKind::OnPath { start, end, .. }) = on_path_frame(&open, [0.5, 7.0]) else { panic!("on a path") };
        assert_eq!((start, end), (0.5, 2.0));
        let (_, span) = on_path("type", on_path_frame(&open, [0.5, 7.0]).unwrap());
        assert!((span - 0.75).abs() < 1e-3, "{span}");
    }

    fn frame_reader(frames: &[u8]) -> Texts {
        Texts {
            stories: vec![],
            fonts: vec![],
            defaults: Val::Dict(BTreeMap::new()),
            para_defaults: Val::Dict(BTreeMap::new()),
            char_sheets: vec![],
            para_sheets: vec![],
            para_style_names: vec![],
            frames: read(frames).unwrap().get("0").unwrap().list().to_vec(),
        }
    }

    #[test]
    fn point_frame_defaults_to_identity_but_rejects_a_malformed_explicit_matrix() {
        let t = frame_reader(b"/0 [ << /0 << /2 << >> >> >> << /0 << /2 << /2 [1 0] >> >> >> ]");
        assert!(matches!(t.frame(0), Some(FrameKind::Point(m)) if m == Affine::IDENTITY.as_coeffs()));
        assert!(t.frame(1).is_none());
    }

    #[test]
    fn translated_area_frames_apply_their_own_matrix() {
        let t = frame_reader(b"/0 [ << /0 << /1 << /0 [10 20 10 20 30 40 30 40] >> /2 << /0 1 /2 [1 0 0 1 100 200] >> >> >> ]");
        let Some(FrameKind::Area { segments: s, .. }) = t.frame(0) else { panic!("area") };
        assert_eq!(s, [[110.0, 220.0, 110.0, 220.0, 130.0, 240.0, 130.0, 240.0]]);
        let t = frame_reader(b"/0 [ << /0 << /1 << /0 [10 20 10 20 30 40 30 40] >> /2 << /0 1 /2 [2 0 0 1 0 0] >> >> >> ]");
        assert!(t.frame(0).is_none(), "non-translation needs corresponding style transforms");
    }

    #[test]
    fn character_positions_retain_superscript_and_subscript_styles() {
        let t = frame_reader(b"/0 []");
        for (value, expected) in
            [(1, CharPosition::Superscript(ScriptMetrics::DEFAULT)), (2, CharPosition::Subscript(ScriptMetrics::DEFAULT)), (0, CharPosition::Normal)]
        {
            let v = read(format!("/0 << /6 << /1 20 /13 {value} >> >>").as_bytes()).unwrap();
            assert_eq!(char_style(&t.style(v.get("0")), 1.0, None).position, expected);
        }
    }
    #[test]
    fn area_first_baseline_comes_from_its_layout_after_frame_translation() {
        let mut t = frame_reader(b"/0 [ << /0 << /1 << /0 [10 20 10 20 110 80 110 80] >> /2 << /0 1 /2 [1 0 0 1 7 9] >> >> >> ]");
        let story=read(b"/0 << /0 << /0 (First\\rSecond\\r) >> /1 << /0 [ << /0 0 >> ] /2 [ << /99 /F /0 << /0 [10 20] >> /6 [ << /99 /L /0 << /0 [0 12] >> /6 [ << /99 /S >> ] >> ] >> ] >> >>").unwrap();
        t.stories = vec![story.get("0").unwrap().clone()];
        let story = t.story(0).unwrap();
        let node = story.node(NodeId(1), 0, (0.0, 0.0), Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, 0.0])).unwrap();
        let NodeKind::Text(text) = node.kind else { panic!("text") };
        assert_eq!(text.area.first_baseline, FirstBaseline::Fixed);
        assert_eq!(text.area.first_baseline_min, 12.0);
    }
    #[test]
    fn frame_baselines_match_explicit_identity_and_reject_duplicate_layouts() {
        let mut t = frame_reader(b"/0 [ << /0 << /1 << /0 [10 20 10 20 110 80 110 80] >> /2 << /0 1 >> >> >> ]");
        let story=read(b"/0 << /0 << /0 (Example) >> /1 << /0 [ << /0 0 >> ] /2 [ << /99 /F /10 7 /0 << /0 [10 20] >> /6 [ << /99 /L /0 << /0 [0 55] >> /6 [ << /99 /S >> ] >> ] >> << /99 /F /10 0 /0 << /0 [10 20] >> /6 [ << /99 /L /0 << /0 [0 12] >> /6 [ << /99 /S >> ] >> ] >> ] >> >>").unwrap();
        t.stories = vec![story.get("0").unwrap().clone()];
        let story = t.story(0).unwrap();
        assert_eq!(story.frame_starts, [Some((10.0, 32.0))]);
        let Val::Dict(story) = t.stories.first_mut().unwrap() else { panic!("story") };
        let Val::Dict(view) = story.get_mut("1").unwrap() else { panic!("view") };
        let Val::List(layout) = view.get_mut("2").unwrap() else { panic!("layout") };
        layout[0] = layout[1].clone();
        assert_eq!(t.story(0).unwrap().frame_starts, [None]);
        let Val::Dict(story) = t.stories.first_mut().unwrap() else { panic!("story") };
        let Val::Dict(view) = story.get_mut("1").unwrap() else { panic!("view") };
        let reference = view.get("0").unwrap().list()[0].clone();
        let layout = view.get("2").unwrap().list()[0].clone();
        view.insert("0".into(), Val::List(vec![reference; 1001]));
        view.insert("2".into(), Val::List(vec![layout; 1001]));
        assert!(t.story(0).is_none(), "hostile frame/layout cross-products stay bounded");
    }
    #[test]
    fn area_auto_leading_does_not_double_count_paragraph_spacing() {
        let mut t = frame_reader(b"/0 [ << /0 << /1 << /0 [10 20 10 20 110 80 110 80] >> /2 << /0 1 >> >> >> ]");
        let story=read(b"/0 << /0 << /0 (First\\rSecond\\r) /5 << /0 [ << /0 << /0 << /5 << /5 8 >> >> >> /1 13 >> ] >> >> /1 << /0 [ << /0 0 >> ] /2 [ << /99 /F /0 << /0 [10 20] >> /6 [ << /99 /L /0 << /0 [0 10] >> /6 [ << /99 /S >> ] >> << /99 /L /0 << /0 [0 32.4] >> /6 [ << /99 /S >> ] >> ] >> ] >> >>").unwrap();
        t.stories = vec![story.get("0").unwrap().clone()];
        let story = t.story(0).unwrap();
        let node = story.node(NodeId(1), 0, (0.0, 0.0), Affine::IDENTITY).unwrap();
        let NodeKind::Text(text) = node.kind else { panic!("text") };
        assert_eq!(text.para.space_after, 8.0);
        assert!(text.runs.iter().all(|r| r.style.leading.is_none()), "saved baseline gap includes paragraph space, not an explicit leading override");
    }

    #[test]
    fn character_style_inheritance_is_bounded_and_run_attributes_win() {
        let mut t = frame_reader(b"/0 []");
        t.defaults = read(b"/1 12 /8 10").unwrap();
        t.char_sheets = vec![read(b"/5 0 /6 << /1 18 /8 20 >>").unwrap()];
        let run = read(b"/5 0 /6 << /1 24 >>").unwrap();
        let st = t.style(Some(&run));
        assert_eq!((st.size, st.tracking), (24.0, 20.0));
        let missing = read(b"/5 4096 /6 << /1 24 >>").unwrap();
        let st = t.style(Some(&missing));
        assert_eq!((st.size, st.tracking), (24.0, 20.0));
    }

    #[test]
    fn paragraph_sheet_cycles_are_bounded_and_run_attributes_win() {
        let mut t = frame_reader(b"/0 []");
        t.para_defaults = read(b"/1 2 /9 true").unwrap();
        t.para_sheets = vec![read(b"/6 0 /5 << /1 6 /9 false >>").unwrap()];
        let own = read(b"/6 0 /5 << /1 8 >>").unwrap();
        assert_eq!((t.para(Some(&own)).first_indent, t.para(Some(&own)).hyphenate), (8.0, false));
        assert_eq!((t.para(None).first_indent, t.para(None).hyphenate), (6.0, false));
    }

    #[test]
    fn paragraph_tabs_inherit_sort_deduplicate_and_scale_without_changing_other_styles() {
        let mut t = frame_reader(b"/0 []");
        t.para_sheets = vec![read(b"/5 << /1 6 /30 << /0 [<< /0 80 /1 2 >> << /0 20 /1 1 >> << /0 80.0000001 /1 0 >> << /0 -2 >> << /0 100001 >> << /0 60 /1 7 >> << /0 40 /1 3 >>] >> >>").unwrap()];
        let p = t.para(None);
        assert_eq!(
            p.tabs.iter().map(|t| (t.position, t.align)).collect::<Vec<_>>(),
            [(20.0, TabAlign::Center), (40.0, TabAlign::Decimal), (80.0, TabAlign::Right)]
        );
        let scaled = para_style(&p, 2.0);
        assert_eq!(scaled.tabs.iter().map(|t| t.position).collect::<Vec<_>>(), [40.0, 80.0, 160.0]);
        assert_eq!(scaled.first_line_indent, 12.0);
        let own = read(b"/5 << /30 << /0 [] >> >>").unwrap();
        assert!(t.para(Some(&own)).tabs.is_empty());
    }

    #[test]
    fn paragraph_tab_limits_report_truncation_and_common_styles_do_not_expand_per_paragraph() {
        let t = frame_reader(b"/0 []");
        let list = (0..MAX_TABS + 1).map(|i| format!("<< /0 {i} >>")).collect::<Vec<_>>().join(" ");
        let value = read(format!("/5 << /30 << /0 [{list}] >> >>").as_bytes()).unwrap();
        let p = t.para(Some(&value));
        assert_eq!(p.tabs.len(), MAX_TABS);
        assert!(p.tabs_truncated);
        let text = "row\n".repeat(20_000);
        let st = Story {
            text: text.clone(),
            anchor: (0.0, 0.0),
            lines: vec![],
            frame_starts: vec![],
            frames: vec![],
            paras: vec![(text.chars().count(), p)],
            runs: vec![],
            kerns: vec![],
            names_left_out: false.into(),
            tabs_left_out: true.into(),
        };
        let styles = st.paragraph_styles(&text, 1.0);
        assert_eq!(styles.len(), 1);
        assert_eq!(styles[0].tabs.len(), MAX_TABS);
        assert!(st.tabs_left_out());
    }

    #[test]
    fn mixed_paragraph_styles_bound_expanded_tab_storage_and_report_omissions() {
        let count = MAX_STORY_TABS / MAX_TABS + 2;
        let p =
            Para { tabs: vec![TabStop { position: 10.0, align: TabAlign::Left, leader: String::new(), align_on: '.' }; MAX_TABS], ..Para::default() };
        let q = Para { space_after: 1.0, ..p.clone() };
        let text = "a\n".repeat(count);
        let st = Story {
            text: text.clone(),
            anchor: (0.0, 0.0),
            lines: vec![],
            frame_starts: vec![],
            frames: vec![],
            paras: vec![(2, p), (text.chars().count() - 2, q)],
            runs: vec![],
            kerns: vec![],
            names_left_out: false.into(),
            tabs_left_out: false.into(),
        };
        let styles = st.paragraph_styles(&text, 1.0);
        assert!(st.tabs_left_out());
        assert_eq!(styles.iter().map(|p| p.tabs.len()).sum::<usize>(), MAX_STORY_TABS);
        assert!(styles.last().unwrap().tabs.is_empty());
    }
    #[test]
    fn direct_paragraph_sheets_keep_inherited_spacing_tabs_and_local_overrides() {
        let mut t = frame_reader(b"/0 []");
        t.para_sheets = vec![read(b"/5 << /4 3 /9 false >>").unwrap(), read(b"/6 0 /5 << /2 8 /30 << /0 [<< /0 20 /1 2 >>] >> >>").unwrap()];
        let direct = t.para(Some(&Val::Num(1.0)));
        assert_eq!((direct.left_indent, direct.space_before, direct.hyphenate), (8.0, 3.0, false));
        assert_eq!((direct.tabs[0].position, direct.tabs[0].align), (20.0, TabAlign::Right));
        let own = read(b"/6 1 /5 << /2 12 >>").unwrap();
        let over = t.para(Some(&own));
        assert_eq!((over.left_indent, over.space_before), (12.0, 3.0));
        assert_eq!(over.tabs, direct.tabs);
    }

    #[test]
    fn invalid_paragraph_sheet_indices_take_normal_style_without_truncating() {
        let mut t = frame_reader(b"/0 []");
        t.para_sheets = vec![read(b"/5 << /2 3 >>").unwrap(), read(b"/5 << /2 8 >>").unwrap()];
        for n in [-1.0, 1.5, 1e100, f64::NAN, f64::INFINITY] {
            assert_eq!(t.para(Some(&Val::Num(n))).left_indent, 3.0, "{n}");
        }
        let fractional_parent = read(b"/6 1.5 /5 << /4 9 >>").unwrap();
        let p = t.para(Some(&fractional_parent));
        assert_eq!((p.left_indent, p.space_before), (3.0, 9.0));
    }
    #[test]
    fn a_story_keeps_its_manual_kerning() {
        // "Wave" at 20 points and a Horizontal Scale of 50%, then " tea" at 10 points.
        let styles: &[u8] = b"/6 << /0 [ << /0 << /0 << /6 << /1 20.0 /6 0.5 >> >> >> /1 4 >> << /0 << /0 << /6 << /1 10.0 >> >> >> /1 5 >> ] >>";
        let texts = |kerns: &[u8]| Texts {
            stories: vec![read(&[b"/0 << /0 (Wave tea\r) ", styles, b" ", kerns, b" >> /1 << /0 [ << /0 0 >> ] >>"].concat()).unwrap()],
            fonts: vec![],
            defaults: Val::Dict(BTreeMap::new()),
            para_defaults: Val::Dict(BTreeMap::new()),
            char_sheets: vec![],
            para_sheets: vec![],
            para_style_names: vec![],
            frames: vec![read(b"/0 << /0 [ 0 0 ] /2 << /0 0 >> >>").unwrap()],
        };
        let text = |kerns: &[u8]| -> TextObject {
            let node = texts(kerns).story(0).unwrap().node(NodeId(1), 0, (0.0, 0.0), Affine::IDENTITY).unwrap();
            let NodeKind::Text(t) = node.kind else { panic!("type") };
            *t
        };
        let runs = |kerns: &[u8]| -> Vec<(String, f64, Option<f64>)> {
            text(kerns).runs.iter().map(|r| (r.text.clone(), r.style.size, r.style.kerning)).collect()
        };
        let run = |text: &str, size: f64, kerning: Option<f64>| (text.to_string(), size, kerning);
        // "W" -140, "av" none, "e t" 80 across the style runs, "e" a value that can't be read, "a" none.
        let kerned: &[u8] = b"/8 << /0 [ << /0 << /0 -140 >> /1 1 >> << /0 << >> /1 2 >> << /0 << /0 80 >> /1 3 >> \
            << /0 << /0 (x) >> /1 1 >> << /0 << >> /1 2 >> ] >>";
        assert_eq!(
            runs(kerned),
            [run("W", 20.0, Some(-140.0)), run("av", 20.0, None), run("e", 20.0, Some(80.0)), run(" t", 10.0, Some(80.0)), run("ea", 10.0, None)]
        );
        // Without the key, or with no value in it, the style runs stay as they are.
        let plain = [run("Wave", 20.0, None), run(" tea", 10.0, None)];
        assert_eq!(runs(b""), plain);
        assert_eq!(runs(b"/8 << /0 [ << /0 << >> /1 9 >> ] >>"), plain);
        // Values out of range keep the automatic kerning, and a length that can't be read ends the runs.
        let out_of_range: &[u8] = b"/8 << /0 [ << /0 << /0 1e9 >> /1 1 >> << /0 << /0 NaN >> /1 1 >> << /0 << /0 60 >> /1 1 >> ] >>";
        assert_eq!(runs(out_of_range)[..2], [run("Wa", 20.0, None), run("v", 20.0, Some(60.0))]);
        for bad in [b"-1".as_slice(), b"1.5", b"(1)", b"NaN"] {
            let k = [b"/8 << /0 [ << /0 << /0 60 >> /1 1 >> << /0 << /0 60 >> /1 ".as_slice(), bad, b" >> << /0 << /0 60 >> /1 2 >> ] >>"].concat();
            assert_eq!(runs(&k), [run("W", 20.0, Some(60.0)), run("ave", 20.0, None), run(" tea", 10.0, None)], "{}", String::from_utf8_lossy(bad));
        }
        // Laid out, the space after "W" is 140 thousandths of the em tighter than with a value of
        // 0, of the em as the run's Horizontal Scale (50%) draws it.
        let db = vectnor_text::FontDb::global();
        let gap = |t: &TextObject| {
            let laid = vectnor_text::layout(db, t);
            laid.glyphs[1].origin.x - laid.glyphs[0].origin.x
        };
        let (with, zero) = (gap(&text(kerned)), gap(&text(b"/8 << /0 [ << /0 << /0 0 >> /1 1 >> ] >>")));
        assert!((zero - with - 0.14 * 20.0 * 0.5).abs() < 1e-6, "{with} {zero}");
    }

    #[test]
    fn manual_kerning_reads_at_most_its_limit_of_runs() {
        let dict = |entries: Vec<(&str, Val)>| Val::Dict(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect());
        // One character each, the values alternating, so no two neighbouring runs are one.
        let run = |i: usize| dict(vec![("0", dict(vec![("0", Val::Num(if i.is_multiple_of(2) { 10.0 } else { 20.0 }))])), ("1", Val::Num(1.0))]);
        let list = dict(vec![("0", Val::List((0..MAX_KERN_RUNS + 2).map(run).collect()))]);
        let kerns = manual_kerning(Some(&list));
        assert_eq!(kerns.len(), MAX_KERN_RUNS);
        assert_eq!(kerns.iter().map(|(n, _)| n).sum::<usize>(), MAX_KERN_RUNS);
        assert_eq!(kerns.last(), Some(&(1, Some(20.0))));
    }
    #[test]
    fn manual_kerning_preserves_indic_joiners_and_supplementary_characters() {
        let source = "క్షి క్\u{200d}ష క్\u{200c}ష 😀";
        let chars: Vec<char> = source.chars().collect();
        // Kerning and style boundaries deliberately cross combining sequences. The source is
        // preserved byte-for-byte; shaping still receives the original run context.
        let kerns = [(1, Some(-40.0)), (2, None), (usize::MAX, Some(20.0))];
        let mut walk = Kerns::new(&kerns);
        let mut runs = Vec::new();
        walk.split(&chars, 0, 2, &CharStyle::default(), &mut runs);
        walk.split(&chars, 2, chars.len(), &CharStyle { size: 20.0, ..Default::default() }, &mut runs);
        assert_eq!(runs.iter().map(|r| r.text.as_str()).collect::<String>(), source);
        assert_eq!(runs.iter().map(|r| r.text.chars().count()).sum::<usize>(), chars.len());
        assert_eq!(runs.last().unwrap().style.kerning, Some(20.0));
        let mut text = TextObject::point(Point::ZERO, "", CharStyle::default());
        text.runs = runs;
        let laid = vectnor_text::layout(vectnor_text::FontDb::global(), &text);
        assert!(laid.glyphs.iter().all(|g| g.origin.x.is_finite() && g.origin.y.is_finite()));
        for run in &mut text.runs {
            run.style.kerning = None;
        }
        let plain = vectnor_text::layout(vectnor_text::FontDb::global(), &text);
        let clusters = |l: &vectnor_text::TextLayout| l.glyphs.iter().map(|g| (g.gid, g.byte, g.len)).collect::<Vec<_>>();
        assert_eq!(clusters(&laid), clusters(&plain), "manual spacing must preserve Indic glyph substitutions and source clusters");
    }
    #[test]
    fn named_paragraph_sheets_keep_names_associations_overrides_and_flattened_parents() {
        let para_sheets = vec![
            read(b"/0 (Normal, localized) /5 << /2 1 >>").unwrap(),
            read(b"/0 (Heading) /5 << /1 2 >> /6 2").unwrap(),
            read(b"/0 (Parent) /5 << /2 8 /30 << /0 [ << /0 10 >> ] >> >> /6 3").unwrap(),
            read(b"/0 (Cycle) /5 << /5 3 >> /6 2").unwrap(),
        ];
        let texts = Texts {
            stories: vec![],
            fonts: vec![],
            defaults: Val::Dict(BTreeMap::new()),
            para_defaults: Val::Dict(BTreeMap::new()),
            char_sheets: vec![],
            para_sheets: para_sheets.clone(),
            para_style_names: paragraph_style_names(&para_sheets),
            frames: vec![],
        };
        let style = |run: &[u8]| para_style(&texts.para(Some(&read(run).unwrap())), 1.0);
        let effective = style(b"/5 << /2 19 >> /6 1");
        assert_eq!(effective.style_name.as_deref(), Some("Heading"));
        assert_eq!((effective.left_indent, effective.first_line_indent, effective.space_after), (19.0, 2.0, 3.0));
        assert_eq!(style(b"/5 << >> /6 0").style_name, None);
        assert_eq!(style(b"/5 << /2 19 >>").style_name, None);

        let defs = texts.paragraph_style_defs(1.0, &HashMap::new());
        let heading = defs.iter().find(|def| def.name == "Heading").unwrap();
        assert_eq!(heading.attrs.get("left_indent").and_then(|v| v.as_f64()), Some(8.0));
        assert_eq!(heading.attrs.get("first_line_indent").and_then(|v| v.as_f64()), Some(2.0));
        assert_eq!(heading.attrs.get("space_after").and_then(|v| v.as_f64()), Some(3.0));
        assert_eq!(defs.first().map(|def| def.name.as_str()), Some(NORMAL_PARA_STYLE));
        assert_eq!(defs.len(), 4);

        let mut texts = texts;
        texts.bound_named_paragraph_tabs(1);
        let names: Vec<_> = texts.paragraph_style_defs(1.0, &HashMap::new()).into_iter().map(|def| def.name).collect();
        assert_eq!(names, [NORMAL_PARA_STYLE, "Heading"]);
        let parent = texts.para(Some(&read(b"/5 << >> /6 2").unwrap()));
        assert!(parent.style_name.is_none());
        assert_eq!(parent.tabs.len(), 1);
    }

    #[test]
    fn duplicate_paragraph_style_names_are_not_bound() {
        let sheets = vec![
            read(b"/0 (Normal)").unwrap(),
            read(b"/0 (Shared) /5 << /2 4 >>").unwrap(),
            read(b"/0 (Shared) /5 << /2 9 >>").unwrap(),
            read(b"/0 ([Normal Paragraph Style])").unwrap(),
            read(format!("/0 ({})", "x".repeat(MAX_PARA_STYLE_NAME_BYTES + 1)).as_bytes()).unwrap(),
        ];
        let names = paragraph_style_names(&sheets);
        assert_eq!(names[0].as_deref(), Some(NORMAL_PARA_STYLE));
        assert!(names[1..].iter().all(Option::is_none));
    }
    #[test]
    fn style_scale_votes_ignore_empty_frames_and_count_each_object_once() {
        let make = |content: &str| {
            let mut t = TextObject::point(Point::ZERO, content, CharStyle::default());
            t.para.style_name = Some("Heading".into());
            t
        };
        let mut many = make("one\ntwo");
        many.paras = vec![many.para.clone(); 20];
        let (one, empty) = (make("one"), make(""));
        assert_eq!(linked_own_scales([(2.0, &many), (1.0, &one), (2.0, &empty)]).unwrap()["Heading"], 1.0);
        for scales in [[2.0, 0.5], [0.5, 2.0]] {
            assert_eq!(linked_own_scales(scales.map(|s| (s, &one))).unwrap()["Heading"], 0.5);
        }
        assert_eq!(linked_own_scales([(2.0, &one), (2.0 + 1e-10, &one), (1.0, &one)]).unwrap()["Heading"], 2.0);
        assert!(linked_own_scales([(f64::NAN, &one), (-1.0, &one), (0.0, &one)]).unwrap().is_empty());
        assert!(linked_scales_with_budget([(1.0, &one), (2.0, &one)], 1).is_none());
    }

    #[test]
    fn source_scaling_preserves_area_geometry_and_first_baseline() {
        let mut t = frame_reader(b"/0 [<< /0 << /1 << /0 [10 20 10 20 110 80 110 80] >> /2 << /0 1 /2 [2 0 0 2 7 9] >> >> >>]");
        t.stories = vec![
            read(
                b"/0 << /0 (Text\r) /5 << /0 [<< /0 << /0 << /5 << /2 8 /30 << /0 [<< /0 10 >>] >> >> >> >> /1 5 >>] >> >> \
            /1 << /0 [<< /0 0 >>] /2 [<< /99 /F /0 << /0 [10 20] >> /6 [<< /99 /L /0 << /0 [0 12] >> /6 [<< /99 /S >>] >>] >>] >>",
            )
            .unwrap(),
        ];
        let story = t.story(0).unwrap();
        let node = story.node(NodeId(1), 0, (0.0, 0.0), Affine::new([1.0, 0.0, 0.0, -1.0, 0.0, 0.0])).unwrap();
        let NodeKind::Text(text) = node.kind else { panic!("text") };
        let TextKind::Area { frame } = text.kind else { panic!("area") };
        let bounds = frame.bounds().unwrap();
        assert_eq!((bounds.width(), bounds.height()), (200.0, 120.0));
        assert_eq!(text.area.first_baseline, FirstBaseline::Fixed);
        assert_eq!(text.area.first_baseline_min, 24.0);
        assert_eq!(text.runs[0].style.size, 24.0);
        assert_eq!(text.para.left_indent, 16.0);
        assert_eq!(text.para.tabs[0].position, 20.0);
    }

    #[test]
    fn source_scale_and_document_scale_are_applied_once_to_paragraphs() {
        let mut t = frame_reader(b"/0 [<< /0 << /2 << /0 0 /2 [2 0 0 2 0 0] >> >> >>]");
        t.para_sheets = vec![read(b"/0 (Normal)").unwrap(), read(b"/0 (Heading) /5 << /2 8 /30 << /0 [<< /0 10 >>] >> >>").unwrap()];
        t.para_style_names = paragraph_style_names(&t.para_sheets);
        t.stories = vec![read(b"/0 << /0 (Text\r) /5 << /0 [<< /0 << /0 1 >> /1 5 >>] >> >> /1 << /0 [<< /0 0 >>] >>").unwrap()];
        let story = t.story(0).unwrap();
        let node = story.node(NodeId(1), 0, (0.0, 0.0), Affine::new([2.0, 0.0, 0.0, -2.0, 0.0, 0.0])).unwrap();
        let NodeKind::Text(text) = node.kind else { panic!("text") };
        assert_eq!(text.runs[0].style.size, 48.0);
        assert_eq!(text.para.left_indent, 32.0);
        assert_eq!(text.para.tabs[0].position, 40.0);
        let scales = linked_own_scales([(story.own_scale(0).unwrap(), &*text)]).unwrap();
        let defs = t.paragraph_style_defs(2.0, &scales);
        assert_eq!(defs[1].attrs, text.para.style_attrs());
    }

    #[test]
    fn name_and_catalog_tab_budgets_keep_effective_formatting_unbound() {
        let mut name = Some("Heading".into());
        assert!(bound_style_name(&mut name, &mut 1));
        assert_eq!(name, None);
        let mut t = frame_reader(b"/0 []");
        let stops: String = (0..MAX_TABS + 1).map(|i| format!("<< /0 {i} >>")).collect();
        t.para_sheets = vec![read(b"/0 (Normal)").unwrap(), read(format!("/0 (Heading) /5 << /2 8 /30 << /0 [{stops}] >> >>").as_bytes()).unwrap()];
        t.para_style_names = paragraph_style_names(&t.para_sheets);
        t.bound_named_paragraph_tabs(MAX_PARA_STYLE_TABS);
        let para = t.para(Some(&Val::Num(1.0)));
        assert_eq!(para.style_name, None);
        assert_eq!(para.left_indent, 8.0);
        assert_eq!(para.tabs.len(), MAX_TABS);
        assert_eq!(t.paragraph_style_defs(1.0, &HashMap::new()).len(), 1);
        for bad in [-1.0, 1.5, f64::MAX, f64::NAN] {
            assert!(t.para(Some(&Val::Num(bad))).style_name.is_none());
        }
    }
    #[test]
    fn taking_values_preserves_storage_and_non_list_fallbacks() {
        let mut root = read(b"/1 [ (a story) << /0 (its frame) >> ] /2 (defaults)").unwrap();
        let list = root.get("1").unwrap().list().as_ptr();
        let string = root.get("2").unwrap().str().unwrap().as_ptr();
        let moved = root.take("1").unwrap().into_list();
        assert_eq!(moved.as_ptr(), list);
        let Some(Val::Str(defaults)) = root.take("2") else { panic!("string") };
        assert_eq!(defaults.as_ptr(), string);
        assert_eq!(root, Val::Dict(BTreeMap::new()));
        assert_eq!(root.take("missing"), None);
        assert_eq!(Val::Num(1.0).take("1"), None);
        assert!(Val::Str("x".into()).into_list().is_empty());
    }

    // The pre-optimization extraction remains an independent compatibility oracle.
    fn copied_document(doc: &Val) -> Option<Texts> {
        let fonts = doc
            .get("0")?
            .get("1")?
            .get("0")?
            .list()
            .iter()
            .map(|f| {
                f.get("0")
                    .and_then(|f| f.get("0"))
                    .and_then(|f| f.get("0"))
                    .and_then(Val::str)
                    .filter(|name| name.len() <= MAX_FONT_NAME)
                    .unwrap_or_default()
                    .to_string()
            })
            .collect();
        let main = doc.get("1")?;
        let sheets = |key: &str| -> Vec<Val> {
            doc.get("0")
                .and_then(|d| d.get(key))
                .and_then(|s| s.get("0"))
                .map(Val::list)
                .unwrap_or_default()
                .iter()
                .take(MAX_SHEETS)
                .map(|s| s.get("0").cloned().unwrap_or(Val::Dict(BTreeMap::new())))
                .collect()
        };
        let para_sheets = sheets("6");
        let mut result = Texts {
            stories: main.get("1")?.list().to_vec(),
            fonts,
            defaults: main.get("2")?.clone(),
            para_defaults: main.get("3").cloned().unwrap_or(Val::Dict(BTreeMap::new())),
            char_sheets: sheets("5"),
            para_style_names: paragraph_style_names(&para_sheets),
            para_sheets,
            frames: doc.get("0")?.get("8")?.get("0")?.list().to_vec(),
        };
        result.bound_named_paragraph_tabs(MAX_PARA_STYLE_TABS);
        Some(result)
    }

    #[test]
    fn owned_text_parts_match_copying_for_missing_wrongly_typed_and_named_paths() {
        use crate::import::tests_native::{native_with_text, text_document, unsplit_document};
        let plain = text_document(&[("First story", 0, (10.0, 20.0), (1.0, 2.0), 0.0), ("Second longer story", 1, (30.0, 40.0), (3.0, 4.0), 0.0)]);
        let full = plain
            .replacen(
                "/8 << /0 [",
                "/5 << /0 [ << /0 << /0 (Normal) /6 << /1 9.0 >> >> >> ] >> /6 << /0 [ << /0 << /0 (Body) /5 << /0 2 >> >> >> ] >> /8 << /0 [",
                1,
            )
            .replacen("/2 << /1 12.0 >>", "/2 << /1 12.0 /77 (owned defaults) >> /3 << /0 2 >>", 1);
        let named = "/DocumentResources << /FontSet << /Resources [] >> /TextFrameSet << /Resources [] >> >> /DocumentObjects << /TextObjects [] /OriginalNormalStyleFeatures << /FontSize 13 >> >>";
        let cases = [
            (full.clone(), true),
            (plain, true),
            (named.to_string(), true),
            (full.replacen("\n/1 << /1 [", "\n/1 << /1 5 /7 [", 1), true),
            (full.replacen("/8 << /0 [", "/8 << /0 5 /7 [", 1), true),
            (full.replacen("/2 << /1 12.0 /77 (owned defaults) >>", "", 1), false),
            (full.replacen("/8 << /0 [", "/9 << /0 [", 1), false),
            (full.replacen("\n/1 << /1 [", "\n/1 << /7 [", 1), false),
            (full.replacen("/0 << /1 << /0 [", "/0 << /1 << /7 [", 1), false),
        ];
        for (data, reads) in cases {
            let doc = names::numbered(read(data.as_bytes()).unwrap());
            let copied = copied_document(&doc);
            assert_eq!(copied.is_some(), reads, "{data}");
            let moved = Texts::from_document(doc);
            assert_eq!(moved, copied, "{data}");
            let source = native_with_text("", &unsplit_document(&data));
            assert_eq!(Texts::read(source.as_bytes()), copied);
        }
        let doc = names::numbered(read(full.as_bytes()).unwrap());
        let stories = doc.get("1").unwrap().get("1").unwrap().list().as_ptr();
        let frames = doc.get("0").unwrap().get("8").unwrap().get("0").unwrap().list().as_ptr();
        let defaults = doc.get("1").unwrap().get("2").unwrap().get("77").unwrap().str().unwrap().as_ptr();
        let t = Texts::from_document(doc).unwrap();
        assert_eq!(t.stories.as_ptr(), stories);
        assert_eq!(t.frames.as_ptr(), frames);
        assert_eq!(t.defaults.get("77").unwrap().str().unwrap().as_ptr(), defaults);
    }
    #[test]
    fn owned_parts_timing_keeps_large_document_values_equal() {
        let large = std::env::var_os("VECTNOR_AI_CACHE_BENCH").is_some();
        let n = if large { 2000 } else { 16 };
        let text = "A synthetic story with enough characters to expose tree copies. ".repeat(4);
        let specs: Vec<_> = (0..n).map(|_| (text.as_str(), 0, (8191.5, 8191.5), (0.0, 0.0), 0.0)).collect();
        let source = crate::import::tests_native::text_document(&specs);
        let extract = |moving: bool| {
            let doc = names::numbered(read(source.as_bytes()).unwrap());
            if moving { Texts::from_document(doc).unwrap() } else { copied_document(&doc).unwrap() }
        };
        let mut copy_ms = vec![];
        let mut move_ms = vec![];
        for round in 0..if large { 9 } else { 2 } {
            let order = if round % 2 == 0 { [false, true] } else { [true, false] };
            let mut values = vec![];
            for moving in order {
                let start = std::time::Instant::now();
                let value = extract(moving);
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                if round >= 2 {
                    if moving { move_ms.push(ms) } else { copy_ms.push(ms) }
                }
                values.push(value);
            }
            assert_eq!(values[0], values[1]);
            assert_eq!(values[0].stories.len(), n);
            assert_eq!(values[0].frames.len(), n);
        }
        if large {
            eprintln!(
                "AI_PART_OWNERSHIP_BENCH stories={n} source_bytes={} copy_ms={copy_ms:?} move_ms={move_ms:?}; wall clock, alternating, two warmup pairs",
                source.len()
            );
        }
    }
}
