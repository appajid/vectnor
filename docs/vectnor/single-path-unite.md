# Single-path Pathfinder Unite

[#11663](https://github.com/storytold/vectorcraft/pull/11663) enables Unite for a single path or compound. The current engine already normalizes their overlapping contours, but the panel required two objects. The local adaptation uses one minimum-operand helper for Shape Modes, Pathfinders and panel-menu Repeat. Unite, Divide and Outline accept one operand; other operations require two. A lone object contributes its actual engine shapes, including nested groups/layers; empty containers, images, guides and clipping paths do not count.

Buttons continue to execute the existing engine commands and record the last successful panel operation. The one-operand disabled hint is accurate. Existing geometry, Undo and saved document fields are unchanged. The newer upstream compound-shape mode/Alt-click framework and global Repeat command are not introduced; the current panel’s existing limits remain. No new assets, fonts, dependencies or interface translations.

Original headless tests exercise the actual button on a multi-contour path and a compound, exact Undo, eligible-object counting, successful Repeat Unite, and an unavailable two-operand Repeat. Native visual/input and build evidence is recorded in the [pinned audit](upstream-single-path-unite-2026-12-14.json). Scores and hours are unchanged.

## Local verification

All eight CI gates pass (5570 tests, four existing ignored); normal native app/CLI and actual web WASM builds pass. Actual native single-path and compound button clicks, menu Repeat, exact Undo/Redo and `.vcnr` reopen checks pass; own-app screenshots inspected. The CLI is byte-identical to the preceding Telugu correction, retaining its exact supplied-AI and Indic proof. Local app bundle matches the tested binary. Catalog:25 adapted/237 pending. No upload.
