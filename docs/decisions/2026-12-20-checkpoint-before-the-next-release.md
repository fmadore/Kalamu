# Architecture checkpoint before the next release

20 December 2026

## Context

Before the next release the whole architecture was reviewed, area by area (the engine; the
store, the search and the projects; the providers, `core`, the catalogue and the exports; the
offline engines and the media; the two shells; the interface), and what the review found was
then done, in the order it ranked it: what a release should not go out without, then what
made the app slower than it needs to be, then what the structure had outgrown.

## Decision

**Before the release.**

- A run that panics leaves its job *interrupted*, never *running*: the run is a task of its
  own, and what waits on it records how it ended (`control.rs`, `tests/broken_run.rs`).
- The databases of `v1.15.0`, `v1.16.0` and `v2.0.0` joined the fixtures CI migrates.
- The channel between `kalamu-cli` and the running app proves both ends before a command is
  handed over (protocol 2: a challenge answered with HMAC-SHA-256, limits on size, time and
  connections, the app's version in the endpoint file), a file left by an app that ended
  badly is removed at launch, and a handed command changes the app's own settings, keys,
  servers and offline engines through a `Host` the app implements, with the window told
  (`state-changed`).
- A command that reads the database or the disk no longer runs on the window's thread: 81
  commands became `async` through `commands::with_state` and `with_app`, and a test fails on
  a synchronous command handed the app's state outside a short list.

**Efficiency.**

- The store reads its lists and counts on a second, read-only connection, so a screen
  neither waits behind a running job's writes nor holds them up. One job's line is read
  without the whole list (`job_summary`), the jobs' own rows without their pieces
  (`job_heads`), and the project screens from counts made by SQLite, not from every piece.
  Prepared statements are kept; the word search is asked for the jobs in view alone.
- A job's pieces and corrections are read once and looked up (`JobReading`,
  `CorrectionIndex`, in `core`), where loops read them again for each piece.
- The engine shares a job, its set-ups and its output names (`Arc`) instead of copying them
  for each piece, keeps the month's spending in memory, asks readiness once for a list of
  jobs, and writes a finished job's files off the async workers.
- A file's bytes are held once and shared by every upload (`Arc<[u8]>`); the catalogue is
  lent (`Arc<Catalog>`), not copied, at each question.
- The offline model files are hashed when installed or changed, not at each session
  ([decision](2026-12-20-model-files-verified-once.md)); the features that keep a
  `llama-server` warm share one slot, which ends the others when their models would not fit
  in memory together; decoding leaves the async workers; a video's frames come through one
  FFmpeg pipe; a picture's size is read from its header; a PDF page for a model of the
  researcher's own server is drawn at the size it will be sent.
- A page's picture reaches the window as bytes, not base64 in JSON; progress is gathered for
  100 ms on its way to the window, which is told when some was lost (`forward.rs`); a saved
  correction answers with what changed, and the list patches one row.

**Structure.**

- `kalamu-shell` (`crates/shell`) replaces the files the app and the command line both
  compiled by path: one set of types, one launch middle (`launch.rs`), one order for a
  server's change (`ToSave::publish`, `ToRemove::publish`).
- **Consent is enforced in the engine**, as a kept project is: every path that makes or
  starts work asks `consent.rs`, which reads the researcher's agreement through `Consents`,
  answered by the shell from the settings as they are now. The app's own guards are gone, and
  one gap closed with them: a job resumed by Kalamu when the connection returns is refused
  without consent.
- **What can run is Rust's to say**
  ([decision](2026-12-20-what-can-run-is-rusts-to-say.md)): the interface reads from
  `task_choices` and `resolve_setups` whether a model can run and what keeps a set-up from
  starting, and its own predicates are deleted.
- A provider's batch service is a trait of its own (`Batching`), the offline speech helpers
  speak through `kalamu-speech-protocol`, every call that waits on its answer goes through
  one loop (`retry::send`) and one way of keeping it (`Engine::keep_answer`).
- Files past the checkpoint's length were split along their seams: the engine's `starts`,
  `output`, `document` and its tests; the interface's `state.svelte.ts`; the shell's
  commands for projects; the command line's servers and prompts.
- Two guards were added to `crates/core/tests/architecture.rs` (the crates that do no I/O
  name no runtime, client, database or decoder) and to the command line (its `--json` event
  names are a list a test holds to the code).
- The sentence of [19 December](2026-12-19-app-and-command-line-together.md) on the list of
  exported files being read again is superseded: the app lends its list through the `Host`.

**What the review got wrong**, found when the work began, and left alone: SQLite's busy
timeout was already set by `rusqlite` (a test now says so); the stamps read with each piece
are 64-character hashes, not contents; the jobs' list had the indexes it needs.

