# Pathfinder clipping regions

> **Last reviewed:** 2026-12-15 · **Last updated:** 2026-12-15 · **Status:** verified locally

[#8102](https://github.com/storytold/vectorcraft/pull/8102) makes destructive Pathfinder use the geometry visible through clipping masks. Nested masks intersect, compound holes and even-odd rules survive, and mask paths add no operands. A group selected with other shape-mode objects contributes its visible union and topmost visible paint. Hidden operands retain their stacking positions where Intersect, Minus Front, Minus Back or Crop needs an empty shape. Fully hidden Divide selections give a clear error; existing empty-output refusal preserves the original document.

Crop accepts a single selected group with at least two operand shapes and excludes the entire first-child mask subtree from that count. The local open-Divide prerequisite reuses the existing Live Paint/Shape Builder planar map. Unfilled open paths cut visible regions without supplying their own fill; filled open contours keep their implicit closing edge. Requests above the existing 4096-segment capacity or maps that cannot be built are refused without editing the source. Clipped cutters use bounded derivative-based sampling and bisection; very narrow intervals between samples can still be missed, especially at the 4096-sample cap. Legacy eraser callers retain their original 24-sample behavior.

Layer-root selection, document fields and closed-only Pathfinder algorithms are unchanged. Clipping layers are exercised inside selected ordinary groups. Group masks use supported imported native hierarchies; Make Clipping Mask is not broadened. Live Pathfinder effects, newer Compound Shape/Trap systems and precision preferences remain outside this adaptation.

Eighteen regression functions cover all ten operations, mask types and fill rules, visible paint ownership, empty/hidden operands, invalid handles, open cuts, history and bounded error handling. Seven original runtime examples fail before and pass after, using explicit straight-polygon area/bounds and face-count oracles plus byte-identical expected PNGs. Eight native cases, including single-group Crop with a literal 2500-point-squared expected area, verify exact Undo/Redo and save/close/disk reopen; available app screenshots and CPU art are inspected. All eight CI gates, normal native app/CLI and actual web builds pass. Fresh supplied-AI results are compared exactly with the frozen old CLI; private bytes, decoded data and art remain outside repository evidence. Source pins, limits and before/after performance observations are in the [audit](upstream-pathfinder-clipping-2026-12-15.json). Scores and hour estimates are unchanged. No upload.

## Revision history

| Date | Change |
|---|---|
| 2026-12-15 | Adapted destructive Pathfinder clipping and required bounded open-Divide prerequisites with source, history and native persistence checks. |
