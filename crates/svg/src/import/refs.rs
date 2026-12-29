//! Patterns, masks, clip paths, filters and markers that use one another, checked before usvg runs.
//!
//! usvg converts such a resource where it is used, with all it holds, by recursion. One that uses
//! itself through others is converted without end and overflows the stack (an abort, not an error);
//! usvg itself only leaves out the shortest circles. And when each of a chain of masks uses the
//! next one twice, every mask doubles the work of those after it. So a link that closes a circle is
//! taken out of the SVG here ([`mend`]), and an SVG whose resources would make too much art or nest
//! too deep is refused.
//!
//! Every link usvg could follow counts, also some it doesn't (a fill in a clip path, an object that
//! isn't displayed). Vectorcraft refuses the same files (#13797, #14602, #14648); this is a check
//! of our own.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use usvg::roxmltree::{self, NodeId};

use super::css::{Styles, XNode};
use super::{Edits, tag_name_end};
use crate::SvgError;

/// Most elements the resources of an SVG may make together, each counted as often as it is used.
pub(super) const MAX_MADE: u64 = if cfg!(target_arch = "wasm32") { 500_000 } else { 2_000_000 };

/// Most elements within one another, through the resources they use too. The desktop converts on a
/// thread with room for them ([`super::with_room`]).
const MAX_LEVELS: usize = if cfg!(target_arch = "wasm32") { 128 } else { 2000 };

/// The resources usvg converts where they are used.
const RESOURCES: [&str; 5] = ["pattern", "mask", "clipPath", "filter", "marker"];

/// Elements that aren't drawn where they are.
const NOT_DRAWN: [&str; 14] = [
    "pattern",
    "mask",
    "clipPath",
    "filter",
    "marker",
    "symbol",
    "defs",
    "linearGradient",
    "radialGradient",
    "style",
    "title",
    "desc",
    "metadata",
    "script",
];

/// The properties that link to resources, the resource each links to, and whether elements take it
/// from those around them.
const LINKS: [(&str, &str, bool); 9] = [
    ("clip-path", "clipPath", false),
    ("mask", "mask", false),
    ("filter", "filter", false),
    ("fill", "pattern", true),
    ("stroke", "pattern", true),
    ("marker-start", "marker", true),
    ("marker-mid", "marker", true),
    ("marker-end", "marker", true),
    ("marker", "marker", true),
];

/// The elements that are painted: a `<use>` lends what it shows its own paint.
const PAINTED: [&str; 10] = ["path", "rect", "circle", "ellipse", "line", "polyline", "polygon", "text", "tspan", "use"];

/// The ids in the `url(#…)`s of a value.
fn linked_ids(value: &str) -> impl Iterator<Item = &str> {
    value.split("url(").skip(1).filter_map(|s| {
        let s = s.split(')').next()?.trim().trim_matches(['"', '\'']).trim();
        s.strip_prefix('#')
    })
}

/// A use of a resource (or of an element shown by a `<use>` or `feImage`) by an element.
struct Link {
    /// The element whose property or `href` it is.
    by: NodeId,
    /// The property, or `href`.
    name: &'static str,
    to: NodeId,
    /// How often it is made there.
    times: u64,
    /// How deep `by` is in what holds it, from 1.
    level: usize,
}

/// What one resource (or shown element) holds.
#[derive(Default)]
struct Part {
    elements: u64,
    levels: usize,
    links: Vec<Link>,
}

/// What converting a part takes, with all it uses.
#[derive(Clone, Copy)]
struct Cost {
    made: u64,
    levels: usize,
}

struct Reader<'a, 'i> {
    xml: &'a roxmltree::Document<'i>,
    css: Styles,
    /// Elements by id: every one, since usvg's choice among several depends on how it is used.
    ids: HashMap<&'a str, Vec<XNode<'a, 'i>>>,
    /// The values each element looked at may give the [`LINKS`] itself.
    own: RefCell<HashMap<NodeId, Rc<Own>>>,
}

/// The values an element may give each of the [`LINKS`].
type Own = [Vec<String>; LINKS.len()];

impl<'a, 'i> Reader<'a, 'i> {
    fn new(xml: &'a roxmltree::Document<'i>) -> Self {
        let mut ids: HashMap<&str, Vec<XNode>> = HashMap::new();
        for n in xml.descendants() {
            if let Some(id) = n.attribute("id") {
                ids.entry(id).or_default().push(n);
            }
        }
        Self { xml, css: Styles::new(xml), ids, own: RefCell::default() }
    }

    fn named(&self, id: &str) -> &[XNode<'a, 'i>] {
        self.ids.get(id).map_or(&[], Vec::as_slice)
    }

