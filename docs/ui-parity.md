# UI and interaction parity

> **Last reviewed:** 2026-12-16 · **Last updated:** 2026-12-16 · **Change:** minor (Smart Guides, stroke units and Properties controls, scores unchanged) · **Target:** public documentation and owner requirements

How Vectnor's tools, handles, snapping and panels behave next to Illustrator's. A vector illustrator's
trust is in the details: where a handle lands, what Shift and Alt do mid-drag, what a smart guide snaps to,
how far an arrow key nudges. This checklist is the work list for the **interaction-fidelity pass**
([gaps.md](gaps.md) G1). Part of [target-app-parity.md](target-app-parity.md).

**How it is measured:** from the tool state machines' own documentation and tests (`crates/tools/src/*.rs`,
`crates/ui-egui/src/canvas.rs`, `shortcuts.rs`, the `tests_*` files) against Illustrator's public documentation
(helpx tool pages and the keyboard-shortcut reference). Never against the running app: the clean-room rule
forbids launching or measuring Illustrator, so there has been **no side-by-side session**. Every "done" below is
"behaves as the documentation describes", which is weaker than "a power user can't tell". Status:
**done** (documented behaviour implemented and tested), **partial**, **missing**.

## Summary

| Area | % | Remaining (h) | Kind |
|---|---:|---:|---|
| Pen, Curvature and anchor tools | 85% | 6–10 | estimated |
| Direct Selection, handles and anchors | 85% | 5–8 | estimated |
| Smart guides and snapping | 70% | 8–12 | estimated |
| Transform handles, bounding box, Free Transform | 80% | 5–8 | estimated |
| Nudging, numeric entry, precision, units | 85% | 3–5 | estimated |
| Modifier keys and temporary tools | 80% | 5–8 | estimated |
| Keyboard shortcuts (default set) | 70% | 6–10 | estimated |
| Cursors | 75% | 3–5 | estimated |
| Panels, Control bar, Properties, context menus | 70% | 15–25 | estimated |
| Look and feel (layout, theme, metrics) | 80% | 5–10 | measured once against public screenshots on 2026-10-02; panels added since not re-measured |
| Accessibility (screen reader, keyboard-only canvas) | 20% | 15–25 | estimated: AccessKit on by default for egui widgets; canvas and custom panels not described, never tested with a screen reader |
| **UI/UX overall** | **~55%** | **~70–110** (overlaps the feature areas) | estimated |

The overall figure is lower than the rows because what users notice first (small differences across many
tools, never checked side by side) isn't captured row by row.

## Pen, Curvature and anchor tools

