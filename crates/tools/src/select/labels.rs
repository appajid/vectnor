//! Smart Guide readouts outside the normal Selection hit. No hit tolerances change.
use vectnor_doc::{Node, NodeKind, hit};
use vectnor_geom::{Point, hit::fill_contains};

use super::{HOVER_REACH, ToolContext};

type Label = (Point, &'static str);

/// Search topmost first, bounding work on dense paths and repeated cover checks.
pub(super) fn nearby(cx: &ToolContext, p: Point) -> Option<Label> {
    let mut search = Search { cx, p, reach: cx.tol(HOVER_REACH), anchors: 20_000, probes: 16 };
    if let Some(scope) = cx.isolation {
        return search.visit(cx.doc.node(scope)?, cx.outline);
    }
    cx.doc
        .layers
        .iter()
        .rev()
        .filter(|layer| cx.doc.pattern_edit.as_ref().is_none_or(|edit| edit.layer == layer.id))
        .find_map(|layer| search.visit(layer, cx.outline))
}

struct Search<'a> {
    cx: &'a ToolContext<'a>,
    p: Point,
    reach: f64,
    anchors: usize,
    probes: usize,
}

impl Search<'_> {
    fn visit(&mut self, node: &Node, outline: bool) -> Option<Label> {
        if self.probes == 0 || !node.visible || node.locked || node.is_template() {
            return None;
        }
        let outline = outline || matches!(node.kind, NodeKind::Layer { preview: false, .. });
        // The local hit model lacks evaluated effect outlines. Don't invent an
        // extra hit for a source point that may have moved in Preview.
        if !outline
            && (node.appearance.effects.iter().any(|e| e.visible)
                || node.appearance.items.iter().any(|i| i.visible() && i.effects().iter().any(|e| e.visible)))
        {
            return None;
        }
        if matches!(
            node.kind,
            NodeKind::Layer { .. }
                | NodeKind::Group { .. }
                | NodeKind::Compound { .. }
                | NodeKind::Blend { .. }
                | NodeKind::Envelope { editing: true, .. }
        ) {
            let skip = usize::from(node.shaper.is_some() || node.clips());
            return node.children()?.iter().skip(skip).rev().find_map(|c| self.visit(c, outline));
        }
        let NodeKind::Path { path, rule, guide: false, .. } = &node.kind else { return None };
        let bounds = path.control_bounds()?;
        if !bounds.inflate(self.reach, self.reach).contains(self.p) {
            return None;
        }
        let mut closest = None;
        let mut distance = self.reach;
        for (_, _, a) in path.anchors().take(self.anchors) {
            self.anchors -= 1;
            let d = a.p.distance(self.p);
            if d <= distance && (closest.is_none() || d < distance) && self.visible(node, a.p) {
                distance = d;
                closest = Some(a.p);
            }
        }
        if let Some(q) = closest {
            return Some((q, "anchor"));
        }
        if outline
            || self.cx.path_only
            || !path.is_closed()
            || node.appearance.items.iter().any(|i| i.visible() && i.is_fill() && !i.paint().is_none())
            || !node.appearance.items.iter().any(|i| i.visible() && !i.is_fill() && !i.paint().is_none())
        {
            return None;
        }
        let center = if self.cx.preview_bounds { node.visual_bounds()? } else { node.geometric_bounds()? }.center();
        (center.distance(self.p) <= self.reach && fill_contains(&path.to_bezpath(), *rule, self.p) && self.visible(node, center))
            .then_some((center, "center"))
    }

    /// A clip must admit the actual point, even when the pointer is just outside it.
    /// Compare tree paths in paint order so a lower object cannot hide a lone point.
    fn visible(&mut self, node: &Node, q: Point) -> bool {
        if self.probes == 0 {
            return false;
        }
        self.probes -= 1;
        let doc = self.cx.doc;
        let Some(chain) = doc.ancestry(node.id) else { return false };
        for id in chain {
            if let Some(parent) = doc.node(id)
                && parent.clips()
                && let Some(mask) = parent.children().and_then(|children| children.first())
                && !mask
                    .clip_shapes(Some(&|n| {
                        let frame = vectnor_geom::shapes::rectangle(n.geometric_bounds()?);
                        Some(Node::path(n.id, frame, Default::default()))
                    }))
                    .iter()
                    .any(|(path, rule)| fill_contains(path, *rule, q) || vectnor_geom::hit::stroke_contains(path, 0.0, 1e-7, q))
            {
                return false;
            }
        }
        let opt = hit::HitOptions { tol: 0.0, path_only: false, ..self.cx.hit_options() };
        hit::hit_test(doc, q, opt).is_none_or(|h| h.leaf == node.id || doc.index_path(h.leaf) <= doc.index_path(node.id))
    }
}
