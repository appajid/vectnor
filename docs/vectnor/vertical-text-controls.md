# Vertical text controls

Local adaptation of [#6480](https://github.com/storytold/vectorcraft/pull/6480), with the character controls and point/area layout it requires. The interface stays English.

Enable **Show East Asian Options** in Type preferences, then use the Character panel menu:

- **Standard Vertical Roman Alignment** stands half-width characters upright individually.
- **Tate-chu-yoko** marks a horizontal block inside a vertical column, including a single character, letters or a number longer than three digits. Automatic two/three-digit blocks retain their existing behavior.
- **Tate-chu-yoko Settings** opens editable fields inside the Character panel and stores Up/Down and Left/Right in points. Positive values move a manual block up or right. The first character supplies the cell size and offsets for the whole block. Automatic digit blocks ignore these offsets.

The controls act on the text selection or selected text objects through existing commands. Mixed selections remain mixed until changed. Offsets are limited to ±1296 points and non-finite stored values cannot enter transforms. Native files omit default values, preserving older documents. Character styles capture these defaults so redefining a style or clearing overrides can reset them.

Horizontal text retains the stored settings without changing its shaping or breaking ligatures across those settings. Vertical text keeps distinct settings per character. Upright combining glyphs share their original cluster's turn; manual blocks stop at soft line separators and inline artwork and remain atomic at narrow-frame line breaks. Shrink Text to Fit scales offsets with the text. Existing vertical path-type limitations remain separate; this batch adds point/area controls, not a new path composer, ruby or proportional vertical metrics.

Behavior references: [current public guide](https://helpx.adobe.com/illustrator/desktop/design-with-text/edit-format-text/format-east-asian-characters-in-vertical-text.html) and [published formatting guide](https://helpx.adobe.com/lu_en/illustrator/using/formatting-asian-characters.html). No vendor software or installation was inspected. [Pinned source and verification](upstream-vertical-controls-2026-12-13.json). No new dependencies, assets, font binaries or interface translations. Work stays local.

All eight CI gates pass: 5,535 tests, zero failures and four existing ignored tests (sixteen new regressions). Native menu toggles, typed 4 pt/7 pt offsets, menu Undo/Redo and exact node/PNG native save/reopen passed. Native and actual web WASM builds pass. The supplied AI retains its ten editable text objects, two linked pairs, original frames, formatting, import warnings and both artboards exactly. The development app bundle was refreshed locally; nothing was uploaded.
