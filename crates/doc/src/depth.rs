//! How deep objects may nest, and how deep symbols and patterns may draw one another.
//!
//! The tree is walked by recursion everywhere (drawing, bounds, hit tests, saving, exporting), so
//! an endless or very deep one overflows the stack: an abort no guard catches. A symbol holding an
//! instance of itself (directly or through others) and a pattern painted with itself draw without
//! end. The engine refuses an edit that would make either ([`Document::nests_too_deep`],
//! [`Document::draws_itself`]); files are brought within the limits as they are read
//! ([`Document::limit_nesting`]).
//!
//! The approach follows Vectorcraft's `depth.rs` (#1852, #5064; MIT OR Apache-2.0).

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use vectnor_color::Paint;

use crate::{Document, Node, NodeKind, swatches};

/// The deepest an object may be: a top-level layer is 1 deep, what it holds 2, and so on (the art
/// of an opacity mask is one deeper than the object it masks). A symbol's or pattern's art counts
/// from 1 again. A native file writes three levels of JSON for each.
pub const MAX_DEPTH: usize = 64;

/// The deepest a symbol's or pattern's art may be drawn, the art of the symbols and patterns it
/// uses counted under the objects that use them.
pub const MAX_DRAWN_DEPTH: usize = 128;

/// A symbol (`false`) or a pattern (`true`) by name: what art draws by name.
type Def<'a> = (bool, &'a str);

/// What [`Document::limit_nesting`] had to change, as warnings.
fn merged_note() -> String {
    format!("objects nested more than {MAX_DEPTH} deep were merged into the group around them")
}

fn circle_note() -> String {
    format!("symbols and patterns drawn inside themselves, or more than {MAX_DRAWN_DEPTH} deep, were left out there")
}

/// Is anything in `now` (each `depth` deep), the art of opacity masks included, deeper than
/// [`MAX_DEPTH`]? Without recursion: the trees may be of any depth. With `before` (the same list
/// before an edit, within the limit) only what the edit changed is looked at.
fn deeper(now: &[Arc<Node>], before: Option<&[Arc<Node>]>, depth: usize) -> bool {
    type Pending<'a> = Vec<(&'a Node, Option<&'a Node>, usize)>;
    fn push<'a>(stack: &mut Pending<'a>, now: &'a [Arc<Node>], before: Option<&'a [Arc<Node>]>, depth: usize) {
        for (i, n) in now.iter().enumerate() {
            let was = before.and_then(|b| b.get(i));
            if !was.is_some_and(|w| Arc::ptr_eq(w, n)) {
                stack.push((n, was.map(|w| &**w), depth));
            }
        }
    }
    let mut stack = vec![];
    push(&mut stack, now, before, depth);
    while let Some((n, was, d)) = stack.pop() {
        if d > MAX_DEPTH {
            return true;
        }
        if let Some(ch) = n.children() {
            push(&mut stack, ch, was.and_then(Node::children).map(Vec::as_slice), d + 1);
        }
        if let Some(m) = &n.mask {
            let was = was.and_then(|w| w.mask.as_ref()).map(|m| std::slice::from_ref(&m.art));
            push(&mut stack, std::slice::from_ref(&m.art), was, d + 1);
        }
    }
    false
}

