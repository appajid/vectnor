# World-Ready paragraph composition

Pagenor, Vectnor and Imagenor share the persisted `worldReady` composer id and English paragraph controls. The alias `worldReadyParagraph` is accepted for command/JSON compatibility. Document languages remain independent of the interface.

Vectnor's World-Ready Paragraph Composer adds mixed-font whole-paragraph composition and shared safe metrics. Real glyph ink contributes to automatic leading, including fallback-font marks and transformed glyphs. Explicit leading remains an intentional user setting. Existing fallback, contextual OpenType shaping, bidi and language features remain active.

All composers now map font subclusters to complete Unicode editing graphemes and apply tracking once at their boundary. Extra justification spacing cannot split a conjunct or a cursive join. This preserves source text, outline placement, per-run paint and separate original text frames.

Set `text.setFormat` with `composer: "worldReady"`, or use the Paragraph panel menu. The paragraph attribute supports undo, named paragraph styles and `.vcnr` saves. Fonts must cover the chosen scripts; no new fonts are bundled. This implementation does not claim parity with proprietary composition algorithms or add kashida insertion.

Fallback selection also checks Indic script layout support: GSUB current/legacy script tags, or an AAT substitution program. Installed shaping faces are searched before accepting nominal-only coverage. The composer cannot create shaping rules absent from a font. Explicit covering fonts remain the user’s choice; choose a script-capable face when needed. No new font binaries are bundled. [Telugu fallback correction](telugu-fallback-layout.md).
