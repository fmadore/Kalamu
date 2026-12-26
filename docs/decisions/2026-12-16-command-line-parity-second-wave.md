# Command-line parity, second wave: consent for one run, runs followed, trials in one command

**Date:** 16 December 2026

## Context

The [first wave](2026-12-16-command-line-parity-first-wave.md) closed jobs, projects and
Settings. The second took pipelines, prompts, workflows and their runs; a project's search,
search by meaning and themes; servers of the researcher's own, Ollama, offline models and the
second place of the safety copies. Several of these keep state the app holds in its window's
process, or consent the app records, which the command line by
[decision](2026-12-12-a-command-line-beside-the-app.md) never saves.

## Decision

- **Consent to the search by meaning for one run lives in the engine, unrecorded.** The
  engine's checks read only the consent recorded per project. Rather than bypass them, `Meaning`
  holds beside it the projects agreed to for as long as it lives (`consent_for_now`), which the
  command line calls only after the engine refused and `--allow-send` was given. Nothing is
  written; the next command is refused again; the kept-on-this-computer refusal comes first and
  ignores it. The app never calls it. (Amended on
  [26 December](2026-12-26-eight-faults-a-second-audit-found.md): held by the command it was given to,
  and let go when that ends.)
- **A run is followed until it settles.** A step's job runs only while a `kalamu-cli` holds the
  data folder, so `runs start`, `approve` and `resume` stay until the run finishes or waits.
  A run that waits for a step to be approved ends with a new exit code, **9**: 0 would say it
  finished, 7 means "resume".
- **`runs resume` does the app's launch duty for one run** (`Engine::resume_runs`, then the
  run's unfinished step jobs started), each job through the kept-here check and consent.
- **A workflow is saved from its JSON**, not built step by step: the rules for what each step
  reads are still in the interface (`src/lib/workflows.ts`) and move to `prompts` before a
  `workflows new --step` is written.
- **A server is found, tried and saved in one command.** Trials live in memory, so `servers add`
  and `servers try` do all three; Ctrl+C leaves nothing saved. A model still earns each task in
  its trial.
- **What the system knows about folders is `headless/folders/`'s**: synced and redirected
  folders moved there from `platform/`, one file per system, so both shells check a second
  place alike.
- **`headless/` keeps growing by what a shell does around a call** (`search.rs`, `themes.rs`,
  `servers.rs`, `offline.rs`, `ollama.rs`, `second_place.rs`); the app's commands keep the
  thread, the event and the error id.
- **A theme synthesis and a next interview's brief are built once, in Rust.** The app's panels
  built the request in TypeScript and the command line in Rust; the app's commands now take what
  the researcher chose and build it through `headless/themes.rs`, as the command line does. A
  fixture made by running the panels' code before it was removed proves the request, and so its
  cache key, is unchanged. The guide's absent themes keep the interface's order through
  `core::collate`, which follows the default Unicode rules and not a language's own (Swedish
  `ä` after `z`): there a brief may be asked once more. Without `--language` the command line
  writes in the interface's language, as the app does.

## Consequences

- `cli` depends on `search` too. `crates/cli/src/servers.rs` is past 500 lines and is to be
  split (clap types and printing; add, try, save).
- The engine does not refuse approving a step of a cancelled run (it records the approval and
  starts nothing); the command line refuses it with a sentence.
- Code a Windows PC cannot compile changed again (`headless/folders/macos.rs`, `linux.rs`,
  `platform/macos.rs`, `linux.rs`).
- Still missing: a project's dictionary and pseudonymised copies, descriptions from a
  bibliography, samples and comparisons, IIIF, `run --project`, a workflow run on a project's
  documents, QDA export and export profiles, units.
