# 2026-12-14 · Checkpoint before 1.15

## Context

The audit before 1.15.0 left four issues of follow-ups, none of them a feature:
[#459](https://github.com/fmadore/Kalamu/issues/459) (files past the ~500-line mark, bounds
written twice), [#460](https://github.com/fmadore/Kalamu/issues/460) (a project's single calls
written twice, domain logic in the shell), [#461](https://github.com/fmadore/Kalamu/issues/461)
(the interface's state, caches and teardown; commands reading the database on the window's
thread) and [#462](https://github.com/fmadore/Kalamu/issues/462) (downloads built from without a
digest, tests that wound a database back by hand). They were done together as the architecture
checkpoint before the release, so the release candidate's test pass covers them.

## Decision

**One path for a project's single calls.** `engine/src/project_call.rs` holds
`Engine::run_project_call`: the kept-here check, the cache, the month's ceiling, the key, one call
per cache key however many ask, the gated retries, a refused answer billed, the result stored and
the ledger line. `meaning/answer.rs` and `cross_interview.rs` both go through it, with their cache
keys unchanged. A cross-interview synthesis or brief asked twice at once is now sent and paid
once, and can be left waiting as an answer can (`synthesise_theme_stoppable`,
`next_interview_brief_stoppable`, `cancel_cross_interview`); no command reaches those three yet.
A synthesis now places its quotations before it is stored, as an answer does: read back from the
cache it used to come without them. One stored before this stays without until asked again.

**The shell is thinner.** What a command worked out itself moved to the crate whose job it is: a
project's coded export gathered in `projects` (`qda.rs`, its types in `core::qda`), a drop's files
in `media` (`expand`), a YouTube video's title in `providers` (`youtube.rs`), a server's listing
in `core::found` (so `providers` reads it and `catalog` maps it, neither depending on the other,
as `Dialect` already does), a fetched image's type in `iiif`, the folders a sync service keeps in
`platform/`. The theme matrix's documents carry their `source_id`, which ends a query per
document. The shell has one way to lock (`crate::lock`, a poisoned lock recovered), one way to
leave the window's thread (`commands::off_thread`) and names every error by an `errors::id`
constant.

**Commands that read the database or the disk are `async`.** The remaining ones were converted.
Settings saves, which the interface sometimes sends without awaiting the one before, take
`settings_writes` first so they stay in the order sent, and each reads, changes and writes under
the settings lock, so a consent given meanwhile is not lost.

**Files split where they had grown.** `providers/src/http.rs` became `http/` (`errors.rs` for
what a failure means) and `turns.rs`; the interface's catalogs became a folder per language
(`src/lib/i18n/en/`, `fr/`, the same file names in both, each French part typed by its English
one); `tauri.ts` kept `api` whole and took its project, server and storage calls from modules
beside it; `ThemesView`, `ServerForm` and `ReviewView` each gave up a part.

**Large answers the interface never changes are `$state.raw`.** Each was converted only after
every write to it was found to replace it whole. The browser preview's mock now hands back a copy,
as the app's own bridge does. A finished job's live pieces are dropped, page thumbnails are kept
up to 600 with the least recently shown going first, and late answers are dropped where a screen
has moved on.

**Bounds are written once.** The most requests a server is sent at once and a picture's sides
(`catalog`), the most pages at once and the most per minute (the shell's settings) are read by
the interface from `src/lib/serverLimits.json` and `settingsLimits.json`, each written by a test
of the crate that holds the constant, as `coreLists.json` is by `core`; CI fails when a file
differs from what the test writes. The two "at once" are two bounds, both 8 today.

**What a build downloads is checked.** `ffmpeg.yml` verifies FFmpeg, Opus and llvm-mingw against
pinned SHA-256 digests; `llama.yml` fetches the Khronos sources by commit. Older databases in
`store`'s tests come from the migrations themselves (`SqliteStore::open_at`), not from SQL that
undid them by hand and had already fallen behind.

## Where Kalamu deliberately differs from the issues

- **The other language is not loaded lazily.** `t()` is synchronous and `everyCatalog()` and
  `shownName()` read every language at each call; loading one on demand would make those async or
  incomplete, for nothing a desktop app reading from its own disk would gain.
- **`ThemesView`'s panels do not reuse `ModelChoice`,** which draws other pickers and chooses its
  defaults differently: reusing it would have changed what the researcher sees.
- **Tests fill an older database through today's functions, then wind it back** (`wound_back`
  copies the rows in the columns both schemas share): today's functions write columns an older
  schema lacks. The helper names no migration.
- **`ServerForm.svelte` and `ReviewView.svelte` are still past 500 lines** after the parts the
  issue named were taken out.

## Consequences

- Two results change slightly: a coded export takes each analysis's source from the one the
  matrix chose (different only where a document links several sources of one job), and the
  OneDrive folders are looked for on Windows only.
- `platform/windows.rs` and `platform/macos.rs` were edited on Linux; CI compiles them, and the
  release candidate tries them.
- The llvm-mingw digest was computed from the download alone: GitHub's release page could not be
  read to compare it. FFmpeg's was checked against its signature, Opus's against Xiph's list.
- Stopping a cross-interview call from the interface needs a command, its capability and its
  bridge call; the engine's side is ready.
