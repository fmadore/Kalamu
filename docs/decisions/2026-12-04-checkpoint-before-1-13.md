# 2026-12-04 · Checkpoint before the next candidate: the newest paid paths keep the main loop's rules

## Context

Nine features reached `main` after 1.12.0 (pseudonyms, a second place for the safety copies,
references from Zotero, a photograph's preparation, the page before, an answer from a search's
passages, New job's model before its prompt, and two rounds of provider fixes), and the
[reliability round](2026-12-04-reliability-before-release.md) had just been merged. `AGENTS.md`
asks for an architecture checkpoint before a release. A whole-repository audit of `main` at
`3ec3e5ef` (1,982 Rust tests and 555 front-end tests passing, one failing locally) gave ten
findings and five smaller ones. Two readers then took the checkpoint's own steps: the
documents against the code, and duplication and coverage of resuming, caching, progress and
provenance across every path that calls a provider.

The audit's findings had one shape: the newest secondary paths had not taken the rules the
main piece loop already keeps.

## Decision

### Every paid call keeps the rules a job's piece keeps

- **An empty answer is refused before any check.** `refuse_empty` ran only when no
  `AnswerCheck` was given, and every cited analysis carries one, whose check passed an answer
  with no quotations. The empty answer to a long text is now refused first, so a cited analysis
  is asked again with more thinking as decided on
  [22 November](2026-11-22-empty-answer-more-thinking.md), instead of being kept and cached empty.
- **A source's last calls are held at a ceiling.** A table of contents' combining call and a
  long text's second step went out without `hold_if_over`, though `spending.rs` promised the
  check "before a table of contents is combined". `finish_source` now holds before them, and the
  job pauses as for any pause: the calls are made when it is resumed.
- **A preparation for the search by meaning stops at the month's ceiling.** The
  [spending decision](2026-11-28-spending.md) left the search by meaning unstopped because
  each request was "one short request the researcher asked for". That reasoning fits a
  question, not a preparation, which embeds a whole project batch after batch, each written to
  the ledger as it lands. A preparation now stops between two batches, keeping what it
  embedded, with its own sentence (`meaning.month_ceiling`): `spending.month_ceiling` says
  "nothing has been sent", which would be wrong part-way. Questions and the review's requests
  stay unstopped.
- **A preparation waits out a provider's limits.** Its batches counted each rate limit as one of
  four attempts, so an ordinary per-minute limit could fail the run where a job's page waits.
  A batch now waits at the gate for up to `LIMIT_PATIENCE` (a quarter of an hour) without
  counting it, as a piece does. A question still counts them: the researcher waits on it.
- **A batch submission goes at the provider's pace.** It retried a rate limit on its own
  backoff, against `gate.rs`'s "one pace per provider, shared by everything the engine sends to
  it". It now waits at the gate and tells it what the provider answered.
- **A recording heavier than the model's request limit is converted.** A single-piece recording
  in an accepted format was sent whole, so a long WAV or FLAC was refused by Gemini (72 MB
  inline) or OpenAI (25 MB) on every attempt. `OpenSource::prepare_within` takes the
  catalogue's `max_request_mb`, read in decimal megabytes, and FFmpeg converts what is heavier.
  No cache key moves: those requests had all failed.
- **One key lookup.** `Engine::key_for` honours `needs_key()` for every path. The batch and
  grouped-page paths asked for a saved key even from a provider that needs none, which no
  current model reached.
- **An answer from passages records what its request carried** (`sent_settings`), as a
  job's piece does, rather than the model's general settings.

### What a model is told, and what is said of it

- **The schema sent has its variables filled in.** A field's instruction such as "Keywords in
  `{languages}`" reached the model inside the JSON schema beside a prompt that named the
  language, and appeared in the record's fields table. The snapshot now fills `{languages}`
  and `{speakers}` in the schema's instructions (`render::filled`). The prompt text is
  described from the fields as written, exactly as before, so whether a *Language* section is
  added does not change. New jobs with a language chosen key their analyses afresh once. Jobs
  already created keep their frozen schema.
- **A piece goes with its file's name, and the policy says so.** The audit saw a file name
  sent to Anthropic and Mistral as an optional field. In fact every text goes to every
  provider in `<document name="…">`, and uploads (audio to OpenAI and Mistral, PDFs to OpenAI)
  need a name to tell the format. Dropping two fields would not have made the policy true, and
  the name helps a model read a periodical's date or a series. The
  [privacy policy](../privacy.md) now says that each piece goes with a name made from the file's
  name, under the same effective date.
- **A model trial's English note goes to the log.** It crossed IPC, and nothing showed it.

### Boundaries and smaller fixes

- **A library's redirects are judged hop by hop.** The proxy defence of the reliability round
  covered only the first address: reqwest's redirect policy is synchronous and could not look a
  name up. Redirects are now followed by `Library::once`, each hop taken by the address rule and
  `leads_here`. A client that cannot be built refuses every request, instead of
  `unwrap_or_default` silently giving a client without the resolver, the redirect rule or
  `https_only`.
- **A volume's record is written every 20 pages and when the fetch ends**, not whole after each
  page. That was about 10 GB of writes for a volume at the 10,000-page cap. A crash loses at
  most 20 pages' records, which are then fetched again.
- **Descriptions filled many at once are written in one transaction**, through
  `attach_documents`, so a failure part-way leaves nothing that *Take back* cannot reach. A
  document filled twice is filled the second time from the first fill's result.
- **A shared preset is the local one only if its question and themes guide match too.** An
  edited default keeps its id, so a pipeline shared with a question lost it on import.
- **The dictionary's and the replacement table's exports run off the window's thread**, as
  every other table export does.
- **Pages sent at once are saved within 1 to 8** (`MOST_AT_ONCE`): Settings showed a typed 50
  while the engine ran 8.
- **`test_build` reads lossily** the files it walks, so the model watch's `__pycache__` no longer
  fails `cargo test` on the maintainer's computer.
- **Tests added**: a cited analysis's empty answer asked again; a ceiling reached before the
  combining call; a preparation stopped at the month's ceiling and gone on; more rate limits
  than attempts in a preparation; a page a batch refuses as blocked, sent alone once for a model
  with a fallback and failed for one without; a submission refused for the rate and sent again;
  a recording over the request limit; each redirect judged; a shared edited default; the
  error-sentence test widened to the `library`, `passage`, `records`, `region` and `spending`
  ids.

### One retry policy, one Chat Completions reader

The second reader found two copies worth removing before the release rather than after it.

- **Three retry loops became one policy** (`retry.rs`). A job's piece, a batch of the search by
  meaning and an answer from passages each wrote the same rule: wait out a refusal for the rate
  at the gate, try a passing failure again after a doubling delay while attempts remain, fail on
  anything else. `Retry` holds that rule; a call says only whether it is patient (a piece, a
  preparation's batch: refusals for the rate not counted for up to `LIMIT_PATIENCE`) and which
  piece spreads it. A piece keeps its own handling of a connection not made, which may pause the
  job, and takes its delays from the policy. One thing moves: a piece refused for the rate past
  its quarter of an hour sends again as soon as the gate lets it, as the other two paths already
  did, instead of adding its own delay to the gate's. A batch's submission keeps its rule, since
  a timed-out submission may have made the batch.
- **Chat Completions is read once** (`providers/src/chat_completions.rs`): the strict
  `json_schema` format, the text as a string or text chunks, `finish_reason`, the counts under
  `usage`, and the refusal of an answer without text. Mistral's chat and a server of the
  researcher's own keep what is theirs: Mistral's documents and cache key, a server's thinking
  tags and its check for a text read in part. Mistral's reading now marks a `content_filter`
  stop as a filter's, which its copy lacked; Mistral documents none, so nothing a researcher sees
  changes today.

### The documents

The readers found the docs behind the code in ten places. The README still called a server of
one's own unreleased, a feature 1.11.0 shipped. The specification said a server's key survives
a changed address, left out the stored paths a moved data folder rewrites and the answers the
month's ceiling stops, and gave 1.4.1 as the first Mac App Store submission. The roadmap's
status date, its *Since 1.12.0* list and eleven rows of its improvements table were behind.
`AGENTS.md`'s `offline` row left out `llm/` and `embed/`, its `store` row left out
`relocate.rs`, its `engine` row did not exclude `diagnostics` and `storage`, as
`architecture.rs` does, and its trait list lacked `SourceDocuments`. All are corrected. The
dependencies themselves still point inwards, and every module the table names exists.

## Seen and left

- **`answer.rs` copies `store_answer` and `bill`**, because `Paid` requires a job. Letting
  `Paid` name a job or a project removes the copy. `contents.rs`'s `save_merge` copies
  `piece::save`.
- **A question's vector is not cached**: a repeated question is embedded and paid again.
- **JPEG written at three qualities** (92, 85, 80) in three places.
- **Files past 500 lines** (without inline tests): `providers/src/http.rs` (875; its transcript
  helpers and error classification are separate jobs), `whisper/mod.rs` (711), `setup.rs` (703,
  `assemble` alone is 300 lines), `commands/projects.rs` (702), `catalog/lib.rs` (697, mostly
  serde types), `media/lib.rs` (689, `impl OpenSource` could stand alone), `piece.rs` (620), and
  in the interface `PipelineDiagram.svelte` (974, mostly markup and style), `ReviewView.svelte`
  (754) and `SettingsView.svelte` (640). `tauri.ts` (775) is the typed bridge and stays whole.
  None blocks the release; each is split when next touched.
- No abstraction turned out unnecessary: every single-implementation trait crosses a boundary
  the architecture table requires.

## Consequences

- The search by meaning's preparation, the combining call, a long text's second step and a
  batch's submission now keep the spending holds and the provider's pace that a job's pages
  keep. A new paid path must do the same.
- Analyses with a language chosen are asked again once in new jobs. Earlier results are not
  affected.
- `AGENTS.md`'s rules are unchanged, and so are its dependency columns and the internal
  dependencies; its `engine` and `providers` rows name `retry` and `chat_completions.rs`. A new
  path that calls a provider and waits on its answer takes `Retry`, and a new Chat Completions
  speaker reads its answers through `chat_completions`.
- Checked on Windows ARM64: `cargo fmt`, Clippy with warnings denied, `cargo test` across the
  workspace (without `whisper-vulkan`), and the front end's lint, type checks and tests. Not
  tried: a real recording over a provider's limit, a live IIIF redirect behind a proxy, and all
  of it on a Mac.