/// Bring `nodes` (each `depth` deep) within [`MAX_DEPTH`]: a container at the limit is replaced by
/// the objects in it, hidden or locked as they were (a compound path by one path of its contours);
/// its clipping path and an opacity mask too deep go. Recurses no deeper than the limit.
fn limit(nodes: &mut Vec<Arc<Node>>, depth: usize) -> bool {
    if !deeper(nodes, None, depth) {
        return false;
    }
    let mut out = Vec::with_capacity(nodes.len());
    // What is left to look at, the next one last.
    let mut left: Vec<Arc<Node>> = std::mem::take(nodes);
    left.reverse();
    while let Some(mut a) = left.pop() {
        if !deeper(std::slice::from_ref(&a), None, depth) {
            out.push(a);
            continue;
        }
        let n = Arc::make_mut(&mut a);
        if n.mask.as_ref().is_some_and(|m| deeper(std::slice::from_ref(&m.art), None, depth + 1)) {
            n.mask = None;
        }
        if n.children().is_none_or(Vec::is_empty) {
            out.push(a);
            continue;
        }
        if depth < MAX_DEPTH {
            if let Some(ch) = n.children_mut() {
                limit(ch, depth + 1);
            }
            out.push(a);
            continue;
        }
        if let NodeKind::Compound { children, .. } = &n.kind
            && children.iter().all(|c| c.path_data().is_some())
            && let Some((path, rule, _)) = crate::blend::node_path(n)
        {
            n.kind = NodeKind::Path { path, rule, live: None, clipping: false, guide: false };
            out.push(a);
            continue;
        }
        let clips = matches!(n.kind, NodeKind::Group { clip: true, .. } | NodeKind::Layer { clip: true, .. });
        let (visible, locked, opacity) = (n.visible, n.locked, n.opacity);
        let mut held = n.children_mut().map(std::mem::take).unwrap_or_default();
        if clips && !held.is_empty() {
            held.remove(0);
        }
        let alone = held.len() == 1;
        for c in &mut held {
            // The opacity of a group of several objects isn't the opacity of each: it goes.
            if !visible || locked || (alone && opacity != 1.0) {
                let c = Arc::make_mut(c);
                c.visible &= visible;
                c.locked |= locked;
                if alone {
                    c.opacity *= opacity;
                }
            }
        }
        // What it held takes its place, and is looked at in its turn.
        left.extend(held.into_iter().rev());
    }
    *nodes = out;
    true
}

/// What `n` itself draws by name: the symbol it is an instance of, those in its text, and the
/// patterns that paint it.
fn uses(n: &Node) -> impl Iterator<Item = Def<'_>> {
    let symbol = match &n.kind {
        NodeKind::SymbolInstance { symbol, .. } => Some(symbol.as_str()),
        _ => None,
    };
    let runs = match &n.kind {
        NodeKind::Text(t) => t.runs.as_slice(),
        _ => &[],
    };
    let inline = runs.iter().filter_map(|r| r.inline.as_ref()).map(|i| i.symbol.as_str());
    let patterns = swatches::node_paints(n).filter_map(|p| match p {
        Paint::Pattern { pattern, .. } => Some((true, pattern.as_str())),
        _ => None,
    });
    symbol.into_iter().chain(inline).map(|s| (false, s)).chain(patterns)
}

/// Everything in `art`, the art of masks included, with how deep it is, without recursion.
fn each<'a>(art: impl Iterator<Item = &'a Arc<Node>>, f: &mut impl FnMut(&'a Node, usize)) {
    let mut stack: Vec<(&Node, usize)> = art.map(|n| (&**n, 1)).collect();
    while let Some((n, d)) = stack.pop() {
        f(n, d);
        stack.extend(n.children().into_iter().flatten().map(|c| (&**c, d + 1)));
        stack.extend(n.mask.iter().map(|m| (&*m.art, d + 1)));
    }
}

/// How deep a symbol's or pattern's own art is, and what it uses with the deepest use of each.
type Own<'a> = (usize, Vec<(Def<'a>, usize)>);

