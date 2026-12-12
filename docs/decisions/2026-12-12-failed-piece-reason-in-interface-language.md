# 2026-12-12 · A failed piece's reason in the interface language

## Context

When a piece failed, the engine stored the English sentence of its `ProviderError` in the
`pieces.error` column, and every screen showed that sentence as it was: the job's page (each
file's reasons), the reviews (text, analysis, table of contents, records) and the list of what to
check. A French-speaking researcher read *The computer ran short of memory…* (#380) in English,
although `fr.ts` already held its sentence under the error's id (`provider.out_of_memory`),
used only where a command's error reaches the interface with its id (`AppError`).

## Decision

- **The id is stored beside the sentence**, never in its place. `PieceState` gains an optional
  `reason` (`FailureReason`: `id`, `detail`, `params`, the shape of `AppError` without `step`),
  kept as JSON in a new nullable column, `pieces.error_reason` (migration `jobs::ERROR_REASON`).
  No serialised record held the failure, so a column was the least invasive place; a value this
  version cannot read is left out rather than refused.
- **`ProviderError::reason()`** gives the id (`code()`), the provider's own words as the detail
  (its message, a refusal's reason) and never Kalamu's English sentence again; an offline
  engine's line for the log stays out. `PieceState::fail`, `fail_saying` and `clear_error` set
  and clear both together, so a sentence never keeps an older id.
- **A model no longer served for a part whose answer is gone** gets an id of its own,
  `provider.retired_unkept`, naming the model: `provider.retired`'s sentence (choose the model
  that replaces it in New job) is the command's, not the piece's. **A piece stopped at this
  month's spending ceiling** is worded from `spending.month_ceiling`, no longer filed as an
  unexpected response from the provider.
- **The interface reuses the command errors' wording** (`describeError`) through
  `failureText(error, reason, m)`: the id's sentence with the detail after it when the
  translation files know the id; the stored English sentence otherwise (no id, an id from a
  newer version).
- **`provider.rate_limited`** no longer says the page will be retried: a piece that shows it
  has failed for good, after waiting.
- **What is written stays English.** Exports, `provenance.json`, the project manifest and the
  log line of #380 keep the stored sentence, whatever the interface's language.

## Consequences

- Pieces that failed before this change, and failures without an id (a file FFmpeg could not
  cut, a source that could not be opened, a batch given up on, a table of contents not
  combined), still show their English sentence.
- The job database's schema moves on by one migration: the next release adds its database to
  the fixtures CI migrates (`crates/store/fixtures/make.sh <tag>`). A project file saved by an
  earlier version opens, its failed pieces with the sentence alone; one saved by this version is
  refused as newer by an earlier one, as after every migration.
- A new failure with an id needs its sentence in `en.ts` and `fr.ts`; `errors.test.ts` already
  fails when an id in `crates/core/src/provider.rs` has none.