    fn own(&self, n: XNode<'a, 'i>) -> Rc<Own> {
        if let Some(own) = self.own.borrow().get(&n.id()) {
            return own.clone();
        }
        let own = Rc::new(LINKS.map(|(name, _, _)| self.css.possible(n, name)));
        self.own.borrow_mut().insert(n.id(), own.clone());
        own
    }

    /// The ids the property at index `i` of [`LINKS`] may link to on `n`, its value taken from the
    /// elements around it when `inherited`.
    fn linked(&self, n: XNode<'a, 'i>, i: usize, inherited: bool) -> Vec<String> {
        let mut out = vec![];
        for a in n.ancestors().filter(|a| a.is_element()) {
            let own = self.own(a);
            let values = own.get(i).map_or(&[] as &[String], Vec::as_slice);
            out.extend(values.iter().flat_map(|v| linked_ids(v)).map(str::to_string));
            // `inherit` takes the value from outside also when the property isn't inherited.
            if if values.is_empty() { !inherited } else { values.iter().all(|v| v != "inherit") } {
                break;
            }
        }
        out
    }

    /// The links of element `n`, which is `level` deep.
    fn links(&self, n: XNode<'a, 'i>, level: usize, out: &mut Vec<Link>) {
        let tag = n.tag_name().name();
        let mut link = |name, to: XNode, times| out.push(Link { by: n.id(), name, to: to.id(), times, level });
        for (i, (name, resource, inherited)) in LINKS.into_iter().enumerate() {
            if inherited && !PAINTED.contains(&tag) {
                continue;
            }
            for to in self.linked(n, i, inherited).iter().flat_map(|id| self.named(id)).filter(|t| t.tag_name().name() == resource) {
                // Everything a `<use>` shows may take its paint.
                let times = if inherited && tag == "use" { self.shown(n).map(|t| t.descendants().count() as u64).sum() } else { 1 };
                link(name, *to, times.max(1));
            }
        }
        if matches!(tag, "use" | "feImage" | "pattern" | "filter") {
            for to in self.shown(n) {
                link("href", to, 1);
            }
        }
    }

    /// The elements the `href` of `n` may name.
    fn shown(&self, n: XNode<'a, 'i>) -> impl Iterator<Item = XNode<'a, 'i>> {
        n.attributes().filter(|a| a.name() == "href").filter_map(|a| a.value().trim().strip_prefix('#')).flat_map(|id| self.named(id)).copied()
    }

    /// What `root` holds: the elements drawn in it, itself included.
    fn part(&self, root: XNode<'a, 'i>) -> Part {
        let mut part = Part::default();
        let mut todo = vec![(root, 1)];
        while let Some((n, level)) = todo.pop() {
            part.elements += 1;
            part.levels = part.levels.max(level);
            self.links(n, level, &mut part.links);
            todo.extend(n.children().filter(|c| c.is_element() && !NOT_DRAWN.contains(&c.tag_name().name())).map(|c| (c, level + 1)));
        }
        part
    }

    /// Is `n` a pattern usvg makes once, however often it is used?
    fn kept(&self, n: XNode) -> bool {
        n.tag_name().name() == "pattern"
            && n.attribute("patternUnits") == Some("userSpaceOnUse")
            && n.attribute("patternContentUnits").is_none_or(|u| u == "userSpaceOnUse")
    }
}

/// `part` with what it uses, given the costs of those (one that closes a circle has none yet).
fn cost(r: &Reader, part: &Part, costs: &HashMap<NodeId, Option<Cost>>) -> Cost {
    let mut all = Cost { made: part.elements, levels: part.levels };
    for l in &part.links {
        let Some(Some(c)) = costs.get(&l.to) else { continue };
        // The elements of one that is made once are counted once, beside all this ([`check`]).
        let made = if r.xml.get_node(l.to).is_some_and(|n| r.kept(n)) { 1 } else { c.made };
        all.made = all.made.saturating_add(made.saturating_mul(l.times));
        all.levels = all.levels.max(l.level.saturating_add(c.levels));
    }
    all
}

