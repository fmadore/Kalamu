# Kalamu: instructions for coding agents

Read by Claude Code (through `CLAUDE.md`) and Codex. [docs/specification.md](docs/specification.md)
says what the app must do, [docs/roadmap.md](docs/roadmap.md) what is built; this file says how
to build it. The [README](README.md) is the short public introduction.

## Windows and macOS, always both, and Linux

Linux x86-64 (Ubuntu 24.04 and later) is the third system: it has its own file in each layer
below (`platform/linux.rs`, `forSystem`'s `linux`, `tauri.linux.conf.json`), CI builds and tests
it, and releases carry its packages while the repository variable `LINUX_PACKAGES` is set
([decision](docs/decisions/2026-12-11-linux-first-build.md)). What follows names Windows and macOS
because they came first; a change keeps Linux working too.

Kalamu is developed for Windows (x64 and ARM64) and macOS (Apple Silicon) alike, and every
change ships to both. The maintainer works on Windows, so the Mac is the side to remember:

- **Nothing assumes Windows.** Paths go through `Path` and `PathBuf`, never a `\` or `/`
  written into a path; file names Kalamu makes avoid what either system refuses (`<>:"/\|?*`,
  control characters, a trailing dot or space).
- **What differs lives in one place per layer** (see *Architecture*): `src-tauri/src/platform/`,
  one file per system with the same items; `src/lib/platform.ts`, which components ask
  instead of testing the system (Ctrl or ⌘, how a shortcut is written, what the system calls
  its keychain); `tauri.<system>.conf.json`.
- **Two webviews.** The interface runs in WebView2 on Windows and WebKit on macOS: the review's
  player gets each one's formats from the app, and `npm run test:webkit` checks the interface
  in WebKit (CI runs it on Linux, and its main screens on a Mac).
- **Words for both.** Interface text, documentation and the privacy policy name each system's
  own places: Credential Manager and the Keychain, File Explorer and Finder, the notification
  area and the menu bar, each system's data folder.
- **Done means both.** CI builds and tests Windows x64, Windows ARM64 and macOS, and a change is
  finished only when all three pass. Code a Windows PC cannot compile (`platform/macos.rs`) is
  checked by CI before merging, and a pull request says what has not yet been tried on a real
  Mac.

## Before writing code

- Read docs/specification.md in full. Keep it, the roadmap and the README in sync when a
  decision changes them.
