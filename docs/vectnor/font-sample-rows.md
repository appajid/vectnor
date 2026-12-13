# Font sample placement

Locally adapts upstream [#11674](https://github.com/storytold/vectorcraft/pull/11674), reviewed 2026-12-13. Font menu previews center their visible glyph ink in the sample row, including faces whose ascender or descender metrics extend far beyond their glyphs. The existing em-size policy, selected-text coverage and generic-sample fallback remain the preview renderer’s inputs.

Vectnor uses bitmap previews. Their paths are positioned by the actual ink bounds before rasterization; a sample without visible ink keeps its previous line-box baseline. The row’s painter clips the texture at its native scale. Clipping does not squeeze a tall texture into a short row. This covers current Character, Properties, Glyphs, Find Font and in-window Type-menu samples; the newer upstream Retype system is a separate feature.

The texture worker rejects heights outside its existing 96-pixel maximum and bounds width before converting it to an integer. Asynchronous work budgets, cache limits and document typography are unchanged. This is Vectnor’s own menu-layout rule, adapted from the pinned MIT OR Apache-2.0 source; no vendor application or installation was inspected.

Original synthetic font programs and isolated font databases test deep descent, tall ascent, normal metrics, three pixel heights and empty glyphs. A headless painter check verifies clipping, tint and preserved texture scale against both light and dark ink. Native menu inspection and existing preview/cancel behavior are recorded in the [audit](upstream-font-sample-rows-2026-12-13.json).

No font binaries, assets, dependencies, interface translations, document fields or native-format changes are added to the repository. Temporary test font programs are generated from original rectangular glyphs for local verification. Stage, parity scores and effort estimates are unchanged.
