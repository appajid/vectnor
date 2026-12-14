//! Compound path transparency and opacity-mask ownership.

use serde_json::{Value, json};
use vectnor_color::{BlendMode, Paint};
use vectnor_doc::Knockout;

use crate::*;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap()
}

fn rect(s: &mut Session, x: f64) -> NodeId {
    NodeId(run(s, "shape.rectangle", json!({"x": x, "y": 0, "width": 40, "height": 40}))["id"].as_u64().unwrap())
}

/// A compound path of two black rectangles and a loose black rectangle → (compound, members, loose).
fn compound() -> (Session, NodeId, Vec<NodeId>, NodeId) {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"width": 200, "height": 100}));
    let (a, b) = (rect(&mut s, 0.0), rect(&mut s, 10.0));
    run(&mut s, "select.set", json!({"ids": [a.0, b.0]}));
    run(&mut s, "object.compoundPath.make", json!({}));
    let compound = s.doc().unwrap().selection.objects[0];
    let loose = rect(&mut s, 100.0);
    run(&mut s, "paint.setFill", json!({"color": "#000000", "ids": [compound.0, loose.0]}));
    run(&mut s, "paint.setStroke", json!({"color": "#000000", "ids": [compound.0, loose.0]}));
    let doc = &s.doc().unwrap().doc;
    let members: Vec<NodeId> = doc.node(compound).unwrap().children().into_iter().flatten().map(|m| m.id).collect();
    assert_eq!(members.len(), 2);
    (s, compound, members, loose)
}

/// The hex of `id`'s own top fill (`fill`) or stroke, `None` when it has none or it isn't solid.
fn paint(s: &Session, id: NodeId, fill: bool) -> Option<String> {
    match s.doc().unwrap().doc.node(id).unwrap().appearance.paint_at(None, fill)? {
        Paint::Solid { color, .. } => Some(color.to_hex()),
        _ => None,
    }
}

fn solid(hex: &str) -> Option<String> {
    Some(hex.to_string())
}

/// The opacity, blend mode, Isolate Blending, Knockout Group and Knockout Shape of `id`.
fn transparency(s: &Session, id: NodeId) -> (f32, BlendMode, bool, Knockout, bool) {
    let n = s.doc().unwrap().doc.node(id).unwrap();
    (n.opacity, n.blend, n.isolate, n.knockout, n.knockout_shape)
}

/// The id and the clip and invert settings of `id`'s opacity mask, `None` when it has none.
fn mask(s: &Session, id: NodeId) -> Option<(NodeId, bool, bool)> {
    let n = s.doc().unwrap().doc.node(id).unwrap();
    n.mask.as_deref().map(|m| (m.art.id, m.clip, m.invert))
}

/// An opacity mask made from a new rectangle for `id`, with Invert Mask on → the mask art's id.
fn give_mask(s: &mut Session, id: NodeId) -> NodeId {
    let art = rect(s, 5.0);
    run(s, "select.set", json!({"ids": [id.0, art.0]}));
    run(s, "transparency.makeOpacityMask", json!({}));
    run(s, "transparency.setOpacityMask", json!({"ids": [id.0], "invert": true}));
    art
}

#[test]
fn release_gives_each_path_the_compound_paths_transparency() {
    let (mut s, compound, members, _) = compound();
    let set = json!({"ids": [compound.0], "opacity": 50, "blend": "multiply", "isolate": true, "knockout": "on", "knockoutShape": true});
    run(&mut s, "object.setProps", set);
    run(&mut s, "select.set", json!({"ids": [compound.0]}));
    run(&mut s, "object.compoundPath.release", json!({}));
    let released = s.doc().unwrap().selection.objects.clone();
    assert_eq!(released, members);
    for id in released {
        assert_eq!(transparency(&s, id), (0.5, BlendMode::Multiply, true, Knockout::On, true), "path {id:?}");
        assert_eq!(paint(&s, id, true), solid("#000000"));
    }
}

#[test]
fn release_gives_each_path_the_compound_paths_opacity_mask() {
    let (mut s, compound, members, _) = compound();
    let art = give_mask(&mut s, compound);
    run(&mut s, "select.set", json!({"ids": [compound.0]}));
    run(&mut s, "object.compoundPath.release", json!({}));
    // The mask art is in document coordinates, so each path masked by it draws as its part of the
    // masked compound path did. The first path keeps the art; the others get copies with ids of
    // their own, since stored art is in the document once.
    let masks: Vec<_> = members.iter().map(|id| mask(&s, *id)).collect();
    assert_eq!(masks[0], Some((art, true, true)));
    let (copy, clip, invert) = masks[1].unwrap();
    assert!((clip, invert) == (true, true) && copy != art, "{masks:?}");
    let geometry = |id: NodeId, art: NodeId| {
        let n = s.doc().unwrap().doc.node(id).unwrap();
        let m = n.mask.as_deref().unwrap();
        assert_eq!(m.art.id, art);
        m.art.geometric_bounds()
    };
    assert_eq!(geometry(members[0], art), geometry(members[1], copy));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(mask(&s, compound), Some((art, true, true)), "one undo step gives the compound path its mask back");
}