/// The uses to leave out so no symbol or pattern of `d` draws itself or deeper than
/// [`MAX_DRAWN_DEPTH`]: by the definition whose art holds them. Without recursion: they may use one
/// another in a chain of any length.
fn endless(d: &Document) -> HashMap<Def<'_>, HashSet<Def<'_>>> {
    let mut own: HashMap<Def, Own> = HashMap::new();
    let symbols = d.symbols.iter().map(|s| ((false, s.name.as_str()), std::slice::from_ref(&s.art)));
    for (def, art) in symbols.chain(d.patterns.iter().map(|p| ((true, p.name.as_str()), p.art.as_slice()))) {
        let (mut deepest, mut used) = (0, HashMap::<Def, usize>::new());
        each(art.iter(), &mut |n, depth| {
            deepest = deepest.max(depth);
            for u in uses(n) {
                let at = used.entry(u).or_default();
                *at = (*at).max(depth);
            }
        });
        let mut used: Vec<_> = used.into_iter().collect();
        // What is left out doesn't depend on the order of the hash map.
        used.sort_unstable();
        // The first of a name is the one drawn.
        own.entry(def).or_insert((deepest, used));
    }
    let mut out: HashMap<Def, HashSet<Def>> = HashMap::new();
    // How deep each is drawn once it is known; `None` while it is being worked out.
    let mut heights: HashMap<Def, Option<usize>> = HashMap::new();
    let mut names: Vec<Def> = own.keys().copied().collect();
    names.sort_unstable();
    for start in names {
        if heights.contains_key(&start) {
            continue;
        }
        heights.insert(start, None);
        // (definition, how many of its uses were looked at)
        let mut path = vec![(start, 0)];
        while let Some((def, at)) = path.last_mut() {
            let (def, i) = (*def, *at);
            let Some((deepest, used)) = own.get(&def) else {
                path.pop();
                continue;
            };
            if let Some((u, _)) = used.get(i) {
                *at += 1;
                match heights.get(u) {
                    // Being worked out: it holds this one.
                    Some(None) => {
                        out.entry(def).or_default().insert(*u);
                    }
                    None if own.contains_key(u) => {
                        heights.insert(*u, None);
                        path.push((*u, 0));
                    }
                    _ => {}
                }
                continue;
            }
            let mut height = *deepest;
            for (u, depth) in used {
                let Some(Some(h)) = heights.get(u) else { continue };
                if depth + h > MAX_DRAWN_DEPTH {
                    out.entry(def).or_default().insert(*u);
                } else {
                    height = height.max(depth + h);
                }
            }
            heights.insert(def, Some(height));
            path.pop();
        }
    }
    out
}

/// Take the uses `drop` out of `art`: an instance becomes an empty group, a pattern paint none, and
/// a graphic in text shows nothing.
fn leave_out(art: &mut Arc<Node>, drop: &HashSet<(bool, String)>) {
    let holds = |n: &Node| uses(n).any(|(pattern, name)| drop.contains(&(pattern, name.to_string())));
    let mut any = false;
    each(std::iter::once(&*art), &mut |n, _| any |= holds(n));
    if !any {
        return;
    }
    let n = Arc::make_mut(art);
    if holds(n) {
        let gone = |name: &String| drop.contains(&(false, name.clone()));
        match &mut n.kind {
            NodeKind::SymbolInstance { symbol, .. } if gone(symbol) => n.kind = NodeKind::Group { children: vec![], clip: false },
            NodeKind::Text(t) => {
                for i in t.runs.iter_mut().filter_map(|r| r.inline.as_mut()).filter(|i| gone(&i.symbol)) {
                    i.symbol = String::new();
                }
            }
            _ => {}
        }
        for p in swatches::node_paints_mut(n) {
            if matches!(p, Paint::Pattern { pattern, .. } if drop.contains(&(true, pattern.clone()))) {
                *p = Paint::None;
            }
        }
    }
    // No deeper than MAX_DEPTH: the art was limited first.
    for c in n.children_mut().into_iter().flatten() {
        leave_out(c, drop);
    }
    if let Some(m) = &mut n.mask {
        leave_out(&mut m.art, drop);
    }
}

impl Document {
    /// Is anything in the layers, symbols or patterns deeper than [`MAX_DEPTH`]? With `before` (this
    /// document before an edit, within the limit) only what changed is looked at.
    pub fn nests_too_deep(&self, before: Option<&Document>) -> bool {
        deeper(&self.layers, before.map(|b| b.layers.as_slice()), 1)
            || self.symbols.iter().enumerate().any(|(i, s)| {
                let was = before.and_then(|b| b.symbols.get(i)).map(|s| std::slice::from_ref(&s.art));
                deeper(std::slice::from_ref(&s.art), was, 1)
            })
            || self.patterns.iter().enumerate().any(|(i, p)| deeper(&p.art, before.and_then(|b| b.patterns.get(i)).map(|p| p.art.as_slice()), 1))
    }

