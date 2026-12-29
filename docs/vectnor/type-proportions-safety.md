# Safe document type proportions

> **Last reviewed:** 2026-12-15 · **Last updated:** 2026-12-15 · **Status:** verified locally

[#4952](https://github.com/storytold/vectorcraft/pull/4952) replaces non-finite superscript, subscript and small-cap proportions with their defaults before applying the existing Document Setup ranges. Vectnor now has the required shared normalizer: script sizes 1–500%, positions −500–500%, small caps 1–200%, and bleed 0–72 pt with non-finite bleed reset to zero. Other fields and language mappings remain intact.

The native save boundary normalizes a copy before JSON serialization. This prevents programmatic NaN/infinity settings from becoming `null` and producing an unreadable saved document; the original source remains bit-exact. Native load bounds older finite values. Valid settings and existing command-side validation are retained. No field, format version, dependency, asset, font or interface translation is added.

Six regression functions cover all five type slots, NaN and both infinities, defaults, finite limits, bleed, signed zero, idempotence, language/unrelated-field preservation and compressed/uncompressed native I/O. Two failures are established through the old public format APIs, with a separate passing valid control; no missing-method compilation failure is treated as evidence. Three original native examples check literal setup values, exact styled nodes and PNGs against the frozen old CLI on valid expected settings. Native app checks exercise superscript editing, exact Undo/Redo and actual save/close/disk reopen; available screenshots and CPU artwork are inspected.

All eight CI gates, normal native app/CLI and actual web builds pass. The supplied AI's full nodes, inspect, linked threads, styles, Document Setup, warnings and both artboard PNGs are compared exactly, without ignored fields; its source is untouched. Private supplied data and artwork stay outside repository evidence. [Pinned audit and performance observations](upstream-type-proportions-safety-2026-12-15.json). Scores and hour estimates are unchanged. No upload.

This normalizer is a prerequisite for later AI type-proportion import; #11262 and the AI editing-data writer remain separate work. Malformed serialized `null` or non-numeric values still fail decoding, and other character-level numeric validation retains its existing scope.

## Revision history

| Date | Change |
|---|---|
| 2026-12-15 | Adapted finite type proportions with required shared-model and native save/load boundaries, source preservation and native persistence verification. |