#[test]
fn make_takes_the_backmost_objects_transparency_and_release_gives_it_back() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"width": 200, "height": 100}));
    let (back, front) = (rect(&mut s, 0.0), rect(&mut s, 10.0));
    run(&mut s, "object.setProps", json!({"ids": [back.0], "opacity": 50, "blend": "screen", "knockout": "off"}));
    run(&mut s, "object.setProps", json!({"ids": [front.0], "opacity": 80}));
    run(&mut s, "select.set", json!({"ids": [back.0, front.0]}));
    let compound = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
    assert_eq!(transparency(&s, compound), (0.5, BlendMode::Screen, false, Knockout::Off, false));
    run(&mut s, "object.compoundPath.release", json!({}));
    for id in [back, front] {
        assert_eq!(transparency(&s, id), (0.5, BlendMode::Screen, false, Knockout::Off, false), "path {id:?}");
    }
}

#[test]
fn make_takes_the_backmost_objects_opacity_mask() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"width": 200, "height": 100}));
    let (back, front) = (rect(&mut s, 0.0), rect(&mut s, 10.0));
    let art = give_mask(&mut s, back);
    run(&mut s, "select.set", json!({"ids": [back.0, front.0]}));
    let compound = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
    assert_eq!(mask(&s, compound), Some((art, true, true)));
    // The backmost path gives its mask to the compound path rather than keeping a second one.
    assert_eq!(mask(&s, back), None);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(mask(&s, back), Some((art, true, true)), "one undo step gives the path its mask back");
}

#[test]
fn make_from_a_group_takes_the_groups_transparency() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"width": 200, "height": 100}));
    let (back, front) = (rect(&mut s, 0.0), rect(&mut s, 10.0));
    run(&mut s, "object.setProps", json!({"ids": [back.0], "opacity": 80}));
    run(&mut s, "select.set", json!({"ids": [back.0, front.0]}));
    let group = NodeId(run(&mut s, "object.group", json!({}))["id"].as_u64().unwrap());
    run(&mut s, "object.setProps", json!({"ids": [group.0], "opacity": 50, "blend": "multiply"}));
    let art = give_mask(&mut s, group);
    run(&mut s, "select.set", json!({"ids": [group.0]}));
    let compound = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
    // The group's 50% applied to the backmost path's 80%.
    assert_eq!(transparency(&s, compound), (0.4, BlendMode::Multiply, false, Knockout::Neutral, false));
    assert_eq!(mask(&s, compound), Some((art, true, true)));
}

#[test]
fn release_of_an_unmasked_compound_path_keeps_a_front_paths_own_mask() {
    let mut s = Session::new();
    run(&mut s, "file.new", json!({"width": 200, "height": 100}));
    let (back, front) = (rect(&mut s, 0.0), rect(&mut s, 10.0));
    let art = give_mask(&mut s, front);
    run(&mut s, "select.set", json!({"ids": [back.0, front.0]}));
    let compound = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
    assert_eq!(mask(&s, compound), None);
    run(&mut s, "select.set", json!({"ids": [compound.0]}));
    run(&mut s, "object.compoundPath.release", json!({}));
    assert_eq!(mask(&s, front), Some((art, true, true)));
    assert_eq!(mask(&s, back), None);
}

fn assert_unique_owned_ids(s: &Session) {
    fn collect(n: &vectnor_doc::Node, seen: &mut std::collections::HashSet<NodeId>) {
        assert!(seen.insert(n.id), "duplicate stored node id {:?}", n.id);
        for child in n.children().into_iter().flatten() {
            collect(child, seen);
        }
        if let Some(mask) = &n.mask {
            collect(&mask.art, seen);
        }
    }
    let mut seen = std::collections::HashSet::new();
    for layer in &s.doc().unwrap().doc.layers {
        collect(layer, &mut seen);
    }
}

#[test]
fn copied_compound_member_keeps_parent_paint_transparency_and_unique_mask_ids() {
    for gradient in [false, true] {
        let (mut s, parent, members, _) = compound();
        if gradient {
            run(
                &mut s,
                "paint.setFill",
                json!({"ids": [parent.0], "gradient": {"kind": "linear", "stops": [
                    {"offset": 0, "color": "#ff0000"}, {"offset": 1, "color": "#0000ff"}
                ]}}),
            );
        }
        let art = give_mask(&mut s, parent);
        run(
            &mut s,
            "object.setProps",
            json!({"ids": [parent.0], "opacity": 30, "blend": "screen", "isolate": true, "knockout": "on", "knockoutShape": true}),
        );
        let original_parent = s.doc().unwrap().doc.node(parent).unwrap().clone();
        let mut expected_paint = original_parent.appearance.clone();
        if gradient {
            expected_paint.pin_gradients(original_parent.geometric_bounds().unwrap());
        }
        run(&mut s, "select.set", json!({"ids": [members[0].0]}));
        let before = s.doc().unwrap().doc.clone();
        run(&mut s, "edit.copy", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *before, "Copy does not alter the source");
        run(&mut s, "edit.pasteInPlace", json!({}));
        let pasted = s.doc().unwrap().selection.objects[0];
        let n = s.doc().unwrap().doc.node(pasted).unwrap();
        assert!(matches!(n.kind, NodeKind::Path { .. }), "only the selected member is copied");
        assert_eq!(n.appearance, expected_paint, "the parent's fitted gradient stays in its original bounds");
        assert_eq!(transparency(&s, pasted), (0.3, BlendMode::Screen, true, Knockout::On, true));
        let m = n.mask.as_ref().unwrap();
        assert!(m.invert && m.clip);
        assert_ne!(m.art.id, art);
        assert_eq!(s.doc().unwrap().doc.node(parent).unwrap(), &original_parent);
        assert_unique_owned_ids(&s);
        let after = s.doc().unwrap().doc.clone();
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *before);
        run(&mut s, "edit.redo", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *after);
    }
}

