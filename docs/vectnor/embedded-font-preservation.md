# Embedded font preservation

Local adaptation of upstream [#4569](https://github.com/storytold/vectorcraft/pull/4569), pinned to `8676f599a55021c1ead42a941add5dd618d1c9f3`.

When PDF artwork embeds a font whose named family/style is unavailable, Vectnor gathers its mapped glyph contours and source advances into a bounded TrueType resource. The text remains a text object with its original Unicode and font names. Its carried font belongs to that document, rather than becoming an installed font or a font-menu entry. Native `.vcnr` save/reopen, clipboard resources and placed native artwork retain the resource.

The carried representation remains active while the object's text matches its imported text. Moving, resizing and restyling do not discard it. Editing the text uses the named installed font or its substitute; undo to the original text restores the carried appearance. Installing the exact named face takes precedence. Find Font still lists unavailable fonts and indicates which runs use carried fonts. Preferences → File Handling → Use Embedded Fonts controls new artwork imports; the `embeddedFonts` open/place option can override it.

Runtime face identifiers are not serialized. References are rebound only to valid font bytes in the owning document; a key cannot borrow a font from another document. Clipboard collision renaming updates both serialized references and runtime bindings. Weak database entries release their allowance when document, undo and clipboard owners are gone. Glyph, point, byte and live-face limits bound untrusted input.

Original embedding flags are retained, including restrictive flags. Existing export policy applies: PDF embeds allowed programs and outlines restricted ones with a warning; SVG keeps carried text only when font embedding is enabled and permitted, otherwise it preserves the appearance as paths. This does not install or grant rights to a font.

Not every source can remain editable. Missing programs, unmapped text, one glyph mapped to multiple characters, conflicting glyphs/widths for the same character, unrepresentable contours and quota failures keep the existing conservative fallback or outline behavior with import notes. Indic text also passes the source-ink check from #6906/#6957; carrying a program does not waive that check. Complete native AI editing data remains the preferred independent import route; its restored frames keep their own font resolution and may still substitute unavailable faces. PDF paragraph heuristics defer to native frame recovery when editing data is enabled, so carrying fonts cannot merge original frames. This feature does not recover font programs that a file never embedded.

The implementation adapts the newer upstream ownership model and source-spacing prerequisites to Vectnor's current document/font database. It retains local character-size and horizontal/vertical scaling controls rather than adding unsupported newer height-reference fields. No font binaries or user documents were added to the repository.

Public behavior/specification references:

- [PDF font handling](https://helpx.adobe.com/acrobat/desktop/create-documents/explore-advanced-conversion-settings/font-handling-distiller.html)
- [OpenType OS/2 embedding flags](https://learn.microsoft.com/en-us/typography/opentype/spec/os2#fstype)

All eight CI gates passed: 5,509 tests, zero failures and four existing ignored tests. Native app/CLI edit/undo/reopen and actual web WASM checks passed. The owned AI comparison retains eight original frames and two linked pairs; all pixel changes are confined to its two newly preserved PDF text objects. Performance met nine of ten budgets; the existing 400% zoom miss remains, with changing host load preventing a causal timing claim. [Pinned source hashes and verification](upstream-embedded-fonts-2026-12-12.json). Parity scores and hour estimates are unchanged.