    /// Does a symbol or a pattern draw itself (its art holds an instance of it, or is painted with
    /// it, directly or through others), or are they drawn deeper in one another than
    /// [`MAX_DRAWN_DEPTH`]? `false` without looking when `before` (this document before an edit,
    /// where none did) has the same ones.
    pub fn draws_itself(&self, before: Option<&Document>) -> bool {
        let same = before.is_some_and(|b| {
            b.symbols.len() == self.symbols.len()
                && b.patterns.len() == self.patterns.len()
                && b.symbols.iter().zip(&self.symbols).all(|(a, b)| Arc::ptr_eq(&a.art, &b.art) && a.name == b.name)
                && b.patterns
                    .iter()
                    .zip(&self.patterns)
                    .all(|(a, b)| a.name == b.name && a.art.len() == b.art.len() && a.art.iter().zip(&b.art).all(|(a, b)| Arc::ptr_eq(a, b)))
        });
        !same && !endless(self).is_empty()
    }

    /// Would symbol `name` draw itself with `art` as its art: does `art` hold an instance of it,
    /// directly or through other symbols and patterns?
    pub fn art_draws_symbol(&self, art: &Node, name: &str) -> bool {
        let art = Arc::new(art.clone());
        let (mut todo, mut seen): (Vec<Def>, HashSet<Def>) = (vec![], HashSet::new());
        each(std::iter::once(&art), &mut |n, _| todo.extend(uses(n)));
        while let Some(def) = todo.pop() {
            if def == (false, name) {
                return true;
            }
            if !seen.insert(def) {
                continue;
            }
            let held: &[Arc<Node>] = match def {
                (false, s) => self.symbols.iter().find(|x| x.name == s).map_or(&[], |x| std::slice::from_ref(&x.art)),
                (true, p) => self.patterns.iter().find(|x| x.name == p).map_or(&[], |x| &x.art),
            };
            each(held.iter(), &mut |n, _| todo.extend(uses(n)));
        }
        false
    }

    /// Bring a document read from a file within the limits: objects nested deeper than
    /// [`MAX_DEPTH`] are merged into the group around them, and what makes a symbol or pattern draw
    /// itself is left out. Returns what was changed, as warnings.
    pub fn limit_nesting(&mut self) -> Vec<String> {
        let mut notes = vec![];
        if self.nests_too_deep(None) {
            limit(&mut self.layers, 1);
            for s in &mut self.symbols {
                // The art of a symbol stays one object.
                let mut art = vec![s.art.clone()];
                if limit(&mut art, 1)
                    && let Some(one) = art.pop()
                {
                    s.art = one;
                }
            }
            for p in &mut self.patterns {
                limit(&mut p.art, 1);
            }
            notes.push(merged_note());
        }
        let out: HashMap<(bool, String), HashSet<(bool, String)>> = endless(self)
            .into_iter()
            .map(|((pattern, name), used)| ((pattern, name.to_string()), used.into_iter().map(|(p, n)| (p, n.to_string())).collect()))
            .collect();
        if !out.is_empty() {
            for s in &mut self.symbols {
                if let Some(drop) = out.get(&(false, s.name.clone())) {
                    leave_out(&mut s.art, drop);
                }
            }
            for p in &mut self.patterns {
                if let Some(drop) = out.get(&(true, p.name.clone())) {
                    p.art.iter_mut().for_each(|a| leave_out(a, drop));
                }
            }
            notes.push(circle_note());
        }
        notes
    }
}

#[cfg(test)]
mod tests {
    use vectnor_geom::{Affine, FillRule, Rect, shapes};

    use super::*;
    use crate::{NodeId, Symbol};

    fn rect(id: u64) -> Node {
        Node::new(
            NodeId(id),
            NodeKind::Path {
                path: shapes::rectangle(Rect::new(0.0, 0.0, 9.0, 9.0)),
                rule: FillRule::NonZero,
                live: None,
                clipping: false,
                guide: false,
            },
        )
    }