A bug the new tests showed, older than this work: two jobs made in the same millisecond gave
a project's choices in either order. They are now ordered by time, then by id.

## Left for later

- `llama-completion` stays in `llama.yml` and `scripts/llama.json` until the next llama.cpp
  pin; text embeddings do not yet go through the warm server.
- The built-in offline models still receive a 300 dpi page: drawing it smaller changes cache
  keys, which is a decision of its own.
- `JobStore` is still one trait of some 75 methods. A document's results are still read
  piece by piece from the cache (it wants one `stored_results(&[CacheKey])`).
- The interface's stand-in still works out which models can run, held to 219 answers written
  by Rust; `nameTaken`, `sameAddress` and `limitsProblem` are still mirrored in TypeScript;
  `canWorkOffline`, `hasKey` and `readyToWork` stay there.

Done on 21 December 2026 (from [#551](https://github.com/fmadore/Kalamu/issues/551)):

- A job refused consent when Kalamu resumes it after a lost connection now records
  `JobHold::NoConsent`, emits `ProgressEvent::JobHoldChanged`, and tells the researcher in
  the job banner (and `kalamu-cli` status).
- `kalamu-ipc.json` now receives a protected user-only NTFS DACL on Windows
  (`platform::restrict_to_current_user`) before the token is written.

## Consequences and candidate checks

Checked on Linux only: formatting, Clippy (also with `test-overrides`), every Rust test, the
interface's checks and unit tests, and its Playwright suite in Chromium. One test fails on
the machine the work was done on and nowhere else: the Tesseract pin, built there from
another version's sources.

Not compiled there, so CI is their first check: `platform/windows.rs`, `platform/macos.rs`,
`crates/shell/src/folders/windows.rs` and `macos.rs`, and `helpers/whisper-vulkan`. Not run:
`npm run test:webkit`, `npm run test:app`, a real model, a real provider.

For the candidate, on Windows and on a Mac:

1. Start a job, then quit Kalamu while it runs; at the next launch it is *interrupted* and
   resumes.
2. With the app open, run `kalamu-cli` commands that change a setting, a key, a server and
   an offline model: the window follows each without a restart. Then end the app from the
   task manager or Activity Monitor and run the command line again: it works standalone.
3. During a long job, open the job list, a project and the review: none waits on the job.
4. Review a document of many pages: pages appear as before, and memory stays level.
5. Each offline engine once (Whisper, Cohere Transcribe 2, an OCR model, an analysis, the
   search by meaning, a quick decision), then two in turn on a machine with little memory.
6. After an update, the offline models are not hashed again at launch, and one whose file
   was changed by hand is refused.
7. Withdraw consent to a provider in Settings while a job for it is paused: resuming is
   refused, from the app and from the command line; `--allow-send` agrees for one run only.
8. A server of the researcher's own with a PDF: its pages are read as well as before.
9. Open a job database from 1.14, 1.15, 1.16 and 2.0.

## Measured since (22 December 2026)

The store of 2.0.0 and the store after 2.1.0, by the same program: 600 jobs, 599 of 40 pieces
and one of 3,000, release builds, Linux x86-64, two runs each.

| | 2.0.0 | After 2.1.0 |
| --- | --- | --- |
| The whole job list, idle (median) | 21 to 27 ms | 23 to 25 ms |
| The whole job list while a job writes (median) | 28 to 35 ms | 27 to 33 ms |
| One job's line while a job writes (median) | 24 to 37 ms, from the whole list | 3 ms |
| Pieces stored a second, nothing read | 21,000 | 33,000 to 38,000 |
| Pieces stored a second while the lists are read | 2,500 to 3,900 | 31,000 to 33,000 |

The second connection does what it was made for: screens no longer hold a job's writes up. The
whole list itself is not faster. These are the job database's alone: a long job's screens, the
review of a long document and a launch with offline models installed are still to time in the
app, on Windows and macOS.

The app itself, by `npm run time:app` ([development.md](../development.md#the-app-timed)): a job
of 100 scanned pages, an unoptimised test build, Linux x86-64 without a screen, the median of
ten, or of one for a start and for the review opened.

| | |
| --- | --- |
| Start, on an empty data folder and with the job in it | 1.5 s |
| Settings, Projects, Prompts or the job's page opened while the job runs | 28 to 52 ms |
| The review opened on its first page | 0.6 s |
| The next page | 146 ms |

A running job does not hold the screens up. Windows and macOS are still to time.

On 29 December, with Sunflower 9B and Omnilingual ASR 1B installed (6.7 GB, both checked before), an
optimised test build on the same system, two runs:

| | |
| --- | --- |
| Start, with the job and no model | 1.4 to 1.6 s |
| Start, with the job and the models | 1.6 s |
| *Settings › Offline models* opened | 0.14 s |

Installed models do not hold the start up.
