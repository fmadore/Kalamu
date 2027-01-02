---
title: The command line
nav: First steps
lede: kalamu-cli does from a terminal what the app does in its window. Run a pipeline on a folder of scans overnight, follow and export the jobs, and organise projects, on the same data folder as the app.
description: "kalamu-cli, Kalamu’s command line for Windows, macOS and Linux: a first run from a terminal, and the rules on consent, keys and costs."
---

[Français](fr/command-line.md)

## What it is for

`kalamu-cli` is Kalamu without its window. It is for work such as a corpus of scans to read
overnight, a script that sends each new batch of recordings through the same settings, or results
exported on a machine without a screen. It runs a **pipeline** (a model, a prompt and their settings, saved under a name) on the
files you give it, follows the job until it ends, and lists, resumes and exports jobs. It also
organises projects, searches them, manages prompts, workflows, servers and Settings: almost
everything the app does, by the same code.

> **Overnight, the computer stays awake.** `kalamu-cli` keeps it from falling asleep while a job runs, as the app does. A laptop usually still sleeps when you close its lid.

It is for researchers at ease in a terminal. Nothing here is needed to use Kalamu: the desktop app
does all of it too, and this chapter says where.

It uses the same engine and the same data folder as the app. Jobs started on the command line
appear in **Jobs** when you open Kalamu, and jobs started in the app appear in `kalamu-cli`'s
lists. It sends what the app would send for the same work, to the same provider, and nothing to
anyone else. Its messages are in English.

## Where it comes from

The Windows installer, the Microsoft Store package, the macOS disk image (and Homebrew cask) and the
Linux `.deb` package include `kalamu-cli`, beside the app. The Mac App Store version and the Linux
AppImage do not include it: Apple's App Sandbox does not allow a standalone command-line tool that
reads arbitrary files outside the app's container, and an AppImage mounts at a temporary path on
each launch. On macOS, to have `kalamu-cli`, install Kalamu from the notarised disk image on
Kalamu's website, or with Homebrew:

```sh
brew install --cask fmadore/tap/kalamu
```

On any system you can also build it from the source code.

`kalamu-cli` is installed with Kalamu, and removed with it. In the app, **Settings › General ›
Command line** says where it is (**Copy its path** puts the path on the clipboard) and how a
terminal finds it. That section changes nothing on your computer until you press its button, and
it undoes what it did.

- **Windows (Microsoft Store):** the package registers `kalamu-cli.exe` as an App Execution Alias
  (`%LOCALAPPDATA%\Microsoft\WindowsApps\kalamu-cli.exe`), already on your `PATH`, and removes it
  when Kalamu is uninstalled. There is nothing to do in Settings. It runs under the Store package's
  identity, so it shares the same data folder and works alongside the open app automatically.
- **Windows (installer):** the program is `kalamu-cli.exe`, in a folder of its own,
  `%LOCALAPPDATA%\Kalamu\cli`. **Add to the PATH** adds that folder at the end of your own
  account's `PATH` (not the computer's, so no administrator is needed), and nothing else: Kalamu's
  other programs, such as FFmpeg, stay off it. Terminals opened afterwards find `kalamu-cli`; one
  already open does not, so open a new one. **Remove from the PATH** takes the folder out again,
  and so does uninstalling Kalamu (an update keeps it).
- **macOS (disk image or Homebrew):** the program is inside the app, at
  `Kalamu.app/Contents/MacOS/kalamu-cli`, signed and notarised with it. **Make the link** creates
  one link, `/usr/local/bin/kalamu-cli`, which every terminal's `PATH` includes. On most Macs that
  folder belongs to the system, so macOS asks for an administrator's name and password in its own
  window; Kalamu never sees them. **Remove the link** removes it. If you move Kalamu to the Bin
  first, the link is left leading nowhere. This removes it:

  ```sh
  sudo rm /usr/local/bin/kalamu-cli
  ```

  If another program already uses that name there, Kalamu leaves it alone and says so. The first
  time `kalamu-cli` reads a key that Kalamu saved, macOS may ask whether it may use the Keychain's
  item: choose **Always Allow**. (The Mac App Store build is sandboxed and does not include
  `kalamu-cli`.)