| Behaviour (Illustrator, public docs) | Status | Notes |
|---|---|---|
| Click: corner anchor; drag: smooth anchor with symmetric handles | done | Movement below three screen pixels remains a corner click; smooth-to-corner regression covered (#1663). |
| Shift constrains segments and handles to 45° | done | Illustrator's Constrain Angle preference is honoured (`constrainAngle`) |
| Alt mid-drag splits the handles (only the outgoing follows) | done | keeps the curve already shaped |
| Space mid-drag repositions the anchor, handles and all | done | |
| Click the first anchor to close; the drag shapes the closing curve | done | |
| Click the last anchor to retract its outgoing handle; drag from it to pull a new one | done | |
| Alt over a handle, anchor or segment acts as the Anchor Point tool | done | |
| Cmd/Ctrl lends the last-used selection tool | done | the path being drawn continues afterwards |
| Click an open path's end to continue it; click another path's end to join | done | #776 |
| Rubber Band preview | done | Preferences option |
| Auto Add/Delete on a selected path; Shift or the preference disables it | done | |
| Pen cursors (new path ×, continue /, close o, add +, delete −, convert ^) | partial | vector cursors exist; not every state verified |
| Each anchor snaps to Smart Guides and construction angles | done | `DrawSnap` |
| Curvature tool: click/drag points, double-click or Alt-click for a corner, temporary Direct Selection, point conversion | partial | modifiers requested in #975 |
| Add/Delete/Anchor Point tools; Anchor Point tool drags segments to reshape | done | |
| Pencil: Fidelity, Keep selected, Alt to Smooth, edit selected paths, close by proximity | partial | Keep selected is saved per tool. Optional Alt/Option smoothing is shared by Pencil/Paintbrush and borrows Smooth with its own saved fidelity; release/Escape restore the drawing tool. Open-end continuation works; interior path redrawing and unchecked Alt straight-line drawing remain gaps. [Pencil options reference](https://helpx.adobe.com/illustrator/desktop/draw-shapes-and-paths/draw-shapes/pencil-tool-options.html). |
| Join tool scrubbing, Average, Join with corner/smooth choice | done | |
| Simplify (slider, auto, corner angle threshold) | done | |

## Direct Selection, anchors and handles

| Behaviour | Status | Notes |
|---|---|---|
| Click/Shift-click anchors; marquee toggles with Shift | done | #483 |
| Drag a curved segment to bend it, a straight one to move its anchors | done | |
| Handles shown are the handles that drag; tolerance from Selection & Anchor Display | done | #494 |
| Drag a handle with Shift (45° about its anchor), Alt (move one handle alone) | done | handles snap to smart guides |
| Show handles when multiple anchors are selected; Highlight anchors on mouse over; anchor and handle size | done | Preferences › Selection & Anchor Display |
| Convert selected anchors to corner/smooth from the Control bar and Properties | done | |
| Align selected anchors to Selection or Artboard | done / partial | Panel/shared controls and engine move points/handles; unselected points remain fixed. Repeated alignment adds no history. Key anchors remain missing (#1641; #1216/#1276 dependencies). |
| Width Point Edit: Shift-double-click adjusts adjoining points | done | Saved geometry, Cancel and Undo/Redo regression coverage (#1630). |
| Cut path at selected anchors, Remove Anchor Points, Delete removes segments | partial | Delete removes all selected original anchor indexes and whole objects together; surviving paths remain selected. Newer independent segment-selection semantics remain outside this backport. |
| Live Corners widgets (radius readout, Alt-click cycles kind, double-click the Corners dialog) | done | clicking a widget without pre-selecting the anchor (#908) missing |
| Corners between curved sides, Relative rounding | missing | |
| Isolation mode by double-click, breadcrumbs, Esc to exit | done | Direct/Group Selection picks only the isolated subtree; selected paths win overlapping anchor hits (#1666, #1509). |
| "Magnetic" moves of selected anchors with a modifier (#955 request) | missing | not an Illustrator feature as documented; under discussion |

## Smart guides and snapping

| Behaviour | Status | Notes |
|---|---|---|
| Snap to anchors, centres, edges, artboards, bleed and ruler guides with magenta lines | done | `guides.rs` kinds: Anchor, Center, Edge, Artboard, Bleed, Guide |
| Anchor/Path labels ("anchor", "center", "path", "align") | done | |
| "intersect" label and snapping to path intersections | missing | |
| Construction guides at preference angles while drawing | done | #506 |
| Measurement labels while drawing, moving and resizing | partial | sizes and offsets; angle and distance readouts while drawing missing |
| Spacing guides (equal distances) | partial | for moves (#394); not for resizing or drawing |
| Snapping tolerance preference | done | |
| Snap to Point, Snap to Grid, Snap to Pixel; Pixel Preview | done | |
| Snap to Glyph | missing | menu stub |
| Tangent and perpendicular snapping for line endpoints (new in 30.0) | missing | |
| Snapping panel/popover consolidating the snap options (30.0) | missing | |
| Customisable rotation snap angle (#973) | missing | Illustrator: Constrain Angle and construction angles only |
| Ruler guides: drag out, select, move, delete, lock, Make/Release Guides | done | #414, #451 |
| Ruler guides as Layers rows: shown, hidden, locked and deleted with their layer; rows dragged to another layer | done | `guide.setLayer`; guides from older files go on a layer |
| Alt/Option swaps a new ruler guide's orientation while dragging from a ruler | done | Press/release updates the preview without pointer movement; snapping follows the effective axis. Existing-guide Alt-drag still copies. [Public shortcut reference](https://helpx.adobe.com/illustrator/using/default-keyboard-shortcuts.html). |
| Global and video rulers | missing | menu stubs |

## Transform handles, bounding box, Free Transform

| Behaviour | Status | Notes |
|---|---|---|
| Bounding-box handles: Shift proportional, Alt from centre, rotate outside the corners | done | |
| Rotated objects keep a rotated bounding box and their angle; Reset Bounding Box | done | |
| Free Transform, Scale and Reflect along a rotated box | missing | |
| Free Transform widget: constrain, free distort, perspective distort; the key-held variants | done | |
| Transform tools: click sets the reference point (snaps to anchors/centres), Alt-click opens the dialog, Alt-release copies | done | |
| Transform Again, Transform Each, Scale Strokes & Effects, Scale Corners | done | Transform Again after a type-area resize scales the type (gap) |
| Reference point locator (nine squares) in Control bar and Transform panel | done | |

## Nudging, numeric entry and precision

| Behaviour | Status | Notes |
|---|---|---|
| Arrow keys nudge by Keyboard Increment (0.001–1296 pt); Shift ×10; Alt copies | done | |
| Number fields: Up/Down step, Shift ×10, Cmd/Ctrl ÷10, wheel over a focused field | done | Shift+arrow in the Stroke weight field doesn't step by 10 (#991) |
| Arithmetic in fields (`+ - * /`) and unit suffixes (`3 mm`, `1in`, `2p6`) | done | `Unit::parse`; mixed units in one expression not verified |
| Units: pt, pc, in, mm, cm, px, ft-in, m, yd, ft; General/Stroke/Type units | done | units preference reverting to points on SVG output reported (#864) |
| Field precision: 3 decimals for steps; values kept as f64 | done | |
| Scrubby labels (beyond Illustrator) | done | #400 |
| Dialogs open with the first field focused and selected; Enter confirms | done | |

## Modifier keys and temporary tools

| Behaviour | Status | Notes |
|---|---|---|
| Space: Hand; Cmd+Space / Cmd+Alt+Space: zoom in/out; middle button pans | done | |
| Cmd/Ctrl: last-used selection tool; Cmd+Alt: Group Selection inside Direct Selection | partial | |
| Alt-drag duplicates (objects, artboards with their art) | done | |
| Shape tools: Shift constrains, Alt from centre, Space moves while dragging, arrows change sides/points/rows | done | |
| Tool double-click opens its options | done | |
| Per-platform mapping (Cmd ↔ Ctrl, Option ↔ Alt) | done | |
| Every tool's modifiers checked against the shortcut reference | missing | this is the fidelity pass |

## Keyboard shortcuts

~110 distinct modified shortcuts on menu commands plus single-key tool shortcuts for the default toolbar
(`crates/tools/src/catalog.rs`), a shortcut editor with chords, and saved sets. Not yet diffed item by item
against Illustrator's published default shortcut list; estimated ~70% of it. Remaining: the panel shortcuts,
the type shortcuts (tracking/kerning/leading/baseline steps with Alt/Shift), and selection shortcuts in the
Layers panel. Eligible parameter-free panel commands and Duplicate can now receive shortcuts (#1549/#1580).

## Panels, Control bar, Properties, context menus

| Behaviour | Status | Notes |
|---|---|---|
| ~40 panels with ≡ menus; dock, icon column, collapse, tabs | done | 51 panel modules incl. tests |
| Panels float inside the window, stack, dock back | done | #495 |
| Floating groups stack into sets; sets dock as extra dock columns (a multi-column dock); groups drop anywhere in a set or column, or onto its tabs; a column taller than the window scrolls | done | `window.panel.float {below, above}`, `window.panel.dock {column}` |
| Panels outside the app window (another monitor) | missing | single OS window |
| Properties panel per context (every selection type's Quick Actions) | partial | |
| Contextual task bar | done | |
| Control bar with Transform and Stroke popovers | done | |
| Canvas context menu | done | Layers rows, panels and type have none (gap) |
| Blend panel (30.7) | missing | Blend Options dialog exists |
| SVG Interactivity, Retype, Comments, Version History panels | missing | the last two are cloud features (out of scope) |
| Middle-click a document tab or its × to close it (Vectnor addition; not scored) | done | Existing unsaved-change prompt; Cancel/source and other documents’ views preserved. [Evidence](vectnor/middle-click-tabs.md). |
| Workspaces (save, reset, switch) | done | Welcome hides editing controls without changing the saved workspace; document tabs and New/Open return to editing. |
| Canvas scrollbars when zoomed in (project owner requirement) | done | Overflowing axes get draggable scrollbars; ranges follow rotated artboards/artwork and free panning. Fit, Welcome and Presentation hide them. |
| Welcome page without editing tools or panels (project owner requirement) | done | `lib.rs` gates the editor workspace while `menus::home_showing` is true. Recent files are artwork thumbnail cards; the page scrolls in short windows. |
| Preferences: every option acts | partial | ~17 stored but unused (#394) |

## Reviewed correctness fixes

- [UI review](vectnor/ui-review-2026-12-16.md) covers six-point Selection guide labels (#12286, #12365), unit-aware stroke controls (#12340) and Properties tool dialogs and Liquify fields (#12325). Preview effects remain partial.

- Current font-picker previews, samples and mixed family/style reads retain the original Type selection across linked-frame reflow (#11599). [Evidence](vectnor/font-preview-range.md).

- Native documents open with bounded Document Setup type defaults; valid values and existing language mappings remain exact. Saving normalizes a copy, preserving source state (#4952). [Evidence](vectnor/type-proportions-safety.md).

- Destructive Pathfinder follows visible nested mask regions, visible source paint and empty-operand roles; bounded open Divide retains source fills, with atomic limit/error handling and exact history (#8102). [Evidence and sampling limits](vectnor/pathfinder-clipping.md).

- Compound Make/Release and whole-member Copy/Cut retain effective paint/transparency/masks; Cut keeps unselected siblings, Copy pins inherited gradients and nested mask copies have independent stored IDs (#10189). [Evidence](vectnor/compound-transparency.md).

- Clean Up retains complete clipping-mask subtrees in groups and layers, including compound/group members and blank text; ordinary junk removal and Undo/Redo remain active (#9793). [Evidence](vectnor/cleanup-clipping-masks.md).

- Shape Builder line grids merge through shared edges; persisted loose-piece cutting regression fixed. Other region cases remain.
- Paint/Appearance restore a visible 1 pt stroke when adding color to an unpainted zero-width stroke; explicit painted zero widths and other appearance items remain.
- Saved views reject malformed coordinates and rotation before changing document/history.

## Look and feel

Medium Dark theme and four brightness levels, the categorized and Advanced toolbars, 35 pt document tabs,
33 pt panel tabs, hint bar, contextual task bar and native macOS menus, restyled to values measured from
public screenshots on 2026-10-02 (~75–80% then). Missing: a System theme that follows the OS (#825), a
re-measure of the panels added since.

## Local interaction follow-up — 2026-10-17

- [x] Typed panel fields commit on focus loss before a canvas click selects another object; Escape drops typed edits and externally changed values replace stale buffers.
- [x] Direct Selection Escape cancels anchor/handle/segment/object drag states using the current tool APIs.
- [x] Filled Pencil paths preserve Stroke None. Liquify segment expansion is capped.
- [x] Arithmetic handles signed operands, negative picas and mixed multiplication/division; input/depth caps reject excessive expressions.

The [upstream audit](vectnor/UPSTREAM_AUDIT.md) records source pins, verification and deferred guide/widget cancellation. Scores and estimates are unchanged.

## Local interaction follow-up — 2026-10-21

Double-click text editing returns to the invoking tool on Escape; typed text claims keys before shortcuts. Dropdown choices close the popup, Transform menu flips use the selected reference point, layers ignore a second double click while already renaming, and isolated Wand/container guards have focused coverage. [Pinned PR audit](vectnor/UPSTREAM_AUDIT.md). Scores unchanged.

## Local interaction follow-up — 2026-10-22

Exact-size rectangle/ellipse Alt-click uses the click as its centre; Polygon/Star counts persist through tool settings. Zero endpoint edit/close distances disable those Pencil/Paintbrush behaviors. Clipped art stays above its clipping path. Welcome thumbnails/Open Recent reuse an open tab, retaining unsaved work; Properties/Layers scrollbars leave controls visible. These are focused regressions, not a full interaction assessment. [Pinned audit](vectnor/UPSTREAM_AUDIT.md). Scores unchanged.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-16 | minor | [UI review](vectnor/ui-review-2026-12-16.md) covers Smart Guide labels, readable stroke units and active tool controls in Properties. Estimates unchanged. |
| 2026-12-16 | minor | #11599: current font-picker previews keep the original Type selection across linked-frame reflow; samples and committed mixed font fields use the matching snapshot. Cancel, choice, undo and persistence verified. Scores and hours unchanged. |
| 2026-12-15 | minor | #4952 and required current native I/O boundaries: type proportions use finite defaults and documented ranges, saved on a copy; valid settings and language metadata retained. Scores unchanged. |
| 2026-12-15 | minor | #8102: destructive Pathfinder uses visible clipped geometry, nested mask regions and visible source paint; bounded open-Divide prerequisites verified. Scores unchanged. |
| 2026-12-15 | minor | #10189: compound Make/Release retain effective transparency and opacity masks; whole-member Copy/Cut and nested-mask identity prerequisites verified. Scores unchanged. |
| 2026-12-15 | minor | #9793: Clean Up preserves the complete clipping-mask subtree in groups and layers while removing ordinary junk. Source copyright wording restored; scores unchanged. |
| 2026-12-14 | minor | #6568: middle-click tab closing uses the existing save prompt; Cancel/source and other views retained. Vectnor addition, not scored. |
| 2026-12-14 | minor | #11663: Pathfinder Unite accepts one path/compound; Repeat uses each operation’s operand requirements. Scores unchanged. |
| 2026-10-22 | minor | Nineteen reviewed upstream scopes for ordered Indic/AltGr input, threaded text, brush references, clipping, EPS/CSS, exact-size shapes, Recent tabs and panel scrolling. Scores unchanged; no upload. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-21 | minor | Thirty-two reviewed local upstream adaptations: Indic caret/joiners, style resets, selection, bounded mesh/EMF processing, CSV/SVG and raster-scale export correctness. Scores unchanged; no upload. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-17 | minor | Eighteen reviewed upstream adaptations for save/export safety, bounded processing, automation framing and editing; scores unchanged. [Audit](vectnor/UPSTREAM_AUDIT.md). No upload. |
| 2026-10-13 | minor | Reviewed upstream correctness pass: twenty updated adaptations and two alignment dependencies; English interface/Indic text retained; scores unchanged. See the [audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-12 | minor | Optional Alt/Option smoothing from Pencil/Paintbrush borrows the saved Smooth tool, preserves Cmd selection priority and restores the original tool on release/cancel. Scores unchanged. |
| 2026-10-12 | minor | Pencil/Paintbrush Keep selected is configurable and saved per tool; previews remain selected, completed/continued strokes follow the setting with one undo step. Scores unchanged. |
| 2026-10-12 | minor | New ruler guides switch orientation with Alt/Option, including stationary-pointer previews and snapping on the effective axis; one undo step. Scores and estimates unchanged. |
| 2026-10-12 | minor | Nine reviewed upstream fixes adapted: Shape Builder seams/cutting, EPS angle hangs, renderer safety, saved views, MCP no-replay, stroke visibility, DXF closed splines and stable generated sources. Pagenor structure/provenance conventions aligned; scores unchanged. |
| 2026-10-12 | minor | Horizontal/vertical canvas scrollbars follow zoom, rotation and Hand/wheel panning; dragging pans without editing artwork. Hidden when the document fits, on Welcome and in Presentation. Parity scores unchanged. |
| 2026-10-12 | minor | Welcome recent files are clickable artwork thumbnails with names/folders, bounded background preview loading, and scrolling on small windows. Parity scores unchanged. |
| 2026-10-12 | minor | Welcome hides editing toolbars, docked/floating panels and status controls; opening or choosing a document restores the saved workspace. Parity scores unchanged. |
| 2026-10-12 | minor | Community links, commands and unused icons removed; About shows Appaji Ambarisha as developer and retains Contributors/Models tabs. Parity scores unchanged. |
| 2026-10-12 | minor | Renamed to Vectnor; supplied theme icons, wordmarks, About/splash artwork and document icons integrated. Parity estimates unchanged. |
| 2026-10-10 | major | First checklist, built from the tool sources and tests against Illustrator 2026's public documentation |

| 2026-10-12 | minor | Removed retired branding, upstream promotional links and screenshots; Vectnor platform identity and supplied artwork remain. Parity estimates unchanged. |

## Single-path Unite — 2026-12-14

The Pathfinder panel enables Unite for one contributing path or compound, matching the existing engine command. Divide and Outline also accept one operand; other operations keep their two-operand requirement. Repeat uses the same minimum and empty/noncontributing lone objects do not count as art. No geometry algorithm, native-format field or parity-score change. [Scope and verification](vectnor/single-path-unite.md).

## Middle-click document tabs — 2026-12-14

A middle-click on a document tab or its close box follows the existing save/close flow. Modified documents ask first and Cancel retains their source. Closing another clean tab retains the active document and remaining view settings. This Vectnor addition is not scored; the current single-view model and broader window/view gaps remain. [Scope and verification](vectnor/middle-click-tabs.md).

## Clean Up clipping masks — 2026-12-15

Clean Up skips the complete first-child clipping-mask subtree in both clipped groups and clipped layers, including compound/group members and empty text masks. Stray points, unpainted objects and empty text outside that subtree still follow the selected cleanup options, with one Undo/Redo step. Existing first-child mask ownership is retained; no geometry algorithm, document field or score change. [Scope and verification](vectnor/cleanup-clipping-masks.md).

## Compound transparency — 2026-12-15

Compound Make takes the effective backmost object’s paint and inherited transparency/mask; Release gives members the compound’s values, with independent mask-art IDs. Whole-member Copy/Cut preserves the parent appearance and mask while retaining unselected siblings. Nested mask cloning and clipboard layer-ID reservation cover stored art outside layer children. Partial-anchor fragment behavior, winding and true-Compound-only Release retain their current scope. No document field or score change. [Scope and verification](vectnor/compound-transparency.md).

## Pathfinder clipping — 2026-12-15

Destructive Pathfinder uses the renderer’s clipping outlines, including nested Group/Layer masks, compound holes and even-odd rules. Mask paths add no shapes; hidden operands retain their role where needed. Open Divide reuses the existing bounded planar map, retains filled open contours and clips cutters with capped sampling. Layers remain excluded as operation roots; live effects and newer Compound Shape/Trap systems remain outside this adaptation. [Scope, verification and limits](vectnor/pathfinder-clipping.md).

## Finite type proportions — 2026-12-15

Document Setup keeps superscript/subscript sizes and positions and small caps finite and within the existing ranges. Native save normalizes its copy before JSON serialization; native load bounds older settings. Valid settings, unrelated fields, source documents and language mappings are retained. This shared prerequisite does not add AI type-proportion import or editing-data save. [Scope and verification](vectnor/type-proportions-safety.md).

## Font-preview selection ranges — 2026-12-16

Successive font-picker hover/arrow previews edit the original selected byte range even after an earlier font moves characters into another linked frame. The sample, committed style and mixed family/style fields read that same original document; other Type-tool range reads keep their live-document scope. Current caret behavior, selected-story formatting, cancel and one-step choice/undo are retained. The newer upstream wheel-preview framework is absent and remains outside this adaptation. [Scope and verification](vectnor/font-preview-range.md).
