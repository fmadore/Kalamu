# Command-line parity, first wave: what moved below the window

**Date:** 16 December 2026

## Context

The rule of 15 December says that what a researcher can do in the app, `kalamu-cli` can do too,
by the same code ([parity list](../command-line-parity.md)). The list then showed about 45 rows
missing. A first wave closed three areas at once: jobs, projects, and Settings with keys,
spending, storage and diagnostics.

Much of what those rows needed was not in a crate but in the app's commands
(`src-tauri/src/commands/`): the loop that stops a job's waiting batches before deleting it, the
provenance written again after a project changes, the checks a saved setting meets, the table
export that never replaces a researcher's file, the diagnostics file gathered.

## Decision

- **Work moves down before a subcommand is written.** Into the crate whose job it is when it is
  the domain's (`Engine::delete_jobs_and_batches`, `Engine::source_text`, `Engine::export_to`
  taking one source, `Projects::memos_export`, `kalamu_storage::clear_listening`), into
  `src-tauri/src/headless/` when it is what a shell does around a call and uses no Tauri
  (`projects.rs`, `exports.rs`, `disk.rs`, `catalog.rs`, `diagnostics.rs`, the saving rules in
  `settings.rs`, a key checked and saved in `keychain.rs`). The app's commands call the moved
  code and keep only what is the window's: the thread, the event, the error id.
- **One table writer.** Two batches moved the table export down separately; the one kept is
  `headless/exports.rs`, beside the list of files exports wrote, which it reads.
- **`headless/` is no longer only the launch.** It holds what both shells do alike. It still
  uses no Tauri and is still compiled into both by path.
- **Each area is its own module of `crates/cli`** with its own clap types and tests file;
  `main.rs` holds one variant and one arm per command.
- **Asked at a terminal, a flag in a script.** What deletes (`delete`, `storage clear-unused`)
  asks at a terminal and needs `--yes` elsewhere, as consent to send does.
- **A key is never an argument.** `keys save` reads it typed unseen (`rpassword`, Apache-2.0)
  or from the standard input.
- **Not applicable, with the reason:** cancelling a running job (only the command line that
  follows a job holds the data folder; Ctrl+C pauses it) and the folders the app asks about
  (the Mac App Store sandbox's, which the command line is not in).

## Consequences

- `cli` now depends on `projects`, `dictionary` and `diagnostics` as well
  (`crates/core/tests/architecture.rs`).
- `projects keep` and `lift-lock` do not decide again whether safety copies go to the second
  place: the command line sends none, and the app decides at its next launch.
- `diagnostics save` from the command line lacks what only the window knows (the webview, the
  offline engines found).
- Code a Windows PC cannot compile changed (`headless/folders/macos.rs`, `linux.rs`,
  `platform/macos.rs`, `linux.rs`): CI checks it, and nothing of this wave has been tried on a
  real Mac.
- Still missing, for later waves: pipelines and prompts exported and imported, workflows and
  their runs, a project's search, dictionary and themes, servers, Ollama and offline models,
  samples and comparisons, IIIF, `run --project`, a second place chosen.
