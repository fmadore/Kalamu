---
layout: guide
title: The command line
order: 11
lede: For power users who script their work. Run a saved pipeline on files from a terminal, follow and export its jobs, without opening the window.
description: kalamu-cli, Kalamu's command line, to run saved pipelines, follow jobs and export results from a terminal.
---

[Français](fr/command-line.md)

> **Not in the installers yet.** `kalamu-cli` is built and tested with each change, but the
> Microsoft Store package, the Windows installer, the macOS disk image and the Linux packages do
> not carry it yet. For now you build it from the source code
> ([development notes](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).
> Everything below is for researchers at ease in a terminal; the app does all of it too.

## What it is for

A corpus of scans to read overnight, a script that sends each new batch of recordings to the same
settings, results exported on a machine without a screen. `kalamu-cli` runs a **pipeline** you
saved in New job (**Save as a pipeline**) on files you name, and follows the job until it ends.

It works on the same data folder as the app: its jobs appear in **Jobs** once you open Kalamu,
and the app's jobs in its lists. It sends what the app would send for the same job, to the same
provider, and nothing to anyone else.

## The commands

```
kalamu-cli pipelines                             the pipelines you saved
kalamu-cli run --pipeline Letters scans/*.pdf    run one on files, and follow the job
kalamu-cli jobs                                  the jobs, newest first
kalamu-cli status 3f2a91c0                       where one job stands
kalamu-cli resume 3f2a91c0                       go on with a paused job
kalamu-cli export 3f2a91c0 docx --to results     write its results in one format
kalamu-cli models --task text_extraction         the models Kalamu offers
```

A job is named by the first characters of its id, as `jobs` lists them. A pipeline is named by
its name, in any case. `export` writes from what is stored, your corrections included, and sends
nothing. Its formats are `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`,
`searchable-pdf`, `alto` and `page-xml`. `kalamu-cli --help`, and `--help` after any command,
list every option.

`run` writes its files where the pipeline says (beside the sources, or a folder), or into the
folder `--out` names. Press Ctrl+C to pause the job: the pages in progress finish first and
are kept with those already read, and `resume` takes it up where it stopped, as **Resume** does
in the app. Press Ctrl+C again to stop at once: a page cut short on this computer is read again
from its start on `resume`.

## Sending your files: consent and keys

The app asks once, for each provider, before it sends your files to it. A provider you agreed to
in the app counts here too. Otherwise, at a terminal, `kalamu-cli` asks the same question; in a
script, it starts nothing until you add **`--allow-send`** (or `--yes`), which agrees for that run
only and is never saved.

A project marked **Keep on this computer** is refused any work that would leave it, whatever you
agree to, as in the app.

Keys come first from an environment variable named after the provider, then from the keys you
saved in Kalamu's Settings (in Credential Manager on Windows, the Keychain on macOS, the system's
keyring on Linux):

```
KALAMU_GEMINI_API_KEY   KALAMU_OPENAI_API_KEY   KALAMU_ANTHROPIC_API_KEY   KALAMU_MISTRAL_API_KEY
```

`--no-keychain` reads the environment only. A key is never printed, written to a log or saved by
the command line.

## What it costs

The same as in the app: the job is estimated before it starts, and **Stop a job at (USD)**,
**Stop all work in a month at (USD)** and the pause of a job running well past its estimate, in
**Settings › Spending**, all hold. `--ceiling 2.50` sets this job's ceiling. A paused job goes on
with `resume`, with `--ceiling` to raise it.

## One Kalamu at a time

The app and the command line never work on the same data folder at once. While Kalamu is open,
`kalamu-cli` says so and stops; while `kalamu-cli` runs, the app says so when you open it. Let one
finish, then start the other. `--data-dir` points the command line at another folder, for a
separate set of jobs.

The files it writes say they came from the command line: their record of how they were made
(`provenance.json`, and the JSON export) holds `"interface": "command line"`.

## For scripts

`--json` prints one JSON object a line instead of sentences: the job created, its progress, its
end, or an error. Output is in English. The exit code says how it ended:

| Code | Meaning |
| --- | --- |
| 0 | Done. |
| 1 | An error: the database, a file, an export that could not be written. |
| 2 | The command was not understood. |
| 3 | The data folder is in use (Kalamu or another `kalamu-cli`), or cannot be found. |
| 4 | Sending needs your consent: add `--allow-send`. |
| 5 | Refused: a project kept on this computer. |
| 6 | The job ended unfinished: pieces failed, or it was cancelled. |
| 7 | The job is paused: a ceiling, its estimate, or Kalamu paused it. |
| 8 | Not found: the pipeline, the job or the format. |
| 130 | Stopped with Ctrl+C: the job is paused. |

Not in this version: projects, workflows, comparisons and reviews, which stay in the app.