- **Linux (`.deb`):** the package installs `/usr/bin/kalamu-cli`, already on the `PATH`, and
  removing the package removes it. There is nothing to do in Settings. The AppImage does not
  include it.
- **From the source code** (any system, or alongside a store version):

  ```bash
  cargo build -p kalamu-cli --release
  ```

  This writes `target/release/kalamu-cli.exe` on Windows and `target/release/kalamu-cli` on macOS
  and Linux. Put it on your `PATH`, or call it by its full path. For offline models that rely on
  FFmpeg or llama.cpp, place those helper programs beside it (a debug build also looks in
  `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` and the `PATH`; Tesseract and Whisper on the processor
  are built in) ([development notes](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).

Check that it works:

```bash
kalamu-cli --version
```

`kalamu-cli --help` lists the commands, and `kalamu-cli <command> --help` gives each one's
options; a command with subcommands takes `--help` after any of them (`kalamu-cli projects meaning
ask --help`).

## Before your first run

1. **Make `kalamu-cli` reachable from a terminal**, as above, or call it by its full path.
2. **Have a key for the provider you will use**, saved in the app's **Settings › API keys** or
   with [`kalamu-cli keys save`](command-line-settings.md#keys-keys), or given in an environment
   variable ([below](#sending-your-files-consent-and-keys)). An offline model needs none.
3. **Run with Kalamu open or closed.** If Kalamu is open on the same data folder, `kalamu-cli`
   hands the command to the running app over a local channel so jobs appear live in **Jobs**; if
   Kalamu is closed, `kalamu-cli` runs standalone
   ([Working beside the open app](#one-kalamu-at-a-time)).

## A first run, end to end

Say you have a folder `scans` of handwritten letters in French. First choose a model that reads
pages, and save a pipeline that names it with the ready-made prompt for handwriting:

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name Letters --model gemini-helium --prompt handwritten --language fr --format txt,docx
```

A pipeline saved in the app's **New job** with **Save as a pipeline** does the same, and
`kalamu-cli pipelines` lists both kinds. Then ask what the job would cost, without sending anything:

```bash
kalamu-cli run -p Letters scans --dry-run
```

This reads the files, prints their warnings (a low-resolution scan, a two-page spread) and the
estimate, and names the providers that still need your consent. When the estimate suits you, run
it, with the results written to a folder of your choice:

```bash
kalamu-cli run -p Letters scans --out results
```

`run` prints the estimate, asks before sending your files to a provider you have not agreed to,
then follows the job page by page until it ends. Press <kbd>Ctrl</kbd>+<kbd>C</kbd> to pause it;
`kalamu-cli resume` goes on later, without paying again for what was read. Once it has finished:

```bash
kalamu-cli jobs                          # the jobs, newest first, with their short ids
kalamu-cli text 3f2a91c0 > letters.txt   # the job's text, with your corrections
kalamu-cli export 3f2a91c0 page-xml --to results
```

Open Kalamu to check the text against the scans in the review: the job is in **Jobs**, and the
corrections you make there are in the next `text` or `export`.

## Global options

These go before or after the command, and work with every one:

- `--data-dir <FOLDER>`: use this data folder instead of the app's.
- `--json`: one JSON object a line instead of sentences, for scripts
  ([The command line in scripts](command-line-scripts.md)).
- `--no-keychain`: read API keys from environment variables only, never from the system keychain.

## What every command shares

**Naming things.** A job is named by its full id or by any unique first characters: the eight
`jobs` prints are usually enough. A pipeline, a prompt, a workflow, a project, a collection or a
profile is named by its name, in any case, or its id; a document by its title, its file's name or
the first characters of its id. Where a name contains spaces, put it in quotes.

**Asking first.** A command that deletes or removes something (a job, a prompt, a server, a
model's files) asks first at a terminal. In a script, or with `--json`, it cannot ask, so it does
nothing unless you add `--yes` (`-y`). Where a command would send your files to a provider you have
not agreed to, `--yes` means `--allow-send` instead
([below](#sending-your-files-consent-and-keys)).

**Stopping.** <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses a job cleanly: the pages being read finish and are
kept, and the command ends with exit code `130`. A second press stops work on this computer or on a
server of your own at once; a page cut short there is read again from its start when you resume. A
download, a library's fetch or a search by meaning's preparation stops the same way, keeping what
came down. An answer a project asked for (from the passages found, a synthesis, a preparation) is
paid for once it is sent: the command waits for it and keeps it, so that asking again costs nothing;
a second press ends at once. A job that the open app runs is paused or cancelled from any terminal,
with [`pause` and `cancel`](command-line-jobs.md#stopping-a-job-the-app-runs-pause-cancel), and
[`delete`](command-line-jobs.md#renaming-and-deleting-jobs) is the way to be rid of a job.

**What it records.** Every file `kalamu-cli` writes records that it came from the command line:
`provenance.json` and JSON exports carry `"interface": "command line"`.

## Sending your files: consent and keys

The app asks once, for each provider, before sending your files to it, and keeps your answer.
Consent you gave in the app carries over to `kalamu-cli`. For a provider you have not agreed to:

- at a terminal, `kalamu-cli` asks `[y/N]` before sending anything;
- in a script, or whenever `--json` is set, it stops without sending (exit `4`) unless you pass
  `--allow-send` (also `--yes` or `-y` where `--help` lists them). Consent given on the command
  line holds for that run only and is never saved: the next run asks again, unless you agree in the
  app.

The same holds for what the commands on a project send: its text for the search by meaning,
quotations for a synthesis, a dictionary's names for proposed merges. A model on this computer
needs no consent.

**A project kept on this computer.** A project marked **Keep on this computer** is refused any
work that would send its documents, its text or its quotations elsewhere, whatever you agreed to,
as in the app: the command stops before sending (exit `5`), and `--dry-run` or `--estimate`
are refused too. Engines on this computer, and a server of your own at `localhost`, still work.

**Keys.** API keys are read first from environment variables, then from the keys saved in Kalamu's
Settings (Credential Manager on Windows, the Keychain on macOS, your desktop's keyring on Linux):

```text
KALAMU_GEMINI_API_KEY
KALAMU_OPENAI_API_KEY
KALAMU_ANTHROPIC_API_KEY
KALAMU_MISTRAL_API_KEY
```

For a server of your own that asks for a key, the variable is named after its provider id (shown by
`kalamu-cli models`), in capitals with hyphens turned into underscores: `own-0000abcd` becomes
`KALAMU_OWN_0000ABCD_API_KEY`. Pass `--no-keychain` to read environment variables only, useful on a
machine without a screen whose keyring is locked. A key is never printed, logged or saved by
`kalamu-cli`; [`keys save`](command-line-settings.md#keys-keys) saves one where the app reads it.

These variables are read only when `kalamu-cli` runs on its own. While Kalamu is open on the same
data folder, the open app runs the command with the keys saved in its Settings, and a key in your
terminal's environment is not read: it is never sent to the app. `kalamu-cli` says so in one line
on the standard error, naming the variables it found set
([Working beside the open app](#one-kalamu-at-a-time)).

## What it costs

Costs are the app's, from the same price list ([Costs and privacy](costs.md)). Every command that
pays for something says its estimate first: `run` before it sends, the others with `--dry-run` or
`--estimate`, which print the estimate and stop, with nothing made or sent. Pages Kalamu has
already read are taken from what it kept, at no cost: resuming a job, running the rest of a sample
or comparing a finished job with another model pays only for what is new.

The limits in **Settings › Spending** all apply: **Stop a job at (USD)**, **Stop all work in a month
at (USD)**, and pausing a job whose cost runs well past its estimate. `--ceiling 2.50` sets one
job's limit instead of the default. A job paused at its ceiling ends with exit code `7`; resume it
with a higher one (`kalamu-cli resume 3f2a91c0 --ceiling 5`). The limits themselves are changed
with [`settings set`](command-line-settings.md#settings-settings), and what was spent is added up by
[`spending`](command-line-settings.md#spending-spending).

## Working beside the open app {#one-kalamu-at-a-time}

One engine runs on a data folder at a time, so the cache, spending limits, provider pace and offline
model memory stay unified:

- **While Kalamu is open**, `kalamu-cli` hands its command to the running app over a local loopback
  channel (`127.0.0.1`, authenticated by a per-launch token in `kalamu-ipc.json` inside the data
  folder). Relative paths resolve from your terminal's working directory, `Ctrl+C` pauses or stops
  the job, and jobs started from the terminal appear live in the app's **Jobs** list.
  (`--no-keychain` is refused while the app is open, because the running app uses its own keychain:
  close Kalamu or pass `--data-dir` if you want environment-only keys.) The open app runs the
  command, so it runs with the app's keys, settings and servers as they are at that moment: a
  `KALAMU_…_API_KEY` variable set in the terminal is not read, and `kalamu-cli` says so in one line;
  `keys save`, `settings set` and `servers` change what the app itself holds, at once. If the open
  Kalamu is another version than your `kalamu-cli`, one line says which runs the command. Text
  piped to a command (`-`) is refused over 15 MB while the app is open: save it to a file and name
  the file, or close Kalamu first.
- **While a standalone `kalamu-cli` is running**, opening Kalamu (or a second standalone
  `kalamu-cli`) says so and waits for it to finish (exit code `3` for another `kalamu-cli`, except
  a [`watch`](command-line-jobs.md#watch), which waits too).
- If a move of the data folder waits for Kalamu's next launch, or a moved folder's disk is not
  connected, `kalamu-cli` stops with code `3` rather than moving folders itself.
- If `settings.json` is there but cannot be read, `kalamu-cli` stops and leaves it as it is, rather
  than run without your limits and your agreements: open Kalamu, which sets it aside and says so.
- If the job database cannot be read, `kalamu-cli` leaves it untouched: open Kalamu to restore it
  from its safety copies.

`--data-dir <FOLDER>` runs `kalamu-cli` on a separate data folder. On macOS, the Mac App Store's
Kalamu keeps its data inside its sandbox container rather than in
`~/Library/Application Support/Kalamu`: point `--data-dir` at that container to share jobs with it.

## The other pages

- [Running and following jobs](command-line-jobs.md): `run` on files, folders, YouTube links, a
  project's documents, a library's volume or a finished job's text; reading each new file of a folder
  as it lands; following, resuming, retrying, stopping, renaming and deleting jobs; their text and
  exports; comparisons and samples; subtitle files imported as transcripts; PAGE and ALTO XML extractions imported offline; an interview analysed; a quick decision and its answers; a table
  of contents' items; the works a publication cites; a file for QDA software.
- [Models, pipelines and workflows](command-line-pipelines.md): `models`, `pipelines`, `prompts`,
  `workflows` and their `runs`.
- [Projects from the command line](command-line-projects.md): projects and their documents, a
  project file, memos and exports; the search, the search by meaning and themes; descriptions and
  bibliographies; the dictionary and pseudonyms; screening and export profiles.
- [Settings, servers and storage](command-line-settings.md): `settings`, `keys`, `servers`,
  `ollama`, `offline`, `spending`, `storage`, `copies`, `diagnostics` and `about`.
- [The command line in scripts](command-line-scripts.md): JSON lines and their events, exit codes, examples in
  PowerShell and a POSIX shell, and what stays in the app.
