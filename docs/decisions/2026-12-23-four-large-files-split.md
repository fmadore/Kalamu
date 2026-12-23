# Four large files split

**Date:** 2026-12-23
**Context:** the [checkpoint after the third wave](2026-12-23-checkpoint-after-the-third-wave.md)
left four files well over 500 lines, to be split before New job gains another step.

## Decision

Each is cut where its own jobs already parted, and nothing a researcher sees changes.

- **`crates/catalog/src/choice.rs`** (693 lines, now 136) keeps a set-up as chosen and how a new one
  opens. What the files ask of a model is in `choice/needs.rs`, which model is picked in
  `choice/pick.rs`, what a set-up sends in `choice/sent.rs`, and the one answer a form asks for in
  `choice/offered.rs`, beside `choice/ready.rs`. The crate's public names are the same.
- **`crates/cli/src/pipelines/make.rs`** (667, now about 360) keeps how a pipeline is made. The
  options typed are in `choices.rs`, their checks in `checks.rs`.
- **`NewJob.svelte`** (806, now about 510) keeps the form's steps in order, and what Start does.
  What the job costs (`newJobCost.svelte.ts`), whether it can start (`newJobReady.svelte.ts`), what
  Start says of it (`newJobSummaries.svelte.ts`) and the form kept for next time
  (`newJobForm.svelte.ts`) are each read from the form's choices; the files' step and the folded
  pace are components (`InputStep`, `PaceDisclosure`).
- **`DocumentView.svelte`** (683, now about 350): the strip that opens a reading
  (`DocumentReading`), the collections and tags (`DocumentGroups`) and the same file elsewhere
  (`SameContent`) are components. Which reading opens is a rule in `documentReading.ts`, tested on
  its own.

## Consequences

- **`--vocabulary` is tidied by New job's rule.** The command line had its own copy, which told
  *Émile* and *émile* apart where New job does not; it calls `vocabulary_of` now.
- A step added to New job is a component handed `JobChoices`; what it asks of Start goes into
  `newJobReady.svelte.ts`.
- `DocumentTable.svelte` (712 lines) is now the longest component of the projects' pages, and was
  not part of this change.
