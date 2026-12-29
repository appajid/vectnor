# Suitable upstream PR candidates — 2026-12-11

The complete recommendation list from this review contains **262 suitable PR candidates**. Thirty-three catalog scopes have since been adapted locally, leaving **229 pending**: **204 merged upstream** and **25 open proposals**. It includes useful work whose supporting systems are not yet implemented in Vectnor.

The date-partitioned scan returned **4,851 distinct PR metadata records** updated from November 11 through December 11, plus separately checked older foundation/deferred PRs. Metadata suitability is not a source-code approval: seven immutable postimages were verified for the earlier three fixes, followed by 22 postimages for this eight-scope AI/Indic batch. Remaining candidates need a source/dependency/behavior check before implementation.

English UI, Indic document text, original AI text frames/linked stories, `.vcnr`, developer identity and Contributors/Models remain requirements. Interface translation catalogs, community controls, vendor assets, paid/hosted AI services and closed-unmerged proposals are excluded. Do not auto-grow original AI text frames merely to hide overflow.

Priority: **P1** = strongest correctness/workflow value; **P2** = important feature/performance work or dependency chains; **P3** = useful later additions. These are priorities, not effort estimates.

Pending priorities: P1 **76**, P2 **127**, P3 **26**. Source patches stay local unless the owner asks for upload.

## Already adapted in this round