#[test]
fn compound_make_uses_backmost_paint_inside_groups_in_paint_order() {
    for grouped in [false, true] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({}));
        let back = rect(&mut s, 0.0);
        run(&mut s, "paint.setFill", json!({"color": "#ff0000"}));
        let front = rect(&mut s, 100.0);
        run(&mut s, "paint.setFill", json!({"color": "#0000ff"}));
        run(&mut s, "select.set", json!({"ids": [front.0, back.0]}));
        if grouped {
            run(&mut s, "object.group", json!({}));
        }
        let before = s.doc().unwrap().doc.clone();
        let out = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
        assert_eq!(paint(&s, out, true), solid("#ff0000"));
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *before);
    }
}

#[test]
fn compound_make_combines_nested_group_transparency_without_overriding_member_values() {
    for own_values in [false, true] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({}));
        let back = rect(&mut s, 0.0);
        run(
            &mut s,
            "object.setProps",
            json!({"opacity": 80, "blend": if own_values { "screen" } else { "normal" }, "knockout": if own_values { "off" } else { "neutral" }}),
        );
        let own_mask = own_values.then(|| give_mask(&mut s, back));
        let front = rect(&mut s, 100.0);
        run(&mut s, "select.set", json!({"ids": [back.0, front.0]}));
        let inner = NodeId(run(&mut s, "object.group", json!({}))["id"].as_u64().unwrap());
        run(&mut s, "object.setProps", json!({"ids": [inner.0], "opacity": 50, "blend": "multiply", "isolate": true, "knockout": "on"}));
        let inherited_mask = give_mask(&mut s, inner);
        run(&mut s, "select.set", json!({"ids": [inner.0]}));
        let outer = NodeId(run(&mut s, "object.group", json!({}))["id"].as_u64().unwrap());
        run(&mut s, "object.setProps", json!({"ids": [outer.0], "opacity": 25, "blend": "difference", "knockoutShape": true}));
        let before = s.doc().unwrap().doc.clone();
        let compound = NodeId(run(&mut s, "object.compoundPath.make", json!({}))["id"].as_u64().unwrap());
        let values = transparency(&s, compound);
        assert!((values.0 - 0.1).abs() < 1e-6);
        assert_eq!(
            (values.1, values.2, values.3, values.4),
            (if own_values { BlendMode::Screen } else { BlendMode::Multiply }, true, if own_values { Knockout::Off } else { Knockout::On }, true)
        );
        assert_eq!(mask(&s, compound).unwrap().0, own_mask.unwrap_or(inherited_mask));
        assert!(mask(&s, back).is_none(), "the path hands its effective mask to the compound");
        assert_unique_owned_ids(&s);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *before);
    }
}

#[test]
fn compound_make_rejects_unsupported_group_members_without_losing_editable_content() {
    for with_path in [false, true] {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({}));
        let mut ids = Vec::new();
        if with_path {
            ids.push(rect(&mut s, 0.0));
        }
        ids.push(NodeId(run(&mut s, "text.create", json!({"text": "Editable source", "x": 0, "y": 80}))["id"].as_u64().unwrap()));
        run(&mut s, "select.set", json!({"ids": ids.iter().map(|id| id.0).collect::<Vec<_>>()}));
        run(&mut s, "object.group", json!({}));
        let before = s.doc().unwrap().doc.clone();
        let selection = s.doc().unwrap().selection.clone();
        let history = s.doc().unwrap().history.undo.len();
        assert!(s.execute("object.compoundPath.make", &json!({})).is_err());
        assert_eq!(*s.doc().unwrap().doc, *before);
        assert_eq!(s.doc().unwrap().selection, selection);
        assert_eq!(s.doc().unwrap().history.undo.len(), history);
        run(&mut s, "object.compoundPath.release", json!({}));
        assert_eq!(*s.doc().unwrap().doc, *before);
        assert_eq!(s.doc().unwrap().selection, selection);
        assert_eq!(s.doc().unwrap().history.undo.len(), history);
    }
}
