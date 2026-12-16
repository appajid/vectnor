# Vectnor Roadmap

**Stage: alpha** · next: beta, ~13 points (ready for real work ~62% → ~75%, and reliable `.ai` exchange) and ~170–270 h away

> **Last reviewed:** 2026-12-16 · **Last updated:** 2026-12-16 · **Change:** minor (Smart Guides, stroke units and Properties controls, scores unchanged) · **Target:** public documentation and owner requirements

Vectnor is a clean-room, open-source, pure-Rust reimplementation of the Adobe Illustrator workflow. It runs
on macOS, Windows, Linux, FreeBSD and the web (WASM), and agents can drive all of it over MCP, the CLI and a JSON
control channel. This page is the summary; the evidence is in [`docs/target-app-parity.md`](docs/target-app-parity.md)
and the work list in [`docs/gaps.md`](docs/gaps.md).

**Why alpha:** the core workflows exist end to end (drawing and path editing, Pathfinder, paint and appearance,
type, SVG/PDF/EPS, print, export) and feature depth is ~75%, but a professional can't yet switch: Illustrator's
own `.ai` files open with a wrong layer structure in real cases and can't be saved back with Illustrator's
editing data, the interaction details have never been checked side by side, and some machines fail to start the
app. Beta needs those closed (the beta list in [gaps.md](docs/gaps.md)). It passes the core-workflow
gate: all six core workflows (path drawing and editing, paint and style, type, layers/artboards/export, print
production, file exchange) work end to end on macOS with save and reopen, and only the last is partial, without
blocking it ([Alpha gate](docs/roadmap.md#alpha-gate)).

Local development 2026-12-12: [World-Ready paragraph composition](docs/vectnor/world-ready-composer.md) adds mixed-font paragraph layout and Indic syllable protection. Verified locally; parity estimates above are unchanged.

## Headline numbers

| | Value | Kind |
|---|---|---|
| **Feature breadth** (Illustrator's menu items, tools, effects, formats exist) | **~88%** | measured in part: menu items 348/375 wired (92.8%), tools 89/92, Illustrator effects 44/50, Photoshop effects 28/57, 3D 1/4 (initial Revolve) |
| **Feature depth** (weighted by use, scored by behaviour) | **~75%** | estimated |
| **To beta** | **~170–270 h** one agent · ~50–80 h with 4–6 agents | estimated |
| **To full parity** | **~360–590 h** one agent · ~95–165 h with 4–6 agents | estimated |

**Readiness by audience** (all estimated; method in [target-app-parity.md](docs/target-app-parity.md#ready-for-real-work)):

| Audience | Ready % | Opus 5.5 agent hours to ~95% (one agent) | With 4–6 agents | Work that dominates |
|---|---:|---:|---:|---|
| **Full Illustrator** (ready for real work; decides the stage) | **~62%** (57–67%) | **~340–560 h** | ~95–160 h | the mainstream work below, plus 3D (50–85 h), raster effects (24–40 h), advanced type (20–28 h), generative AI (30–60 h), ecosystem (historical estimate included 70–110 h of interface localization; scope reassessment pending) |
| **Mainstream illustrator** | **~65%** (60–70%) | **~230–380 h** | ~65–110 h | the interaction-fidelity pass (60–90 h), hardening and QA (30–50 h), stability (20–35 h), performance budgets (15–25 h), `.ai` exchange (10–20 h), the remaining depth of the everyday areas |
| **Essentials user** | **~75%** (70–80%) | **~60–105 h** | ~25–45 h | launch and stability on Windows (20–35 h), in-app help and onboarding (8–15 h), basic QA (10–15 h), Shape Builder regions (4–8 h), UI polish |

Hours are Opus 5.5 agent wall-clock hours, calibrated from this repo's merged-PR timestamps (e.g. 0.7–1.2 h per
Photoshop-style filter, ~0.8 h per medium feature); see [calibration](docs/target-app-parity.md#calibration).
The installed Illustrator was **not** inspected: the clean-room rule in [`AGENTS.md`](AGENTS.md) forbids it, so
everything is measured from our code against Illustrator's public documentation.

## By dimension

| Dimension | % | One agent (h) | Doc |
|---|---:|---:|---|
| Features (depth) | 75% | 220–360 | [target-app-parity.md](docs/target-app-parity.md) |
| UI/UX fidelity | 55% | 70–110 | [ui-parity.md](docs/ui-parity.md) |
| File formats | 75% | 15–30 | [file-format-parity.md](docs/file-format-parity.md) |
| Hardware (GPU, pen, touch, displays) | 35% | 25–45 | [hardware-parity.md](docs/hardware-parity.md) |
| Interface localization | out of scope (English only) | — | [localization-parity.md](docs/localization-parity.md) |
| Performance | ~60% | 15–25 | [gaps.md › G15](docs/gaps.md#g15-performance-budgets-and-a-gpu-renderer) |
| Stability | ~60% | 30–50 | [gaps.md › G10](docs/gaps.md#g10-launch-and-stability-on-real-machines) |
| Platforms | 80% | 15–25 | [gaps.md › G8](docs/gaps.md#g8-hardening-at-scale) |
| Ecosystem and plug-ins | 15% | 30–60 | [gaps.md › G17](docs/gaps.md#g17-ecosystem-third-party-plug-ins) |
| AI features (generative) | 0% | 30–60 + owner decision | [gaps.md › G18](docs/gaps.md#g18-generative-ai-features) |
| Agent automation | beyond Illustrator | — | [mcp.md](docs/mcp.md) |

The dimension hours overlap (feature rows hold some UI, format and AI work), so they don't add up to the total.

## Features

| Area | % | One agent (h) |
|---|---:|---:|
| Selection, transform & align | 85% | 4–6 |
| Drawing tools | 85% | 8–13 |
| Path operations, Pathfinder, Shape Builder, Live Paint | 80% | 4–8 |
| Colour, swatches, gradients, patterns, mesh, recolor | 92% | 4–7 |
| Strokes, brushes, width profiles | 88% | 8–15 |
| Appearance, transparency, graphic styles, masks | 97% | 1–2 |
| Live vector effects | 85% | 6–10 |
| Raster effects (Effect Gallery) — [effects-parity.md](docs/effects-parity.md) | 48% | 24–40 |
| 3D and Materials | ~8% | 50–85 |
| Type core — [type-parity.md](docs/type-parity.md) | 80% | 14–19 |
| Type advanced (CJK, spelling, Touch Type) | 50% | 20–28 |
| Symbols, blends, envelopes, Repeat, perspective | 85% | 6–10 |
| Image Trace, graphs, image tools | 75% | 5–8 |
| Layers, artboards, document setup | 78% | 5–8 |
| View & navigation | 70% | 9–14 |
| Guides, grids, smart guides, snapping | 80% | 4–7 |
| File formats — [file-format-parity.md](docs/file-format-parity.md) | 75% | 10–20 |
| Export for Screens, Asset Export, slices | 85% | 2–4 |
| Print, colour management, separations | 80% | 2–4 |
| Automation (Actions, Variables, scripting) | 60% | 8–14 |
| UI chrome (panels, Properties, preferences) | 80% | 13–20 |
| Libraries, Links, Package | 82% | 2–3 |
| Generative AI | 0% | 30–60 |

Weights, evidence and the missing items per area: [target-app-parity.md](docs/target-app-parity.md#feature-areas).

## Interface and document languages

Vectnor ships an **English-only interface**, as requested by Appaji Ambarisha on 2026-10-12.
International interface versions, translation catalogs and language selectors are outside the current scope.
**Indic document text remains in scope**: Unicode text, font selection, script shaping, editing and `.vcnr`
save/reopen are independent of the interface language. Devanagari, Telugu, Bengali, Tamil, Kannada,
Malayalam, Gujarati, Gurmukhi and Odia shaping requires a suitable installed or craft-fonts font.
No additional font binaries are bundled. See [language scope](docs/localization-parity.md) and
[type coverage](docs/type-parity.md). Existing headline readiness numbers are the historical 2026-10-10
assessment; removing translations does not raise those scores and a revised scope assessment is pending.

## Upcoming

Ranked; detail in [docs/roadmap.md](docs/roadmap.md) and [docs/gaps.md](docs/gaps.md).

1. **Interaction-fidelity pass** (G1), tool by tool from [ui-parity.md](docs/ui-parity.md): 60–90 h.
2. **`.ai` files from real users** (G9): layer structure, guides, speed: 10–20 h.
3. **Launch and stability on real machines** (G10): 20–35 h.
4. **Core-tool correctness** (G11: Shape Builder regions, Asset Export borders): 8–15 h.
5. **Raster effects** (G2) alongside: 29 filters and the Effect Gallery, 24–40 h.
6. **Then:** type core and advanced type (G4), the Illustrator 2026 additions (G13), 3D (G3).

## Progress log

| Date | What landed |
|---|---|
| 2026-12-16 | M2.ui-refresh adds guide labels, stroke unit sizing and tool settings in Properties. [UI review](docs/vectnor/ui-review-2026-12-16.md) |
| 2026-12-16 | M7.font-preview-range: repeated font previews preserve the whole original selection across linked-frame reflow (#11599). |
| 2026-12-15 | M4.ai-bounding-crop: AI Bounding Box imports retain editable pasteboard artwork after original-page validation (#11533). |
| 2026-12-15 | M7.type-proportions-safety: finite document type defaults and native save/load integration (#4952), retaining valid data. |
| 2026-12-15 | M6.pathfinder-clipping: destructive operations follow clipping masks, with visible paint ownership and bounded open-Divide prerequisites (#8102). |
| 2026-12-15 | M6.compound-transparency: compound Make/Release, whole-member Copy/Cut and nested-mask cloning retain effective appearance and ownership (#10189). |
| 2026-12-15 | M6.cleanup-clipping-masks: Clean Up protects group/layer masks and their descendants (#9793); ordinary removal and Undo retained. |
| 2026-12-14 | M9.outline-paint-style: live and panel Outline preserve layer transparency, blend and overprint (#7956); source and Undo retained. |
| 2026-12-13 | #6480 plus vertical character controls, manual blocks and upright cluster layout; scores unchanged. |
| 2026-12-12 | #8262/#8379 reuse AI text reads and move parsed text parts; behavior and scores unchanged. |
| 2026-10-22 | Supplied two-artboard AI recovers 10 original text objects from 143 fragments, including two linked-frame pairs. Local only; scores unchanged. |
| 2026-10-22 | Recover original AI text frames when unsupported artwork needs fallback: separate frames stay separate; multiline and styled spans stay inside their original frame. Scores unchanged; local only. |
| 2026-10-22 | Direct AI opening avoids PDF margin fallback and recovers native structure in a supplied file. Scores unchanged; no upload. [Evidence](docs/vectnor/AI_IMPORT.md). |
| 2026-10-22 | Nineteen reviewed local PR scopes improve ordered Indic input, editing and EPS/CSS correctness, exact-size shapes, Recent tab reuse and panel scrollbars. Scores unchanged; no upload. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-21 | Thirty-two reviewed local PR adaptations for Indic editing, styles, selection, bounded processing and export correctness. English UI retained; scores unchanged; no upload. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-17 | Eighteen reviewed local adaptations: save/export safety, bounded input/work, MCP envelope/reply matching, Direct Selection/Pencil fixes and field focus/arithmetic. English UI and Indic text retained; scores unchanged; no upload. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-13 | Local upstream correctness pass: isolated/overlapping anchor selection, anchor Align/Delete, grouped Pathfinder, Pen jitter, Width modifiers, style capture/Auto leading, CSV precision, readable fields/rails, template Preview, clipboard images, ICC alignment, macOS flush fallback and a clean-room CI gate. No headline score change. |
| 2026-10-12 | Owner scope: English-only interface; removed translated UI variants and selectors while retaining Indic document text. Nine-script shaping and edit/undo/redo/native round-trip checks added. |
| 2026-10-12 | G1: Alt/Option smoothing from Pencil/Paintbrush is optional and saved; it edits the selected path through Smooth and restores the drawing tool, with one-step undo. |
| 2026-10-12 | G1: Pencil and Paintbrush have a saved Keep selected option; live preview stays selected, finished and continued strokes follow the choice with one-step undo. |
| 2026-10-12 | G1: Alt/Option switches new ruler-guide orientation during a drag; live preview and snapping follow the effective axis. Existing guide copying preserved. |
| 2026-10-12 | Renamed the app, Rust packages, packaging, documentation and native extension to Vectnor. Previous native files and embedded editing data remain readable. Supplied Vectnor theme icons, logos, About/splash artwork and document icons replace the former branding. |
| 2026-10-11 | Effect › Brush Strokes: Accented Edges, Angled Strokes, Crosshatch, Dark Strokes, Ink Outlines, Spatter, Sprayed Strokes, Sumi-e (G2). Command parameters from agents and files checked before anything changes (paint, place, cuts, dashes, crop, asset ids, anchors, paths, distort; #984–#999); command dialogs keep whole numbers whole, so Create Object Mosaic takes the tiles typed (#1000); stepper arrows take Shift (×10) and Ctrl/Cmd (÷10) like the arrow keys (#991). Exports and Rasterize supersample Art Optimized edges, so shapes meeting edge to edge leave no seam (#983). Character and paragraph styles take leading, kerning, mojikumi and the other attributes left out at their defaults (#1001). Drawing, typing and pasting with no layer shown and unlocked is refused instead of adding art to a hidden or locked layer (#1002). MCP `add_text` gives type on or in a path the colour asked for (#1003). MCP `screenshot` of a connected app renders the artboard asked for (#1004). `vectnor-cli run` ends quietly when its reader closes early (#1005). Select › All on Active Artboard selects on the artboard made active, not always the first (#1006). Reverse Gradient keeps off-centre midpoints, mirrored (#1007). A polar grid with no radial dividers draws none (#1008). Use Precise Cursors also covers the Pen's join pointer (#1009). SVGs with one absolute and one unitless root side import at their size, unstretched (#1010). DXF US survey inches, yards and miles open at their size and name (#1011). A file placed into a document with no other links follows its first change even while the app sits idle (#1031). PDF import keeps the style a font name says when the file doesn't embed the font (#1023). Shift selects ruler guides and art together, and Delete removes both (#1022). Open filled paths are hit by their fill on every side, the rotate cursor bows around the corner it is at, the flip icons match their flips, the Color Picker previews on the selection, and Properties › Transform reaches Scale Corners and Scale Strokes & Effects (#1036). Offset Path and the other booleans finish on outlines where the sweep used to loop until memory ran out (linesweeper 0.5, #1028). Floating panel groups stack into sets that move together, collapse to their tabs and dock as extra dock columns that scroll (#1020). Ruler guides live on layers: listed in the Layers panel, shown, hidden, locked, duplicated, merged and deleted with their layer, and moved between layers (#1021). A `.ai` whose editing data uses global process colours (`Xk`/`XK`) or pattern fills keeps its sublayers: the colours come in as global swatches at their tint, the patterns as pattern swatches (#1025). A `.ai` in PostScript form opens through its layers, read from the program itself, also when it names the prolog defining its operators without including it, as Rhino and other CAD apps write it (#1027). |
| 2026-10-10 | Initial live Revolve (Effect › 3D and Materials, #846, #605), in its own `three-d` crate. Progress docs re-measured and restructured to the craftrules standard (this page, `docs/target-app-parity.md`, `gaps.md`, `ui-parity.md`, the format, hardware, localization, effects and type checklists). Same day: v0.8.0; Effect › Distort, Pixelate and Texture filters (13); German interface; Variables (data merge); Graph Type value axes and tick marks; restart when the first frame never reaches the screen (#964) |
| 2026-10-09 | Radial Blur, Smart Blur, Unsharp Mask (gap 2 begins); 340 commits, the busiest day |
| 2026-10-08 | v0.5.0–v0.7.0; community contributions: Pen and shape-tool modifiers, Layers, Artboards, Japanese composition, Hebrew/Arabic type, interface languages, saved selections |
| 2026-10-07 | v0.4.0; issue fixes; Layers panel rework |
| 2026-10-06 | M8 transform and distort fidelity pass (M8.1–M8.20) |
| 2026-10-05 | M4 files done (M4.14–M4.98); M3 paint and appearance done (92 tasks over two days) |
| 2026-10-02 | First weighted parity estimate (22 areas); look and feel measured against public screenshots |
| 2026-10-01 | Renamed from Vectnor to Vectnor |
| 2026-09-30 | Repository history begins |

The full pre-standard record of what landed is kept in [docs/roadmap.md](docs/roadmap.md#progress-log-before-the-progress-docs-standard).

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-16 | minor | [UI review](docs/vectnor/ui-review-2026-12-16.md) covers Smart Guide labels, readable stroke units and active tool controls in Properties. Estimates unchanged. |
| 2026-12-16 | minor | #11599: current font-picker previews keep the original Type selection across linked-frame reflow; samples and committed mixed font fields use the matching snapshot. Cancel, choice, undo and persistence verified. Scores and hours unchanged. |
| 2026-12-15 | minor | #11533: a single-page AI Bounding Box crop validates editing data against the original page, keeps editable pasteboard artwork, and applies the crop after validation. Explicit page/PDF options and mismatched-data fallback retained; scores and hours unchanged. |
| 2026-12-15 | minor | #4952 and required current native I/O boundaries: type proportions use finite defaults and documented ranges, saved on a copy; valid settings and language metadata retained. Scores unchanged. |
| 2026-12-15 | minor | #8102: destructive Pathfinder uses visible clipped geometry, nested mask regions and visible source paint; bounded open-Divide prerequisites verified. Scores unchanged. |
| 2026-12-15 | minor | #10189: compound Make/Release retain effective transparency and opacity masks; whole-member Copy/Cut and nested-mask identity prerequisites verified. Scores unchanged. |
| 2026-12-15 | minor | #9793: Clean Up preserves the complete clipping-mask subtree in groups and layers while removing ordinary junk. Source copyright wording restored; scores unchanged. |
| 2026-12-14 | minor | #7956: live and destructive Pathfinder Outline retain the selected fill/stroke paint, opacity, blend and overprint. Scores unchanged. |
| 2026-12-14 | minor | #6568: middle-click tab closing uses the existing save prompt; Cancel/source and other views retained. Vectnor addition, not scored. |
| 2026-12-14 | minor | #11663: Pathfinder Unite accepts one path/compound; Repeat uses each operation’s operand requirements. Scores unchanged. |
| 2026-12-14 | minor | Telugu/Indic fallback prefers script shaping rules over nominal Unicode coverage; explicit font choices retained. Scores unchanged. |
| 2026-12-13 | minor | #8129: clipping paths grouped inside compounds become editable mask subpaths; scores unchanged. |
| 2026-12-13 | minor | #9302: imported documents offer their source Fonts folder; read roots and saved paths respected. Scores unchanged. |
| 2026-12-13 | minor | #11674: visible font-sample ink centers in its row; clipping preserves scale. Scores unchanged. |
| 2026-12-13 | minor | #7127: edited final insertion paragraphs retain formatting across linked-frame reflow; scores unchanged. |
| 2026-12-13 | minor | #7385: linked-story Character, Paragraph, font and Tabs scope, mixed reads and grouped reset undo; scores unchanged. |
| 2026-12-12 | minor | #4569 embedded font preservation: document-owned resources, native/clipboard lifecycle, edit/undo and export flags. Scores unchanged. |
| 2026-10-22 | minor | Supplied two-artboard AI: recover translated and linked original text frames, identity point matrices, saved first baselines and script positions; 143 fragments become 10 text objects locally. Scores unchanged. [Evidence](docs/vectnor/AI_IMPORT.md#multi-artboard-linked-frames--2026-10-22). |
| 2026-10-22 | minor | Recover original AI text frames during artwork fallback: multiline and mixed-style text stays together; ambiguous ownership stays unchanged. Scores unchanged. [Evidence](docs/vectnor/AI_IMPORT.md#original-text-frames--2026-10-22). |
| 2026-10-22 | minor | Prefer complete AI editing data before its optional PDF drawing; local real-file check and synthetic margin/option/hostile-input coverage. Scores unchanged. [Evidence](docs/vectnor/AI_IMPORT.md). |
| 2026-10-22 | minor | Nineteen reviewed upstream scopes for ordered Indic/AltGr input, threaded text, brush references, clipping, EPS/CSS, exact-size shapes, Recent tabs and panel scrolling. Scores unchanged; no upload. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-21 | minor | Thirty-two reviewed local upstream adaptations: Indic caret/joiners, style resets, selection, bounded mesh/EMF processing, CSV/SVG and raster-scale export correctness. Scores unchanged; no upload. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-17 | minor | Eighteen reviewed upstream adaptations for save/export safety, bounded processing, automation framing and editing; scores unchanged. [Audit](docs/vectnor/UPSTREAM_AUDIT.md). No upload. |
| 2026-10-13 | minor | Reviewed upstream correctness pass: twenty updated adaptations and two alignment dependencies; English interface/Indic text retained; scores unchanged. See the [audit](docs/vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-12 | scope | English-only interface by owner request; Indic document text retained with nine-script shaping and edit/undo/redo/native round-trip checks. Historical readiness estimates unchanged pending reassessment. |
| 2026-10-12 | minor | Optional Alt/Option smoothing from Pencil/Paintbrush borrows the saved Smooth tool, preserves Cmd selection priority and restores the original tool on release/cancel. Scores unchanged. |
| 2026-10-12 | minor | Pencil/Paintbrush Keep selected is configurable and saved per tool; previews remain selected, completed/continued strokes follow the setting with one undo step. Scores unchanged. |
| 2026-10-12 | minor | New ruler guides switch orientation with Alt/Option, including stationary-pointer previews and snapping on the effective axis; one undo step. Scores and estimates unchanged. |
| 2026-10-12 | minor | Nine reviewed upstream fixes adapted: Shape Builder seams/cutting, EPS angle hangs, renderer safety, saved views, MCP no-replay, stroke visibility, DXF closed splines and stable generated sources. Pagenor structure/provenance conventions aligned; scores unchanged. |
| 2026-10-12 | minor | Horizontal/vertical canvas scrollbars follow zoom, rotation and Hand/wheel panning; dragging pans without editing artwork. Hidden when the document fits, on Welcome and in Presentation. Parity scores unchanged. |
| 2026-10-12 | minor | Welcome recent files are clickable artwork thumbnails with names/folders, bounded background preview loading, and scrolling on small windows. Parity scores unchanged. |
| 2026-10-12 | minor | Welcome hides editing toolbars, docked/floating panels and status controls; opening or choosing a document restores the saved workspace. Parity scores unchanged. |
| 2026-10-12 | minor | About and Splash artwork explicitly credit Developer: Appaji Ambarisha; Contributors/Models retained. Parity scores unchanged. |
| 2026-10-12 | minor | Community links, commands and unused icons removed; About shows Appaji Ambarisha as developer and retains Contributors/Models tabs. Parity scores unchanged. |
| 2026-10-12 | minor | Native document extension changed to `.vcnr`; save/open filters, file associations, recovery, examples and documentation agree. Stable `vectnor` format header and parity scores unchanged. |
| 2026-10-12 | minor | Renamed to Vectnor; supplied theme icons, wordmarks, About/splash artwork and document icons integrated. Parity estimates unchanged. |
| 2026-10-10 | minor | Method aligned with the standard, no new evidence: full ready for real work is the additive weighted sum, ~62%; hours per audience; beta ~13 points away |
| 2026-10-10 | minor | Added the essentials-user readiness score (~75%) |
| 2026-10-10 | minor | Ready for real work re-examined against the issue tracker and user feedback: 50% → 55% (full), 65% mainstream added; see target-app-parity.md |
| 2026-10-10 | minor | Applied the core-workflow gate (docs/roadmap.md › Alpha gate): passes, stage stays alpha |
| 2026-10-10 | major | Re-measured against Illustrator 2026 (30.x) from code counts, 71 open issues and public docs; stage set to alpha; moved the parity estimate, honest assessment and "Shipped so far" to `docs/target-app-parity.md`, the gap list to `docs/gaps.md`, milestones to `docs/roadmap.md`, the `.ai` scope to `docs/file-format-parity.md` |
| 2026-10-05 | major | Honest assessment by dimension and the prioritized gap list |
| 2026-10-02 | major | First 22-area weighted parity estimate |

- 2026-10-12: completed Vectnor branding removal across UI, packaging and documentation. Feature/parity estimates unchanged.


### 2026-12-12 local PDF/Indic follow-up

#6906/#6957 preserve Indic PDF glyph appearance when mapped text cannot reproduce it, retaining individual stroke/transparency/mask state. Correctly reproduced text stays editable; native AI frames remain independent. [Details](docs/vectnor/pdf-indic-fidelity.md). This is a correctness follow-up; stage and headline estimates remain unchanged.


## Embedded font preservation — 2026-12-12

Locally adapted upstream #4569: embedded glyph programs preserve editable imported text when its font is unavailable. Native save/reopen, clipboard and placement retain document-owned resources; text edits use a substitute and undo restores the original appearance. Runtime IDs stay private, source positions and embedding flags are retained, and malformed or ambiguous sources remain conservative. Native AI recovery stays independent. Scores and hour estimates are unchanged. [Scope and limits](docs/vectnor/embedded-font-preservation.md).


## AI text caching and ownership — 2026-12-12

Locally adapted #8262/#8379: an import-scoped editing-data context reuses decoded bytes and text across native attempts and page/frame recovery, including failed reads. Stories, defaults and frames move out of the parsed tree. Document semantics, warnings, original frames, named styles and embedded-font handling remain unchanged. Scores and hour estimates are unchanged. [Scope](docs/vectnor/ai-import-text-cache.md).


## Vertical text controls — 2026-12-13

Locally adapted #6480 with its prerequisites: default-omitted vertical character controls, manual Tate-chu-yoko blocks and offsets, upright Roman alignment, combining-cluster placement and English Character menu actions through existing text commands. Horizontal ligatures retain vertical-only settings without splitting. Native persistence and named-style resets include the controls. Existing path-type, ruby and proportional-metrics limits remain separate. Scores and hour estimates are unchanged. [Scope and verification](docs/vectnor/vertical-text-controls.md).

## Story-wide panel formatting — 2026-12-13

Selection-tool Character, Paragraph, font and Tabs changes reach every linked frame, with mixed-value reads, preview/cancel and one-step reset undo. Explicit command targets and Type-tool ranges retain their existing scope. This is Vectnor’s documented story-formatting rule; broader type gaps, scores and hours remain unchanged. [Scope and verification](docs/vectnor/story-wide-formatting.md).

## Linked-frame paragraph boundaries — 2026-12-13

Formats applied to a frame’s empty final paragraph survive reflow into empty or occupied successor frames; later explicit edits retain precedence. Complete paragraph attributes, Indic source bytes, frame geometry and undo/redo are covered. This adapts #7127 to existing area-text threads; newer list/path-thread foundations remain separate. Scores and hours are unchanged. [Scope and verification](docs/vectnor/thread-boundary-formatting.md).

## Font sample placement — 2026-12-13

Font samples center their visible glyph ink within menu rows, including faces with unusual vertical metrics. Row clipping preserves texture scale, and blank samples retain line-box placement. Adapted #11674 to the current bitmap preview renderer; no document typography or score/hour changes. [Scope and verification](docs/vectnor/font-sample-rows.md).

## Import source font folder — 2026-12-13

Imported documents with no save path offer the adjacent `Fonts` folder from their source location. Saved-document paths take precedence; existing search exclusions and automation read roots still govern the offer. Source tracking covers lossless templates and survives replacement and recovery using existing session metadata. No font is loaded or installed by offering the folder. Scores and hours are unchanged. [Scope and verification](docs/vectnor/source-font-folder.md).

## Grouped compound clipping paths — 2026-12-13

Clipping paths held in ordinary groups inside an AI compound path become that compound’s editable subpaths. Nested ordinary groups preserve the clipping indexes, so art is clipped with the compound’s fill rule instead of painting outside the mask. Current painted-clip compatibility checks and groups outside compounds retain their existing behavior. Scores and hours are unchanged. [Scope and verification](docs/vectnor/grouped-compound-clips.md).

## Indic fallback layout — 2026-12-14

Fallback prefers faces with script shaping support before nominal-only Unicode coverage. This corrects the reproduced Telugu default-font case, where a generic Unicode font drew detached marks despite the source text and editing clusters being intact. Explicit covering fonts and document-owned outline fonts retain their existing behavior. No stage, parity score or remaining-hour change. [Scope and verification](docs/vectnor/telugu-fallback-layout.md).

## Single-path Unite — 2026-12-14

The Pathfinder panel enables Unite for one contributing path or compound, matching the existing engine command. Divide and Outline also accept one operand; other operations keep their two-operand requirement. Repeat uses the same minimum and empty/noncontributing lone objects do not count as art. No geometry algorithm, native-format field or parity-score change. [Scope and verification](docs/vectnor/single-path-unite.md).

## Middle-click document tabs — 2026-12-14

A middle-click on a document tab or its close box follows the existing save/close flow. Modified documents ask first and Cancel retains their source. Closing another clean tab retains the active document and remaining view settings. This Vectnor addition is not scored; the current single-view model and broader window/view gaps remain. [Scope and verification](docs/vectnor/middle-click-tabs.md).

## Pathfinder Outline appearance — 2026-12-14

Outline takes the top visible non-None fill, otherwise the top visible painted stroke of positive width. The 1 pt edges retain that layer’s opacity, blend and overprint independently of object transparency. Hidden/None fills and hidden/zero-width strokes are skipped; zero-opacity layers retain zero opacity. Live effects and the destructive panel command share this rule. The newer Hard Mix/Soft Mix/Trap systems are absent and remain prerequisite work; their upstream helper changes are not claimed. No score or hours change. [Scope and verification](vectnor/outline-paint-style.md).

## Clean Up clipping masks — 2026-12-15

Clean Up skips the complete first-child clipping-mask subtree in both clipped groups and clipped layers, including compound/group members and empty text masks. Stray points, unpainted objects and empty text outside that subtree still follow the selected cleanup options, with one Undo/Redo step. Existing first-child mask ownership is retained; no geometry algorithm, document field or score change. [Scope and verification](vectnor/cleanup-clipping-masks.md).

## Compound transparency — 2026-12-15

Compound Make takes the effective backmost object’s paint and inherited transparency/mask; Release gives members the compound’s values, with independent mask-art IDs. Whole-member Copy/Cut preserves the parent appearance and mask while retaining unselected siblings. Nested mask cloning and clipboard layer-ID reservation cover stored art outside layer children. Partial-anchor fragment behavior, winding and true-Compound-only Release retain their current scope. No document field or score change. [Scope and verification](vectnor/compound-transparency.md).

## Pathfinder clipping — 2026-12-15

Destructive Pathfinder uses the renderer’s clipping outlines, including nested Group/Layer masks, compound holes and even-odd rules. Mask paths add no shapes; hidden operands retain their role where needed. Open Divide reuses the existing bounded planar map, retains filled open contours and clips cutters with capped sampling. Layers remain excluded as operation roots; live effects and newer Compound Shape/Trap systems remain outside this adaptation. [Scope, verification and limits](vectnor/pathfinder-clipping.md).

## Finite type proportions — 2026-12-15

Document Setup keeps superscript/subscript sizes and positions and small caps finite and within the existing ranges. Native save normalizes its copy before JSON serialization; native load bounds older settings. Valid settings, unrelated fields, source documents and language mappings are retained. This shared prerequisite does not add AI type-proportion import or editing-data save. [Scope and verification](vectnor/type-proportions-safety.md).

## AI Bounding Box crop — 2026-12-15

Single-page AI/AI-template Bounding Box imports keep original editable paths beyond the page. Page dimensions are checked before cropping and the requested output frame is applied after successful native comparison. Explicit page, layer and editing-data choices retain their meaning; stale dimensions retain the cropped-PDF fallback. Broader multi-artboard crop recovery, complex masks and editable AI export remain separate. [Scope and verification](docs/vectnor/ai-bounding-crop.md).

## Font-preview selection ranges — 2026-12-16

Successive font-picker hover/arrow previews edit the original selected byte range even after an earlier font moves characters into another linked frame. The sample, committed style and mixed family/style fields read that same original document; other Type-tool range reads keep their live-document scope. Current caret behavior, selected-story formatting, cancel and one-step choice/undo are retained. The newer upstream wheel-preview framework is absent and remains outside this adaptation. [Scope and verification](docs/vectnor/font-preview-range.md).
