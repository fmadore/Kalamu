---
layout: guide
title: The command line
order: 11
lede: For power users who script their work. Run a saved pipeline on files from a terminal, follow its progress and export its results, without opening the window.
description: kalamu-cli, Kalamu's command line, to run saved pipelines, follow jobs and export results from a terminal.
---

[Français](fr/command-line.md)

> **Not in the installers yet.** `kalamu-cli` is built and tested with each change, but the
> Microsoft Store package, the Windows installer, the macOS disk image and the Linux packages do
> not carry it yet. For now, build it from the source code
> ([development notes](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).
> Everything below is for researchers at ease in a terminal; the desktop app does all of it too.

## What it is for

A corpus of scans to read overnight, a script that sends each new batch of recordings through the
same settings, or results exported on a machine without a screen. `kalamu-cli` runs a **pipeline**
you saved in **New job** (**Save as a pipeline**) on the files you pass it, follows the job until
it finishes, and lets you resume or export jobs from a terminal.

It uses the same engine and the same data folder as the desktop app: jobs created on the command
line appear in **Jobs** when you open Kalamu, and jobs created in the app appear in `kalamu-cli`'s
lists. It sends what the app would send for the same job, to the same provider, and nothing to
anyone else.

## Before your first run

1. **Build `kalamu-cli`** from the repository root:

   ```bash
   cargo build -p kalamu-cli --release
   ```

   This writes `target/release/kalamu-cli.exe` on Windows and `target/release/kalamu-cli` on macOS
   and Linux. Put it on your `PATH`, or call it by its full path. For offline models that rely on
   FFmpeg or llama.cpp, place those helper programs beside the release binary (a debug build also
   checks `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` and `PATH`; Tesseract and CPU Whisper are built
   in).
2. **Save a pipeline in the app.** Open Kalamu, go to **New job**, choose the task, model, prompt
   and export formats you want, and press **Save as a pipeline** (for example, `Letters`).
3. **Close Kalamu.** The app and the command line never use the same data folder at the same time.
4. **Check that `kalamu-cli` sees your pipeline:**

   ```bash
   kalamu-cli pipelines
   ```

## The commands

```bash
kalamu-cli pipelines                                 # list saved pipelines
kalamu-cli run --pipeline Letters scans/*.pdf        # run one on files and follow the job
kalamu-cli jobs                                      # list jobs, newest first
kalamu-cli status 3f2a91c0                           # inspect one job
kalamu-cli resume 3f2a91c0                           # resume a paused or interrupted job
kalamu-cli export 3f2a91c0 docx --to results         # export stored results in one format
kalamu-cli models --task text_extraction             # list models Kalamu offers
```

Run `kalamu-cli --help`, or `kalamu-cli <command> --help`, to see every option. All messages from
`kalamu-cli` are in English.

### Global options

These work with any command:

- `--data-dir <FOLDER>`: use a different data folder instead of the app's.
- `--json`: print one JSON object per line instead of plain text, for scripts.
- `--no-keychain`: read API keys from environment variables only, never from the system keychain.

### Running a pipeline (`run`)

`run` creates a job from a saved pipeline, inspects every input file, prints the estimated cost and
follows the job to completion.

- `--pipeline <NAME|ID>` (`-p`): the saved pipeline, matched by id or by name in any case.
- `<FILE>...`: one or more input files. If any file cannot be read, `run` stops before creating a
  job; input warnings (such as a low-resolution scan or a two-page spread) are reported before
  sending.
- `--name <NAME>`: a custom name for the job (defaults to the pipeline's name).
- `--out <FOLDER>`: write exported files into this folder rather than where the pipeline specifies
  (beside the sources, or its saved output folder).
- `--ceiling <USD>`: maximum spend for this job, in US dollars (must be above zero; defaults to
  the limit in **Settings › Spending**).
- `--allow-send` (`--yes`, `-y`): agree, for this run only, to send files to providers you have not
  yet consented to in the app.

**Passing files across shells.** `kalamu-cli` expects file paths rather than folder paths (folders
are not expanded automatically yet). On macOS and Linux, bash and zsh expand wildcards such as
`scans/*.pdf` before `kalamu-cli` sees them. On Windows, PowerShell passes literal wildcards to
native programs, so pass explicit paths or expand them first:

```powershell
# PowerShell on Windows
kalamu-cli run -p Letters --out results (Get-Item scans\*.pdf).FullName
```

```bash
# bash or zsh on macOS and Linux
kalamu-cli run -p Letters --out results scans/*.pdf
```

### Checking and resuming jobs (`jobs`, `status`, `resume`)

A job is identified by its full id or by any unique leading characters (the 8-character prefix
`jobs` prints is usually enough).

- `kalamu-cli jobs` lists all jobs, newest first, with their short id, status (including why
  Kalamu paused a job), finished and total pieces, cost and name.
- `kalamu-cli status <JOB>` shows one job's full id, task, status, piece counts, cost and ceiling,
  models and source files.
- `kalamu-cli resume <JOB>` continues a paused, interrupted or unfinished job where it stopped.
  Completed pieces come from the cache and are never sent or paid for twice. Pass `--ceiling <USD>`
  to raise a job's ceiling, and `--allow-send` if the job's provider still needs consent.

### Pausing a running job

Press <kbd>Ctrl</kbd>+<kbd>C</kbd> once to pause a running job cleanly: pieces already in progress
finish first and are kept with those already read, and `kalamu-cli` exits with code `130`. Resume
later with `kalamu-cli resume <JOB>` or **Resume** in the app.

Press <kbd>Ctrl</kbd>+<kbd>C</kbd> a second time to stop local and own-server work immediately: any
piece cut short on this computer is read again from its start when you resume.

### Exporting stored results (`export`)

`kalamu-cli export <JOB> <FORMAT> [--to <FOLDER>]` writes a job's results from what is stored,
including any corrections you made in the app, and sends nothing. `--to` defaults to the current
folder (`.`).

Supported `<FORMAT>` values: `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`,
`searchable-pdf`, `alto` and `page-xml`. Formats that need word or block positions (`searchable-pdf`,
`alto`, `page-xml`) are written only when the job's model recorded positions, and `export` refuses
formats that do not apply to the job's task (such as subtitles for a text extraction).

### Listing models (`models`)

`kalamu-cli models` lists every model in the catalogue alongside models from servers you added in
**Settings › Other servers**, with each model's provider id, model id and supported tasks. Filter
by task with `--task`: `text_extraction`, `audio_transcription`, `analysis`, `contents`,
`text_correction` or `translation` (hyphens such as `text-extraction` are accepted too).

## Sending your files: consent and keys

The app asks once, for each provider, before sending your files to it. Consent you gave in the app
carries over to `kalamu-cli`. For a provider you have not consented to yet:

- in an interactive terminal, `kalamu-cli` asks `[y/N]` before starting;
- in a script, or whenever `--json` is set, it stops without sending (exit `4`) unless you pass
  `--allow-send` (or `--yes` / `-y`). Consent given on the command line applies to that run only
  and is never saved.

A project marked **Keep on this computer** is refused any work that would leave the computer,
regardless of `--allow-send`, just as in the app (exit `5`).

API keys are read first from environment variables, then from the keys saved in Kalamu's Settings
(Credential Manager on Windows, Keychain on macOS, your desktop's keyring on Linux):

```text
KALAMU_GEMINI_API_KEY
KALAMU_OPENAI_API_KEY
KALAMU_ANTHROPIC_API_KEY
KALAMU_MISTRAL_API_KEY
```

For a server of your own that requires a key, derive the variable name from its provider id (shown
by `kalamu-cli models`), uppercased with hyphens turned into underscores: for example,
`own-0000abcd` becomes `KALAMU_OWN_0000ABCD_API_KEY`.

Pass `--no-keychain` to read environment variables only (useful on headless machines without an
unlocked keyring). A key is never printed, logged or saved by `kalamu-cli`.

## What it costs

Costs match the desktop app. `run` prints an upfront estimate before sending anything, and the
limits set in **Settings › Spending** — **Stop a job at (USD)**, **Stop all work in a month at
(USD)** and pausing a job that runs well past its estimate — all apply. Pass `--ceiling 2.50` to
set this job's limit, or pass a higher `--ceiling` to `resume` after a job pauses at its ceiling
(exit `7`).

## One Kalamu at a time

The desktop app and `kalamu-cli` never open the same data folder at the same time:

- While Kalamu is open, `kalamu-cli` reports this and exits with code `3`.
- While `kalamu-cli` is running, opening Kalamu reports this and waits for you to let the command
  finish.
- If a data-folder move is waiting for Kalamu's next launch, or a moved folder's disk is not
  connected, `kalamu-cli` stops with code `3` rather than moving folders itself.
- If the job database cannot be read, `kalamu-cli` leaves it untouched: open Kalamu to restore from
  its safety copies.

Pass `--data-dir <FOLDER>` to run `kalamu-cli` against a separate data folder while the app stays
open. On macOS, the Mac App Store build keeps its data inside its sandbox container rather than
`~/Library/Application Support/Kalamu`, so point `--data-dir` at that container if you want to
share jobs with the Store copy.

Every file `kalamu-cli` writes records that it came from the command line: `provenance.json` and
JSON exports carry `"interface": "command line"`.

## For scripts

With `--json`, `kalamu-cli` writes one JSON object per line to standard output (`stdout`):
`job_created`, `warning`, `progress`, `job_finished`, `job`, `written`, `model`, `pipeline` or
`error`. Diagnostic messages and errors go to standard error (`stderr`), so pipes and JSON parsers
receive clean lines. Set `RUST_LOG=warn` (or `RUST_LOG=info`) to print more diagnostics on
standard error.

```bash
kalamu-cli --json run -p Letters --allow-send --ceiling 5.00 --out results scans/*.pdf
```

Typical lines on standard output:

```json
{"event":"job_created","job":"3f2a91c0-…","name":"Letters","pipeline":"…","files":12,"estimate_usd":0.42}
{"event":"progress","progress":{"event":"PieceUpdated","job_id":"3f2a91c0-…","status":"done"}}
{"event":"job_finished","job":{"id":"3f2a91c0-…","status":"completed","pieces_finished":48,"pieces_total":48,"pieces_failed":0,"cost_usd":0.39}}
```

The exit code tells a script how the command ended:

| Code | Meaning |
| --- | --- |
| `0` | Done: the job finished, or the list or export succeeded. |
| `1` | An error: the database, an input file, or an export that could not be written. |
| `2` | The command or its arguments were not understood. |
| `3` | The data folder is in use (by Kalamu or another `kalamu-cli`), awaits a move, or cannot be found. |
| `4` | Sending needs your consent: re-run with `--allow-send` (or `--yes`). |
| `5` | Refused: a project marked **Keep on this computer**. |
| `6` | The job ended unfinished: some pieces failed, or it was cancelled. |
| `7` | The job is paused: a spending ceiling, its estimate, or Kalamu paused it. |
| `8` | Not found: the pipeline, job, task or export format does not exist. |
| `130` | Stopped with <kbd>Ctrl</kbd>+<kbd>C</kbd>: the job is paused and can be resumed. |

## Not in this version

Projects, multi-step workflows, model comparisons, interactive reviews, automatic folder expansion
and switching a moved data folder stay in the desktop app.
