# Font previews keep the original linked-frame selection

> **Last reviewed:** 2026-12-16 · **Last updated:** 2026-12-16 · **Status:** verified locally

[#11599](https://github.com/storytold/vectorcraft/pull/11599) corrects repeated font previews over selected text that reaches a linked frame's end. A wider preview can move selected characters into the next frame. Vectnor now reads the next preview's original range from the same interaction snapshot the command edits. The selected sample, committed style and mixed family/style fields use that document too. Other Type-tool range reads keep their live-document behavior.

The local adaptation uses the existing FontPick/context preview state and shared selected-story traversal. Hover and arrow previews, cancel, choosing a family, one-step undo, standalone UTF-8 ranges and existing collapsed-caret behavior are covered. Newer upstream wheel-preview/EditEvent controls are absent and remain separate work; this scope adds no wheel system, document schema, dependency, font, asset or UI language version.

Three actual pre-fix regressions fail while a standalone Telugu-joiner control passes. Six regression functions cover partial reflow, a whole selected word moving into its successor, stable samples/committed style/mixed fields, live versus preview range scope, caret targeting and exact cancel/pick/undo. The unchanged native app independently reproduced missed bytes 97–115 of selection 58–116. Native menu input after the fix matches a literal whole-range document and PNG generated with the frozen old CLI; prefix/suffix and unrelated Indic text stay exact. Cancel, one Undo/Redo and actual save/close/disk reopen of nodes, threads and pixels pass. Own native screenshots and CPU art are inspected.

All eight CI gates, normal native app/CLI and actual WASM builds pass. The supplied AI's full inspected nodes, linked stories, paragraph styles, Document Setup, warnings and both artboard PNGs remain exactly equal without ignored fields; its original source is untouched. Private supplied bytes and artwork stay outside repository evidence. [Pinned source and verification](upstream-font-preview-range-2026-12-16.json). No upload.

This corrects UI snapshot reads; renderer, file format and geometry pipelines are unchanged. No performance improvement or broader typography parity is claimed. Scores and hours remain unchanged.

## Revision history

| Date | Change |
|---|---|
| 2026-12-16 | Adapted snapshot-based font-preview range, sample and committed mixed-field reads to the current FontPick model. |
