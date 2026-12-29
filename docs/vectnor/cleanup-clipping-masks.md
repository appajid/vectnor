# Clean Up clipping masks

> **Last reviewed:** 2026-12-15 · **Last updated:** 2026-12-15 · **Status:** verified locally

[#9793](https://github.com/storytold/vectorcraft/pull/9793) protects the complete clipping-mask subtree during Object › Path › Clean Up. The current first child of a clipping group or layer defines its mask, so the walk skips it before inspecting its node kind. Compound members, groups used as masks, stray mask points and blank text masks remain intact. Ordinary stray points, unpainted objects and empty text outside that subtree still follow the selected options.

The existing `Node::clips` API covers both groups and layers. No newer marked-mask model, geometry algorithm, document field, dependency, font, asset or interface translation is added. Scores and hour estimates are unchanged. The exact upstream copyright wording is restored in the existing licence records.

Two regressions cover 56 protected-only combinations and four mixed-junk cases. Complete documents, mask subtrees, selection and history are checked; ordinary removal remains one exact Undo/Redo step. Eight original native-format runtime fixtures check exact source equality after removing only the three ordinary junk nodes, plus unchanged PNGs. Six cases fail before the fix; all eight pass after.

All eight CI gates and normal native app/CLI plus actual web WASM builds pass. Native command checks verify group and layer cases, Undo/Redo, save, close, reload from disk and exact artwork. App screenshots, when available, and CPU artwork are inspected. The supplied AI’s inspect/nodes/styles/threads/warnings and both artboard PNGs match the frozen previous CLI exactly, with the source unchanged. Supplied bytes, decoded dumps and artwork remain outside the repository. [Pinned audit](upstream-cleanup-clipping-masks-2026-12-15.json). No GitHub upload.

## Revision history

| Date | Change |
|---|---|
| 2026-12-15 | Adapted #9793 to the existing first-child group/layer mask model; source, history, native persistence and builds verified. |
