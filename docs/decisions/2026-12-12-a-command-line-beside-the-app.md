# 2026-12-12 · A command line beside the app

## Context

[#345](https://github.com/fmadore/Kalamu/issues/345) asks for `kalamu-cli`: a saved pipeline run
on files without the window, jobs listed and exported, for researchers who script around Kalamu
(a corpus of scans read overnight, results exported on a machine without a screen). The engine
knows nothing of Tauri, and `src-tauri/examples/live` already builds one headless. A new crate
is an architecture checkpoint, and the question it raises is what the app's shell does at launch
(`src-tauri/src/setup.rs` and what it calls) that a second shell must do identically, so that the
two cannot drift.

## Decision

- **A second shell, `crates/cli` (`kalamu-cli`), beside the app.** It may depend on `engine`,
  `storage` and the library crates to wire them up, as the app does; nothing depends on it, and
  `crates/core/tests/architecture.rs` holds both. Everything it does goes through the engine:
  resume, the cache, the spending ledger and ceilings, the refusals for a project kept on this
  computer, `reach()`. No daemon and no socket.
- **What both shells do at launch is written once, in `src-tauri/src/headless/`,** compiled into
  the app and, by path, into `kalamu-cli`, as `helpers/whisper-vulkan` includes `offline`'s
  engine file: where the data folder is on each system and the earlier folders moved into it
  (`folders/`, one file per system, with the bundled programs' folders), the settings file
  (`settings.rs`, moved there whole), the keychain's entries (`keychain.rs`), `servers.json`
  and the servers' providers (`servers.rs`), the cloud providers and the engines inside Kalamu
  (`providers.rs`), and the engine's configuration and what it takes from Settings and the
  projects (`engine.rs`). Nothing there uses Tauri; the app's `platform/` keeps what does. No
  existing crate fits these: each is the shell's own wiring, below no crate's one job, and a new
  library crate for them would be a larger move than this increment needs. If a third shell ever
  comes, they become one.
- **What fits a crate went into it.** The data folder in use, read without switching a move
  (`kalamu_storage::in_use`), and the folder's locks (`kalamu_storage::lock`); the rule for
  which providers still need consent (`Engine::unconsented`), and a job made from a saved
  pipeline (`NewJob::from_pipeline`), which a workflow's step now uses too.
- **Same data folder and job database as the app by default,** found as the app finds it (the
  pointer of a folder moved in Settings › Storage included); `--data-dir` points elsewhere. A
  move waiting for the app's next launch, or a moved folder whose disk is missing, is refused:
  the command line never switches folders. The job database opens through the store's
  protection (copied before an update); one that cannot be read is left for the app, which
  offers its newest copy.
- **One Kalamu at a time on a data folder.** The app holds `kalamu.lock` while it runs and its
  single-instance plugin ends a second launch, but nothing ended a second *program*. The
  command line now takes `kalamu-cli.lock`, then `kalamu.lock`, and refuses to start (exit 3)
  when either is held; the app, at launch, refuses to open a folder whose `kalamu-cli.lock` is
  held, saying so in its start-up message. What is guaranteed: the app and a command line, or
  two command lines, never have the same job database open at once, so no job is run twice and
  `recover()` never marks another program's running job as interrupted. Started at the same
  instant, both may refuse; never both go on. The locks are the system's file locks, released
  when the process ends however it ends. Not guaranteed: a data folder on a network share whose
  server does not honour file locks, and the Mac App Store build, whose sandboxed folder is not
  the one a command line outside the sandbox finds (`--data-dir` reaches it).
- **Consent is a flag, never a prompt for a script.** Providers the researcher agreed to in the
  app's Settings count. Otherwise `--allow-send` (or `--yes`) agrees for that run only, never
  written to the settings; at a terminal the command line asks; with neither it refuses before
  anything is made (exit 4). A project kept on this computer is refused before consent is asked
  (exit 5), from the engine, on both paths that make or start work (`run`, `resume`).
- **Keys:** `KALAMU_<PROVIDER>_API_KEY` first, then the keychain's entry the app's Settings wrote,
  through the same `keyring` entries (`headless::keychain`); `--no-keychain` reads the
  environment only. Never printed, logged or written.
- **Provenance says which interface wrote the files:** `generator.interface` is `command line`
  in files `kalamu-cli` writes, absent in the app's. Files written again later by the app (after
  a correction) say what wrote them then.
- **Output in English,** human lines or `--json` lines, with stable exit codes
  (`crates/cli/src/exit.rs`, the guide's page). The interface's translation files are the
  window's; a command line in French is for later, if asked.
- **Not shipped yet.** CI builds and tests it on every system with the workspace; the installers,
  the MSIX, the Mac App Store build and the Linux packages do not carry it.

## Consequences

- The app's launch is unchanged but for the refusal while a command line runs; its folders,
  settings, servers and providers are now read through `headless`, and `platform/` keeps only
  what needs Tauri or the system's own API.
- Nothing new is sent or kept: the command line sends what the app would send for the same job,
  to the same providers, with the same consent, and writes the same files. `docs/privacy.md` is
  unchanged.
- Shipping it needs the maintainer's decisions: a second binary in the Windows installer and the
  MSIX (whose store package would need an execution alias to be reachable from a terminal), in
  the macOS `.dmg` (signed and notarised with the app, outside the App Store's sandbox, which
  forbids a second program reaching the app's container), and in the Linux packages (in
  `/usr/bin` beside `kalamu`); `headless::folders::program_folders` already finds the bundled
  programs relative to it as the app does, once it sits beside the app.
- Open for later: a pipeline file exported from the app as `run`'s input, directories expanded
  as New job expands them, and the app's launch duties the command line leaves to the app (the
  day's copy of the database, batches collected at launch, workflow steps resumed).
