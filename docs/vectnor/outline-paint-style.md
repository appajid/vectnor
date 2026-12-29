# Pathfinder Outline appearance

[#7956](https://github.com/storytold/vectorcraft/pull/7956) fixes layer appearance lost when live Pathfinder Outline turns faces into stroked edges. The local adaptation also fixes the existing destructive panel command, using one shared stroke-construction helper.

Each 1 pt edge takes the top visible non-None fill’s paint, opacity, blend mode and overprint. With no such fill it takes the top visible painted stroke of positive width. Hidden/None fills and hidden/zero-width strokes are skipped; zero-opacity layers keep their zero opacity. Object opacity and blend remain independent. The edge’s default stroke geometry stays unchanged, and evaluating a live effect does not modify its source.

Upstream also changes the newer Hard Mix, Soft Mix and Trap implementations. Those systems are absent locally and remain prerequisite work; these changes are not claimed. The catalog records the supported Outline adaptation. Other Pathfinder operations and appearance-panel proxies keep their semantics. The fill-to-edge choice is Vectnor’s existing rule; scores and hour estimates are unchanged. No document field, dependency, font, asset or UI translation is added.

Two regressions cover source layer selection, metadata, node transparency, open geometry, live/command agreement, source nonmutation and exact Undo/Redo. Eight original runtime cases compare live and destructive results against literal expected paint attributes assigned using the frozen previous CLI; live Expand Appearance must render identically too. Native command checks verify source Undo/Redo, expansion, save, close and reload from disk. No OS pointer/keyboard input is claimed.

The [pinned audit](upstream-outline-paint-style-2026-12-14.json) records all eight CI gates, native/web builds, before/after performance observations, exact supplied-AI comparison and local bundle hashes. Supplied document bytes, dumps and artwork stay outside the repository. No GitHub upload.