- **Keep the documents lean.** Each fact has one home, and the others link to it. A finished item
  leaves the roadmap (the release notes and the decision keep it), a superseded text or test pass
  leaves its page (the file's history keeps it), and this file holds rules, not descriptions.
- A change a researcher can see (a new feature, a new step, a renamed control) also updates
  the [guide](docs/guide/), in English (`docs/guide/`) and French (`docs/guide/fr/`), in the
  same pull request. Say where the feature is reached and what it sends and costs, and quote
  the interface's labels exactly as the catalogs in `src/lib/i18n/en/` and `fr/` write them
  (one file per part of the app, the same names in each language). When a screenshot in the
  guide no longer matches the app, say so in the pull request, so the next screenshot session
  retakes it.
- The [website](docs/development.md#the-website) (`site/`) publishes the guide and says what
  Kalamu does. A feature added or withdrawn also changes its features page, in English and French
  (`site/src/copy/en/features.ts` and `fr/`), in the same pull request.
- **Everything a researcher can do, the command line can do too.** A change that adds or
  changes something a researcher can do in the app also makes it doable with `kalamu-cli`, in
  the same pull request: through the engine, the library crates and `kalamu-shell` (`crates/shell/`),
  as the app's command does, never a second implementation (see *Architecture*). The guide's
  [command-line page](docs/guide/command-line.md) says how, in both languages. What cannot be
  done there (a screen by nature, such as the review's player or a region drawn on a page) is
  listed with why in [docs/command-line-parity.md](docs/command-line-parity.md), which also
  lists what existing features the command line still lacks; a pull request that closes one of
  them moves its line, and one that adds an app command adds its line.
- A change to what the app sends, to whom, or what it keeps also updates
  [docs/privacy.md](docs/privacy.md), the published privacy policy, with a new effective date;
  a change to what it advertises updates [docs/store-listing.md](docs/store-listing.md).
- Review the three reference projects the specification lists (`iwac-ai-pipelines`, `zmo-ai-pipelines`,
  `Live-translation`) for the part being built, and port what they already solve rather than
  reinventing it. Note in the decision log where Kalamu deliberately differs.
- Check the latest version of every dependency on its registry before adding it.
- When the `tauri-dev` skill is installed (it lives in `fmadore/agent-skills`), load it for
  framework detail: Tauri's current versions and pitfalls, the ACL, CSP, signing and Store
  packaging. This file wins where the two differ, and every rule here holds without it.

## Dependencies and security

- Dependabot security alerts are enabled on the GitHub repository. When the first manifests
  exist, add `.github/dependabot.yml` covering `cargo`, the front end's package manager and
  `github-actions`, with grouped weekly update pull requests.
- Treat a security alert as a priority over feature work: update, or record why the
  vulnerable path is not reachable.
- Run `cargo audit` (or `cargo deny`, which also checks licences against the licence rules in
  the specification) in CI.

## Architecture

A Cargo workspace (Rust 2024 edition) of small crates with one job each, plus a thin Tauri app.
Dependencies point inwards: the domain knows nothing about Tauri, SQLite, HTTP or FFmpeg.
`crates/core/tests/architecture.rs` holds the table's last column and fails when a crate
depends on one it may not; a new crate goes into both. The same test keeps the crates that do no
I/O (`core`, `diagnostics`, `references`, `search`, `projects`, `dictionary`) from naming a
runtime, a network client, a database or a decoder among their dependencies.

| Crate | Job | May depend on |
| --- | --- | --- |
| `core` | Domain types, the traits below, errors, and the pure rules both shells or several crates share. No I/O. | nothing internal |
| `catalog` | The models: what each can do, costs and is replaced by, the researcher's own servers merged in, and the set-up a new job starts with (`choice/`). | `core` |
| `prompts` | Presets, saved pipelines, workflows, export profiles and question sets, with their editors' rules. | `core` |
| `media` | Conversion, splitting and input checks. Never modifies originals. | `core` |
| `iiif` | A library's IIIF manifest read and its pages fetched politely. Never calls a model. | `core` |
| `references` | A bibliography file read and matched to a project's documents. No I/O. | `core` |
| `providers` | One module per cloud provider, and `own` for the researcher's servers. | `core` |
| `offline` | The engines on this computer: speech, OCR, language, embedding and decision models. | `core`, `media`, `speech-protocol` |
| `store` | SQLite: jobs, cache, projects, dictionary, spending, indexes, project files, safety copies. | `core` |
| `projects` | Documents, collections, tags, preferred results, timeline. Organises only. | `core` |
| `dictionary` | A project's names, merges, pseudonyms and translations. Never calls a model. | `core` |
| `search` | Search by word and by meaning, concordance, quotations. Never calls a model. | `core` |
| `export` | One module per output format. | `core` |
| `speech-protocol` | What the speech engines and their helper programs say to each other. | nothing internal |
| `diagnostics` | The diagnostics file: what it holds, and every log line cut down. No I/O beyond its writer. | nothing internal |
| `storage` | The data folder: its size, moving it, a second place for copies. | `core` |
| `engine` | Orchestration: queue, calls, retries, cache, resume, consent, cost, workflows. | all of the above through their traits, except `diagnostics` and `storage` |
| `shell` | What a shell does without a window, shared by `app` and `cli`. No Tauri. | `engine`, `projects`, `dictionary`, `search`, `diagnostics`, `storage`, and others only to wire them up |
| `app` | The Tauri shell: commands, events, keychain, `platform/`, packaging. | as `shell`, plus `shell` and `cli` |
| `cli` | `kalamu-cli`, the shell with no window. Only `app` depends on it. | as `shell`, plus `shell` |

[docs/architecture.md](docs/architecture.md) says which module of each crate holds what, and
describes the two helper programs and the traits in `core` (`Provider`, `Embedder`, `Exporter`,
`JobStore`, `ProjectStore`, `DictionaryStore`, `SearchIndex`, `VectorIndex`, `ProjectArchive`,
`EmbeddingLog`, `SourceDocuments`, `Consents`). Read a crate's entry before changing it, and keep
the entry true: a module added, moved or given another job changes it in the same pull request.

Rules that keep this modular:

- **Adding a provider, model, export format or prompt preset is local.** A new provider is a
  new module plus one registration line; a new model is a catalogue entry (and, when its provider
  names it the replacement of an older one, a `successor` on that one, never its removal), with
  `revision` raised in `catalog.json` at every change and no value older releases refuse, which
  the *Model list* workflow checks; a new format is a new exporter. If it needs edits in several crates, the design is wrong: fix the design first.
- **The engine never matches on a provider's name, nor a provider on a model's.** What shapes a
  model's request is a catalogue field, passed in `Tuning`; what a provider can do beyond the
  common path it says itself (`identity()`, `loaded()`, `batching()`, `gives_more_now()`), nothing by
  default.
- **A rule lives in `core` only when it is pure and shared.** A rule that takes values and
  gives values (no file, no database, no network, no clock but the one it is handed) and that
  more than one crate above `core` needs, or both shells, belongs in `core`. A rule one crate
  alone uses stays in that feature's crate, and moves down to `core` the day a second crate
  needs it, never by one crate depending on another beside it. A crate whose tests hold to the
  rule needs it: what the engine asks a model and reads back, which the providers' recorded
  answers are checked against (`project_answer`), and what it hands an exporter, which the golden
  files are made from (`aligned`, `regions/export`).
- **A server of the researcher's own earns each task in a trial.** Its models' catalogue entries
  are written from what a few small requests showed (an answer, a bundled picture read, a form
  of two fields filled, a bundled page's blocks placed), never from its name nor from what the
  interface or the researcher declares
  ([decision](docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)). Whether work
  leaves the computer is asked through `Provider::reach()`, never `needs_key()`, which says only
  that a key must be there. A server is on this computer when its address is and the researcher
  has not ticked *This address leads to another computer* (an SSH tunnel's end): one function,
  `kalamu_core::address::server_on_this_computer`, answers it for `reach()`, the catalogue and
  the shells, and Kalamu never guesses a tunnel from the port
  ([decision](docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)). The catalogue with the servers merged in (`Catalog::with_servers`,
  handed to the engine by the shell's one `use_catalog`) is never written to the cache nor
  passed through the downloaded list's checks, and a downloaded list that names a server fails
  them.
- **A project kept on this computer is refused work that leaves it, in the engine.** Every path
  that makes or starts work (a job created, started, resumed or retried, a workflow run or step,
  a passage or region asked, the search by meaning, an answer from its passages, a synthesis or a
  brief, a sample's next step) asks `kept.rs` before it sends, through `reach()` and the projects
  the shell gives the engine (`SourceDocuments::kept_here`). What a job does not hold says what it
  was read from (`ReadFrom`), so a document of a kept project is refused in an open one too; when
  that is not known, every document of the project is asked about. A command that keeps a
  project, or puts a file or a job in one, then calls `Engine::pause_kept_jobs`, which stops what
  was sending. A new way of making
  work asks it too, with a test in `tests/kept.rs`
  ([decision](docs/decisions/2026-11-28-a-project-kept-on-this-computer.md)).
- **Nothing is sent off this computer without the researcher's consent, in the engine.** The
  same paths (a job created, started, resumed or retried, a workflow run or step, a passage or
  region asked, an answer from the search's passages, a synthesis or a brief, a sample's next
  step, a comparison) ask `consent.rs` for every provider whose `reach()` leaves this computer;
  one on this computer is never asked about. What the researcher agreed to stays the shell's to
  keep: the engine reads it through `Consents`, which `kalamu-shell` answers from the settings
  as they are now (`consent::Agreed`, a required part of `launch::engine`), and an engine handed
  none sends nothing out. The command line's `--allow-send` agrees for one run through
  `Engine::consent_for_now`, held until the command ends and never written. A shell asks earlier
  only to word its own question (`Engine::unconsented` for the window, `consent::to_ask` for
  the command line), never as the guard. A new way of making work asks consent in the engine
  too, with a test in `tests/consent.rs`; a new way for a run to send a piece asks
  `Engine::agreed_to_send` before it does. The search by meaning keeps its own consent, per
  project, in `Meaning`.
- **What differs between operating systems lives in one place per layer.** In the shell,
  `src-tauri/src/platform/` (and, for what the command line shares, `crates/shell/src/folders/`: the data folder's place, the logs, the system's version, the folders a cloud service syncs or the system redirects, and `crates/shell/src/awake/`: the computer kept awake; for
  Settings' *Command line*, `platform/command_line/`), one file per system with the same items; in the interface,
  `src/lib/platform.ts`; in Tauri's configuration, `tauri.<system>.conf.json`. The crates below
  `app` never match on the system: they receive what they need as values (the player's formats
  through `EngineConfig`), and `cfg` stays only where the C runtime or the system's own API
  differs. Adding a system is one more file per layer. Kalamu ships for Windows (x64, ARM64)
  and macOS (Apple Silicon); CI builds and tests all three.
- **No hard-coded interface text.** The interface ships in English first, but every visible
  string, including error messages and tips, goes through translation files from the first
  screen, so French and German are added without touching code.
- **A style that several components need is written once, in `src/app.css`.** A component's own
  styles keep only what differs, never what `app.css` already says of the same selector (a list is
  plain there, and one read as a text's is `bulleted`). Every class the markup names is styled in
  one of the two, and what only a script looks for is a `data-` attribute
  (`src/lib/classes.test.ts` holds all three).
- **The front end only talks to `app` through typed commands and events**, with types generated
  from Rust so both sides cannot drift. No business logic in the front end: whether a model can run now, and what keeps a set-up from starting, are read from `task_choices` and `resolve_setups` (`src/lib/taskChoices.svelte.ts`), never worked out from the key list or the offline status. A command has four
  places, held together by tests: its handler, `COMMANDS`, its capability, and the bridge's
  call in `src/lib/tauri.ts` or a bridge module beside it (`tauriCited`, `tauriProjects`, `tauriReading`,
  `tauriServers`, `tauriStorage`, `tauriCommandLine`, `tauriQuestions`, `tauriMatrix`, `tauriReferences`, `tauriTranscripts`, `tauriTranslation`, each in the test's `BRIDGE` list) with its argument names
  (`src/lib/commands.test.ts`). A command that reads the database or the disk is `async` and
  does so through `commands::off_thread` (`with_state`, `with_app`): a test in `src-tauri/src/lib.rs` fails on a
  synchronous command handed the app's state outside its short list of exceptions; the shell locks through `crate::lock`, which recovers
  a poisoned lock, and names an error by an `errors::id` constant.
- **The command line reaches what the app does, by the same code.** `kalamu-cli` calls the
  engine, the library crates and `kalamu-shell` that the app's commands call. Work that lives in an
  app command (`src-tauri/src/commands/`) and that the command line needs moves down first: into
  the crate whose job it is, or into `kalamu-shell` when it is the shell's wiring and uses no Tauri,
  so both shells call one implementation. A subcommand that copied it would drift from the app.
  Its output is English lines or `--json` lines, whose event names are listed in
  `crates/cli/src/tests/events.txt` (a test holds the list to the code: a name added or renamed
  changes it), its exit codes in `crates/cli/src/exit.rs`, and
  its tests run a stand-in provider on a temporary data folder (`crates/cli/src/tests.rs`).
- **A job runs one or more set-ups** (provider, model, prompt, settings) over the same sources,
  from the first version of `core` and `store`. A normal job is simply a job with one set-up, so
  comparison mode is not bolted on later. Results are keyed by source piece and set-up.
- **AI output is immutable.** User corrections and review status are stored as a separate layer
  on top of it; exporters read the corrected view, provenance records both.
- **Every piece of work is resumable.** Anything that calls a provider goes through the engine,
  which records it in the store before and after. No side channel that bypasses the cache, and
  no way for a job to be given the answers of a project file that it did not come with
  (`core`'s `brought`). A workflow step is a job like any other, and only the engine decides when
  one starts. A request made outside a job (a passage or a region asked again, a synthesis, a brief,
  an answer from passages) goes through the engine's `single.rs`, and what the cache serves either is
  `served.rs`'s to say.
- **What a loop asks for each document is looked up, never searched for.** A job or a project holds
  thousands: what is needed of the others is read once before the loop and held by id
  (`Job::sources_by_id`, the engine's `Recorded`, `TiedResults`). `tests/large.rs` and
  `tests/scale.rs`, ignored unless asked for, time 5,000 documents.
- **Async with Tokio**; cancellation and pause are explicit, not by dropping tasks mid-write.
- **Errors**: `thiserror` types in library crates, with messages a researcher can understand at
  the edge; `anyhow` only in `app`. No `unwrap()` or `expect()` outside tests and startup:
  Clippy denies both, so startup code that needs one says why in an `#[allow]`.
- **Secrets** never leave the system keychain except into the request that needs them, and never
  reach logs, the store or `provenance.json`.

## Testing

- Unit tests in each crate; providers tested against recorded responses, never live APIs in CI.
- Golden-file tests for every exporter.
- A test that counts the job database's calls or has one fail wraps it in
  `kalamu_core::test_support::WatchedStore`; a method added to `JobStore` is added there too.
- Resume tests that stop a job mid-run and check that it restarts without repeating or losing
  work.
- `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test --workspace` pass before every
  commit, plus the front end's lint and type checks.
- A release that changes the job database's schema or a stored record adds that release's
  database to the fixtures CI migrates (`crates/store/fixtures/make.sh <tag>`).
- The app driven: `npm run test:app` drives a test build (`--features test-overrides`) against
  a stand-in provider, on Windows; a renamed English label can break `e2e-app/` as it breaks
  `e2e/`.
- The live check (`src-tauri/examples/live`) calls the providers' real services and spends
  the maintainer's money: it runs by hand or from `live.yml` only, never from an agent without
  being asked, and its own tests use stand-ins.

## Pull requests

- **Every pull request targets `main`.** One built on another branch waits until that branch
  is merged, then is rebased onto `main`; or it is retargeted to `main` before it is merged.
  A pull request merged into a branch that already reached `main` never reaches it: #99's
  work was lost that way until #101 replayed it.
- **Clean up after merging.** Once a pull request is merged, remove its worktree
  (`git worktree remove`) and delete its local branch; `git fetch --prune` drops the remote
  one. Every few pull requests, or when `git worktree list` or `git branch` grows past a
  handful, sweep the lot: a branch can go once `git cherry origin/main <branch>` shows no `+`
  line (squash merges included) and its worktree has nothing uncommitted. Anything else is
  asked about, not deleted. Never delete the remote `stats` branch: it is never merged, and
  `.github/workflows/stats.yml` writes the repository's daily statistics to it.

## Releases

- A final version tag publishes only after a `vX.Y.Z-rcN` candidate of its commit, or of an
  ancestor with only documentation changed since, and the `release` environment's approval,
  which the maintainer gives after the test pass and an agent never does
  ([development.md](docs/development.md#releases)). Candidate tags are kept: the gate reads them.
- The version moves in five files together: `package.json`, `src-tauri/tauri.conf.json`,
  `Cargo.toml`, `README.md` (*How to cite*, twice) and `CITATION.cff`, whose `date-released` is
  the day the release goes out; `scripts/check-version-files.sh` checks them in CI and at the tag.
- `rust-version` in `Cargo.toml` equals the channel in `rust-toolchain.toml`; CI checks it, so
  a toolchain update moves both.

## Architecture checkpoints

Stop feature work and review the whole architecture, not just the current change:

- at the end of each milestone (e.g. first end-to-end job, second provider, offline mode,
  first release);
- before adding the second implementation of any trait, when the abstraction is first tested;
- when a crate wants a new dependency on another internal crate, or a file passes ~500 lines;
- when a change needed edits in more places than expected.

At each checkpoint:

1. Re-read the specification, the roadmap and this file against the code as it is now.
2. Check that dependencies still point inwards and each crate still has one job.
3. Look for duplication across providers, exporters or media steps that belongs in a shared
   helper, and for abstractions that turned out to be unnecessary.
4. Check that resuming, caching, progress and provenance still cover every path.
5. Write down what changed and why as a short entry in `docs/decisions/` (date, context,
   decision, consequences), update this file, the specification, the roadmap and the README if
   needed, and refactor before continuing.

Summarise the checkpoint findings for the user before resuming feature work.
