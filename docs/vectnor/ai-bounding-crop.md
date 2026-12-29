# Editable AI artwork with a Bounding Box crop

> **Last reviewed:** 2026-12-15 · **Last updated:** 2026-12-15 · **Status:** verified locally

[#11533](https://github.com/storytold/vectorcraft/pull/11533) fixes single-artboard AI/AI-template imports where choosing Bounding Box rejected otherwise valid editing data. Vectnor now keeps the original PDF page frame, checks the declared and native artboard dimensions against it, compares artwork against that uncropped page, then applies the requested crop. Editable paths beyond the page remain in their original layers. A failed comparison retains the cropped PDF fallback.

The adaptation uses Vectnor's current monolithic PDF importer and import-owned AI cache. Normal native-first AI opening stays independent of its optional PDF drawing. Explicit page, layer and editing-data choices keep their meaning; existing text ownership, original-frame recovery and outline behavior are retained. No document schema, dependency, asset, font or UI language change is introduced.

Two pre-fix engine regressions fail while a separate control passes. Four new regression functions cover retained layer trees/IDs, AIT, shifted editing coordinates, page/PDF options, stale dimensions, changed artwork, damaged private data, rotated page metadata and multi-page exclusion. The mutated-AI property test also exercises Bounding Box. Seven original runtime fixtures compare exact trees, literal crop rectangles and PNGs; native checks edit a retained pasteboard path, verify Undo/Redo and actual save/close/disk reopen. Available native screenshots and CPU artwork are inspected.

All eight CI gates, normal native app/CLI and actual WASM builds pass. The supplied AI's complete inspected nodes, linked stories, paragraph styles, Document Setup, warnings and both artboard PNGs remain exactly equal, without ignored fields; its source is untouched and its private content stays outside repository evidence. [Pinned source, verification and performance observations](upstream-ai-bounding-crop-2026-12-15.json). No upload.

This scope does not add multi-artboard crop recovery, the separate Windows drag-and-drop case, complex mask recovery or AI editing-data export. Existing artwork-comparison tolerances and broader real-file gaps remain. Scores and hour estimates are unchanged.

## Revision history

| Date | Change |
|---|---|
| 2026-12-15 | Adapted original-page validation before Bounding Box output cropping, retaining editable pasteboard art and verified fallback behavior. |
