# Compound path transparency and mask ownership

> **Last reviewed:** 2026-12-15 · **Last updated:** 2026-12-15 · **Status:** verified locally

[#10189](https://github.com/storytold/vectorcraft/pull/10189) preserves object transparency and opacity masks during Make and Release Compound Path. Make takes the effective backmost path or compound’s paint and transparency. Nested groups multiply opacity; blend, knockout and mask use the source’s fallback rules, with isolation and knockout shape combined. The chosen path hands its mask to the compound, keeping stored mask art unique. Unsupported nonpath group contents are refused without losing editable text.

Release gives each member the compound’s opacity, blend mode, isolation, knockout, knockout shape and opacity mask. When the compound has no mask, a member keeps its own. Later copies of a shared mask receive fresh IDs throughout nested mask art. Non-compound selections remain intact.

Required local clipboard prerequisites let fully selected compound members Copy or Cut with their parent’s appearance, fill rule, transparency and mask. Fitted gradients stay in the parent’s original bounds. Cut removes the same member that Copy preserves and retains unselected siblings. Pasted nodes and their nested masks receive independent IDs; the standalone clipboard layer is placed above every owned mask node. Original source objects remain unchanged by Copy.

The existing partial-anchor clipboard model, contour winding and true-Compound-only Release scope are retained; newer segment selection and multi-subpath Release systems are not introduced or claimed. No document field, dependency, font, asset or interface translation is added. Scores and hour estimates are unchanged.

Eleven new test functions plus the strengthened existing Cut regression cover inheritance, overrides, source ownership, fitted gradients, nested masks and exact Undo/Redo. Eight original native-format examples compare explicit expected paint/masks and byte-identical PNGs; only fresh Node.id values are omitted from those semantic tree comparisons, with uniqueness checked separately. Seven examples fail before; an existing own-mask case remains a control. Native command checks cover all four operations, Undo/Redo and actual close/reload from disk. CPU artwork and available app screenshots are inspected.

All eight CI gates and normal native app/CLI plus actual web builds pass. The supplied AI is compared sequentially against the unchanged frozen old CLI, exactly without canonicalization: inspect, full root nodes, styles, linked threads, warnings and both artboard PNGs are unchanged, and its original bytes remain untouched. The initial AI capture differs from a fresh run of the same unchanged old binary in text/font data and pixels; its cause is unassigned. Fresh old/new results are exact; this does not establish temporal importer/font determinism. Both captures remain private. Supplied bytes, decoded dumps and artwork stay outside repository evidence. Before/after performance observations and remaining budget limits are recorded in the [pinned audit](upstream-compound-transparency-2026-12-15.json). No GitHub upload.

## Revision history

| Date | Change |
|---|---|
| 2026-12-15 | Adapted #10189 with current compound/clipboard ownership prerequisites, source and history preservation, native persistence and builds. |
