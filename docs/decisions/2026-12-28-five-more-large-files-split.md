# Five more large files split, and the others left

**Date:** 28 December 2026
**Context:** [#586](https://github.com/fmadore/Kalamu/issues/586), upkeep an audit asked for just
before 2.3.0, ends with the files over 500 lines, the size at which `AGENTS.md` asks for a look, and
names the four largest that hold logic. The [checkpoint of 23 December](2026-12-23-one-list-of-offline-engines.md)
had left them: three components "to split when one grows", as the review's just had, and
`vectors.rs` as one table's one implementation, which it no longer is. The roadmap had a fifth, the
dictionary's view.

## Decision

Each is cut where its jobs already parted.

- **`store/vectors.rs`** (767 lines, now 575) held two tables since pages are found as pictures (#475).
  It keeps the passages; the pages and recordings are in `vectors/media.rs`.
- **`ReviewView.svelte`** (820, now 698) gives up the bar that counts the differences
  (`DifferencesBar`), what a page's text is warned of (`PieceNotes`), and the readings taken as
  corrections, with the focus given back to the text after them (`readingsTaken.svelte.ts`).
- **`ReviewQueue.svelte`** (710, now 516): its filter by reason, whose colours were most of its styles
  (`QueueReasons`).
- **`DocumentTable.svelte`** (704, now 579): the filter by a tag, with its renaming, stands beside the
  filter by an answer (`TagFilter`), and what was read from a document is a row of marks
  (`ResultMarks`).
- **`DictionaryView.svelte`** (550, now 398): what is done with the names ticked
  (`DictionarySelectionBar`), as the documents table already had it, and a name with its spellings
  (`DictionaryName`).

## Consequences

- Two things change for a researcher, both where something typed outlived what it was typed for. A
  tag's new name went to whichever tag was filtered on next, and a merged entry's label was offered
  for the next names ticked. Each now goes with its tag or its names. Neither renaming a tag nor
  merging names had a test in the interface; both have one.
- 105 files are still over 500 lines with their tests left out, 96 when the audit counted. The five
  longest were looked at and left, each being one thing: default prompts, which are data
  (`prompts/defaults/analysis.rs`), the trait a store implements (`store/lib.rs`), the two ends of one
  protocol (`cli/ipc.rs`), one table's calls (`store/jobs.rs`), one record's fields
  (`core/provenance.rs`). The next is split when it grows a second job, not for its length.