| PR | Result |
|---|---|
| [#11450](https://github.com/storytold/vectorcraft/pull/11450) | Direct AI paragraph-sheet references resolve through bounded inheritance; no new named-style catalog. |
| [#11584](https://github.com/storytold/vectorcraft/pull/11584) | EPS zero-opacity object/appearance handling; the newer legacy AI writer portion remains outside this adaptation. |
| [#11681](https://github.com/storytold/vectorcraft/pull/11681) | Replace Spine availability shares execution eligibility; the newer no-spine model is absent. |

Full source/test audit: [UPSTREAM_AUDIT.md](UPSTREAM_AUDIT.md) and [pinned snapshot](upstream-audit-2026-12-11.json).

## AI text/frame and Indic batch — implemented locally

Eight reviewed scopes: [#10152](https://github.com/storytold/vectorcraft/pull/10152), [#10206](https://github.com/storytold/vectorcraft/pull/10206), [#7735](https://github.com/storytold/vectorcraft/pull/7735), [#2182](https://github.com/storytold/vectorcraft/pull/2182), [#2948](https://github.com/storytold/vectorcraft/pull/2948), [#6500](https://github.com/storytold/vectorcraft/pull/6500), [#6928](https://github.com/storytold/vectorcraft/pull/6928), [#10962](https://github.com/storytold/vectorcraft/pull/10962).

[Compatibility details, source hashes and verification](upstream-ai-indic-2026-12-11.json). The pending list below excludes them. #10152 is an open proposal adapted independently. The import cache/ownership batch followed on December 12 (below). Named paragraph styles/source scaling followed on December 12; the joined-cluster/caret batch follows below.

## Named paragraph styles/source scaling — 2026-12-12

[#10327](https://github.com/storytold/vectorcraft/pull/10327) and [#11082](https://github.com/storytold/vectorcraft/pull/11082) are adapted locally. Named definitions, explicit associations, overrides and source-scaled spacing share the existing style commands. [Pinned source and compatibility limits](upstream-paragraph-styles-2026-12-12.json). That batch brought the implemented count to ten, with 252 pending at that point.

## Ligature carets/joined text — 2026-12-12

[#5225](https://github.com/storytold/vectorcraft/pull/5225), [#6084](https://github.com/storytold/vectorcraft/pull/6084) and [#6565](https://github.com/storytold/vectorcraft/pull/6565) are adapted locally with their feature-value, glyph-query and persistence prerequisites. All eight CI gates pass: 5,463 tests, zero failures, four existing ignored tests. Native/web builds and exact owned-AI artboard/node/thread comparisons pass. [Pinned source, scope and verification](upstream-joined-text-2026-12-12.json).

Appaji Ambarisha requested implementation of the full 262-item shortlist, including missing prerequisites, on December 12. At that point thirteen catalog scopes were implemented and 249 remained pending. Work remains local. The import/cache and vertical-control batches followed below.

## Indic PDF glyph fidelity — 2026-12-12

[#6906](https://github.com/storytold/vectorcraft/pull/6906) and [#6957](https://github.com/storytold/vectorcraft/pull/6957) are adapted locally: horizontal zero-advance marks stay with their line, and source glyph outlines preserve appearance when mapped Indic text would differ. Stroke, alpha, blending and mask grouping are preserved conservatively. Thirteen regressions and all eight CI gates pass (5480 tests, 4 existing ignored). Native AI frame/story recovery remains independent. [Pinned audit](upstream-pdf-indic-2026-12-12.json), [scope and limits](pdf-indic-fidelity.md). That batch brought the implemented count to fifteen, with 247 pending at that point. Embedded fonts followed below.

## Embedded font preservation — 2026-12-12

[#4569](https://github.com/storytold/vectorcraft/pull/4569) is adapted locally with document-owned glyph programs, source spacing, native/clipboard/placement resources, edit/undo behavior, embedding flags and missing-font reporting. All eight CI gates pass (5509 tests, 4 existing ignored). [Scope and limits](embedded-font-preservation.md), [pinned audit](upstream-embedded-fonts-2026-12-12.json). That batch brought the implemented count to sixteen, with 246 pending at that point. Work stays local.

## AI import caching and text ownership — 2026-12-12

[#8262](https://github.com/storytold/vectorcraft/pull/8262) and [#8379](https://github.com/storytold/vectorcraft/pull/8379) are adapted locally. One import owns its decoded editing data and cached text, including failed reads, across native attempts and page-assisted original-frame recovery. Stories, defaults and frames move out of the parsed tree. All eight CI gates pass (5519 tests, 4 existing ignored). [Scope and compatibility](ai-import-text-cache.md), [pinned audit](upstream-ai-import-cache-2026-12-12.json). That batch brought the implemented count to eighteen, with 244 pending at that point. No upload.

## Vertical text controls and horizontal ligatures — 2026-12-13

[#6480](https://github.com/storytold/vectorcraft/pull/6480) is adapted locally with manual Tate-chu-yoko blocks and offsets, upright Roman point/area text, cluster placement, command validation, named-style resets and native persistence. Horizontal ligatures ignore vertical-only settings; line breakers retain manual blocks. [Scope and limits](vertical-text-controls.md), [pinned audit](upstream-vertical-controls-2026-12-13.json). All eight CI gates pass (5535 tests, 4 existing ignored), native/web builds, native UI/roundtrip and exact supplied-AI comparisons pass. That batch brought the implemented count to nineteen, with 243 pending at that point. No upload.

## Selected-story panel formatting — 2026-12-13

[#7385](https://github.com/storytold/vectorcraft/pull/7385) is adapted to the current text-thread model. Character, Paragraph, font preview/choice and Tabs edits cover selected stories, including hidden/locked frames; fields read mixed values, resets use one undo step, and explicit command targets/Type ranges retain their existing scope. [Scope and limits](story-wide-formatting.md), [pinned audit](upstream-story-format-2026-12-13.json). All eight CI gates, native/web builds, native panels/undo/reopen and exact supplied-AI comparisons pass. That batch brought the implemented count to twenty, with 242 pending at that point. No upload.

## Empty final-paragraph formatting — 2026-12-13

[#7127](https://github.com/storytold/vectorcraft/pull/7127) preserves paragraph formatting at linked-frame boundaries, including empty successors, competing edits, World-Ready composition, direction, spacing, tabs and no-op/undo behavior. Adapted to current area-text threads; newer path-thread/list systems remain separate. [Scope and limits](thread-boundary-formatting.md), [pinned audit](upstream-thread-boundaries-2026-12-13.json). All eight CI gates, native/web builds, native caret/panel/reopen and exact supplied-AI comparisons pass. That batch brought the adapted count to twenty-one, with 241 pending at that point. No upload.

## Font sample placement — 2026-12-13

[#11674](https://github.com/storytold/vectorcraft/pull/11674) centers the visible ink of font samples within their rows, including unusual ascender/descender metrics. Current bitmap previews clip at native scale without squashing; their existing font-size and coverage policies remain. Newer upstream Retype/Craft UI systems remain separate. [Scope and limits](font-sample-rows.md), [pinned audit](upstream-font-sample-rows-2026-12-13.json). All eight CI gates, native/web builds, native filtered-menu/cancel/reopen checks and exact supplied-AI comparisons pass. That batch brought the adapted count to twenty-two, with 240 pending at that point. No upload.

## Fonts beside an imported document — 2026-12-13

[#9302](https://github.com/storytold/vectorcraft/pull/9302) offers the adjacent Fonts folder before an imported document has a save path. Adapted to existing import-source/session/recovery tracking, including lossless templates. Saved paths take precedence; read roots and search exclusions are retained. The existing button starts a manual search. [Scope and limits](source-font-folder.md), [pinned audit](upstream-source-font-folder-2026-12-13.json). All eight CI gates, native/web builds, native dialog/search/reopen and exact supplied-AI comparisons pass. That batch brought the adapted count to twenty-three, with 239 pending at that point. No upload.

## Grouped compound clipping paths — 2026-12-13

[#8129](https://github.com/storytold/vectorcraft/pull/8129) keeps clipping paths in ordinary groups as the subpaths of their surrounding compound mask. Adapted to the current monolithic reader; fill rules, paint compatibility and standalone-group behavior retained. [Scope and limits](grouped-compound-clips.md), [pinned audit](upstream-grouped-compound-clips-2026-12-13.json). All eight CI gates, native/web builds, grouped/ungrouped pixel comparisons, native subpath edit/undo/reopen and exact supplied-AI checks pass. Twenty-four catalog scopes are adapted; 238 remain pending. No upload.

## Single-path Unite — 2026-12-14

[#11663](https://github.com/storytold/vectorcraft/pull/11663) enables Unite on a lone contributing path or compound and uses each operation’s minimum for Repeat. Existing engine geometry/Undo retained. [Scope and limits](single-path-unite.md), [pinned audit](upstream-single-path-unite-2026-12-14.json). All eight CI gates, native/web builds and actual native button/undo/reopen checks pass. Twenty-five scopes adapted; 237 pending. No upload.

## Middle-click document tabs — 2026-12-14

[#6568](https://github.com/storytold/vectorcraft/pull/6568) closes a tab through the existing save prompt, with local session identity/tool preservation and journal prerequisites. [Scope](middle-click-tabs.md), [pinned audit and native-input qualifications](upstream-middle-click-tabs-2026-12-14.json). All eight CI gates and native/web builds pass; actual Middle/Cancel button, Telugu continuity and replay regressions pass headlessly. Explicit native source/view/reopen commands and fresh exact supplied-AI comparison pass. Twenty-six scopes adapted;236 pending. No upload.

## Pathfinder Outline appearance — 2026-12-14

[#7956](https://github.com/storytold/vectorcraft/pull/7956): live and destructive Outline retain fill/stroke transparency, blend and overprint. Newer Mix/Trap systems remain absent. [Scope](outline-paint-style.md), [pinned verification](upstream-outline-paint-style-2026-12-14.json). All eight CI gates and native/web builds pass, including literal paint oracles, source/Undo, close/reopen and fresh exact supplied-AI comparison. Twenty-seven scopes adapted;235 pending. No upload.

## Clean Up clipping masks — 2026-12-15

[#9793](https://github.com/storytold/vectorcraft/pull/9793) protects entire group/layer clipping-mask subtrees. Ordinary junk removal, exact Undo/Redo and disk reopen remain verified. [Scope](cleanup-clipping-masks.md), [pinned audit](upstream-cleanup-clipping-masks-2026-12-15.json). Full CI/native/web and all eight original source/PNG cases pass; fresh supplied-AI comparison is exact. Twenty-eight scopes adapted;234 pending. No upload.

## Compound transparency and mask ownership — 2026-12-15

[#10189](https://github.com/storytold/vectorcraft/pull/10189): Make/Release preserve effective transparency/masks; current whole-member clipboard and nested-mask identity prerequisites are included. [Scope and retained limits](compound-transparency.md), [pinned verification](upstream-compound-transparency-2026-12-15.json). Full CI/native/web, original source/PNG cases, exact Undo/Redo and disk reload pass; supplied-AI comparison remains strict. Twenty-nine scopes adapted;233 pending. No upload.

## Pathfinder clipping — 2026-12-15

[#8102](https://github.com/storytold/vectorcraft/pull/8102): destructive Pathfinder uses visible clipped geometry, nested masks and visible source paint, with bounded open-Divide prerequisites. [Scope](pathfinder-clipping.md), [pinned verification](upstream-pathfinder-clipping-2026-12-15.json). Full CI/native/web, seven original geometry/PNG cases, exact Undo/Redo and disk reload pass; supplied-AI comparison remains strict. Thirty scopes adapted; 232 pending. No upload.

## Safe document type proportions — 2026-12-15

[#4952](https://github.com/storytold/vectorcraft/pull/4952): shared finite/default/range normalization plus current native save-copy/load boundaries. [Scope](type-proportions-safety.md), [pinned verification](upstream-type-proportions-safety-2026-12-15.json). Six regression functions, full CI/native/web, exact valid controls, native superscript persistence and strict supplied-AI comparison pass. Later AI import/writer work remains separate. Thirty-one scopes adapted; 231 pending. No upload.

## AI Bounding Box crop — 2026-12-15

[#11533](https://github.com/storytold/vectorcraft/pull/11533): validate a single-artboard editing copy against the original page before applying Bounding Box, retaining editable pasteboard paths and cropped-PDF fallback. [Scope](ai-bounding-crop.md), [pinned verification](upstream-ai-bounding-crop-2026-12-15.json). Full CI/native/web, original layer/frame/PNG controls, native path editing/history/disk reopen and strict supplied-AI comparison pass. Thirty-two scopes adapted; 230 pending. No upload.

## Font-preview selection ranges — 2026-12-16

[#11599](https://github.com/storytold/vectorcraft/pull/11599): current hover/arrow previews keep the original range across linked-frame reflow, with stable samples/committed mixed fields. Newer wheel-preview controls remain absent. [Scope](font-preview-range.md), [pinned verification](upstream-font-preview-range-2026-12-16.json). Full CI/native/web, real baseline failures, native menu/cancel/pick/Undo/disk reopen and strict supplied-AI comparisons pass. Thirty-three scopes adapted; 229 pending. No upload.

## Complete pending list

### AI import and editable AI export

**P1 — AI character and paragraph fidelity.** Keep script positioning, stroked type, manual kerning, language and overprint.

Prerequisites: Adapt the ATE and legacy-type models separately; preserve source Unicode.

| PR | Upstream state | Title |
|---|---|---|
| [#11262](https://github.com/storytold/vectorcraft/pull/11262) | Merged | .ai import and save: superscript and subscript come back at the document's proportions | <!-- brand-ok: upstream PR title -->
| [#7226](https://github.com/storytold/vectorcraft/pull/7226) | Merged | PDF/.ai import: legacy type keeps manual kerning, discretionary hyphens and language | <!-- brand-ok: upstream PR title -->
| [#11272](https://github.com/storytold/vectorcraft/pull/11272) | Merged | .ai save and import: type keeps Overprint Stroke | <!-- brand-ok: upstream PR title -->

**P1 — Legacy AI tabs.** Read old-format text tabs without repeating large identical tab lists.

Prerequisites: Add the missing legacy AI type reader; modern ATE tab support already exists locally.

| PR | Upstream state | Title |
|---|---|---|
| [#5811](https://github.com/storytold/vectorcraft/pull/5811) | Merged | .ai import: legacy type keeps its tab stops | <!-- brand-ok: upstream PR title -->
| [#5885](https://github.com/storytold/vectorcraft/pull/5885) | Merged | .ai import: legacy type keeps one copy of tab stops its paragraphs share | <!-- brand-ok: upstream PR title -->

**P1 — Bounding crop and complex clipping.** Improve crop-aware native-art checking and preserve compound, text and opacity masks.

Prerequisites: Port the geometry/comparison chain conservatively; retain original text frames and fallback behavior.

| PR | Upstream state | Title |
|---|---|---|
| [#11537](https://github.com/storytold/vectorcraft/pull/11537) | Open proposal | .ai import: recover deep plain clipping masks with checked geometry | <!-- brand-ok: upstream PR title -->
| [#8107](https://github.com/storytold/vectorcraft/pull/8107) | Merged | .ai import: type that ends a clipping group without a clipping path clips it | <!-- brand-ok: upstream PR title -->
| [#5990](https://github.com/storytold/vectorcraft/pull/5990) | Merged | .ai import: opacity mask art of one object opens as that object | <!-- brand-ok: upstream PR title -->
| [#10022](https://github.com/storytold/vectorcraft/pull/10022) | Open proposal | .ai import: type with an opacity mask keeps its mask | <!-- brand-ok: upstream PR title -->
| [#7783](https://github.com/storytold/vectorcraft/pull/7783) | Merged | .ai editing data: opacity mask art in symbols and pattern tiles keeps live effects | <!-- brand-ok: upstream PR title -->

**P1 — Graphic styles, gradients and patterns.** Keep named style paints and patterns on paths and text.

Prerequisites: Review the newer style/pattern reader against the local mask/pattern recursion limits.

| PR | Upstream state | Title |
|---|---|---|
| [#8240](https://github.com/storytold/vectorcraft/pull/8240) | Merged | .ai import: a path or compound path filled with a pattern through its art style comes in with it | <!-- brand-ok: upstream PR title -->
| [#7046](https://github.com/storytold/vectorcraft/pull/7046) | Merged | .ai import: graphic styles of one paint open with their fill and stroke | <!-- brand-ok: upstream PR title -->
| [#7528](https://github.com/storytold/vectorcraft/pull/7528) | Merged | PDF/.ai import: graphic styles that paint with a named gradient load with it | <!-- brand-ok: upstream PR title -->
| [#6864](https://github.com/storytold/vectorcraft/pull/6864) | Merged | .ai import: type filled or stroked with a pattern keeps its pattern | <!-- brand-ok: upstream PR title -->

**P2 — Text envelopes and warped type.** Keep warped text editable with the correct stroked source box.

Prerequisites: Requires the newer envelope/type ownership and geometry checks.

| PR | Upstream state | Title |
|---|---|---|
| [#6508](https://github.com/storytold/vectorcraft/pull/6508) | Merged | .ai import: warps of type open as mesh envelopes on their saved grid | <!-- brand-ok: upstream PR title -->
| [#6535](https://github.com/storytold/vectorcraft/pull/6535) | Merged | .ai import: stroked type in an envelope maps from its glyphs grown by half its stroke | <!-- brand-ok: upstream PR title -->
| [#6844](https://github.com/storytold/vectorcraft/pull/6844) | Merged | .ai import: type in an envelope is also tried mapped from the box of what it paints | <!-- brand-ok: upstream PR title -->
| [#7146](https://github.com/storytold/vectorcraft/pull/7146) | Merged | .ai and EPS import: envelopes of type stay live where other art differs from the page | <!-- brand-ok: upstream PR title -->

**P2 — Brushes, symbols, graphs and rulers in AI.** Improve fidelity of imported editable vector resources and older AI artboards.

Prerequisites: Adapt resource records and transforms as complete chains; no vendor asset libraries.

| PR | Upstream state | Title |
|---|---|---|
| [#5967](https://github.com/storytold/vectorcraft/pull/5967) | Merged | .ai import: paths with an Art brush open with the brush on their stroke | <!-- brand-ok: upstream PR title -->
| [#7383](https://github.com/storytold/vectorcraft/pull/7383) | Merged | .ai import and save: Art brushes keep None, their width, scale and flips | <!-- brand-ok: upstream PR title -->
| [#7365](https://github.com/storytold/vectorcraft/pull/7365) | Merged | .ai import and save: Scatter brush art comes in turned over, as Art brush art does | <!-- brand-ok: upstream PR title -->
| [#7357](https://github.com/storytold/vectorcraft/pull/7357) | Merged | .ai editing data: Scatter and Art brushes keep their art's opacity masks | <!-- brand-ok: upstream PR title -->
| [#6109](https://github.com/storytold/vectorcraft/pull/6109) | Merged | .ai import: symbol libraries open with their symbols | <!-- brand-ok: upstream PR title -->
| [#7311](https://github.com/storytold/vectorcraft/pull/7311) | Merged | PDF/.ai import: graphs keep their data and settings when their records read whole | <!-- brand-ok: upstream PR title -->
| [#7724](https://github.com/storytold/vectorcraft/pull/7724) | Merged | .ai import: symbol instances in older files are read, so art outside the artboard opens | <!-- brand-ok: upstream PR title -->
| [#7547](https://github.com/storytold/vectorcraft/pull/7547) | Merged | .ai and EPS import: large canvas symbols come in at the file's size | <!-- brand-ok: upstream PR title -->
| [#7743](https://github.com/storytold/vectorcraft/pull/7743) | Merged | .ai import: legacy PostScript .ai files open on their own artboard | <!-- brand-ok: upstream PR title -->
| [#7369](https://github.com/storytold/vectorcraft/pull/7369) | Merged | .ai import: hidden ruler guides open as ruler guides with their own state | <!-- brand-ok: upstream PR title -->

**P1 — Editable AI writer foundation.** Save layers, paths, colors and artboards as native AI editing data.

Prerequisites: A new writer/roundtrip project; this is absent locally and is not a small importer patch.

| PR | Upstream state | Title |
|---|---|---|
| [#4968](https://github.com/storytold/vectorcraft/pull/4968) | Merged | .ai save: write editing data with layers, paths, colors and artboards | <!-- brand-ok: upstream PR title -->

**P2 — AI writer resources.** Roundtrip gradients, patterns, images/links, symbols, variables and brushes.

Prerequisites: Implement and verify the editable AI writer first.

| PR | Upstream state | Title |
|---|---|---|
| [#5771](https://github.com/storytold/vectorcraft/pull/5771) | Merged | .ai save: the editing copy keeps gradients and patterns | <!-- brand-ok: upstream PR title -->
| [#5784](https://github.com/storytold/vectorcraft/pull/5784) | Merged | .ai save: the editing copy keeps images and linked files | <!-- brand-ok: upstream PR title -->
| [#6136](https://github.com/storytold/vectorcraft/pull/6136) | Merged | .ai save: the editing copy keeps symbols and their instances | <!-- brand-ok: upstream PR title -->
| [#6024](https://github.com/storytold/vectorcraft/pull/6024) | Merged | .ai save: the editing copy keeps variables, data sets and bindings | <!-- brand-ok: upstream PR title -->
| [#6904](https://github.com/storytold/vectorcraft/pull/6904) | Merged | .ai save: the editing copy keeps brushes and brushed paths | <!-- brand-ok: upstream PR title -->

**P2 — AI writer live art and text wrap.** Preserve meshes, blends, editable envelope text, graphs and wrapping.

Prerequisites: Depends on the writer and the matching live-art/document models.

| PR | Upstream state | Title |
|---|---|---|
| [#8246](https://github.com/storytold/vectorcraft/pull/8246) | Merged | .ai save: the editing copy keeps gradient meshes | <!-- brand-ok: upstream PR title -->
| [#8289](https://github.com/storytold/vectorcraft/pull/8289) | Merged | .ai save: the editing copy keeps live blends | <!-- brand-ok: upstream PR title -->
| [#7428](https://github.com/storytold/vectorcraft/pull/7428) | Merged | .ai save: type in an envelope stays editable | <!-- brand-ok: upstream PR title -->
| [#7627](https://github.com/storytold/vectorcraft/pull/7627) | Merged | .ai save: live graphs are written as graph records | <!-- brand-ok: upstream PR title -->
| [#7319](https://github.com/storytold/vectorcraft/pull/7319) | Merged | .ai save: the editing copy keeps text wrap Offset and Invert Wrap | <!-- brand-ok: upstream PR title -->
| [#7970](https://github.com/storytold/vectorcraft/pull/7970) | Merged | .ai save: area type wrapped by plain paths, compound paths or groups stays type | <!-- brand-ok: upstream PR title -->
| [#7830](https://github.com/storytold/vectorcraft/pull/7830) | Merged | .ai save: live art written as a group keeps wrapping type by its bounds | <!-- brand-ok: upstream PR title -->

**P2 — AI writer limits, inks and font instances.** Bound editing-data output and preserve spot links, image inks and object metadata.

Prerequisites: Depends on the writer, swatch/font-instance support and bounded resource serialization.

| PR | Upstream state | Title |
|---|---|---|
| [#6220](https://github.com/storytold/vectorcraft/pull/6220) | Merged | .ai save: the editing copy stops at the reader's object limit | <!-- brand-ok: upstream PR title -->
| [#6453](https://github.com/storytold/vectorcraft/pull/6453) | Merged | G9: .ai save names a variable font instance's design space (#6388) | <!-- brand-ok: upstream PR title -->
| [#9796](https://github.com/storytold/vectorcraft/pull/9796) | Merged | .ai save: type in a spot ink keeps its swatch link | <!-- brand-ok: upstream PR title -->
| [#10067](https://github.com/storytold/vectorcraft/pull/10067) | Merged | .ai save: images colorized with a spot ink keep their ink in the editing data | <!-- brand-ok: upstream PR title -->
| [#8028](https://github.com/storytold/vectorcraft/pull/8028) | Merged | .ai save: a cut clipping object keeps its name, opacity mask and visibility variables | <!-- brand-ok: upstream PR title -->

### Indic text, typography and font workflows


**P2 — Shared shaping and plan caches.** Improve consistent shaping, cluster boundaries, caret maps and reuse of outlines/plans.

Prerequisites: A shared-library/font-stack migration; preserve local language-aware shaping and fallback.

| PR | Upstream state | Title |
|---|---|---|
| [#7878](https://github.com/storytold/vectorcraft/pull/7878) | Merged | Use shared contextual run shaping | <!-- brand-ok: upstream PR title -->
| [#7890](https://github.com/storytold/vectorcraft/pull/7890) | Merged | Use shared shaping segment boundaries | <!-- brand-ok: upstream PR title -->
| [#7904](https://github.com/storytold/vectorcraft/pull/7904) | Merged | Use shared ligature caret mapping | <!-- brand-ok: upstream PR title -->
| [#7910](https://github.com/storytold/vectorcraft/pull/7910) | Open proposal | Use shared shaping plan cache | <!-- brand-ok: upstream PR title -->
| [#7877](https://github.com/storytold/vectorcraft/pull/7877) | Merged | Share cached glyph outline drawing | <!-- brand-ok: upstream PR title -->

**P1 — Story-wide text formatting.** Apply formatting, previews and selection across linked frames without losing empty paragraphs.

Prerequisites: Use the local story/range API; verify existing story-wide behavior before changing it.

| PR | Upstream state | Title |
|---|---|---|
| [#7419](https://github.com/storytold/vectorcraft/pull/7419) | Merged | Type: Justification, OpenType, text styles and Convert to Text change every frame of a selected story | <!-- brand-ok: upstream PR title -->
| [#5542](https://github.com/storytold/vectorcraft/pull/5542) | Merged | Type: Select All in a threaded frame selects the whole story | <!-- brand-ok: upstream PR title -->

**P1 — Thread layout and wrap efficiency.** Measure the needed paragraphs and reflow correctly after font-state changes.

Prerequisites: Adapt to local frame ownership, font revision and wrap models.

| PR | Upstream state | Title |
|---|---|---|
| [#7150](https://github.com/storytold/vectorcraft/pull/7150) | Merged | Type: a threaded story measures each frame with the paragraphs it needs | <!-- brand-ok: upstream PR title -->
| [#7231](https://github.com/storytold/vectorcraft/pull/7231) | Merged | Type: threaded paths and frames aligned off the top measure the paragraphs they need | <!-- brand-ok: upstream PR title -->
| [#7259](https://github.com/storytold/vectorcraft/pull/7259) | Merged | Threaded Text: thread edits find frames and threads in one pass | <!-- brand-ok: upstream PR title -->
| [#7279](https://github.com/storytold/vectorcraft/pull/7279) | Merged | Type: threaded type on a path aligned Justify All is measured by paragraphs | <!-- brand-ok: upstream PR title -->
| [#11364](https://github.com/storytold/vectorcraft/pull/11364) | Merged | Type: lay type out again when a state from before a font change comes back, and re-flow threads and text wrap | <!-- brand-ok: upstream PR title -->

**P2 — Paragraph styles, tabs and hyphenation.** Improve paragraph options, style tabs, exception refresh and bounded tab/RTL layout.

Prerequisites: Preserve English UI, local Indic patterns and original imported frame sizes.

| PR | Upstream state | Title |
|---|---|---|
| [#6734](https://github.com/storytold/vectorcraft/pull/6734) | Merged | Paragraph Styles: Style Options edits indents, spacing, composition, hyphenation and justification | <!-- brand-ok: upstream PR title -->
| [#6815](https://github.com/storytold/vectorcraft/pull/6815) | Merged | Paragraph Styles: Style Options edits a style's tab stops | <!-- brand-ok: upstream PR title -->
| [#7390](https://github.com/storytold/vectorcraft/pull/7390) | Merged | Type: hyphenated type lays out again when the hyphenation exceptions change | <!-- brand-ok: upstream PR title -->
| [#6840](https://github.com/storytold/vectorcraft/pull/6840) | Merged | Tabs: the ruler and Repeat Tab stop at 256 tab stops, and a paragraph with more can lose them | <!-- brand-ok: upstream PR title -->
| [#7555](https://github.com/storytold/vectorcraft/pull/7555) | Merged | Type: a tabbed right-to-left line with negative tracking stops reading after a bounded number of breaks | <!-- brand-ok: upstream PR title -->
| [#7610](https://github.com/storytold/vectorcraft/pull/7610) | Merged | Text wrap: an out-of-range or non-number offset is refused | <!-- brand-ok: upstream PR title -->

**P2 — Composite fonts and placed text.** Use character-class fonts consistently in native, linked and placed artwork.

Prerequisites: Requires the missing composite-font definitions and a local/portable font resolution policy.

| PR | Upstream state | Title |
|---|---|---|
| [#6244](https://github.com/storytold/vectorcraft/pull/6244) | Merged | Type: Composite Fonts… sets each class of character in a font of its own | <!-- brand-ok: upstream PR title -->
| [#7770](https://github.com/storytold/vectorcraft/pull/7770) | Merged | Type: composite fonts take custom character sets | <!-- brand-ok: upstream PR title -->
| [#6575](https://github.com/storytold/vectorcraft/pull/6575) | Merged | Type: an opened file flows its threads in its own composite fonts | <!-- brand-ok: upstream PR title -->
| [#10015](https://github.com/storytold/vectorcraft/pull/10015) | Merged | Keep composite fonts when placing native artwork | <!-- brand-ok: upstream PR title -->
| [#10892](https://github.com/storytold/vectorcraft/pull/10892) | Merged | Place: placed type keeps an installed font that shares a composite font's name | <!-- brand-ok: upstream PR title -->

**P1 — Font discovery, refresh and preview.** Reload modified fonts, show available families, align previews and find packaged fonts.

Prerequisites: Fit the older bitmap sample renderer/font catalog; no new bundled font files. #9950 carries #9243.

| PR | Upstream state | Title |
|---|---|---|
| [#11525](https://github.com/storytold/vectorcraft/pull/11525) | Merged | Type: a font file saved again under the same name loads its new version | <!-- brand-ok: upstream PR title -->
| [#11550](https://github.com/storytold/vectorcraft/pull/11550) | Merged | Type: font menus leave out the fonts macOS does not list as available | <!-- brand-ok: upstream PR title -->
| [#11535](https://github.com/storytold/vectorcraft/pull/11535) | Merged | Missing Fonts: offer the package folder beside imported files | <!-- brand-ok: upstream PR title -->
| [#9950](https://github.com/storytold/vectorcraft/pull/9950) | Merged | Missing Fonts: a folder search finds the file of a PostScript name split into family and style (carries #9243) | <!-- brand-ok: upstream PR title -->

**P2 — Text wrap geometry.** Handle selected type, negative offsets and inverse wrapping more accurately.

Prerequisites: Preserve local frame geometry and bounded region calculations.

| PR | Upstream state | Title |
|---|---|---|
| [#10281](https://github.com/storytold/vectorcraft/pull/10281) | Merged | Fix #3211: Text Wrap › Make wraps the area type selected with the object | <!-- brand-ok: upstream PR title -->
| [#7295](https://github.com/storytold/vectorcraft/pull/7295) | Merged | Text Wrap: a negative Offset lets text run into the wrap object | <!-- brand-ok: upstream PR title -->
| [#7561](https://github.com/storytold/vectorcraft/pull/7561) | Merged | Text wrap: Invert Wrap with an offset lets a line use all the room the grown shape holds | <!-- brand-ok: upstream PR title -->
| [#7272](https://github.com/storytold/vectorcraft/pull/7272) | Merged | Text Wrap: Invert Wrap intersects a line's spans in one pass | <!-- brand-ok: upstream PR title -->

**P3 — Optional text productivity.** Improve Smart Punctuation, stylistic sets, path-type alignment and optical margins.

Prerequisites: Check local coverage and keep changes specific to document text, not UI localization.

| PR | Upstream state | Title |
|---|---|---|
| [#7651](https://github.com/storytold/vectorcraft/pull/7651) | Merged | Type: Smart Punctuation replaces ligatures, extra spaces and fractions and reports results | <!-- brand-ok: upstream PR title -->
| [#5447](https://github.com/storytold/vectorcraft/pull/5447) | Merged | Add font-aware OpenType stylistic sets menu | <!-- brand-ok: upstream PR title -->
| [#6717](https://github.com/storytold/vectorcraft/pull/6717) | Merged | Type: Center on Top and Center on Bottom for type on a closed path | <!-- brand-ok: upstream PR title -->
| [#3394](https://github.com/storytold/vectorcraft/pull/3394) | Merged | Type: Optical Margin Alignment hangs punctuation in right-to-left paragraphs | <!-- brand-ok: upstream PR title -->
| [#3310](https://github.com/storytold/vectorcraft/pull/3310) | Merged | Type: Optical Margin Alignment hangs punctuation at the ends of type on a path | <!-- brand-ok: upstream PR title -->

### Other file formats and print exchange

**P2 — CDR reader foundations.** Add a bounded native/shared CDR import path.

Prerequisites: New format project: review the parser/dependency licence and supported versions; #3123 is open.

| PR | Upstream state | Title |
|---|---|---|
| [#3123](https://github.com/storytold/vectorcraft/pull/3123) | Open proposal | CDR.12: add bounded native CorelDRAW import on the current format registry | <!-- brand-ok: upstream PR title -->
| [#8857](https://github.com/storytold/vectorcraft/pull/8857) | Merged | refactor(cdr): use shared craft-cdr from craft-libs | <!-- brand-ok: upstream PR title -->

**P2 — CDR images, clipping warnings and text.** Read CDR bitmaps, report omitted PowerClip art and recover artistic/paragraph text.

Prerequisites: Requires the CDR reader. Text support is currently an open proposal, not local capability.

| PR | Upstream state | Title |
|---|---|---|
| [#11005](https://github.com/storytold/vectorcraft/pull/11005) | Merged | CDR import: bitmaps open as embedded images | <!-- brand-ok: upstream PR title -->
| [#10847](https://github.com/storytold/vectorcraft/pull/10847) | Merged | CDR import: warn that PowerClip frames whose contents were left out open empty | <!-- brand-ok: upstream PR title -->
| [#11689](https://github.com/storytold/vectorcraft/pull/11689) | Open proposal | CDR import: artistic and paragraph text open as type | <!-- brand-ok: upstream PR title -->

**P3 — FreeHand documents.** Open FreeHand 8–11 while protecting existing unsaved artwork on rejection.

Prerequisites: Open proposal requiring a bounded format reader and owned-document/synthetic coverage.

| PR | Upstream state | Title |
|---|---|---|
| [#11518](https://github.com/storytold/vectorcraft/pull/11518) | Open proposal | Open FreeHand 8–11 drawings with bounded desktop reads and preserve unsaved artwork on rejection | <!-- brand-ok: upstream PR title -->

**P2 — DWG read/write and templates.** Read drawings, write supported DWG versions and handle templates/version limits.

Prerequisites: Requires a decoder/encoder integration and honest per-platform availability.

| PR | Upstream state | Title |
|---|---|---|
| [#10802](https://github.com/storytold/vectorcraft/pull/10802) | Merged | File formats: DWG drawings open and place through the DXF reader | <!-- brand-ok: upstream PR title -->
| [#10870](https://github.com/storytold/vectorcraft/pull/10870) | Merged | DWG: export writes the DXF drawing as DWG 2000 to 2018 | <!-- brand-ok: upstream PR title -->
| [#10877](https://github.com/storytold/vectorcraft/pull/10877) | Merged | DWG: .dwt templates and .dws standards files open as DWG drawings | <!-- brand-ok: upstream PR title -->
| [#10946](https://github.com/storytold/vectorcraft/pull/10946) | Merged | DWG import: R12, R13, R14 and 2018 files are tested, and R12 reports its own version | <!-- brand-ok: upstream PR title -->
| [#10947](https://github.com/storytold/vectorcraft/pull/10947) | Merged | DWG import: a drawing of a version the reader skips names its version | <!-- brand-ok: upstream PR title -->

**P2 — CAD entity fidelity.** Preserve external references, hatches, scaled block styling, regions, images and meshes.

Prerequisites: Review as a CAD reader chain, with explicit bounds and missing-resource handling.

| PR | Upstream state | Title |
|---|---|---|
| [#10929](https://github.com/storytold/vectorcraft/pull/10929) | Merged | DXF/DWG import: external references draw the drawings they name | <!-- brand-ok: upstream PR title -->
| [#10917](https://github.com/storytold/vectorcraft/pull/10917) | Merged | DXF/DWG import: pattern hatches keep their pattern and gradient hatches their gradient | <!-- brand-ok: upstream PR title -->
| [#10930](https://github.com/storytold/vectorcraft/pull/10930) | Merged | DXF/DWG import: scaled block inserts scale their dashes and polyline widths | <!-- brand-ok: upstream PR title -->
| [#10897](https://github.com/storytold/vectorcraft/pull/10897) | Merged | DXF/DWG import: REGION entities open as filled paths | <!-- brand-ok: upstream PR title -->
| [#10880](https://github.com/storytold/vectorcraft/pull/10880) | Merged | DXF/DWG import: raster images come in as linked images | <!-- brand-ok: upstream PR title -->
| [#10859](https://github.com/storytold/vectorcraft/pull/10859) | Merged | DXF/DWG import: polyface and polygon meshes come in seen from above | <!-- brand-ok: upstream PR title -->

**P2 — CAD/CNC export behavior.** Improve cutting presets, block references, legacy unit warnings and selection export state.

Prerequisites: Some are small adaptations; others require the newer DXF writer/options model.

| PR | Upstream state | Title |
|---|---|---|
| [#5500](https://github.com/storytold/vectorcraft/pull/5500) | Merged | DXF: a CNC / CAM preset sets the export options for cutting software | <!-- brand-ok: upstream PR title -->
| [#6797](https://github.com/storytold/vectorcraft/pull/6797) | Merged | DXF: export options leave placed images and fill hatches out, and CNC / CAM turns both off | <!-- brand-ok: upstream PR title -->
| [#10873](https://github.com/storytold/vectorcraft/pull/10873) | Merged | DXF export: Always Export Group as Block Reference | <!-- brand-ok: upstream PR title -->
| [#11600](https://github.com/storytold/vectorcraft/pull/11600) | Merged | DXF export: R12 to R14 say that the drawing unit is not recorded | <!-- brand-ok: upstream PR title -->
| [#11118](https://github.com/storytold/vectorcraft/pull/11118) | Merged | Export: Export Selection in DXF, DWG and EPS Options is not remembered | <!-- brand-ok: upstream PR title -->

**P1 — SVG bounds, positions and bidi.** Bound SVG import memory and preserve absolute glyph positions and nested directions.

Prerequisites: Reconcile the older SVG text/chunk model before replacing placement code.

| PR | Upstream state | Title |
|---|---|---|
| [#10303](https://github.com/storytold/vectorcraft/pull/10303) | Merged | SVG import: refuse an SVG the memory can't hold instead of running out | <!-- brand-ok: upstream PR title -->
| [#11588](https://github.com/storytold/vectorcraft/pull/11588) | Merged | SVG import: absolutely placed characters stay on their x when kerning turns pair kerning off | <!-- brand-ok: upstream PR title -->
| [#7496](https://github.com/storytold/vectorcraft/pull/7496) | Merged | SVG import: a nested tspan keeps its direction and unicode-bidi | <!-- brand-ok: upstream PR title -->

**P1 — SVG physical units and clipboard size.** Preserve mm/cm/in/pt sizes and avoid scaling surprises on clipboard/reopen.

Prerequisites: Keep legacy sizing as the default unless an explicit compatible option is chosen; three proposals remain open.

| PR | Upstream state | Title |
|---|---|---|
| [#5450](https://github.com/storytold/vectorcraft/pull/5450) | Merged | Fix #4462: SVG export can write width and height in mm, cm or in | <!-- brand-ok: upstream PR title -->
| [#11282](https://github.com/storytold/vectorcraft/pull/11282) | Merged | Clipboard: copied SVG keeps the size of a millimeter document's art | <!-- brand-ok: upstream PR title -->
| [#11634](https://github.com/storytold/vectorcraft/pull/11634) | Open proposal | SVG export: a document opened from a point-sized SVG saves its size in points | <!-- brand-ok: upstream PR title -->
| [#11661](https://github.com/storytold/vectorcraft/pull/11661) | Open proposal | SVG import: a root size such as 172.8pt keeps its written value | <!-- brand-ok: upstream PR title -->
| [#11543](https://github.com/storytold/vectorcraft/pull/11543) | Open proposal | SVG import: add opt-in standard sizing while keeping legacy default | <!-- brand-ok: upstream PR title -->

**P1 — PDF editable/outlines policy.** Offer an explicit text treatment and retain it through recovery/revert.

Prerequisites: Keep AI native-first behavior independent of a general PDF preference; two proposals are open.

| PR | Upstream state | Title |
|---|---|---|
| [#8739](https://github.com/storytold/vectorcraft/pull/8739) | Merged | PDF import: open or place a PDF's text as outlines (#8717) | <!-- brand-ok: upstream PR title -->
| [#11686](https://github.com/storytold/vectorcraft/pull/11686) | Open proposal | PDF import: Revert, recovery and PDFs with editing data follow PDF Text | <!-- brand-ok: upstream PR title -->
| [#11526](https://github.com/storytold/vectorcraft/pull/11526) | Open proposal | PDF import: extend script checks and preserve editable Arabic/Hebrew | <!-- brand-ok: upstream PR title -->

**P2 — PDF inks, grayscale and separations.** Preserve grayscale/CMYK/spot data and improve print preflight.

Prerequisites: Review color-profile and image-budget prerequisites; separated/indexed plate work is partly open.

| PR | Upstream state | Title |
|---|---|---|
| [#11548](https://github.com/storytold/vectorcraft/pull/11548) | Merged | Fix #11397: a DeviceGray PDF image opens grayscale and is written in DeviceGray again | <!-- brand-ok: upstream PR title -->
| [#11519](https://github.com/storytold/vectorcraft/pull/11519) | Open proposal | Fix #11398: an Indexed PDF image with a CMYK palette keeps its inks, its palette read within the format's limit | <!-- brand-ok: upstream PR title -->
| [#11513](https://github.com/storytold/vectorcraft/pull/11513) | Open proposal | Preserve native separated image plates in PDF export | <!-- brand-ok: upstream PR title -->
| [#7870](https://github.com/storytold/vectorcraft/pull/7870) | Merged | PDF export: Preserve Numbers converts tagged images from their profile | <!-- brand-ok: upstream PR title -->
| [#10922](https://github.com/storytold/vectorcraft/pull/10922) | Merged | Fix #10902: PDF spot images and image masks keep their fill overprint | <!-- brand-ok: upstream PR title -->
| [#11480](https://github.com/storytold/vectorcraft/pull/11480) | Merged | Preflight: warn when a CMYK document's RGB images go into the PDF in RGB | <!-- brand-ok: upstream PR title -->

**P2 — Large-image/data handling and compression.** Speed intermediate PNG storage and handle large editing payloads/images with explicit budgets.

Prerequisites: Do not increase limits blindly; memory-budget work is an open proposal.

| PR | Upstream state | Title |
|---|---|---|
| [#10607](https://github.com/storytold/vectorcraft/pull/10607) | Merged | PDF/EPS/.ai import: store imported images with fast PNG compression | <!-- brand-ok: upstream PR title -->
| [#10613](https://github.com/storytold/vectorcraft/pull/10613) | Merged | EPS export: flattened effect rasters are written with fast PNG compression | <!-- brand-ok: upstream PR title -->
| [#11506](https://github.com/storytold/vectorcraft/pull/11506) | Merged | PDF: a PDF saved with Preserve Editing past 256 MB of editing data reopens | <!-- brand-ok: upstream PR title -->
| [#11635](https://github.com/storytold/vectorcraft/pull/11635) | Open proposal | PDF export: fit large images within one memory budget and report what is left out | <!-- brand-ok: upstream PR title -->

**P3 — Text/RTF/Word opening.** Bring document text into a new vector document for layout work.

Prerequisites: New document-text readers/options; source text must remain editable.

| PR | Upstream state | Title |
|---|---|---|
| [#10874](https://github.com/storytold/vectorcraft/pull/10874) | Merged | Open: text, RTF and Word files open as a new document | <!-- brand-ok: upstream PR title -->

### Saving, recovery, Undo and safety

**P1 — Protect file contents and completed saves.** Protect converted/recovered documents, detect real external changes and close only after a save completes.

Prerequisites: Reconcile with local source-overwrite protection and atomic/confined file writes.

| PR | Upstream state | Title |
|---|---|---|
| [#11308](https://github.com/storytold/vectorcraft/pull/11308) | Merged | Fix #11305: Save on a converted or recovered document asks where to save | <!-- brand-ok: upstream PR title -->
| [#11125](https://github.com/storytold/vectorcraft/pull/11125) | Merged | Save: a copy over the document's own file is no change on disk | <!-- brand-ok: upstream PR title -->
| [#10944](https://github.com/storytold/vectorcraft/pull/10944) | Merged | Fix #10734: Save asks about a changed file only when its bytes changed | <!-- brand-ok: upstream PR title -->
| [#10719](https://github.com/storytold/vectorcraft/pull/10719) | Merged | Save: a checked save opens an existing file without creating one | <!-- brand-ok: upstream PR title -->
| [#10579](https://github.com/storytold/vectorcraft/pull/10579) | Merged | Save: a checked save refuses a folder moved outside the write root | <!-- brand-ok: upstream PR title -->
| [#11603](https://github.com/storytold/vectorcraft/pull/11603) | Open proposal | Close: Save in the close prompt closes only a document whose file was written | <!-- brand-ok: upstream PR title -->

**P1 — Multi-instance recovery integrity.** Keep linked-file warnings and avoid recovery races or stale cross-process cleanup.

Prerequisites: Fit the existing recovery storage/locking model; monotonic web locks need browser verification.

| PR | Upstream state | Title |
|---|---|---|
| [#7393](https://github.com/storytold/vectorcraft/pull/7393) | Merged | Recovery: restoring documents keeps their linked-file lines and warnings | <!-- brand-ok: upstream PR title -->
| [#6710](https://github.com/storytold/vectorcraft/pull/6710) | Merged | Data Recovery: saving no longer fails when another running copy tidies the new area | <!-- brand-ok: upstream PR title -->
| [#6828](https://github.com/storytold/vectorcraft/pull/6828) | Merged | Data Recovery: another app leaves a copy alone until its app writes it again | <!-- brand-ok: upstream PR title -->
| [#6766](https://github.com/storytold/vectorcraft/pull/6766) | Merged | Data Recovery: a running app locks its area again when the lock file is removed | <!-- brand-ok: upstream PR title -->
| [#6851](https://github.com/storytold/vectorcraft/pull/6851) | Merged | Data Recovery: restore and discard act on copies kept by an area they already hold | <!-- brand-ok: upstream PR title -->
| [#7445](https://github.com/storytold/vectorcraft/pull/7445) | Merged | Web: Data Recovery's lock snapshots use the monotonic clock | <!-- brand-ok: upstream PR title -->

**P1 — Undo during focused fields and gestures.** Keep non-history settings and real commands when previews or fields settle unchanged.

Prerequisites: Preserve transactional Begin/Preview/Commit and exact document/selection rollback.

| PR | Upstream state | Title |
|---|---|---|
| [#8382](https://github.com/storytold/vectorcraft/pull/8382) | Merged | Undo: undo and redo keep the settings changed without an undo step | <!-- brand-ok: upstream PR title -->
| [#11394](https://github.com/storytold/vectorcraft/pull/11394) | Merged | Undo: Cmd+Z undoes a value committed in a focused panel field | <!-- brand-ok: upstream PR title -->
| [#11608](https://github.com/storytold/vectorcraft/pull/11608) | Merged | Undo: a drag that settles unchanged typing keeps a command run during it | <!-- brand-ok: upstream PR title -->
| [#7505](https://github.com/storytold/vectorcraft/pull/7505) | Merged | Undo: no step when Randomize Opacity or a type setting changes nothing | <!-- brand-ok: upstream PR title -->

**P2 — No-op command history.** Avoid empty Undo entries for Live Paint, moves, layers, symbols and brushes.

Prerequisites: Verify complete document and selection equality for each operation.

| PR | Upstream state | Title |
|---|---|---|
| [#7335](https://github.com/storytold/vectorcraft/pull/7335) | Merged | Live Paint: an edit that changes nothing records no undo step | <!-- brand-ok: upstream PR title -->
| [#9914](https://github.com/storytold/vectorcraft/pull/9914) | Merged | Undo: a move by 0 and Layer Options that change nothing add no step | <!-- brand-ok: upstream PR title -->
| [#9771](https://github.com/storytold/vectorcraft/pull/9771) | Merged | Keep unchanged Layer and Object Options out of Undo | <!-- brand-ok: upstream PR title -->
| [#10071](https://github.com/storytold/vectorcraft/pull/10071) | Merged | Symbols: Symbol Options and Replace Symbol that change nothing add no undo step | <!-- brand-ok: upstream PR title -->
| [#10069](https://github.com/storytold/vectorcraft/pull/10069) | Merged | Brushes: Brush Options and Apply Brush that change nothing add no undo step | <!-- brand-ok: upstream PR title -->

**P1 — Bounded inputs and history memory.** Bound font/path/history work and reject invalid typed indices/numeric/code input.

Prerequisites: Some target APIs are absent; add validation with the feature, not unused compatibility stubs.

| PR | Upstream state | Title |
|---|---|---|
| [#6677](https://github.com/storytold/vectorcraft/pull/6677) | Merged | Text: bounded font fallback file searches, COLR layer outlines, frame baseline search and glyph outline size | <!-- brand-ok: upstream PR title -->
| [#7402](https://github.com/storytold/vectorcraft/pull/7402) | Merged | MCP: path, type, panel, library, style and ruler indices refuse a wrong-type value | <!-- brand-ok: upstream PR title -->
| [#11445](https://github.com/storytold/vectorcraft/pull/11445) | Open proposal | path.create: read `d` with a bounded reader, arcs as bounded cubics | <!-- brand-ok: upstream PR title -->
| [#5035](https://github.com/storytold/vectorcraft/pull/5035) | Merged | Undo: the history keeps steps within a quarter of installed memory on every desktop OS
 | <!-- brand-ok: upstream PR title -->
| [#6240](https://github.com/storytold/vectorcraft/pull/6240) | Merged | Reject a plus sign in type.insert unicode hex digits | <!-- brand-ok: upstream PR title -->

**P1 — Crash/hang diagnostics and placement jobs.** Improve diagnostics and make failed/panicked placement work release the queue.

Prerequisites: Adapt to the older worker/control architecture without leaking private paths.

| PR | Upstream state | Title |
|---|---|---|
| [#11198](https://github.com/storytold/vectorcraft/pull/11198) | Merged | Logging: panics on any thread are written to vectorcraft.log and a crash log | <!-- brand-ok: upstream PR title -->
| [#6709](https://github.com/storytold/vectorcraft/pull/6709) | Merged | Help: a stalled interface writes a hang report, and Copy Troubleshooting Info copies it | <!-- brand-ok: upstream PR title -->
| [#11335](https://github.com/storytold/vectorcraft/pull/11335) | Merged | Placing: a read job that never starts or panics no longer stops later places | <!-- brand-ok: upstream PR title -->
| [#9917](https://github.com/storytold/vectorcraft/pull/9917) | Merged | Placed documents: a bitmap made on the drawing thread stops being pending when it panics | <!-- brand-ok: upstream PR title -->

### Drawing, canvas, performance and hardware

**P1 — Pathfinder and clipping correctness.** Preserve clipping/transparency during cleanup and path operations.

Prerequisites: Clipping/compound operations need geometry and Undo tests.

| PR | Upstream state | Title |
|---|---|---|

**P2 — Clipping order, release and Draw Inside.** Preserve mask identity/intersections and avoid deleting Shaper/Draw Inside art.

Prerequisites: Requires a coordinated clipping-tree convention migration; two proposals are open.

| PR | Upstream state | Title |
|---|---|---|
| [#11631](https://github.com/storytold/vectorcraft/pull/11631) | Open proposal | Clipping masks: the clipping path stays on top, and a clip finds it by its mark | <!-- brand-ok: upstream PR title -->
| [#11646](https://github.com/storytold/vectorcraft/pull/11646) | Open proposal | Clipping masks: a group clips where its members overlap, and Release ungroups | <!-- brand-ok: upstream PR title -->
| [#10896](https://github.com/storytold/vectorcraft/pull/10896) | Merged | Shaper: new groups and clipping masks no longer delete a Shaper group | <!-- brand-ok: upstream PR title -->
| [#8817](https://github.com/storytold/vectorcraft/pull/8817) | Merged | Draw Inside: keep the object drawn into as the clipping path, with its stroke | <!-- brand-ok: upstream PR title -->

**P1 — Anchor picking and no-op geometry.** Improve closed-path smoothing, Shift selection and handle display/hit consistency.

Prerequisites: Fit the older selection and transform-box APIs; retain active-point identity.

| PR | Upstream state | Title |
|---|---|---|
| [#7261](https://github.com/storytold/vectorcraft/pull/7261) | Merged | Smooth tool: smoothing over a closed path's first anchor keeps its start | <!-- brand-ok: upstream PR title -->
| [#7464](https://github.com/storytold/vectorcraft/pull/7464) | Merged | Path: path.setHandle to the handle's own point leaves a smooth anchor unchanged | <!-- brand-ok: upstream PR title -->
| [#11629](https://github.com/storytold/vectorcraft/pull/11629) | Merged | Direct Selection: a Shift-click on a partly selected group member toggles only that anchor | <!-- brand-ok: upstream PR title -->
| [#9807](https://github.com/storytold/vectorcraft/pull/9807) | Merged | Selection: a click inside an unfilled closed shape selects it | <!-- brand-ok: upstream PR title -->
| [#9859](https://github.com/storytold/vectorcraft/pull/9859) | Merged | Direct Selection: a press on a member of a selected group keeps the group | <!-- brand-ok: upstream PR title -->
| [#11687](https://github.com/storytold/vectorcraft/pull/11687) | Merged | Selection: a press anywhere on a drawn bounding box handle takes it | <!-- brand-ok: upstream PR title -->
| [#11667](https://github.com/storytold/vectorcraft/pull/11667) | Merged | Selection: bounding box handles follow the anchor display size | <!-- brand-ok: upstream PR title -->
| [#11589](https://github.com/storytold/vectorcraft/pull/11589) | Merged | Canvas: direction handle ends follow the anchor size, and Solid ends are solid dots | <!-- brand-ok: upstream PR title -->

**P2 — Perspective and shape transforms.** Keep source centers, proportions and text/symbol/gradient mappings under distortion.

Prerequisites: Review geometry, appearance and original frame preservation together.

| PR | Upstream state | Title |
|---|---|---|
| [#11497](https://github.com/storytold/vectorcraft/pull/11497) | Merged | Fix #11385: a shape's center point stays where it was drawn about | <!-- brand-ok: upstream PR title -->
| [#11576](https://github.com/storytold/vectorcraft/pull/11576) | Merged | Perspective: Attach to Active Plane keeps an object upright and in proportion | <!-- brand-ok: upstream PR title -->
| [#9904](https://github.com/storytold/vectorcraft/pull/9904) | Merged | Free Transform: Perspective Distort and Free Distort put type and symbol instances' corners on the handles | <!-- brand-ok: upstream PR title -->
| [#11597](https://github.com/storytold/vectorcraft/pull/11597) | Merged | Distort: a gradient on type or a symbol in perspective is fixed to the flat box | <!-- brand-ok: upstream PR title -->

**P1 — Zoom, views, tabs and scrollbars.** Improve selected/pointer zoom, per-document views, tab close and scrollbar/taskbar/fullscreen behavior.

Prerequisites: Keep Welcome thumbnails and the local canvas scrollbar implementation; fullscreen needs a platform dependency review.

| PR | Upstream state | Title |
|---|---|---|
| [#11097](https://github.com/storytold/vectorcraft/pull/11097) | Merged | View: Zoom In and Zoom Out centre the selection from the keyboard | <!-- brand-ok: upstream PR title -->
| [#11158](https://github.com/storytold/vectorcraft/pull/11158) | Merged | Canvas: wheel zoom keeps the point under the pointer off the artboard (carries #10415) | <!-- brand-ok: upstream PR title -->
| [#6911](https://github.com/storytold/vectorcraft/pull/6911) | Merged | View: the art keeps its size at a zoom whatever the UI Scaling | <!-- brand-ok: upstream PR title -->
| [#5774](https://github.com/storytold/vectorcraft/pull/5774) | Merged | Document tabs: views stay with their documents when one batch closes and moves documents (#5663) | <!-- brand-ok: upstream PR title -->
| [#11653](https://github.com/storytold/vectorcraft/pull/11653) | Open proposal | Canvas: the Contextual Task Bar stays clear of the scroll bars | <!-- brand-ok: upstream PR title -->
| [#10171](https://github.com/storytold/vectorcraft/pull/10171) | Open proposal | Full Screen Mode left right after it was entered puts the window back (#8819) | <!-- brand-ok: upstream PR title -->

**P2 — Large-document and idle-frame performance.** Reduce repeated panel/tree/mark work; investigate spatial indexing and optional GPU rendering.

Prerequisites: Measure against local 50k-path budgets. R-tree/GPU proposals are large architecture work, not drop-in fixes.

| PR | Upstream state | Title |
|---|---|---|
| [#10629](https://github.com/storytold/vectorcraft/pull/10629) | Merged | Performance: idle frames replay the Color, Gradient, Stroke, Character, Paragraph, Swatches, Layers and Appearance panels | <!-- brand-ok: upstream PR title -->
| [#11369](https://github.com/storytold/vectorcraft/pull/11369) | Merged | Performance: idle frames replay nine more panels, floating ones included | <!-- brand-ok: upstream PR title -->
| [#10018](https://github.com/storytold/vectorcraft/pull/10018) | Merged | Performance: Document::node reads the node from the lookup cache without copying its path | <!-- brand-ok: upstream PR title -->
| [#9150](https://github.com/storytold/vectorcraft/pull/9150) | Merged | Delete: removing objects one at a time keeps the id lookup cache | <!-- brand-ok: upstream PR title -->
| [#9995](https://github.com/storytold/vectorcraft/pull/9995) | Merged | Canvas: the selection's marks are built once per change | <!-- brand-ok: upstream PR title -->
| [#9979](https://github.com/storytold/vectorcraft/pull/9979) | Merged | Performance: the canvas measures the document once per revision, and idle frames replay the status bar navigation | <!-- brand-ok: upstream PR title -->
| [#1281](https://github.com/storytold/vectorcraft/pull/1281) | Open proposal | perf: bounds cache, change sets and an R-tree for hover, marquee, snapping and drags (#1280) | <!-- brand-ok: upstream PR title -->
| [#2993](https://github.com/storytold/vectorcraft/pull/2993) | Open proposal | M5: add opt-in native GPU canvas with CPU fallback | <!-- brand-ok: upstream PR title -->

**P2 — GPU startup and device recovery.** Avoid device-loss close panics and improve fallback adapter selection.

Prerequisites: Review against the local native graphics shell and test available macOS/Windows/Linux surfaces.

| PR | Upstream state | Title |
|---|---|---|
| [#10273](https://github.com/storytold/vectorcraft/pull/10273) | Merged | Graphics: closing the window after a lost device no longer panics | <!-- brand-ok: upstream PR title -->
| [#9279](https://github.com/storytold/vectorcraft/pull/9279) | Merged | GPU start: try the adapters that crashed an earlier start when no other is left | <!-- brand-ok: upstream PR title -->

**P2 — Pen/tablet input and brush dynamics.** Preserve pressure/tilt/rotation and bound tablet samples, including stroke end handling.

Prerequisites: Different native window/input versions require platform checks; native Wayland work is open.

| PR | Upstream state | Title |
|---|---|---|
| [#10987](https://github.com/storytold/vectorcraft/pull/10987) | Merged | Fix #10231: a Windows pen stroke starts and ends at the pressure the pen reports | <!-- brand-ok: upstream PR title -->
| [#3761](https://github.com/storytold/vectorcraft/pull/3761) | Merged | Linux: a tablet pen's pressure reaches the tools under X11 and XWayland | <!-- brand-ok: upstream PR title -->
| [#11679](https://github.com/storytold/vectorcraft/pull/11679) | Open proposal | Pen: native Wayland windows read pressure, tilt, rotation, wheel and the eraser end | <!-- brand-ok: upstream PR title -->
| [#7833](https://github.com/storytold/vectorcraft/pull/7833) | Merged | Pen input: out-of-range pressure, tilt, rotation and size values are refused | <!-- brand-ok: upstream PR title -->
| [#6907](https://github.com/storytold/vectorcraft/pull/6907) | Merged | Brushes: Art Brush Options' Width can follow the pen's tilt, bearing and rotation | <!-- brand-ok: upstream PR title -->
| [#8962](https://github.com/storytold/vectorcraft/pull/8962) | Merged | Brushes: Pattern Brush Options' Scale follows the pen's pressure, tilt, bearing, rotation and wheel | <!-- brand-ok: upstream PR title -->
| [#5268](https://github.com/storytold/vectorcraft/pull/5268) | Merged | Canvas: moves after the button-up do not join a stroke | <!-- brand-ok: upstream PR title -->

**P2 — Vector halftone feature chain.** Add/extend a code-generated live vector halftone effect and correct clipped dark tones.

Prerequisites: Requires the effect foundation and bounded geometry; merging/new style variants are open.

| PR | Upstream state | Title |
|---|---|---|
| [#4721](https://github.com/storytold/vectorcraft/pull/4721) | Merged | Add-ons: Color Effects — live Vector Halftone effect | <!-- brand-ok: upstream PR title -->
| [#10364](https://github.com/storytold/vectorcraft/pull/10364) | Merged | Vector Halftone: Euclidean and Elliptical dot shapes | <!-- brand-ok: upstream PR title -->
| [#10452](https://github.com/storytold/vectorcraft/pull/10452) | Merged | Vector Halftone: round and diamond dots stay in their cell, so dark tones join cleanly | <!-- brand-ok: upstream PR title -->
| [#10459](https://github.com/storytold/vectorcraft/pull/10459) | Merged | Vector Halftone: add Grid, Grid Angle, Grid Dots and Grid Dots Angle styles | <!-- brand-ok: upstream PR title -->
| [#11177](https://github.com/storytold/vectorcraft/pull/11177) | Merged | Vector Halftone: Euclidean and Elliptical holes are whole across a tone change | <!-- brand-ok: upstream PR title -->
| [#11671](https://github.com/storytold/vectorcraft/pull/11671) | Merged | Vector Halftone: clipped edge dots of every shape take their color from the art only | <!-- brand-ok: upstream PR title -->
| [#11660](https://github.com/storytold/vectorcraft/pull/11660) | Open proposal | Vector Halftone: Merging dots that touch, merge along the sides and close their corner holes | <!-- brand-ok: upstream PR title -->
| [#11669](https://github.com/storytold/vectorcraft/pull/11669) | Open proposal | Vector Halftone: a straight and an angled style for every dot shape | <!-- brand-ok: upstream PR title -->

**P3 — Dimensions, Graph and text Quick Actions.** Improve dimension styling and access to graph/text editing commands.

Prerequisites: Map to the local command registry and existing dimension/graph/text models.

| PR | Upstream state | Title |
|---|---|---|
| [#8673](https://github.com/storytold/vectorcraft/pull/8673) | Merged | #7078: edit Dimension extension-line styles in Properties (#8292) | <!-- brand-ok: upstream PR title -->
| [#8605](https://github.com/storytold/vectorcraft/pull/8605) | Merged | Dimension: Arrow Style offers every built-in stroke arrowhead | <!-- brand-ok: upstream PR title -->
| [#11527](https://github.com/storytold/vectorcraft/pull/11527) | Merged | Graph: add Data to the selected graph context menu | <!-- brand-ok: upstream PR title -->
| [#8778](https://github.com/storytold/vectorcraft/pull/8778) | Merged | Properties panel: add contextual Quick Actions for text (Create Outlines, Retype, Find and Replace) | <!-- brand-ok: upstream PR title -->

**P2 — Color correctness and mixed selections.** Use the selected text paint, preserve ink values and avoid damaging mixed gradients.

Prerequisites: Check the local CMS/paint targeting model; document colors remain independent of UI language.

| PR | Upstream state | Title |
|---|---|---|
| [#11419](https://github.com/storytold/vectorcraft/pull/11419) | Merged | Color Picker: open on the selected text fill | <!-- brand-ok: upstream PR title -->
| [#11625](https://github.com/storytold/vectorcraft/pull/11625) | Merged | Color Wheel: contrast passes AA and AAA only when the color meets them as painted | <!-- brand-ok: upstream PR title -->
| [#11512](https://github.com/storytold/vectorcraft/pull/11512) | Merged | Color Picker: a CMYK color opens with its own inks in the CMYK fields | <!-- brand-ok: upstream PR title -->
| [#11504](https://github.com/storytold/vectorcraft/pull/11504) | Merged | Fix #11407: a spectrum pick keeps the Color panel's CMYK sliders | <!-- brand-ok: upstream PR title -->
| [#11555](https://github.com/storytold/vectorcraft/pull/11555) | Merged | Color panel: a spectrum, chip or hex pick shows the picked color in a wide working space | <!-- brand-ok: upstream PR title -->
| [#11563](https://github.com/storytold/vectorcraft/pull/11563) | Merged | Recolor Artwork: a Color Picker pick for a row shows as picked in a wide working space | <!-- brand-ok: upstream PR title -->
| [#11354](https://github.com/storytold/vectorcraft/pull/11354) | Merged | Fix #11336: a stop's color in Edit Gradient keeps the gradients of a mixed selection | <!-- brand-ok: upstream PR title -->

**P3 — Advanced 3D feature follow-ups.** Improve spot colors, transparency, wireframes, texture export and hidden-face behavior.

Prerequisites: The larger 3D renderer/model foundation must be reviewed first.

| PR | Upstream state | Title |
|---|---|---|
| [#7757](https://github.com/storytold/vectorcraft/pull/7757) | Merged | 3D (Classic): Preserve Spot Colors keeps spot inks in shaded faces | <!-- brand-ok: upstream PR title -->
| [#11017](https://github.com/storytold/vectorcraft/pull/11017) | Merged | 3D and Materials: rendered 3D draws see-through and blended solid colors in their opacity and blending mode | <!-- brand-ok: upstream PR title -->
| [#7747](https://github.com/storytold/vectorcraft/pull/7747) | Merged | 3D and Materials: Render Settings › Wireframe draws the live 3D effect as its faces' edges | <!-- brand-ok: upstream PR title -->
| [#7819](https://github.com/storytold/vectorcraft/pull/7819) | Merged | Export 3D Object: mapped graphics export as textures of their faces | <!-- brand-ok: upstream PR title -->
| [#11520](https://github.com/storytold/vectorcraft/pull/11520) | Merged | Fix #11210: a 3D box turned past 90 degrees draws no hidden face | <!-- brand-ok: upstream PR title -->

**P3 — Resource-panel context menus.** Expose existing editing/export/resource actions directly on panel rows and tiles.

Prerequisites: Adapt each older panel and use commands; no community/promotional controls.

| PR | Upstream state | Title |
|---|---|---|
| [#10456](https://github.com/storytold/vectorcraft/pull/10456) | Merged | Preflight: add finding row context menus | <!-- brand-ok: upstream PR title -->
| [#8844](https://github.com/storytold/vectorcraft/pull/8844) | Merged | Asset Export panel: add tile context menu (Export, Remove, Rename, Select Artwork on Canvas) (#8802) | <!-- brand-ok: upstream PR title -->
| [#8843](https://github.com/storytold/vectorcraft/pull/8843) | Merged | Appearance panel: add row context menu (Duplicate, Delete, Hide/Show, Edit Effect, Clear Appearance) (#8809) | <!-- brand-ok: upstream PR title -->
| [#8712](https://github.com/storytold/vectorcraft/pull/8712) | Merged | Links panel: add row context menu (Relink, Go to Link, Edit Original, Show in Folder) | <!-- brand-ok: upstream PR title -->
| [#8772](https://github.com/storytold/vectorcraft/pull/8772) | Merged | Brushes panel: add item right-click context menu (Brush Options, Duplicate, Delete) (#8689) | <!-- brand-ok: upstream PR title -->
| [#8771](https://github.com/storytold/vectorcraft/pull/8771) | Merged | Graphic Styles panel: add item right-click context menu (Options, Duplicate, Delete, Redefine, Break Link) (#8755) | <!-- brand-ok: upstream PR title -->
| [#8745](https://github.com/storytold/vectorcraft/pull/8745) | Merged | Text styles panel: add item right-click context menu (Options, Duplicate, Delete, Redefine) | <!-- brand-ok: upstream PR title -->
| [#7732](https://github.com/storytold/vectorcraft/pull/7732) | Merged | Swatches: add right-click context menu to swatch items | <!-- brand-ok: upstream PR title -->
| [#7621](https://github.com/storytold/vectorcraft/pull/7621) | Merged | Symbols: add right-click context menu to panel items | <!-- brand-ok: upstream PR title -->
| [#8815](https://github.com/storytold/vectorcraft/pull/8815) | Merged | Actions panel: add context menu for action sets and actions (Play, Duplicate, Delete, Options, Batch) | <!-- brand-ok: upstream PR title -->

## Interpretation and follow-through

“Candidate” means the change is useful to Vectnor and is not recorded as an adopted PR scope in the prior audit set. Some behavior may already exist in the supplied baseline; port only the verified missing portion. A merged upstream PR is not automatically compatible with this older branch. Open proposals receive an additional maturity and dependency review.

Implement original-frame AI correctness and Indic/story-wide editing first, then file/save safety and direct canvas fixes. Native AI writing, CDR/DWG/FreeHand, shared text/rendering migrations and advanced effects are coordinated projects with prerequisite work.

Merged carrier PRs are preferred where an older proposal was replaced. The date-window inventory includes 315 closed-unmerged records, which are not recommendations. Search result membership can change as PRs are updated; this file records the captured review.
