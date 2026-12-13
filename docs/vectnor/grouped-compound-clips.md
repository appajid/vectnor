# Grouped compound clipping paths

Locally adapts upstream [#8129](https://github.com/storytold/vectorcraft/pull/8129), reviewed 2026-12-13. Ordinary groups containing only clipping paths inside a compound path hold its subpaths. Import carries the paths and their clipping indexes through nested ordinary groups, making the compound a clipping path for its surrounding art. Both masks before and masks after the artwork are covered.

The current branch keeps its monolithic reader and existing compound paint/fill-rule policy. The new context check stops at a layer, clipping group or other frame, and retains existing behavior outside a compound. Same-paint compound masks remain supported; incompatible painted subpaths still decline native artwork rather than discard paint. This does not introduce the newer upstream standalone-mask intersection, general compound-group flattening or appearance systems.

Original synthetic fixtures compare grouped masks with equivalent ungrouped masks, including three disjoint contours, even-odd holes, nesting, shared paint and 300 sibling subpaths. Native serialization preserves the mask structure and pixels. Existing importer depth, node and operand limits remain; lifting paths uses the same bounded add operation. Hostile grouped/compound clipping sequences join the existing import fuzz corpus.

Only public MIT OR Apache-2.0 upstream code and original test geometry are used. No vendor application/install inspected; no user artwork, new assets, fonts, dependencies or interface translations committed. Stage, parity scores and estimates are unchanged. [Pinned source audit and verification](upstream-grouped-compound-clips-2026-12-13.json).