/// The links that close circles: `(element, property)`.
type Circles = Vec<(NodeId, &'static str)>;

fn check(r: &Reader) -> Result<Circles, SvgError> {
    let resources: Vec<XNode> = r.xml.descendants().filter(|n| n.is_element() && RESOURCES.contains(&n.tag_name().name())).collect();
    if resources.is_empty() {
        return Ok(vec![]);
    }
    let mut circles = vec![];
    let mut parts: HashMap<NodeId, Part> = HashMap::new();
    // The cost of each once it is known; `None` while it is being worked out.
    let mut costs: HashMap<NodeId, Option<Cost>> = HashMap::new();
    // Without recursion: a chain can have any length.
    for start in &resources {
        if costs.contains_key(&start.id()) {
            continue;
        }
        costs.insert(start.id(), None);
        parts.insert(start.id(), r.part(*start));
        // (part, how many of its links were followed)
        let mut path = vec![(start.id(), 0)];
        while let Some((id, at)) = path.last_mut() {
            let id = *id;
            let Some(part) = parts.get(&id) else {
                path.pop();
                continue;
            };
            let Some(l) = part.links.get(*at) else {
                let c = cost(r, part, &costs);
                costs.insert(id, Some(c));
                path.pop();
                continue;
            };
            *at += 1;
            match costs.get(&l.to) {
                Some(None) => circles.push((l.by, l.name)),
                Some(Some(_)) => {}
                None => {
                    let to = l.to;
                    costs.insert(to, None);
                    if let Some(n) = r.xml.get_node(to) {
                        parts.insert(to, r.part(n));
                    }
                    path.push((to, 0));
                }
            }
        }
    }
    if !circles.is_empty() {
        return Ok(circles);
    }
    let known = |n: &XNode| costs.get(&n.id()).copied().flatten().unwrap_or(Cost { made: 0, levels: 0 });
    let deepest = resources.iter().map(|n| known(n).levels).max().unwrap_or(0);
    let (mut elements, mut levels) = (0u64, 0);
    let mut todo = vec![(r.xml.root_element(), 1usize)];
    while let Some((n, level)) = todo.pop() {
        elements += 1;
        levels = levels.max(level);
        todo.extend(n.children().filter(|c| c.is_element()).map(|c| (c, level + 1)));
    }
    if levels.saturating_add(deepest) > MAX_LEVELS {
        return Err(SvgError::TooComplex("its groups, masks, patterns or clip paths are nested too deep"));
    }
    let largest = resources.iter().map(|n| known(n).made).max().unwrap_or(0);
    let once = resources.iter().filter(|n| r.kept(**n)).fold(0u64, |a, n| a.saturating_add(known(n).made));
    // Only when it could matter is it counted what each element of the drawing uses.
    let mut made = once;
    if largest.saturating_mul(elements).saturating_mul(LINKS.len() as u64) > MAX_MADE {
        let drawing = r.part(r.xml.root_element());
        // What `<use>`s show outside every resource wasn't looked at yet: usvg copies it (and
        // limits that itself), here its links count for each `<use>`.
        let mut all = cost(r, &drawing, &costs);
        for l in drawing.links.iter().filter(|l| !costs.contains_key(&l.to)) {
            if let Some(n) = r.xml.get_node(l.to) {
                all.made = all.made.saturating_add(cost(r, &r.part(n), &costs).made.saturating_mul(l.times));
            }
        }
        made = made.saturating_add(all.made);
    }
    if made > MAX_MADE {
        return Err(SvgError::TooComplex("its masks, patterns, clip paths or filters use one another too many times"));
    }
    Ok(vec![])
}

/// `svg` without the links that make a resource use itself, and how many were taken out.
pub(super) fn mend(svg: &str) -> Result<(Cow<'_, str>, usize), SvgError> {
    if !RESOURCES.iter().any(|t| svg.contains(t)) {
        return Ok((svg.into(), 0));
    }
    let parse = |svg| {
        let options = roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() };
        roxmltree::Document::parse_with_options(svg, options).map_err(|e| SvgError::Parse(e.to_string()))
    };
    let mut edits = Edits::default();
    let count = {
        let xml = parse(svg)?;
        let circles = check(&Reader::new(&xml))?;
        let mut by_element: HashMap<NodeId, HashSet<&str>> = HashMap::new();
        for (by, name) in circles {
            by_element.entry(by).or_default().insert(name);
        }
        for (by, names) in &by_element {
            let Some(n) = xml.get_node(*by) else { continue };
            let mut names: Vec<&str> = names.iter().copied().collect();
            names.sort_unstable();
            if names.contains(&"href") {
                for a in n.attributes().filter(|a| a.name() == "href") {
                    edits.list.push((a.range_value(), String::new()));
                }
            }
            let style: String = names.iter().filter(|n| **n != "href").map(|n| format!("{n}:none !important;")).collect();
            if style.is_empty() {
                continue;
            }
            // Before what the element says itself: usvg takes the first `!important` value.
            match n.attributes().find(|a| a.name() == "style" && a.namespace().is_none()) {
                Some(a) => edits.insert(a.range_value().start, style),
                None => edits.insert(tag_name_end(svg, n), format!(" style=\"{style}\"")),
            }
        }
        by_element.values().map(HashSet::len).sum()
    };
    if count == 0 {
        return Ok((svg.into(), 0));
    }
    let mended = edits.apply(svg);
    // A style sheet can still win (`!important`); and what is left may be too much.
    if check(&Reader::new(&parse(&mended)?))?.is_empty() {
        Ok((mended, count))
    } else {
        Err(SvgError::TooComplex("a mask, pattern, clip path, filter or marker in it uses itself"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn svg(defs: &str, art: &str) -> String {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100" height="100"><defs>{defs}</defs>{art}</svg>"#
        )
    }

    fn mended(s: &str) -> usize {
        mend(s).unwrap().1
    }

    /// `n` masks, each of whose `shapes` shapes uses the next mask.
    fn masks(n: usize, shapes: usize) -> String {
        (0..n)
            .map(|i| {
                format!("<mask id='m{i}'>{}</mask>", format!("<rect width='9' height='9' fill='white' mask='url(#m{})'/>", i + 1).repeat(shapes))
            })
            .collect()
    }

    #[test]
    fn links_that_close_a_circle_are_taken_out() {
        let circles = [
            "<mask id='a'><rect fill='url(#p)'/></mask><pattern id='p'><rect mask='url(#a)'/></pattern>",
            "<clipPath id='a' clip-path='url(#b)'/><clipPath id='b' clip-path='url(#c)'/><clipPath id='c' clip-path='url(#a)'/>",
            // By a style sheet, a style attribute, an inherited fill, a `<use>` and an `href`.
            "<style>.x{mask:url('#a')}</style><mask id='a'><rect fill='url(#p)'/></mask><pattern id='p'><rect class='x'/></pattern>",
            "<g fill='url(#p)'><pattern id='p'><g><rect/></g></pattern></g>",
            "<pattern id='p'><use xlink:href='#s' fill='url(#p)'/></pattern><rect id='s'/>",
            "<mask id='a'><use href='#s'/></mask><g id='s'><rect style='mask: url(#a)'/></g>",
            "<filter id='a'><feImage href='#s'/></filter><g id='s'><rect filter='blur(2px) url(#a)'/></g>",
            "<marker id='a'><path marker='url(#b)'/></marker><marker id='b'><path marker-mid='url(#a)'/></marker>",
            "<pattern id='a' href='#b'/><pattern id='b' href='#c'/><pattern id='c' href='#b'/>",
            // Rules this cascade can't tell the matches of count for every element.
            "<style>rect:first-child{mask:url(#a)}</style><mask id='a'><rect fill='url(#p)'/></mask><pattern id='p'><rect/></pattern>",
        ];
        for c in circles {
            assert!(mended(&svg(c, "")) >= 1, "{c}");
        }
        // The rest of the element stays, and a value that wins by `!important` can't be mended.
        let s = svg("<mask id='a'><g style='mask:url(#a);opacity:.5'><rect/></g></mask>", "");
        assert!(mend(&s).unwrap().0.contains("style='mask:none !important;mask:url(#a);opacity:.5'"));
        let s = svg("<style>rect{mask:url(#a)!important}</style><mask id='a'><rect/></mask>", "");
        assert!(matches!(mend(&s), Err(SvgError::TooComplex(_))));
    }

    #[test]
    fn resources_without_a_circle_stay_as_they_are() {
        let plain = [
            "<mask id='a'><rect fill='url(#p)'/></mask><pattern id='p'><rect clip-path='url(#c)'/></pattern><clipPath id='c'><rect/></clipPath>",
            // Its own fill wins over the inherited one.
            "<g fill='url(#p)'><pattern id='p'><rect fill='red'/></pattern></g>",
            "<pattern id='p'><rect fill='url(#p)' style='fill:red'/></pattern>",
        ];
        for p in plain {
            let s = svg(p, "<rect mask='url(#a)'/>");
            assert!(matches!(mend(&s).unwrap(), (Cow::Borrowed(_), 0)), "{p}");
        }
        // Many objects with one clip path each, and a big pattern used often but made once.
        let many = "<rect clip-path='url(#c)' fill='url(#p)'/>".repeat(20_000);
        let dots = "<circle r='1'/>".repeat(300);
        let defs = format!("<clipPath id='c'><rect/></clipPath><pattern id='p' patternUnits='userSpaceOnUse'>{dots}</pattern>");
        assert_eq!(mended(&svg(&defs, &many)), 0);
    }

    #[test]
    fn too_much_art_and_too_deep_chains_are_refused() {
        let used = "<rect mask='url(#m0)'/>";
        assert_eq!(mended(&svg(&masks(10, 2), used)), 0);
        for defs in [masks(24, 2), masks(8, 8)] {
            let e = mend(&svg(&defs, used)).unwrap_err().to_string();
            assert!(e.contains("too many times"), "{e}");
        }
        // Each fine alone, but used by very many objects.
        assert!(mend(&svg(&masks(10, 2), &used.repeat(3000))).is_err());
        let e = mend(&svg(&masks(5000, 1), used)).unwrap_err().to_string();
        assert!(e.contains("too deep"), "{e}");
    }
}
