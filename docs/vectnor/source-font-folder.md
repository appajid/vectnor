# Fonts beside an imported document

Locally adapts upstream [#9302](https://github.com/storytold/vectorcraft/pull/9302), reviewed 2026-12-13. When an imported document has no save path yet, Missing Fonts offers the `Fonts` folder beside the source file. The existing Search Fonts Folder button starts a manual search; opening a document or offering its folder does not install or load those fonts.

A saved document's own path takes precedence, including when there is no Fonts folder there. Returned folder paths are absolute. The folder must exist and pass the existing search exclusions and the caller's automation read-root check. A disallowed folder is omitted from the response and dialog.

The current branch stores import provenance in `DocState.imported_from`, rather than the newer upstream `links_from`. Opening now retains that provenance independently of import-loss warnings, which also covers lossless templates. Existing document replacement and recovery metadata preserve it. The existing overwrite-loss guard still requires recorded losses; font discovery does not change save authorization or imported artwork. No new document fields or native-format changes are introduced.

Regression coverage includes an unsaved AI import state, an actual lossless SVG template, saved-path precedence, relative sources, search exclusions, confined reads for both saved and unsaved documents, replacement and recovery. An original hand-written PostScript `.ai` is used for native dialog/search and round-trip verification. The supplied AI file is compared locally without committing its bytes, decoded data or artwork.

No new assets, font binaries, dependencies, translations or vendor application inspection. Stage, parity scores and estimates are unchanged. [Pinned source audit and verification](upstream-source-font-folder-2026-12-13.json).