    fn instance(id: u64, symbol: &str) -> Node {
        Node::new(NodeId(id), NodeKind::SymbolInstance { symbol: symbol.into(), xf: Affine::IDENTITY })
    }

    /// A rectangle in `n` groups on a layer (so `n` + 2 deep).
    fn nested(n: u64) -> Document {
        let mut d = Document::new(100.0, 100.0);
        let mut art = rect(1000);
        for i in 0..n {
            art = Node::group(NodeId(2000 + i), vec![Arc::new(art)]);
        }
        let layer = d.layers[0].id;
        d.insert(Some(layer), 0, art).unwrap();
        d
    }

    fn symbols(list: &[(&str, &[&str])]) -> Document {
        let mut d = Document::new(100.0, 100.0);
        let mut id = 5000;
        for (name, used) in list {
            let mut held = vec![Arc::new(rect(id))];
            for u in *used {
                id += 1;
                held.push(Arc::new(instance(id, u)));
            }
            d.symbols.push(Symbol { name: name.to_string(), art: Arc::new(Node::group(NodeId(id + 1), held)) });
            id += 10;
        }
        d
    }

    #[test]
    fn objects_past_the_limit_are_merged_into_the_group_around_them() {
        let top = MAX_DEPTH as u64 - 2;
        let mut d = nested(top);
        assert!(!d.nests_too_deep(None) && d.limit_nesting().is_empty(), "at the limit nothing changes");
        for n in [top + 1, 5000] {
            let mut d = nested(n);
            assert!(d.nests_too_deep(None));
            assert_eq!(d.limit_nesting(), [merged_note()]);
            assert!(!d.nests_too_deep(None));
            assert!(d.node(NodeId(1000)).is_some(), "the art stays");
            assert!(d.limit_nesting().is_empty());
        }
    }

    #[test]
    fn only_what_an_edit_changed_is_looked_at() {
        let before = nested(3);
        let mut after = before.clone();
        after.insert(Some(NodeId(2000)), 0, rect(9000)).unwrap();
        assert!(!after.nests_too_deep(Some(&before)));
        let deep = nested(MAX_DEPTH as u64).layers[0].children().unwrap()[0].clone();
        after.insert(Some(NodeId(2000)), 0, (*deep).clone()).unwrap();
        assert!(after.nests_too_deep(Some(&before)));
    }

    #[test]
    fn symbols_that_draw_themselves_are_found_and_mended() {
        // Sharing isn't a circle.
        let mut d = symbols(&[("A", &["B", "C"]), ("B", &["C"]), ("C", &[])]);
        assert!(!d.draws_itself(None) && d.limit_nesting().is_empty());
        assert!(d.art_draws_symbol(&instance(1, "A"), "C") && !d.art_draws_symbol(&instance(1, "B"), "A"));
        for circle in [&[("A", &["A"] as &[&str])] as &[(&str, &[&str])], &[("A", &["B"]), ("B", &["C"]), ("C", &["A"])]] {
            let mut d = symbols(circle);
            assert!(d.draws_itself(None));
            assert_eq!(d.limit_nesting(), [circle_note()]);
            assert!(!d.draws_itself(None));
            let left: usize = d
                .symbols
                .iter()
                .map(|s| s.art.children().unwrap().iter().filter(|c| matches!(c.kind, NodeKind::SymbolInstance { .. })).count())
                .sum();
            assert_eq!(left, circle.len() - 1, "one instance goes");
        }
        // A long chain draws too deep, though nothing is in a circle.
        let names: Vec<String> = (0..500).map(|i| format!("S{i:03}")).collect();
        let used: Vec<Vec<&str>> = (0..500).map(|i| names.get(i + 1).map(String::as_str).into_iter().collect()).collect();
        let list: Vec<(&str, &[&str])> = names.iter().zip(&used).map(|(n, u)| (n.as_str(), u.as_slice())).collect();
        let mut d = symbols(&list);
        assert!(d.draws_itself(None));
        assert_eq!(d.limit_nesting(), [circle_note()]);
        assert!(!d.draws_itself(None));
    }
}
