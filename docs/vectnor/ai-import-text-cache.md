# AI import text caching and ownership

Local adaptations of [#8262](https://github.com/storytold/vectorcraft/pull/8262) and [#8379](https://github.com/storytold/vectorcraft/pull/8379). These are internal performance changes; they are intended to preserve imported documents, warnings, original frame boundaries and linked stories.

One `AiLayers` context owns an editing copy for a single open. The native attempt, page-assisted build and original-frame recovery share its decoded data and lazily parsed text document. Missing or unreadable text is remembered too. The engine also remembers the absence of editing data, and a failed structural read is reused without suppressing the separate recovery parser. Successful native structures are still built separately for their actual page context, avoiding retained artwork copies. Standalone EPS and legacy AI entry points retain their existing behavior.

The text reader validates the required paths, derives fonts and style sheets, then moves stories, character defaults, optional paragraph defaults and frames out of the normalized value tree. Missing mandatory paths still fail. Values that were accepted as empty lists remain empty lists; absent paragraph defaults remain an empty dictionary. Existing limits, named paragraph styles, source scaling and Indic joiners are unchanged.

The local importer stores its frame records in the text document itself, rather than using the newer upstream frame scanner. These records therefore share the same cached read and ownership transfer. Newer live-envelope and pattern-paint systems are not introduced by this batch.

Regression tests compare cached and fresh reads, count text reads and private-data extraction, retain recovery after a failed structural parse, check document isolation and outline mode, and verify storage identity and equality with the old copy-based extraction. Opt-in synthetic timing uses `VECTNOR_AI_CACHE_BENCH=1`, alternating old/new routes in one process with two warm-up pairs. Timings are evidence, not pass/fail thresholds or promises for every document.

Source hashes and completed verification are recorded in [the batch audit](upstream-ai-import-cache-2026-12-12.json). No vendor application or installation was inspected. No new dependencies, fonts, assets or interface translations were added. Work remains local; parity scores and hour estimates are unchanged.

Local synthetic timing (development build, 2,000 stories, seven alternating measured pairs after two warm-up pairs): repeated text reads have median 57.32 ms afresh versus 26.92 ms cached; parsing/normalizing and extracting the value tree has median 26.68 ms with copies versus 15.31 ms with moves. These are wall-clock microbenchmarks, not full-file import or memory measurements. Storage identity and a single parse are asserted independently of timing.

All eight CI gates pass: 5,519 tests, zero failures and four existing ignored tests (ten new regressions). Native app/CLI and actual web WASM builds pass. The supplied two-artboard AI retains exact node data, paragraph styles, two linked-frame pairs, ten editable text objects, import warnings and both PNGs. A separate original synthetic PDF confirms that unavailable embedded fonts remain editable, with pixel-identical undo and native reopen. The development app bundle was refreshed locally; no upload.
