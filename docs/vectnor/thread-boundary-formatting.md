# Paragraph formatting at linked-frame boundaries

Locally adapts upstream [#7127](https://github.com/storytold/vectorcraft/pull/7127), reviewed 2026-12-13. A paragraph format applied to the empty paragraph after a frame’s final line break now survives reflow into its linked successors. For example, with `a\n` in frame A and an empty frame B, formatting A’s final insertion paragraph to a 30 pt left indent keeps A’s paragraph indents at `[0, 30]` and B’s at `[30]`. Previously both reverted to zero.

Reflow compares the first and last paragraph styles of changed frames with their previous values. The paragraph joiner protects an edited tail across unedited empty frames and occupied successors. If a later frame’s shared first paragraph is also explicitly changed, that later style wins. Empty frames introduce no paragraph boundary of their own; an explicitly restyled empty frame retains its style against unedited empty successors. The helper used without edit provenance retains the later-frame rule at unedited paragraph breaks.

The fix covers the complete paragraph style, including direction, World-Ready composition, spacing and tabs. It uses existing commands and undo transactions, with no new parameters or interface strings. Repeating the same format creates no undo step. Source text, Indic joiners, thread order and fixed frame geometry are preserved. There are no new font files, assets or dependencies.

The public [threading documentation](https://helpx.adobe.com/illustrator/desktop/design-with-text/add-manage-text/create-text-threads-between-objects.html) describes continuous text flow and reflow after edits. It does not specify precedence when formatting a paragraph shared by frames. The precedence above is Vectnor’s own rule, adapted from the upstream source. No vendor application or installation was inspected.

This scope supports Vectnor’s existing area-text threads. It does not add the newer upstream type-on-path threading or numbered-list systems. Those foundations and their PR candidates remain separate. Stage, parity scores and effort estimates are unchanged.

Seven original synthetic regressions cover empty and occupied successors, empty-frame chains, competing edits, middle-frame boundaries, no-op/undo/redo, repeated reflow, Indic bytes and complete paragraph attributes. Pinned source hashes, native reopen checks, exact owned-AI comparisons, builds and performance qualifications: [audit](upstream-thread-boundaries-2026-12-13.json).
