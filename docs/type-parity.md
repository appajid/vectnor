# Type parity

> **Last reviewed:** 2026-12-16 · **Last updated:** 2026-12-16 · **Change:** minor (font-preview selection range #11599; scores unchanged) · **Target:** public documentation and owner requirements

Type is Illustrator's largest single area by use (weight 13 of 105 across "Type core" and "Type advanced" in
[target-app-parity.md](target-app-parity.md)). This checklist lists the features one by one. Status is from the
code and tests (`crates/text`, `crates/engine/src/cmd/type*.rs`, `textstyles.rs`, `crates/tools/src/text.rs`)
against Illustrator's public documentation; **estimated** unless noted.

## Summary

| Part | % | Remaining (h) |
|---|---:|---:|
| Type core (point, area, path type, Character/Paragraph, styles, threading, OpenType, fonts) | 80% | 14–19 |
| Type advanced (CJK composition, Middle Eastern, spelling, Touch Type, Retype, variable fonts) | 50% | 20–28 |

## Checklist

| Feature | Status | Notes |
|---|---|---|
| Document Setup type proportions | verified locally | Superscript/subscript and small caps receive finite defaults and range bounds; native save/load uses the shared helper, with valid settings and language metadata retained (#4952). [Scope](vectnor/type-proportions-safety.md). |
| Indic Unicode text and shaping | partial, regression tested | English-only interface preserves document text. Nine-script matra/conjunct and equal-style run-split checks run with suitable installed/craft-fonts fonts; edit/undo/redo/native round trip is font-independent. Devanagari hit testing, ZWNJ fallback, zero-advance/wrapped bidi stops and grapheme-safe Left/Right/Delete have focused regressions. Comprehensive IME, selection and editable export fidelity remain unassessed. No new font assets.  Script-aware fallback now prefers GSUB current/legacy script tags or AAT over nominal-only coverage, with ten-script original regressions; [scope](vectnor/telugu-fallback-layout.md). |
| Point, area and type-on-a-path type; vertical variants | done / partial | vertical point, area and path type have initial support |
| Area Type Options (rows, columns, inset, first baseline, Auto Size, Shrink Text to Fit) | done | |
| Threaded text, Fit Headline, Text Wrap | done | Empty final paragraphs retain edits across reflow (#7127); [scope](vectnor/thread-boundary-formatting.md). |
| Type on a Path effects and options; brackets | done | #429 |
| Character and Paragraph panels, styles with overrides | done | Capture includes supported default-valued attributes; empty text keeps its insertion style. Auto leading is explicit, redefinition propagates resets while keeping local overrides, with UI/history/native serialization tests. Mixed-value display for differing paragraphs remains missing. |
| OpenType panel, Glyphs panel, alternates | done | Contextual feature values, unencoded glyphs and font-bound choices; Highlight Alternate Glyphs preference unused (#394) |
| Font menu: samples, live preview, filters, favourites; font matching by any name; Find Font | done | #339 |
| Embedded fonts for unavailable faces | implemented, bounded | #4569: carried glyphs retain editable imported text through native reopen and clipboard; edits take a substitute, undo restores original. [Limits](vectnor/embedded-font-preservation.md). |
| Variable fonts | partial | named instances as styles; axis sliders missing |
| Colour fonts (OpenType SVG / COLR) | partial | |
| Every-line and Single-line composers | done | tuned by eye, never compared side by side |
| Hyphenation… and Justification… options | missing | |
| Optical Margin Alignment | missing | menu stub |
| Tab stops and leaders; Tabs panel | partial | Tabs panel and stops with leaders in the model (`text.tabs.set`); leader drawing not verified against the docs |
| Hidden characters (Show Hidden Characters) | done | `type.hiddenCharacters` |
| Spell check (Check Spelling, Auto Spell Check, custom dictionary) | missing | menu stubs; needs an openly licensed dictionary |
| Smart Punctuation, Change Case, Find & Replace | done | |
| Touch Type tool | missing | listed in the toolbar, not implemented |
| Retype (identify fonts in outlines/images) | missing | Illustrator's uses a cloud model |
| Snap to Glyph | missing | menu stub |
| Middle Eastern: bidirectional layout, Paragraph Direction | done | |
| Middle Eastern: Character Direction, digit types, kashidas, Middle Eastern composers, split caret | missing | |
| CJK: input methods (marked text, candidate window) | done | |
| CJK: kinsoku (Hard, Soft, None), Line-end Punctuation Half Width, tate-chu-yoko (auto) | done / partial | custom kinsoku sets, the Mojikumi Settings dialog and the other mojikumi sets missing |
| CJK: manual Tate-chu-yoko, Roman alignment, ruby and proportional metrics | partial | Manual point/area blocks, offsets and upright Roman controls implemented locally (#6480 prerequisites); ruby and `vpal`/`palt` remain missing. |
| Inline symbols in text | beyond Illustrator | not scored |

## Local verification — 2026-10-12

All seven `cargo xtask ci` gates pass: 5,123 tests passed, none failed, four existing tests ignored;
WASM checks pass. All nine Indic shaping cases ran locally with suitable installed fonts (no font binaries
added). The native app was launched with `VECTNOR_LOCALE=fr-FR` and `VECTNOR_NO_PREFS=1`: Preferences
remained English with no language field. Native canvas screenshots show all nine scripts, and real
Telugu `ui.text` input is preserved. Saving and reopening `.vcnr` retains every source string and produces
an identical PNG render (SHA-256 comparison). The reopened window stopped presenting frames, so the
artwork was verified through `ui.render`; the earlier preferences/canvas screenshots were inspected.
Evidence stays local under `/tmp/vectnor-english-*`; no GitHub upload. This remains focused regression
coverage, not a claim of complete Indic IME/editor/export parity.

## Local input and threading follow-up — 2026-10-22

Bengali Backspace and replacement text in one frame, typed text/editing keys/Enter/IME ordering, AltGr typing without command activation and middle-frame thread release receive focused coverage. Half-form tests build positive/negative fixtures in memory from existing OFL bytes and require actual shaping capability. No new font file or interface translation. Comprehensive Indic IME/export parity remains unassessed. [Pinned audit](vectnor/UPSTREAM_AUDIT.md). Scores unchanged.

## AI original text frames

The AI fallback importer can recover an original multiline area/point text frame and its
styled runs, rather than retaining one object per printed line or fragment. Distinct source
frames remain distinct. Complete text, orientation, context and unique ownership must agree;
uncertain cases remain unchanged. [Evidence and limits](vectnor/AI_IMPORT.md#original-text-frames--2026-10-22).
This is an import improvement; type-core/advanced scores and remaining hours are unchanged.

The supplied multi-artboard case also retains both original linked-frame pairs. Translated
area paths, default identity point matrices and superscript/subscript positions are read.
Missing fonts can still change wrapping and leave text overset; unsupported affine area transforms remain conservative.

AI/AIT import notes now report overflow in the final visible text layout after linked
stories reflow, retaining all text and original frame dimensions. Fitting/hidden/point text
and native payload restores avoid spurious notes; bounded checks report incomplete review.
[Evidence](vectnor/AI_IMPORT.md#general-ai-overflow-reporting--2026-10-25). Scores unchanged.

## Story formatting

| Behaviour | Status | Evidence |
|---|---|---|
| Selected linked-story Character/Paragraph/font/Tabs edits and mixed reads | implemented locally | #7385; [scope](vectnor/story-wide-formatting.md); Type range/explicit engine targets preserved |

## Font previews

| Behaviour | Status | Evidence |
|---|---|---|
| Repeated current font previews across linked-frame boundaries | verified locally | #11599; original range, snapshot sample/style/mixed fields, exact cancel/choice/undo and native disk reopen. [Scope](vectnor/font-preview-range.md). |
| Font sample centering and clipping with unusual vertical metrics | implemented locally | #11674; [scope](vectnor/font-sample-rows.md). |

## Font discovery

| Behaviour | Status | Evidence |
|---|---|---|
| Offer the source package Fonts folder before an imported document is saved | implemented locally | #9302; [scope](vectnor/source-font-folder.md); saved paths, read roots and search rules retained. |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-16 | minor | #11599: current font-picker previews keep the original Type selection across linked-frame reflow; samples and committed mixed font fields use the matching snapshot. Cancel, choice, undo and persistence verified. Scores and hours unchanged. |
| 2026-12-15 | minor | #4952 and required current native I/O boundaries: type proportions use finite defaults and documented ranges, saved on a copy; valid settings and language metadata retained. Scores unchanged. |
| 2026-12-14 | minor | Telugu/Indic fallback prefers script shaping rules over nominal Unicode coverage; explicit font choices retained. Scores unchanged. |
| 2026-12-13 | minor | #9302: imported documents offer their source Fonts folder; read roots and saved paths respected. Scores unchanged. |
| 2026-12-13 | minor | #11674: visible font-sample ink centers in its row; clipping preserves scale. Scores unchanged. |
| 2026-12-13 | minor | #7127: edited final insertion paragraphs retain formatting across linked-frame reflow; scores unchanged. |
| 2026-12-13 | minor | #7385: linked-story Character, Paragraph, font and Tabs scope, mixed reads and grouped reset undo; scores unchanged. |
| 2026-12-13 | minor | #6480 plus vertical character controls, manual blocks and upright cluster layout; scores unchanged. |
| 2026-12-12 | minor | #8262/#8379 reuse AI text reads and move parsed text parts; behavior and scores unchanged. |
| 2026-12-12 | minor | #4569 embedded font preservation: document-owned resources, native/clipboard lifecycle, edit/undo and export flags. Scores unchanged. |
| 2026-12-12 | minor | Ligature stops, joined feature ranges, glyph-choice persistence and contextual/unencoded Glyphs UI. [Audit](vectnor/upstream-joined-text-2026-12-12.json). Scores unchanged. |
| 2026-12-11 | minor | AI paragraph runs that refer directly to a style sheet resolve through the bounded inheritance chain; spacing, alignment, hyphenation and tabs retain overrides. Invalid indices fall back to Normal/defaults. No new style catalog. [Audit](vectnor/UPSTREAM_AUDIT.md). Scores unchanged. |
| 2026-11-11 | minor | Modern AI ATE paragraph tab stops retain inherited alignments/positions with bounded storage; right-aligned LTR area tabs keep labels left and final values right. Original frames/first baselines/leading remain; no legacy AI type claim. [Pinned audit](vectnor/UPSTREAM_AUDIT.md). Scores unchanged. |
| 2026-11-11 | minor | Deferred follow-up: language-aware shaping, eleven licensed Indic hyphenation pattern sets using current 6/3/3 limits, AI Normal-style inheritance and mutual mask/pattern guards. English UI; no new fonts/dependencies; scores unchanged. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-11-11 | minor | Fifteen reviewed upstream scopes: inherited AI character styles, editing-data opening/decoding, bounded font/layout parsing, Unicode/colour input and canvas release position. Existing Indic text and original-frame recovery retained; scores unchanged. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-31 | minor | Reviewed whole-grapheme fallback and available font-style selection. Synthetic Indic tests check common-face selection for base/vowel signs; existing shaping/editing tests retained. AI All Caps and Small Caps preserve original characters; custom source Small Caps size remains unread. No new font files; see docs/vectnor/UPSTREAM_AUDIT.md. |
| 2026-10-25 | minor | Reviewed upstream #3755/#3861/#3921/#3735/#3827: split PostScript font names resolve after installation, concurrent font lookups publish complete families and retry loaded fallback faces, collection enumeration is bounded, and Convert To Point Type removes a linked frame with its own text once. No font files added; missing fonts remain a document limitation. See docs/vectnor/UPSTREAM_AUDIT.md. |
| 2026-10-25 | minor | General AI text-overflow notes after linked-story reflow; contents and original frame sizes retained. Scores unchanged. [Evidence](vectnor/AI_IMPORT.md#general-ai-overflow-reporting--2026-10-25). |
| 2026-10-22 | minor | Supplied two-artboard AI: recover translated and linked original text frames, identity point matrices, saved first baselines and script positions; 143 fragments become 10 text objects locally. Scores unchanged. [Evidence](vectnor/AI_IMPORT.md#multi-artboard-linked-frames--2026-10-22). |
| 2026-10-22 | minor | Recover original AI text frames during artwork fallback: multiline and mixed-style text stays together; ambiguous ownership stays unchanged. Scores unchanged. [Evidence](vectnor/AI_IMPORT.md#original-text-frames--2026-10-22). |
| 2026-10-22 | minor | Nineteen reviewed upstream scopes for ordered Indic/AltGr input, threaded text, brush references, clipping, EPS/CSS, exact-size shapes, Recent tabs and panel scrolling. Scores unchanged; no upload. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-21 | minor | Thirty-two reviewed local upstream adaptations: Indic caret/joiners, style resets, selection, bounded mesh/EMF processing, CSV/SVG and raster-scale export correctness. Scores unchanged; no upload. [Audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-13 | minor | Reviewed upstream correctness pass: twenty updated adaptations and two alignment dependencies; English interface/Indic text retained; scores unchanged. See the [audit](vectnor/UPSTREAM_AUDIT.md). |
| 2026-10-12 | scope | English-only interface by owner request; Indic document text retained with nine-script shaping and edit/undo/redo/native round-trip checks. Historical readiness estimates unchanged pending reassessment. |
| 2026-10-10 | major | First checklist, split out of the parity table's Type core and Type advanced rows |

## Local AI/Indic follow-up — 2026-12-11

AI named-key text, stroked type and manual kerning have focused regressions, including original box ownership, later linked frames and horizontal scale. Unicode source text, combining marks and ZWJ/ZWNJ are retained across kerning/style runs. Indic digits also work in numeric fields. Broader caret/IME and named-style-catalog work remains open; scores/hours unchanged. [Evidence](vectnor/upstream-ai-indic-2026-12-11.json).

Indic shaping follow-up in this batch: a style/kerning boundary inside a grapheme now takes effect at the next grapheme, retaining the complete syllable/combining sequence in one fallback span. Source runs remain intact for editing. Glyph IDs and source-byte clusters are regression checked.

## Imported paragraph styles — 2026-12-12

Named AI paragraph definitions, explicit links and local overrides are retained and use source-scaled spacing/tabs. Apply/Clear Overrides and Redefine use the same supported attribute map as import. Uniform area/path frame scaling preserves geometry and first baselines. Live parent-style graphs and newer paragraph-option models remain absent; scores/hours unchanged. [Evidence](vectnor/upstream-paragraph-styles-2026-12-12.json).

## Ligature carets and joined alternates — 2026-12-12

Font-provided or equal-grapheme inner caret stops now drive clicking, arrow movement and partial selection, including RTL, vertical and path text. Feature-only style spans shape together with byte-range OpenType values such as `salt=2`; contextual alternatives and explicit glyph choices retain Unicode. The Glyphs panel includes contextual selection and unencoded glyphs. Geometry/paint boundaries and existing Indic fallback safeguards remain. Newer styled-harakat, manual vertical Roman alignment and composite-font systems remain separate work. Stage, scores and hours remain unchanged. [Source audit and verification](vectnor/upstream-joined-text-2026-12-12.json).


## Embedded font preservation — 2026-12-12

Locally adapted upstream #4569: embedded glyph programs preserve editable imported text when its font is unavailable. Native save/reopen, clipboard and placement retain document-owned resources; text edits use a substitute and undo restores the original appearance. Runtime IDs stay private, source positions and embedding flags are retained, and malformed or ambiguous sources remain conservative. Native AI recovery stays independent. Scores and hour estimates are unchanged. [Scope and limits](vectnor/embedded-font-preservation.md).


## AI text caching and ownership — 2026-12-12

Locally adapted #8262/#8379: an import-scoped editing-data context reuses decoded bytes and text across native attempts and page/frame recovery, including failed reads. Stories, defaults and frames move out of the parsed tree. Document semantics, warnings, original frames, named styles and embedded-font handling remain unchanged. Scores and hour estimates are unchanged. [Scope](vectnor/ai-import-text-cache.md).


## Vertical text controls — 2026-12-13

Locally adapted #6480 with its prerequisites: default-omitted vertical character controls, manual Tate-chu-yoko blocks and offsets, upright Roman alignment, combining-cluster placement and English Character menu actions through existing text commands. Horizontal ligatures retain vertical-only settings without splitting. Native persistence and named-style resets include the controls. Existing path-type, ruby and proportional-metrics limits remain separate. Scores and hour estimates are unchanged. [Scope and verification](vectnor/vertical-text-controls.md).

## Story-wide panel formatting — 2026-12-13

Selection-tool Character, Paragraph, font and Tabs changes reach every linked frame, with mixed-value reads, preview/cancel and one-step reset undo. Explicit command targets and Type-tool ranges retain their existing scope. This is Vectnor’s documented story-formatting rule; broader type gaps, scores and hours remain unchanged. [Scope and verification](vectnor/story-wide-formatting.md).

## Linked-frame paragraph boundaries — 2026-12-13

Formats applied to a frame’s empty final paragraph survive reflow into empty or occupied successor frames; later explicit edits retain precedence. Complete paragraph attributes, Indic source bytes, frame geometry and undo/redo are covered. This adapts #7127 to existing area-text threads; newer list/path-thread foundations remain separate. Scores and hours are unchanged. [Scope and verification](vectnor/thread-boundary-formatting.md).

## Font sample placement — 2026-12-13

Font samples center their visible glyph ink within menu rows, including faces with unusual vertical metrics. Row clipping preserves texture scale, and blank samples retain line-box placement. Adapted #11674 to the current bitmap preview renderer; no document typography or score/hour changes. [Scope and verification](vectnor/font-sample-rows.md).

## Import source font folder — 2026-12-13

Imported documents with no save path offer the adjacent `Fonts` folder from their source location. Saved-document paths take precedence; existing search exclusions and automation read roots still govern the offer. Source tracking covers lossless templates and survives replacement and recovery using existing session metadata. No font is loaded or installed by offering the folder. Scores and hours are unchanged. [Scope and verification](vectnor/source-font-folder.md).

## Indic fallback layout — 2026-12-14

Fallback prefers faces with script shaping support before nominal-only Unicode coverage. This corrects the reproduced Telugu default-font case, where a generic Unicode font drew detached marks despite the source text and editing clusters being intact. Explicit covering fonts and document-owned outline fonts retain their existing behavior. No stage, parity score or remaining-hour change. [Scope and verification](vectnor/telugu-fallback-layout.md).

## Finite type proportions — 2026-12-15

Document Setup keeps superscript/subscript sizes and positions and small caps finite and within the existing ranges. Native save normalizes its copy before JSON serialization; native load bounds older settings. Valid settings, unrelated fields, source documents and language mappings are retained. This shared prerequisite does not add AI type-proportion import or editing-data save. [Scope and verification](vectnor/type-proportions-safety.md).

## Font-preview selection ranges — 2026-12-16

Successive font-picker hover/arrow previews edit the original selected byte range even after an earlier font moves characters into another linked frame. The sample, committed style and mixed family/style fields read that same original document; other Type-tool range reads keep their live-document scope. Current caret behavior, selected-story formatting, cancel and one-step choice/undo are retained. The newer upstream wheel-preview framework is absent and remains outside this adaptation. [Scope and verification](vectnor/font-preview-range.md).
