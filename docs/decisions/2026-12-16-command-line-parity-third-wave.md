# Command-line parity, third wave: rules leave the front end

**Date:** 16 December 2026

## Context

The [second wave](2026-12-16-command-line-parity-second-wave.md) found one request built twice
(a theme synthesis, in TypeScript for the app and in Rust for the command line) and built it
once. The third wave met the same shape again and again: what the command line needed was
decided in the interface. AGENTS.md already says the front end holds no business logic; this
wave made it true where the command line reached, and wrote down where it is not yet.

## Decision

- **A rule the command line needs moves to Rust for both shells, proven by a fixture.** Before
  the TypeScript is removed it is run (Node) over a set of cases, and its output is kept as a
  JSON fixture a Rust test matches word for word, so the request the app sends, and its cache
  key, is unchanged. Done for: a comparison's request (`engine::compare_asked`), the workflow
  editor's step rules (`prompts::workflow_steps`, behind the new `edit_workflow` command, one
  call per click and none per keystroke), and the interview's and the screening's jobs
  (`engine::starts`, behind `interview_job` and `screening_job`).
- **New job's model choice is ported, not moved** (`catalog::choice`). The form calls it
  synchronously in about fifteen components while it redraws, so its TypeScript stays, held
  equal by a fixture of 294 choices; the command line and the two starts use the Rust. #498
  retires the copy. Until then a change to either side updates the other and the fixture.
- **`run` takes its work four ways**: a saved pipeline or none (`--task`, `--model` once per
  set-up, closing the question the [15 December entry](2026-12-15-pipelines-and-prompts-from-the-command-line.md)
  left open), and files, a project's documents (`--project`, their original files as *New job
  with these* reads them) or a library's volume (`--library`). `pipelines new` now builds each
  set-up as New job opens it for its model, where it used to save bare ones.
- **Consent before a comparison covers every provider the job names.** The app asks for all of
  them when the job starts; the command line asked only for those whose pages are read again,
  and started without that check. It now asks for all, before the job is made.
- **`sample compare` compares the reviewed documents first**, as the app's banner does, with
  `--all` for every one.
- **What the window keeps while a dialog is open becomes a file the researcher names**: the
  undo record of descriptions filled from a bibliography (`--undo-file`). A dictionary proposal
  is named by eight characters of its key's fingerprint.
- **A library's volume is read in two commands**: `library` reads the manifest and fetches
  nothing; `run --library` fetches politely, and Ctrl+C keeps what came. `iiif` gains a
  `test-support` feature so a shell's tests reach a stand-in on this computer; real builds keep
  `https` only and refuse this computer and the local network.
- **Jobs the command line names are named in English** ("… (compared)", "Interview analysis:
  …"), since its lines are English; `--name` gives another.

## Consequences

- `cli` depends on `references` and `iiif` too. `commands.rs`, `pipelines.rs` and
  `workflows/runs.rs` were split into folders of modules.
- Still in the front end and wanted by the command line: which images become one document and
  how its page labels count (`src/lib/pageOrder.ts`), which set-ups of a job can be written for
  QDA software (`src/lib/qda.ts`, a dozen lines beside the Rust rule), a project's selection as
  the files of a new job (`selectionPaths`, beside `DocumentRow::file_for_new_job`).
- Found on the way and left as issues: a comparison cannot start once its earlier model's
  server was removed (#497); New job's form (#498).
- The workflow editor now asks Rust at each click; it has not been driven in a real window.
- The guide's command-line page has grown to about 1,500 lines in English and 1,650 in French, written by many
  hands; it is rewritten as several pages after this wave.
