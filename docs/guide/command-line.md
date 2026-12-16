---
layout: guide
title: The command line
order: 11
lede: For power users who script their work. Make pipelines and prompts, run a pipeline on files from a terminal, follow its progress and export its results, without opening the window.
description: kalamu-cli, Kalamu's command line, to make and run pipelines and prompts, follow jobs and export results from a terminal.
---

[Français](fr/command-line.md)

> **Where it comes from.** The Windows installer, the macOS disk image and the Linux `.deb`
> package include `kalamu-cli`, beside the app ([Installing it](#installing-it)). The Microsoft
> Store and Mac App Store versions and the AppImage do not include it yet: install Kalamu from its
> website to have it, or build it from the source code. Everything below is for researchers at
> ease in a terminal; the desktop app does all of it too.

## What it is for

A corpus of scans to read overnight, a script that sends each new batch of recordings through the
same settings, or results exported on a machine without a screen. `kalamu-cli` runs a **pipeline**
on the files you pass it, follows the job until it finishes, and lets you resume or export jobs
from a terminal. A pipeline is saved in **New job** (**Save as a pipeline**) or made on the command
line itself, with the model, prompt and **Thinking** level you choose
([Making a pipeline](#making-a-pipeline-pipelines-new)); your own prompts can be written there too
([Your own prompts](#your-own-prompts-prompts)).

It uses the same engine and the same data folder as the desktop app: jobs created on the command
line appear in **Jobs** when you open Kalamu, and jobs created in the app appear in `kalamu-cli`'s
lists. It sends what the app would send for the same job, to the same provider, and nothing to
anyone else.

## Before your first run

1. **Make `kalamu-cli` reachable from a terminal** ([Installing it](#installing-it)): in Kalamu,
   **Settings › General › Command line** shows where it is, and on Windows and macOS adds it to
   the `PATH` in one click. Or call it by its full path.
2. **Save a pipeline in the app**, or make one with `kalamu-cli pipelines new`
   ([below](#making-a-pipeline-pipelines-new)). In the app, go to **New job**, choose the task,
   model, prompt and export formats you want, and press **Save as a pipeline** (for example,
   `Letters`).
3. **Close Kalamu.** The app and the command line never use the same data folder at the same time.
4. **Check that `kalamu-cli` sees your pipeline:**

   ```bash
   kalamu-cli pipelines
   ```

## Installing it

`kalamu-cli` is installed with Kalamu, and removed with it. **Settings › General › Command line**
says where it is (**Copy its path** puts the path on the clipboard) and how a terminal finds it.
It changes nothing on your computer until you press its button, and the same section undoes it.

- **Windows (installer):** the program is `kalamu-cli.exe` in a folder of its own,
  `%LOCALAPPDATA%\Kalamu\cli`. **Add to the PATH** adds that folder at the end of your own
  account's `PATH` (not the computer's, so no administrator is needed), and nothing else: Kalamu's
  other programs, such as FFmpeg, stay off it. Terminals opened afterwards find `kalamu-cli`; one
  already open does not, so open a new one. **Remove from the PATH** takes that folder out again,
  and uninstalling Kalamu does too (an update keeps it).
- **macOS (disk image):** the program is inside the app, at
  `Kalamu.app/Contents/MacOS/kalamu-cli`, signed and notarised with it. **Make the link** creates
  one link, `/usr/local/bin/kalamu-cli`, which every terminal's `PATH` includes. On most Macs that
  folder belongs to the system, so macOS asks for an administrator's name and password in its own
  window; Kalamu never sees them. **Remove the link** removes it. If you move Kalamu to the Bin
  first, the link is left leading nowhere: remove it with `sudo rm /usr/local/bin/kalamu-cli`. If
  another program already uses that name there, Kalamu leaves it alone and says so. The first time
  `kalamu-cli` reads a key that Kalamu saved, macOS may ask whether it may use the Keychain's item:
  choose **Always Allow**.
- **Linux (`.deb`):** the package installs `/usr/bin/kalamu-cli`, already on the `PATH`, and
  removing the package removes it. Nothing to do in Settings. The AppImage does not include it.
- **From the source code** (any system, or a store version):

  ```bash
  cargo build -p kalamu-cli --release
  ```

  This writes `target/release/kalamu-cli.exe` on Windows and `target/release/kalamu-cli` on macOS
  and Linux. Put it on your `PATH`, or call it by its full path. For offline models that rely on
  FFmpeg or llama.cpp, place those helper programs beside it (a debug build also checks
  `KALAMU_FFMPEG_DIR`, `KALAMU_LLAMA_DIR` and `PATH`; Tesseract and CPU Whisper are built in)
  ([development notes](https://github.com/fmadore/Kalamu/blob/main/docs/development.md#the-command-line)).

Check it works with `kalamu-cli --version`.

## The commands

```bash
kalamu-cli pipelines                                 # list saved pipelines
kalamu-cli pipelines show Letters                    # what one sends, to which model, with which prompt
kalamu-cli pipelines new --name Letters --model …    # make one (see below)
kalamu-cli pipelines delete Letters                  # delete one
kalamu-cli pipelines export Letters letters          # its record to cite or share; pipelines import
kalamu-cli prompts --task text_extraction            # list prompts, ready-made and yours
kalamu-cli prompts show handwritten                  # print one prompt in full
kalamu-cli prompts new --name … --from my-hand.md    # save your own prompt (see below)
kalamu-cli prompts edit handwritten --from my-hand.md # change one; duplicate, delete, export, import
kalamu-cli workflows                                 # list saved workflows; show, save, export one
kalamu-cli workflows new "Read and list" --step Letters --step "People and places"
kalamu-cli workflows step move "Read and list" 2 --to 1   # add, move, remove or set a step
kalamu-cli runs start "Read and list" scans          # run a workflow on files and follow it
kalamu-cli runs start "Read and list" --project interviews # or on a project's documents
kalamu-cli runs approve 7c41e2d9 1                   # go on after checking step 1
kalamu-cli run --pipeline Letters scans/*.pdf        # run one on files and follow the job
kalamu-cli run --pipeline Letters scans --dry-run    # a folder's warnings and estimate, nothing sent
kalamu-cli run --pipeline Summary --text-of 3f2a91c0 # a new job on a finished job's corrected text
kalamu-cli run --pipeline Letters --sample 3 scans   # try a sample first; sample rest reads the rest
kalamu-cli run --task text_extraction scans          # no pipeline: the model New job starts with
kalamu-cli run -p Letters --project interviews --tag Bamako --out results  # a project's documents
kalamu-cli library https://…/manifest.json            # what a library's IIIF volume holds
kalamu-cli run -p Letters --library https://…/manifest.json --out results  # fetch its pages, read them
kalamu-cli interview 3f2a91c0 --question "…"         # Analyse this interview, on a job's transcript
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon # another model on a finished job
kalamu-cli compare scores 9b1c22e4                   # error rates against your corrections
kalamu-cli jobs                                      # list jobs, newest first
kalamu-cli status 3f2a91c0                           # inspect one job
kalamu-cli resume 3f2a91c0                           # resume a paused or interrupted job
kalamu-cli retry 3f2a91c0                            # read a job's failed pages again
kalamu-cli rename 3f2a91c0 "Box 12"                  # rename a job
kalamu-cli delete 3f2a91c0                           # delete a job (its files stay)
kalamu-cli text 3f2a91c0 > box12.txt                 # a job's text, with your corrections
kalamu-cli export 3f2a91c0 docx --to results         # export stored results in one format
kalamu-cli qda 7b1e0d44 themes.qdpx                  # an analysis that quotes, for NVivo, MAXQDA, ATLAS.ti
kalamu-cli units 5d0b9e13                            # a table of contents' items; seed, edit, export
kalamu-cli models --task text_extraction             # list models and their Thinking levels
kalamu-cli projects                                  # list projects; show, organise, export one (see below)
kalamu-cli projects search interviews "prayer"        # search a project's text, nothing sent
kalamu-cli projects meaning interviews               # its search by meaning; choose, prepare, ask
kalamu-cli projects themes interviews                # its themes across interviews; export, synthesise
kalamu-cli projects describe interviews "Interview 3" # a description; references fills many from Zotero
kalamu-cli projects dictionary interviews            # its dictionary of names; merge, propose, export
kalamu-cli projects pseudonyms interviews            # replacements; a document's pseudonymised copy
kalamu-cli projects screen interviews --question "…" # Which of these speak of my question?
kalamu-cli profiles                                  # export profiles; new, save, share, import one
kalamu-cli settings                                  # list Settings; settings set <name> <value>
kalamu-cli keys                                      # which providers have a key; keys save/test/remove
kalamu-cli servers                                   # your own servers; find, add, try, remove one
kalamu-cli ollama                                    # Ollama on this computer; ollama pull a suggested model
kalamu-cli offline                                   # the offline engines' models; download, remove one
kalamu-cli spending --year 2026                      # what your work cost; spending export
kalamu-cli storage                                   # what the data folder takes; clear unused answers
kalamu-cli copies                                    # the job database's safety copies; second-place
kalamu-cli diagnostics save                          # a diagnostics file for a bug report
kalamu-cli about                                     # this version, and a newer release if there is one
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

- `--pipeline <NAME|ID>` (`-p`): the saved pipeline, matched by id or by name in any case. Or,
  without a pipeline, the choices `pipelines new` takes ([below](#a-job-without-a-pipeline)).
- `<FILE>...`: one or more input files or folders, or instead a project's documents
  (`--project`, [below](#a-projects-documents-run---project)) or a digital library's volume
  (`--library`, [below](#a-volume-from-a-digital-library-library-run---library)). A folder is read as **New job** reads one
  dropped on it: walked eight levels deep, each folder's files in order (so `page-2` comes before
  `page-10`), macOS's `._` metadata files left out. A file, or a folder, that gives the
  pipeline's task nothing to read is set aside and named, as **New job** sets it aside, and the
  job goes on with the rest; when nothing is left, nothing is made (exit `2`). If a path does not
  exist (exit `8`) or a file cannot be read, `run` stops before creating a job; input warnings (such as a low-resolution scan or a two-page spread) are reported before
  sending. A public YouTube link (`https://www.youtube.com/watch?v=…`) can stand in for a file
  when the pipeline's task reads videos (a transcript, or an analysis such as *Visual
  description, scene by scene*): Gemini reads the video from its link, as with *Read a YouTube
  video* in the app. A video has no folder of its own, so give `--out` or a pipeline that saves
  to a chosen folder; its title is not looked up, so the video is named after its id.
- `--name <NAME>`: a custom name for the job (defaults to the pipeline's name).
- `--out <FOLDER>`: write exported files into this folder rather than where the pipeline specifies
  (beside the sources, or its saved output folder).
- `--ceiling <USD>`: maximum spend for this job, in US dollars (must be above zero; defaults to
  the limit in **Settings › Spending**).
- `--allow-send` (`--yes`, `-y`): agree, for this run only, to send files to providers you have not
  yet consented to in the app.
- `--sample <PAGES>`: **Try a sample first**: only so many pages of each document, the first
  ones, or with `--spread` pages spread through each document, as **Try on a few pages first**
  chooses them. For a task that reads page by page (refused for a recording). Then `kalamu-cli
  sample rest` reads the rest without paying for these pages again (see below).
- `--dry-run`: read the files, say their warnings and what the job would cost, model by model,
  and which providers would still need your consent, then stop: no job is made and nothing is
  sent. A project marked **Keep on this computer** is refused here as it would be when run.
- `--text-of <JOB>`: instead of files, read a finished job's text as you corrected it, frozen as
  **Use this text in a new job** freezes it in the app: corrections made later do not reach the new
  job, and the files are not read again. For a pipeline whose task reads text (an analysis, a
  correction, a translation). `--setup <LABEL>` names the model of a comparison whose text to
  read, and `--source <FILE>` one file of the job alone. The new job's results go beside the
  original files unless the pipeline or `--out` names a folder.

A pipeline saved with several models (a comparison, made in **New job** with **Compare with
another model** and saved, or imported with `pipelines import`) runs every one of them on the same
files: `--dry-run` prices each, consent is asked once for every provider it names, and the ceiling
holds for the whole job. Each model's files are named after its label.

#### A job without a pipeline

`run` also takes the choices of **New job** directly, without saving a pipeline first: `--task`,
`--model`, `--prompt`, `--reasoning`, `--language`, `--pace` and `--format`, as `pipelines new`
takes them ([below](#making-a-pipeline-pipelines-new)) and checked the same way. Without
`--model`, the job starts with the model **New job** would choose for the task and these files,
among those you can use (a key saved, an offline model downloaded). The job is named after the
folder, or the first file, as **New job** names it; `--name` changes it. `--model` repeated runs
several models on the same files, as **Compare with another model** does. `--pipeline` and these
choices cannot be given together.

```bash
kalamu-cli run --task text_extraction --prompt handwritten --language fr --dry-run scans
kalamu-cli run --model gemini-4-hydrogen --model gemini-4-carbon --prompt printed --out results scans
```

A photograph you turned or cropped in **New job**'s **Turn or crop…** is read as you prepared it:
`run` applies the preparation Kalamu kept for it, as the app does. Preparing a photograph is done
in the app.

**Passing files across shells.** On macOS and Linux, bash and zsh expand wildcards such as
`scans/*.pdf` before `kalamu-cli` sees them. On Windows, PowerShell passes literal wildcards to
native programs, so pass the folder itself, explicit paths, or expand them first:

```powershell
# PowerShell on Windows
kalamu-cli run -p Letters --out results scans
kalamu-cli run -p Letters --out results (Get-Item scans\*.pdf).FullName
```

```bash
# bash or zsh on macOS and Linux
kalamu-cli run -p Letters --out results scans/*.pdf
```

**A pipeline in batch mode.** `run` prints the estimate at the batch price, sends the pages to the
provider's batch service, says how many pieces it sent, and waits for the answers. You need not
keep the terminal open for up to a day: press <kbd>Ctrl</kbd>+<kbd>C</kbd> to pause, and the batch
stays with the provider. `kalamu-cli resume <JOB>` later collects its answers without sending
those pages again (or open Kalamu, which collects them when it opens).

#### A project's documents (`run --project`)

`run --project <PROJECT>` reads a project's documents instead of files, as **New job with these**
does with the documents chosen on the **Projects** page: the job is made for the project and tied
to it before it starts, so its results show on each document's page. Without more, every document
of the project is read; choose some as the page lets you:

- `--document <DOCUMENT>`: one document, by its title, its file's name or the first characters of
  its id; repeat it for several.
- `--collection <COLLECTION>`: the documents of a collection. The job is then tied to the project
  in that collection, as when you start it from the collection's page.
- `--tag <TAG>`: the documents with this tag, in any case; with `--collection`, those of the
  collection with the tag. It cannot be given with `--document`.

Each document is read from its original, where it was added, as **New job** reads files. A
document whose file is no longer there (`projects find-originals` looks for it) and a YouTube video
(run it by its link) are left out and named. A project marked **Keep on this computer** is refused
work that would send its documents elsewhere (exit `5`), whatever the consent, `--dry-run`
included. `--project` takes the place of files, `--text-of` and `--library`.

```bash
kalamu-cli run -p Letters --project interviews --collection "Box 12" --dry-run
kalamu-cli run -p Letters --project interviews --document "Interview 3" --document "Interview 7" --out results
```

#### A volume from a digital library (`library`, `run --library`)

`kalamu-cli library <ADDRESS>` reads a IIIF manifest, as **Add from a digital library (IIIF)** does
in **New job**, and says what it holds: the volume's title, its pages and their sizes, its rights,
and the description it offers (a shelfmark, a date…); for a collection, its volumes and their
addresses. Nothing is fetched.

`run --library <ADDRESS>` reads the volume: its pages are fetched into Kalamu's data folder
(`libraries/`), a few at a time and at about 3,000 pixels on their long side within what the library
allows, made one document in the manifest's order, each page knowing its canvas and its label, and
read by the job.

- `--pages <LIST>`: only these pages, by their place in the manifest (`1-20,25`).
- `--many-pages`: more than 300 pages are fetched only with it, or with your answer at a terminal.
- The document is named after the volume's title, or `--name`.
- The pages lie in Kalamu's data folder, so the results need a folder of your choice: `--out`, or
  a pipeline that saves to one.
- <kbd>Ctrl</kbd>+<kbd>C</kbd> stops the fetch (exit `130`): the pages being fetched finish, every
  page that came is kept, and the same command goes on from them without asking the library for
  them again. `--dry-run` fetches the pages too, since the estimate counts them.

Only public `https://` addresses are asked, never this computer or the local network. The library
sees your computer's address and what you read, as when you visit its site; none of your files is
sent. Using the images within the library's terms remains your responsibility.

```bash
kalamu-cli library https://iiif.example.org/manifest/ms-12.json
kalamu-cli run -p Letters --library https://iiif.example.org/manifest/ms-12.json --pages 1-20 --out results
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
- `kalamu-cli retry <JOB>` is **Retry failed pages**: the pieces that failed are put back and the
  job is followed to its end, with `resume`'s options and refusals (consent, a project kept on this
  computer). A job with no failed pieces is refused (exit `2`).

### Renaming and deleting jobs (`rename`, `delete`)

- `kalamu-cli rename <JOB> <NAME>` gives a job another name, as **Rename** does on its page. The
  files it wrote keep their names.
- `kalamu-cli delete <JOB>...` deletes one or more jobs, all or none, as **Delete** does: their
  results leave Kalamu, and a batch still waiting at a provider is stopped there first so that it is
  not billed. The files the jobs wrote stay on the disk. At a terminal it asks first; in a script,
  or with `--json`, pass `--yes` (`-y`), or nothing is deleted (exit `2`).

There is no `cancel`: a job runs only while the `kalamu-cli` that started it follows it, holding the
data folder, so <kbd>Ctrl</kbd>+<kbd>C</kbd> is the way to stop it ([below](#pausing-a-running-job)),
and `delete` the way to be rid of it.

### A job's text (`text`)

`kalamu-cli text <JOB>` writes a job's text on standard output, as **Copy text** copies it in the
review: what its `.txt` files hold, your corrections and speakers' names included, with page
markers in a document of several pages. Nothing is sent, and no file is written. With several
files, each is headed `==> name <==`.

- `--source <FILE>`: one file of the job, by its name as `status` lists it.
- `--setup <LABEL>`: the model whose text to write, in a job that compares several (needed then).
- `--original`: the text of the file itself as Kalamu read it, for a text, Markdown, CSV or Word
  file, rather than a result.

### Pausing a running job

Press <kbd>Ctrl</kbd>+<kbd>C</kbd> once to pause a running job cleanly: pieces already in progress
finish first and are kept with those already read, and `kalamu-cli` exits with code `130`. Resume
later with `kalamu-cli resume <JOB>` or **Resume** in the app.

Press <kbd>Ctrl</kbd>+<kbd>C</kbd> a second time to stop local and own-server work immediately: any
piece cut short on this computer is read again from its start when you resume.

### Exporting stored results (`export`)

`kalamu-cli export <JOB> <FORMAT> [--to <FOLDER>]` writes a job's results from what is stored,
including any corrections you made in the app, and sends nothing. `--to` defaults to the current
folder (`.`). `--source <FILE>` writes one file of the job alone, by its name as `status` lists
it, under the name it has when the whole job is written.

Supported `<FORMAT>` values: `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`,
`searchable-pdf`, `alto` and `page-xml`. Formats that need word or block positions (`searchable-pdf`,
`alto`, `page-xml`) are written only when the job's model recorded positions, or when the job
corrects an extraction that did, and `export` refuses formats that do not apply to the job's task
(such as subtitles for a text extraction).

The files take the names the app gives the job's own files: the source's name, the model's label
when the job compares several, and the task's ending, such as `letter.corrected.txt`,
`letter.analysis.csv` or `letter.translated.fr.docx`. Two sources whose names meet in the
`--to` folder are numbered there, `scan` then `scan (2)`, and a file is never written over its
source. `export` writes only the format you name: no `provenance.json` beside it, and the job's
own files are left as they are.

### For QDA software, and a table of contents' items (`qda`, `units`)

`kalamu-cli qda <JOB> <FILE>` writes an analysis whose fields quote the text for NVivo, MAXQDA or
ATLAS.ti, as **Export as a REFI-QDA project…** does under **For NVivo, MAXQDA or ATLAS.ti** on
the job's page: one `.qdpx` file (the extension is added when the name has another), with each
document's text and each quotation as a passage coded under the analysis, its field and its
theme, saying the model proposed it and whether you checked it. `--setup <LABEL>` names the model
of a comparison when several quote. A job of another task, or a model whose fields quote nothing,
is refused (exit `2`). Nothing is sent. The whole project's file is `projects export qda`
([above](#projects-projects)).

```bash
kalamu-cli qda 7b1e0d44 interviews-themes.qdpx
```

`kalamu-cli units <JOB>` lists a table of contents' **Items**, each article, letter or item as
pages of its document, numbered as the review's list numbers them, and does what that list does.
`--source <FILE>` names the job's file when it read several, `--setup <LABEL>` the model when it
compared several. Pages are written as Kalamu reads them, in reading order: `1, 3-5, 8 (left)`.
Nothing is sent.

```bash
kalamu-cli units 5d0b9e13                         # the items, their pages, pages they share
kalamu-cli units 5d0b9e13 seed                    # Make items from the entries, once
kalamu-cli units 5d0b9e13 edit 3 --title "Letter from Kankan" --pages "4-5"
kalamu-cli units 5d0b9e13 add --title "Notice" --pages 9
kalamu-cli units 5d0b9e13 join 4                  # item 4 and the one after it
kalamu-cli units 5d0b9e13 split 6 --at 2          # item 6 keeps its first two pages
kalamu-cli units 5d0b9e13 delete 7
kalamu-cli units 5d0b9e13 export items --unit 3 --unit 4   # every item without --unit
```

- `seed` is **Make items from the entries**: one item per entry of the corrected table of
  contents, with its title, pages and fields; the entries it could not place are named. It works
  once: afterwards the items are yours, and correcting the entries does not change them.
- `edit` is **Correct** (its title, its pages, or both), `add` **Add an item**, `join` **Join with
  the next**, `split` **Split**, the second item starting after the pages the first keeps
  (`--at`), and `delete` **Remove**. An item is named by its number in the list or the first
  characters of its id.
- `export` is **Export**: each item's pages as a PDF in the folder, with the list of them as an
  Excel spreadsheet, a CSV and JSON (`<document> units.xlsx`…); files already there are kept and
  the new ones numbered. Only a PDF's items are cut out for now.

### Comparing models, and samples (`compare`, `sample`)

What a job's page offers after a sample, and its **Compare with another model**, are done from
finished work, through the same code as the app. Each new job copies the earlier job's models as
they ran, so what they read comes from what Kalamu kept, at no cost: only the new model, or the
pages not yet read, are paid for. Each says its price first; `--estimate` stops there, nothing made
or sent. A project marked **Keep on this computer** is refused before anything else (exit `5`), and
a provider you have not agreed to needs `--allow-send` (exit `4` otherwise). The job made joins the
projects the earlier job's documents are in, then runs and is followed as `run` follows it
(<kbd>Ctrl</kbd>+<kbd>C</kbd> pauses it; `resume` goes on). `--name` and `--ceiling` work as for
`run`.

```bash
kalamu-cli run -p Letters --sample 3 --spread scans          # 3 pages of each document
kalamu-cli sample rest 3f2a91c0 --estimate                   # what the rest costs, nothing sent
kalamu-cli sample rest 3f2a91c0                              # every page, the sample's from the cache
kalamu-cli sample compare 3f2a91c0 --model gemini-4-carbon   # another model on the sample's pages
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --reasoning low
kalamu-cli compare scores 9b1c22e4                           # error rates, model by model
kalamu-cli compare diff 9b1c22e4 --file letter.pdf --setup "Gemini 4 Hydrogen" --with "Gemini 4 Carbon"
```

- `sample rest <JOB> [--setup <LABEL>]`: **Run the rest with** one of the sample's models (its
  only one by default): every page of its documents, the pages it read taken from the cache. The
  new job is named "… (every page)". Refused for a job that is not a sample.
- `sample compare <JOB> --model <MODEL>`: another model on the sample's pages, beside its models
  and asked the same thing. As the app's dialog offers first, only the files you corrected or
  marked as reviewed are compared when there are any; `--all` takes every file. Named
  "… (compared)".
- `compare with <JOB> --model <MODEL>`: a finished job compared with another model, or with the
  same one asked otherwise: `--prompt` for another prompt than the job's, `--reasoning` for another
  **Thinking** level. By default, as the app's dialog offers first, only the files you corrected
  or marked as reviewed are compared (**Only the documents you corrected or reviewed**); `--all`
  takes every file, `--file <FILE>` (repeated) the ones you name. The earlier job's corrections are
  frozen as the comparison's reference when it is made, so its error rates are measured against
  them. The same model asked the same way is refused: change its prompt or its Thinking level.
- `projects compare <PROJECT> <DOCUMENT>...`: whether documents chosen together on a project's
  page can be compared, and from which job: they must all be read by one job, with a reading
  preferred where there are several (`projects prefer`). With `--model` (and `--prompt`,
  `--reasoning`), the comparison is made on them, as `compare with` makes it.
- `compare reviewed <JOB>`: the files of a job you corrected or marked as reviewed, and how many
  pages: what a comparison made from it is scored against.
- `compare scores <JOB>`: the job's character and word error rates (CER, WER), model by model,
  over the whole job and file by file, as the job's page shows them, against the pages you
  corrected or marked as reviewed (for a comparison made from finished work, against the
  reference frozen when it was made). `--file <FILE>` gives one file's, with how far the models
  differ page by page, as the review's **Scores**. For text read from pages and recordings.
- `compare agreement <JOB>`: how far the models of an analysis agree, field by field: for a choice,
  the share of documents given the same answer and Cohen's kappa; for a list, the overlap of the
  items. Nothing for a job of one model.
- `compare diff <JOB> --setup <LABEL> --with <LABEL> [--file <FILE>]`: where two models of a job
  read one file differently, their texts as you corrected them compared word by word, as the
  review sets them side by side. What only the first reads is marked `[-…-]`, what only the second
  `{+…+}`; curly and straight quotes count as the same. `compare diff-files <LEFT> <RIGHT>` does
  the same for two text files of your own.
- `sample review <PROJECT> --size <PAGES> [--seed <NUMBER>]`: **Draw at random** in a project's
  review list: pages that nothing flags, kept with the project for the review, and written in
  `projects export review`'s list. `--collection` or `--document` (repeated) draws among those
  documents only. The same seed draws the same pages from the same documents: note it to cite the
  sample, or give a seed read in a manifest to draw them again (six digits at most). `--remove`
  removes the sample (**Remove the sample**).

### Analysing an interview, screening a project (`interview`, `projects screen`)

**Analyse this interview** and **Which of these speak of my question?** make their jobs as the app's
dialogs make them: the set-up, the question, the formats and the name come from the same code.
Each says nothing is made with `--dry-run` but its price; a project marked **Keep on this
computer** is refused before anything else (exit `5`), a provider you have not agreed to needs
`--allow-send` (exit `4` otherwise), and `--ceiling`, `--name`, `--model` and `--language` work as
for `run`. The job is followed to its end as `run` follows it.

```bash
kalamu-cli interview 3f2a91c0 --question "How young traders find their first customers" --theme "Savings groups" --theme "Help from the family"
kalamu-cli interview 3f2a91c0 --prompt interview_life_history --project interviews --counter-reading
kalamu-cli projects screen interviews --question "What the market women asked of the town council"
kalamu-cli projects screen interviews "Interview 3" "Interview 7" --question "Land disputes" --dry-run
```

- `interview <JOB>` is **Analyse this interview** on a finished job's transcript, as you corrected
  it, frozen as the dialog freezes it (`--setup <LABEL>` for one model of a comparison,
  `--source <FILE>` for one file). `--question` is **What is your research about?**; `--theme`,
  repeated, is **Your own themes or interview guide**; `--counter-reading` is **Include a
  counter-reading pass**. `--prompt` is the **Analysis approach** (`interview`, `interview_emic`,
  `interview_interactional`, `interview_life_history`, `interview_focus_group`,
  `quasi_identifiers`) or a description you kept in the app, which holds its own question.
  `--project` ties the job to a project, as when the dialog is opened from it. A transcript too
  long for the model is refused before anything is sent: choose another with `--model`.
- `projects screen <PROJECT> [DOCUMENT]...` is **Which of these documents speak of my question?**
  on the documents named, or on all of the project's: each is read in its text as you corrected it
  (your preferred reading). A document with no text yet, read more than once with no reading
  preferred, or too long for the model is left out and named, as the dialog leaves it out.
  `--question` is **Your research question**. The job is tied to the project, and its answers
  filter the project's documents in the app.

### Listing models (`models`)

`kalamu-cli models` lists the models Kalamu offers for new work, from the catalogue and from
servers you added in **Settings › Ollama and other servers**, with each model's provider id, model id,
supported tasks and the **Thinking** levels it takes (`reasoning: low medium high`). Filter by task
with `--task`: `text_extraction`, `audio_transcription`, `analysis`, `contents`, `text_correction`
or `translation` (hyphens such as `text-extraction` are accepted too); a star then marks the level
a job of that task starts at.

`--refresh` first does what **Check for an updated model list** does in **Settings › General**: it
downloads the model list from Kalamu's repository on GitHub, checks it, and keeps it when it is
newer than the one in use, for the app too. Nothing of yours is sent. A list that fails Kalamu's
checks is not used, and `models` says so.

### Making a pipeline (`pipelines new`)

`pipelines new` saves a pipeline from the choices you type, the file **Save as a pipeline** writes:
the app offers it in **New job** too, and `run --pipeline` runs it by name. OCR and HTR are one
task, `text_extraction`; the prompt tells printed text from handwriting. The ready-made prompts are
`text_extraction.printed`, `text_extraction.newspaper` and `text_extraction.handwritten`, and a
pipeline can name them by their last word:

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name "Letters (HTR)" --model gemini-4-hydrogen --prompt handwritten --reasoning low --language fr,ar --format txt,docx,page-xml --out results
kalamu-cli pipelines show "Letters (HTR)"
kalamu-cli run -p "Letters (HTR)" --name "Box 12" scans/*.pdf
```

- `--name <NAME>`: the pipeline's name, as `run --pipeline` takes it (any case).
- `--model <MODEL>`: a model as `models` lists it, by its id alone, or as `provider/id` when two
  providers share an id. A model Kalamu no longer offers is refused, with the one that replaced it.
  Give `--model` again for each model to compare, as **Compare with another model** adds them in
  **New job**: each runs on the same files and writes its own files. Left out, the pipeline starts
  with the model **New job** would choose for the task.
- `--task <TASK>`: needed only when the model does several tasks and no prompt says which.
- `--prompt <PROMPT>`: a prompt as `prompts` lists it, by its id, its name or a ready-made one's
  last word (`handwritten` is the text extraction's, before the correction's); the task's default
  otherwise. With several models, give it once for all of them, or once per `--model` in the same
  order.
- `--reasoning <LEVEL>`: **Thinking** in **New job**, among the levels `models` lists for that
  model. Left out, the job starts at the suggested level, as in the app. More thinking costs more
  and takes longer. Once for all models, or once per `--model`, as `--prompt`.
- `--language <CODE>`: the documents' languages (`fr`, `ar`), repeated or separated by commas;
  detected otherwise.
- `--pace <PACE>`: `fast`, or `economy` (also `batch`) for **Speed and price › Cheaper** in
  **New job**: every page is sent together to the provider's batch service, at about half the
  price, and the results can take up to a day. Refused for a model whose provider has no batch
  service for the task (an offline engine, for one). Fast otherwise.
- `--format <FORMAT>`: the formats to write (`txt`, `docx`, `page-xml`…), repeated or separated by
  commas; the formats **New job** ticks for the task otherwise.
- `--out <FOLDER>`: the folder for the results; beside the files read otherwise. `run --out` still
  overrides it for one run.
- `--replace`: replace the pipeline already saved under that name; without it, a name in use is
  refused.

```bash
kalamu-cli pipelines new --name "Two hands" --model gemini-4-hydrogen --model gemini-4-carbon --prompt handwritten --reasoning low --reasoning high
```

Each model's set-up is the one **New job** opens for it: a transcription asks for the speakers and
their times when the model gives them, and a table of contents is combined by its provider's
cheapest model. A choice the model or the task does not take (a **Thinking** level the model lacks,
a format the task does not write, the same model asked the same thing twice) is refused with what
would be accepted, and nothing is saved (exit `2`).
`kalamu-cli pipelines delete <NAME>` deletes a saved pipeline; the jobs made with it keep what they
ran.

### Sharing a pipeline (`pipelines export`, `pipelines import`)

`pipelines export` writes what **Export “…”: models, settings and full prompts, to cite or share**
writes in **New job**: a JSON file that another Kalamu imports, and the same record as Markdown
beside it, for a methods section. Nothing is sent.

```bash
kalamu-cli pipelines export "Letters (HTR)" methods/letters-htr
kalamu-cli pipelines import letters-htr.json
```

- `pipelines export <PIPELINE> <FILE>`: `.json` is added to the file's name, and the Markdown goes
  beside it as `<name>.md`. A Markdown file of yours already there is kept, and the record goes
  under `<name> (2).md`; a record Kalamu wrote there before is replaced. A JSON file already there
  is replaced only with `--replace`, as the app's save dialog asks first.
- `pipelines import <FILE>` adds the pipeline as **Import a pipeline** does: under a name not yet
  taken (`Letters (2)`), its results written beside the files read rather than in the sharer's
  folder, and with the prompts it brings. A prompt identical to one you have is used as it is; any
  other becomes a prompt of your own, so an import never changes your prompts or the ready-made
  ones.

### Your own prompts (`prompts`)

`kalamu-cli prompts` lists the prompts for every task, or for one with `--task`, each marked
`default`, `edited` or `yours` as **Prompts** marks them in the app. `kalamu-cli prompts show
<PROMPT>` prints one in full: the instructions (the system prompt) and the message sent with each
page; `--instructions` prints the instructions alone, ready to edit.

To write your own, put its instructions in a text or Markdown file and save it under a name:

```bash
kalamu-cli prompts show handwritten --instructions > my-hand.md
# edit my-hand.md, then:
kalamu-cli prompts new --name "Dupuis's hand" --task text_extraction --from my-hand.md --like handwritten
kalamu-cli pipelines new --name Diaries --model gemini-4-hydrogen --prompt "Dupuis's hand"
```

- `--name <NAME>` and `--task <TASK>`: the prompt's name, as `pipelines new --prompt` takes it,
  and the task it is for.
- `--from <FILE>`: the instructions, sent as the system prompt; they may use `{languages}`. Pass
  `-` to read them from standard input.
- `--like <PROMPT>`: the prompt to start from, for what the file does not replace (the message sent
  with each page, an analysis's fields); the task's default otherwise.
- `--request <FILE>`: a file with the message sent with each page, instead of the starting
  prompt's.
- `--description <TEXT>`: a line saying what it is for, shown in **Prompts**.
- `--fields <FILE>`: for an analysis or a table of contents, its fields, as a JSON file
  `prompts show --fields` writes; the starting prompt's otherwise.
- `--replace`: replace your prompt of that name, to improve it and run the pipeline again. A
  ready-made prompt is not replaced by `prompts new`: change it with `prompts edit`.

`prompts edit <PROMPT>` changes a prompt as **Prompts** does, keeping what you do not name. A
ready-made prompt you change becomes your version of it, marked `edited`, until you reset it:

```bash
kalamu-cli prompts edit handwritten --from my-hand.md
kalamu-cli prompts show "People and places" --fields > fields.json
# edit fields.json, then:
kalamu-cli prompts edit "People and places" --fields fields.json --question "Trade in Kankan"
```

- `--name <NAME>`, `--description <TEXT>`: a new name, a new line saying what it is for.
- `--from <FILE>`, `--request <FILE>`: new instructions, a new message sent with each page.
- `--fields <FILE>`: an analysis's or a table of contents' fields, as `prompts show --fields` writes
  them (each field's label, instructions and kind). They are checked as **Prompts** checks them: an
  analysis needs at least one field, each with a name, and nothing is saved otherwise (exit `2`).
- `--combine <FILE>`: for a table of contents, the instructions that combine the pages' readings
  into entries.
- `--question <TEXT>`, `--themes <FILE>`: for an analysis, what your research is about and your
  themes or interview guide, one per line, sent with every document; `""` or an empty file for
  none.

The other changes **Prompts** offers:

- `prompts duplicate <PROMPT> --name <NAME>`: **Duplicate**, a copy of any prompt that is yours to
  change.
- `prompts delete <PROMPT>`: **Delete** for a prompt of yours, which cannot be undone, or **Reset
  to default** for a ready-made one you changed. Asked first at a terminal; in a script, pass
  `--yes`. A saved pipeline that named a prompt you delete is named, as it cannot run until it names
  another. Jobs already run keep the prompt they used.
- `prompts export <PROMPT>... --to <FILE>`: **Export…**, the prompts named in one JSON file to
  share (`--replace` to replace a file already there).
- `prompts import <FILE>`: **Import…**, each prompt of the file added as one of yours, never
  replacing one you have.

A name that answers for several tasks (`handwritten`) takes `--task`.

### Workflows (`workflows`)

A workflow runs pipelines one after another on the same files, as **Workflows** in the app does:
extract the text, check it, then analyse it. `kalamu-cli workflows` lists the saved ones, each
with its version and its steps; `workflows show <WORKFLOW>` shows each step's model and prompt,
what it reads (the files, or an earlier step's corrected text) and whether it waits for your
review.

A workflow is built from saved pipelines, step by step, as the app's workflow editor builds one,
or written as a file: `workflows show --json` writes one, which `workflows save` reads back.

```bash
kalamu-cli workflows new "Read and list" --step "Letters" --step "People and places"
kalamu-cli workflows step set "Read and list" 1 --review
kalamu-cli workflows show "Read and list"
```

Each step is a saved pipeline (`pipelines new` makes one, from a prompt and a model). The editor's
rules hold here, the same code deciding: a step added reads the latest text before it that it can
read (an analysis reads the extraction's text, a translation the correction), and any other reads
the files. Each change is checked as **Save** checks it and saved as the workflow's next version;
runs already started keep the steps they started with.

- `workflows new <NAME> --step <PIPELINE>...`: **New workflow**, one `--step` for each step, in
  order. A name already used is refused: change that workflow's steps instead.
- `workflows step add <WORKFLOW> <PIPELINE>`: **Add a step**, as the last one.
- `workflows step move <WORKFLOW> <STEP> --to <N>`: **Move step *n* up** and **Move step *n* down**, to
  any place. What each step reads follows the step it read; a step that would then read one after it
  reads the files.
- `workflows step remove <WORKFLOW> <STEP>`: **Remove step *n***; a step that read it reads the files.
  A workflow keeps at least one step: delete it with `workflows delete`.
- `workflows step set <WORKFLOW> <STEP>` changes one step:
  - `--reads files` or `--reads <N>`: **Works on**, the files or the text of an earlier step,
    among those the editor offers (an analysis's fields are not a text another step reads, and a
    table of contents reads only scans).
  - `--review` or `--no-review`: **Let me check the results before going on**, for a step a later
    step reads.
  - `--prompt <PROMPT>`: **Prompt**, another prompt of the step's task, for a step of one model
    that takes one. A step still named after its prompt takes the new prompt's name.
  - `--language <CODE>`: **Translate into** for a translation, or the documents' language for a
    model that does not detect it (Tesseract).

Steps are numbered from 1, as `workflows show` numbers them. What the editor would not offer is
refused with the reason, and nothing is saved. With `--json`, each change writes
`workflow_saved` with the workflow and, for each step, what it may read (`inputs`) and whether a
later step reads it (`read`):

```json
{"event":"workflow_saved","workflow":{"id":"workflow-…","name":"Read and list","version":2,"steps":[…],"updated_at":1797434084},"steps":[{"inputs":[{"kind":"sources"}],"read":true},{"inputs":[{"kind":"sources"},{"kind":"step","step":0}],"read":false}]}
```

A workflow written as a file:

```bash
kalamu-cli --json workflows show "Read and list" > read-and-list.json
# edit read-and-list.json (a step's model, prompt, input or review), then:
kalamu-cli workflows save read-and-list.json --replace
```

- `workflows save <FILE>` saves a workflow from a JSON file (`-` for standard input): checked as
  the app checks it (a name, a model for each step, a step that reads text reads an earlier step,
  a translation has its language), and its models and prompts must be ones Kalamu has. Saving under
  the name of a saved workflow makes its next version, only with `--replace`; runs already started
  keep the steps and prompts they started with.
- `workflows duplicate <WORKFLOW> --name <NAME>`: **Duplicate**, a copy as its own first version,
  numbered when the name is taken.
- `workflows delete <WORKFLOW>`: **Delete**; its runs and their jobs are kept. Asked first at a
  terminal; in a script, pass `--yes`.
- `workflows export <WORKFLOW> <FILE>`: **Export**, the JSON another Kalamu imports and the Markdown
  beside it, written as `pipelines export` writes them.
- `workflows import <FILE>`: **Import a workflow**, under a name not yet taken, with its prompts,
  without the sharer's output folders.

### Workflow runs (`runs`)

`runs start` runs a saved workflow on files, as **Run on files** and **Start** do, and follows it
until nothing more runs on its own: every step done, or a step that waits for you.

```bash
kalamu-cli runs start "Read and list" scans --name "Box 12" --out results
kalamu-cli runs                                   # the runs, newest first
kalamu-cli runs show 7c41e2d9                     # each step's state and job
kalamu-cli text 5d0b9e13 > step1.txt              # check step 1's text (or in the app's review)
kalamu-cli runs approve 7c41e2d9 1                # Continue: the next steps read it
```

- `runs start <WORKFLOW> <FILE>...`: the files or folders, read as `run` reads them, for the first
  step that reads the files. `--name` names the run and each step's job (`Box 12 · Extract`);
  `--out <FOLDER>` writes every step's results there. Each step is a job like any other: `jobs`
  lists it, `text` and `export` read it.
- `runs start <WORKFLOW> --project <PROJECT>`: a project's documents instead of files, chosen with
  `--document`, `--collection` and `--tag` as for [`run --project`](#a-projects-documents-run---project),
  as **Run a workflow** starts it from the **Projects** page: each step's job is tied to the project
  (in the collection chosen) as it starts, also when `runs approve` or `runs resume` starts it.
- A step that waits for **Let me check the results before going on** stops the run (exit `9`):
  check and correct its results, in the app or with `text`, then `runs approve <RUN> <STEP>`
  (**Continue**). A step with pages that could not be read stops it too (exit `6`): `retry <JOB>`
  reads them again, or `runs approve` goes on with what was read (**Continue with what was read**).
  Steps are numbered from 1, as `runs show` numbers them.
- `runs resume <RUN>`: goes on with a run where it stopped, a step paused at its ceiling (exit
  `7`) or by <kbd>Ctrl</kbd>+<kbd>C</kbd>, or a run whose terminal was closed: the jobs of steps
  whose input is ready are made, as the app makes them when it opens, and every step's job that is
  paused, interrupted or not started is started again, without sending again what was read.
  `--ceiling <USD>` gives those jobs a new ceiling.
- `runs show --job <JOB>`: the run and step a job belongs to.
- `runs cancel <RUN>`: **Stop the run**, no further step starts and what was read is kept;
  `runs delete <RUN>`: **Remove from this list**, its jobs and their results are kept. Both ask
  first at a terminal; in a script, pass `--yes`.

A step's job runs only while `kalamu-cli` follows the run, so `runs start`, `runs approve` and
`runs resume` stay until the run finishes or waits for you. Consent is asked for every provider the
steps send to before the run starts, and before `approve` or `resume` for the steps they may start;
a project marked **Keep on this computer** is refused (exit `5`); **Settings › Spending**'s limits
apply to each step's job; <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses the running steps (exit `130`).

### Projects (`projects`)

`kalamu-cli projects` organises the projects of the **Projects** page, with the same code: what
you do here shows in the app, and the other way round. Organising never calls a model, so none
of these commands sends anything anywhere or costs anything. A project, a document, a collection
or a memo is named by its name (any case), a document also by its file's name, or by the first
characters of its id as `projects show` lists them.

```bash
kalamu-cli projects                                  # list the projects (--archived for all)
kalamu-cli projects new "Interviews" --description "Bamako, 2024"
kalamu-cli projects show interviews                  # collections, tags, documents, jobs
kalamu-cli projects update interviews --name "Bamako interviews"
kalamu-cli projects archive interviews               # and `restore` to list it again
kalamu-cli projects keep interviews                  # Keep on this computer; `lift-lock` lifts it
kalamu-cli projects delete interviews                # the jobs, results and your files stay
```

- `keep` does what **Keep on this computer** does: from then on the project's documents are read
  only by engines on this computer, and `run` and `resume` refuse work that would send them
  elsewhere (exit code `5`), for jobs already tied to it too. Nothing is sent or read again; the
  `provenance.json` of its results already written is written again to say so. `lift-lock` is
  **Lift the lock**.
- `delete` removes the project and how it organised its documents. The original files Kalamu
  copied into its data folder when the project was opened from a file are removed with it; files
  kept elsewhere are never touched.

**Documents, collections and tags.**

```bash
kalamu-cli projects add interviews recordings/*.m4a --collection "First visit"
kalamu-cli projects document interviews "Interview 3"    # its description and every result
kalamu-cli projects rename-document interviews int3.m4a "Interview 3"
kalamu-cli projects merge-documents interviews int3-copy.m4a "Interview 3"
kalamu-cli projects delete-documents interviews int3-copy.m4a
kalamu-cli projects collections interviews new "First visit"   # also rename, delete, add, remove
kalamu-cli projects tag interviews "Kankan" "Interview 3" "Interview 4"
kalamu-cli projects untag interviews "Kankan" "Interview 4"
kalamu-cli projects rename-tag interviews kankan "Kankan (Guinea)"
```

**Jobs tied to documents.** A job made with `run` is not in a project until it is tied to one,
as **Add an existing job** ties it in the app:

```bash
kalamu-cli projects link interviews 3f2a91c0 7b1e0d44     # each file to its document, or a new one
kalamu-cli projects attach interviews 3f2a91c0 --plan     # show what would be tied, tie nothing
kalamu-cli projects attach interviews 3f2a91c0 --choose int3.m4a="Interview 3" --choose int9.m4a=skip
kalamu-cli projects detach interviews "Interview 3" 3f2a91c0
kalamu-cli projects prefer interviews "Interview 3" --task audio_transcription --job 3f2a91c0
kalamu-cli projects prefer interviews "Interview 3" --task audio_transcription --none
```

`link` ties all the jobs named or none. `attach` follows Kalamu's proposal for each file (the
document added with that very file, the one its text came from, or the same file at the same
place, otherwise a new document); `--choose FILE=DOCUMENT`, `FILE=new` or `FILE=skip` changes one
file's. `prefer` chooses the result a document is read through for a task, with `--setup` when the
job ran several models.

**A project as one file.** `save` writes the project to one file, as **Save to a file…** does,
with `--with-originals` to put the scans and recordings in it; `--plan` only says what it would
hold. `open` opens such a file as a new project, as **Open a project file…** does; `open --check`
only checks it, and ends with exit code `1` when the file is damaged. Both are refused, before
anything is written, when the disk has too little room.

```bash
kalamu-cli projects save interviews interviews.kalamu --with-originals
kalamu-cli projects open interviews.kalamu --check
kalamu-cli projects open interviews.kalamu
kalamu-cli projects find-originals interviews D:/fieldwork --relink
```

`find-originals` does what **Find the files…** does: it looks through a folder and its sub-folders
for the missing originals by their content, whatever their names, and lists what it found;
`--relink` then points the project's documents and jobs at them. Nothing is moved, copied or
changed in the folder.

**Memos.**

```bash
kalamu-cli projects memos interviews                                      # list them
kalamu-cli projects memos interviews new --title "Setting" --from note.md --document "Interview 3"
kalamu-cli projects memos interviews new --from note.md --theme "Trade networks"
kalamu-cli projects memos interviews new --memo 5c0a --from note.md       # replace one's text
kalamu-cli projects memos interviews delete setting
kalamu-cli projects memos interviews export memos.md                      # as Export memos (.md)…
```

`--from -` reads the memo from standard input. A memo on a quotation is written in the app.

**Exports.** Each writes the file named and, beside it, the same table as `.xlsx` and `.csv`, as
the app does: a workbook or CSV of yours already there is never replaced, and the table then goes
under the next free name (`name (2).csv`).

```bash
kalamu-cli projects export descriptions interviews inventory.json --collection "First visit"
kalamu-cli projects export descriptions interviews inventory.json --profile "Archive list"
kalamu-cli projects export answers interviews 7b1e0d44 screening.xlsx
kalamu-cli projects export review interviews review.json
```

- `descriptions`: **Export descriptions**, every part with where it came from, or the columns of
  an export profile (`--profile`, made in the app or with [`profiles`](#export-profiles-profiles)).
- `answers`: one analysis's answers, a row per document, with your tags (`--setup` when the job
  ran several models).
- `review`: the review list of the project, a collection (`--collection`) or documents
  (`--document`, repeated): what needs you, the sample, and what you set aside, with your
  decisions.

`projects export qda` writes the whole project for NVivo, MAXQDA or ATLAS.ti, as the **Themes**
tab's **Export project (.qdpx)…** does: one REFI-QDA file (`.qdpx` is added when the name has
another extension), with each document's text, its quotations coded under the dictionary's
labels, its description as variables, your memos, and its collections and tags as sets. It is
written whole, a file of that name replaced, and refused before anything is written when the
disk has too little room. Nothing is sent.

```bash
kalamu-cli projects export qda interviews interviews.qdpx
```

### Export profiles (`profiles`)

An export profile is the columns **Export descriptions** writes, in your order and under your
headings, saved in the app's **Export descriptions** window and kept for every project. `kalamu-cli
profiles` uses the same profiles: one made here is offered in the app, and the other way round.
`projects export descriptions --profile` writes with one.

```bash
kalamu-cli profiles                                   # list them
kalamu-cli profiles new "Archive list" --from dublin-core   # or --from every (the default)
kalamu-cli profiles show "Archive list" --json > list.json  # the profile as a file
kalamu-cli profiles check list.json                   # what keeps it from being saved, if anything
kalamu-cli profiles save list.json --replace          # saved back over itself
kalamu-cli profiles fields interviews                 # the fields a project's analyses answered
kalamu-cli profiles duplicate "Archive list" --name "Omeka import"
kalamu-cli profiles share "Archive list" archive-list --fixed-texts
kalamu-cli profiles import archive-list.json
kalamu-cli profiles delete "Omeka import"
```

- `new` makes a profile from the columns a new one starts with, as **New profile** does: **From
  every column** (`--from every`) or **From Dublin Core terms** (`--from dublin-core`), and saves
  it. A name already used asks for `--replace`.
- `show --json` writes the profile itself; change its columns in a text editor, then `save` it
  back (`--replace` to save over the profile of its name or id, `-` to read standard input).
  `save` takes a shared file too, and a profile written by hand needs no `id`. Each column is a
  `heading` and a `value`: `{"kind": "title"}`, `{"kind": "part", "field": "creator"}`,
  `{"kind": "fixed", "text": "Fonds Diallo"}`, `{"kind": "text", "task": "text_extraction"}`,
  `{"kind": "answer", "key": "people"}`, `{"kind": "labelled", "key": "people"}` (under the
  dictionary's labels) and the others the app offers. `list_separator`, `missing` and `join_lines` are **Between
  the items of a list**, **What an empty cell holds** and **Line breaks inside a value made a
  space**.
- `check` and `save` refuse a profile as **Save profile** does (no name, no columns, a heading
  missing or used twice, a value Kalamu cannot give), naming the column at fault (exit `2`).
- `fields` lists the fields the project's analyses answered, by key: what an `answer` or
  `labelled` column names.
- `share` is **Share…**: a file another Kalamu imports (`.json` is added), its fixed texts left
  empty unless `--fixed-texts`, since they may belong to one project; a file already there asks for
  `--replace`. `import` is **Import a profile…**, under a name not yet taken. `delete` asks first
  at a terminal, and needs `--yes` in a script; files already exported stay as they are.

### Searching a project (`projects search`, `meaning`, `themes`)

These do what a project's **Search** and **Themes** tabs do, with the same code, on the same
index and vectors: a search made here shows the same passages in the app.

**Search by words.** `projects search` finds every passage that holds your words, in the text as
you corrected it; capitals, accents and Arabic vowel marks are ignored. Nothing is sent: the search
runs on this computer.

```bash
kalamu-cli projects search interviews "Friday prayer"
kalamu-cli projects search interviews Kankan market --mode near --near 5
kalamu-cli projects search interviews "mission catholique" OR "mission protestante" --collection "First visit"
kalamu-cli projects search interviews imam --task analysis --generated --review not-reviewed --all-results
kalamu-cli projects prepare-search interviews        # prepare the text before the first search
kalamu-cli projects rebuild-search-index             # Prepare the text again: start from your results
```

- `--mode` is **Find**: `phrase` (**The exact phrase**, the default), `all-words` (**All these
  words**) or `near` (**These words near each other**, `--near` words apart at most).
- `--collection`, `--tag`, `--task` and `--review` (`any`, `reviewed`, `not-reviewed`) narrow what
  is searched; `--all-results` searches **Every reading** rather than **The preferred one, where
  chosen**; `--generated` is **Also search what models wrote about them: analyses and tables of
  contents**.
- Each match is listed under its document and result; a summary line says how many documents were
  searched and how many have nothing read yet, so finding nothing is not taken for absence.
- `rebuild-search-index` is **Prepare the text again**: the search's copy of your text is emptied
  and made again from your results and corrections at the next search; nothing is lost.

**Search by meaning.** `projects meaning` is the **Search by** › **Meaning** set-up and search.
A model turns each passage of the project into numbers once, when you prepare it, and each question
you ask with it. With a model of a company or a server on the network, the project's text, then
each question, are sent there: see *Sending your files* below.

```bash
kalamu-cli projects meaning interviews                                   # models, the one chosen, what preparing costs
kalamu-cli projects meaning interviews choose openai/text-embedding-3-small   # nothing sent
kalamu-cli projects meaning interviews prepare --allow-send              # Prepare the text, followed to the end
kalamu-cli projects meaning interviews ask "quarrels over who leads the prayer" --allow-send
kalamu-cli projects meaning interviews ask "who leads the prayer" --answer-with gemini/gemini-4-hydrogen --estimate
kalamu-cli projects meaning interviews ask "who leads the prayer" --answer-with gemini/gemini-4-hydrogen --allow-send
kalamu-cli projects meaning interviews neighbours "Interview 3"           # the documents nearest to one
kalamu-cli projects meaning interviews remove openai/text-embedding-3-small --yes
```

- `prepare` is **Prepare the text** (or **Update**, **Continue**): it embeds what is not prepared
  yet and follows the preparation to its end. <kbd>Ctrl</kbd>+<kbd>C</kbd> is **Pause** after the
  batch in flight (exit `130`), pressed again **Cancel**; what was embedded is kept either way, and
  `prepare` goes on from there.
- `ask` takes the filters of `search` (`--collection`, `--tag`, `--task`, `--review`,
  `--all-results`). `--answer-with MODEL` then does **Write an answer from these passages** with
  that model: its estimate first, then the answer, each sentence with the passages it rests on;
  only what Kalamu could check word for word is shown. `--estimate` stops after the estimate.
- `remove` is **Remove**: the numbers one model made of the project are deleted; preparing the text
  again with it would send it again. It asks first, or takes `--yes`.
- The map of the documents is a screen, in the app only.

**Consent for the search by meaning.** The app asks once per project before sending its text
(**Agree to send it**) and keeps your answer. `kalamu-cli` never keeps it: `--allow-send` (or a
`y` at a terminal) agrees for that run only, and the next run asks again unless you agreed in the
app. A model on this computer needs no consent. A project kept on this computer is refused any
model that would send its text, whatever you agreed (exit `5`).

**Themes across interviews.** `projects themes` lists the **Themes** tab's matrix: each theme with
the interviews that raise it and its quotations, then the guide's themes absent from some
interviews.

```bash
kalamu-cli projects themes interviews
kalamu-cli projects themes interviews export-matrix matrix.xlsx          # Export matrix…
kalamu-cli projects themes interviews export-quotations trade.xlsx --theme "Trade networks"
kalamu-cli projects themes interviews synthesise "Trade networks" --model gemini/gemini-4-hydrogen --estimate
kalamu-cli projects themes interviews synthesise "Trade networks" --model gemini/gemini-4-hydrogen --counter-reading --allow-send
kalamu-cli projects themes interviews next-interview --model gemini/gemini-4-hydrogen \
    --question "How did trade change?" --guide guide.txt --lead "the caravans" --allow-send
```

- `export-matrix` and `export-quotations` write a workbook with a CSV beside it, as **Export
  matrix…** and **Export quotations…** do (`--theme` for one theme's).
- `synthesise` is **Synthesise across interviews…** then **Generate verified synthesis**: every
  quotation of the theme is sent to the model, which writes a synthesis whose quotations Kalamu
  checks word for word. `--counter-reading` is **Contrast and check tensions (counter-reading)**.
- `next-interview` is **Prepare next interview…** then **Generate preparation brief**: the themes
  covered, the guide's themes no interview raised, and what you add (`--question`, **Research
  question (optional)**; `--guide FILE`, **Interview guide (one theme per line)**, `-` for standard
  input; `--lead`, repeated, **Unexplored leads or field notes (one per line)**).
- Both print their estimate first (`--estimate` stops there), are refused for a project kept on
  this computer unless the model is on it (exit `5`), need your consent to send to the model's
  provider (`--allow-send` for the run, exit `4` otherwise), stop at **Stop all work in a month at
  (USD)**, and are kept: asking the same again shows the same answer at no cost. `--language`
  names the language to write in. Without it, the answer is written in the language the app
  writes it in, its **Language of the interface** (**Settings › General**): English or Français,
  and for **Same as the system**, the first of this computer's languages that Kalamu has, else
  English. So the same synthesis or brief asked in the app and here is paid for once.

### Descriptions, the dictionary and pseudonyms (`projects describe`, `references`, `dictionary`, `pseudonyms`)

These do what a document's **Source and fieldwork description**, **Fill descriptions from
Zotero**, a project's **Dictionary** and its **Pseudonyms** do in the app, with the same code.
Only `dictionary propose` sends anything; everything else stays on this computer and costs
nothing.

**A document's description.** `projects describe` shows a document's description, or, with
`--shared`, the parts its project's documents share (**Shared by its documents**). `--set
PART=VALUE` writes a part and `--clear PART` empties one, each repeated; the other parts stay as
they were. The provenance of results already written is written again, as **Save description**
does.

```bash
kalamu-cli projects describe interviews "Interview 3"                          # show it
kalamu-cli projects describe interviews "Interview 3" --set site=Kankan --set interview_number=3
kalamu-cli projects describe interviews "Interview 3" --clear interpreter
kalamu-cli projects describe interviews --shared --set repository="Archives nationales"
```

The parts are named as the app's labels say, in this order: `repository` (**Repository**),
`fonds` (**Fonds or collection**), `series` (**Series**), `file` (**Box or folder**), `shelfmark`
(**Shelfmark or call number**), `creator` (**Creator**), `date` (**Date**), `url` (**Web
address**), `citation` (**Citation**), `rights` (**Rights**), `interlocutor` (**Interlocutor (or
pseudonym)**), `interlocutor_role` (**Social position or role**), `site` (**Field site**),
`setting` (**Setting and conditions**), `interview_languages` (**Languages spoken**),
`interpreter` (**Interpreter**), `consent` (**Consent and access**) and `interview_number`
(**Interview number**).

**Descriptions from a bibliography file.** `projects references` is **Fill descriptions from
Zotero**: a BibTeX, RIS or CSL JSON file exported from Zotero is read on this computer and matched
to the project's documents, by an attachment's file name, then by title. Nothing is sent.

```bash
kalamu-cli projects references interviews read zotero.bib                       # what would change; nothing written
kalamu-cli projects references interviews fill zotero.bib --undo-file filled.json
kalamu-cli projects references interviews fill zotero.bib --undo-file filled.json --document "Interview 3"
kalamu-cli projects references interviews unfill filled.json                    # Undo
```

- `read` lists each match with what it would fill, part by part (a part you already wrote is
  **Kept: yours**), then the documents that fit several references (describe those one by one),
  the documents and references left alone, and the entries that could not be read. Nothing is
  written.
- `fill` fills every match that changes something, or only those of the documents named with
  `--document`, as the ticked matches of **Fill N descriptions**: a part a document already has is
  never overwritten, and its title only while it is still the name Kalamu gave it. What was written
  is kept in the file `--undo-file` names (a JSON list of documents and the parts written; nothing
  else), so that `unfill` can take it back.
- `unfill` is **Undo**, at any later time: it takes out what that fill wrote, except what you have
  changed since.

**The dictionary.** `projects dictionary` lists the names the project's analyses listed, field by
field (a list field such as *People*), each row with the documents that name it, how many of the
results that read them listed it (**Listed by**), and whether it is reviewed, kept apart, alike
another or given a replacement. A row is named by its label (any case), one of its spellings, or
the first characters of its entry's id; a field by its key or label, with `--field` when the
project has more than one.

```bash
kalamu-cli projects dictionary interviews                                       # every field and row
kalamu-cli projects dictionary interviews list --field people --to-review --collection "First visit"
kalamu-cli projects dictionary interviews evidence "Moussa Traoré"              # Where it was found
kalamu-cli projects dictionary interviews merge "Moussa Traoré" "M. Traoré" --label "Moussa Traoré"
kalamu-cli projects dictionary interviews relabel "Moussa Traoré" "Moussa Traoré (imam)"
kalamu-cli projects dictionary interviews split "Moussa Traoré (imam)" "M. Traoré"
kalamu-cli projects dictionary interviews reviewed "Fatou Sow" "Kankan"         # --undo: Mark to review
kalamu-cli projects dictionary interviews apart "Oumar Tall" "Omar Tall"        # --undo withdraws it
kalamu-cli projects dictionary interviews export "Interviews dictionary.json"
```

- `merge` is **Merge into one entry**: the rows become one entry under `--label` (**Label of the
  entry**; the first row's label when not given), marked reviewed. Rows you kept apart are refused.
- `split` takes spellings out of an entry (**Take “…” out of this entry**); taking them all undoes
  a merge. `relabel` is **Rename**. `reviewed` is **Mark reviewed**, `--undo` **Mark to review**.
  `apart` is **Keep apart**, `--undo` **No longer keep apart from …**.
- `export` is **Export**: the entries as JSON, with every spelling and its entry as a workbook and a
  CSV beside it. The replacements are not in it.

**Proposed merges.** `dictionary propose` is **Ask a model to propose merges**: a field's rows,
with their spellings, the titles of up to three documents naming each and the pairs you kept
apart, are sent to the model as an analysis job of its own, named *Dictionary: merges in …*, whose
cost and answers are among the jobs. Nothing is merged until you accept a proposal.

```bash
kalamu-cli projects dictionary interviews propose --field people --model gemini/gemini-4-hydrogen --estimate
kalamu-cli projects dictionary interviews propose --field people --model gemini/gemini-4-hydrogen --allow-send --ceiling 1
kalamu-cli projects dictionary interviews proposals                             # requests and proposals
kalamu-cli projects dictionary interviews proposals accept 3e9a0c1f --label "Moussa Traoré" --leave-out "Traoré"
kalamu-cli projects dictionary interviews proposals dismiss 3e9a0c1f            # Turn down; --undo: Take back
kalamu-cli projects dictionary interviews proposals forget 6b2d                 # Forget: the job stays
```

- `propose` prints its estimate first, and `--estimate` stops there. It is refused for a project
  kept on this computer unless the model is on it (exit `5`), needs your consent to send to the
  model's provider (`--allow-send` for this run, exit `4` otherwise), and follows the job to its
  end as `run` does: `--ceiling` is the job's ceiling, **Stop all work in a month at (USD)**
  applies, and <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses it (`resume` goes on). `--pace economy` is
  **Cheaper mode**, where the provider has a batch service. `--collection` compares only the rows
  a collection's documents list.
- `proposals` lists the requests (how many groups were answered, proposals open) and each proposal
  with a short reference, its label, the model's certainty (**Certain**, **Likely**, **Possible**:
  not a probability) and its reason. `accept` merges its rows, as **Merge** does, under its label
  or `--label`, leaving out the rows named with `--leave-out`.

**Pseudonyms.** `projects pseudonyms` lists the rows given a replacement (**Replace with**).

```bash
kalamu-cli projects pseudonyms interviews                                       # the replacements
kalamu-cli projects pseudonyms interviews suggest Person                        # Suggest: "Person 3"
kalamu-cli projects pseudonyms interviews set "Moussa Traoré" "Person 3"        # --none: Remove the replacement
kalamu-cli projects pseudonyms interviews copy "Interview 3"                    # the copy's text
kalamu-cli projects pseudonyms interviews copy "Interview 3" --names            # each name found, numbered
kalamu-cli projects pseudonyms interviews leave "Interview 3" 4                 # name 4 left as written; --undo
kalamu-cli projects pseudonyms interviews export "Interview 3" "Interview 3 (pseudonymised).txt"
kalamu-cli projects pseudonyms interviews table "Interviews replacement table.xlsx"
```

- `set` gives a row its **Replacement**; every spelling gathered in the entry is replaced, and its
  label too. A replacement that is one of those spellings is refused. `suggest` gives the kind
  named and the next free number; nothing is sent.
- `copy` is **Show the pseudonymised copy**: made from the text the project reads the document in
  (the reading you made preferred, your corrections and the speakers' names included), printed,
  and never stored. A document read more than once with no reading preferred is refused until you
  choose one (`projects prefer`). `--names` lists each name found with its number, where it stands
  and what replaces it.
- `leave` is clicking a marked name: it leaves the names numbered as written at that place
  (`--undo` replaces them again). Kalamu keeps the choice for that text only, as the app does.
- `export` is **Export the pseudonymised copy…**: a UTF-8 text file holding the copy's text and
  nothing else (no `provenance.json`, which would name the original). The copy written is the one
  made at that moment; to be sure it is the one you read, give it the fingerprints `copy --json`
  printed (`--shown` for `text_sha256`, `--made-with` for `made_with`), and it is refused, as the
  app refuses it, once the text or the dictionary has changed since.
- `table` is **Save the replacement table…**: a workbook with a CSV beside it, linking every
  pseudonym to the real name. Keep it apart from the copies you share.

Where each thing is kept: the replacements and the names left as written are in the job database
of Kalamu's data folder on this computer, beside the dictionary's entries but never in the
dictionary's export, a project saved to a file (`projects save`) or a pseudonymised copy. They
leave it only in the files `table` writes. The copy itself is written only where `export` is told
to. **A pseudonymised copy is not anonymous**: Kalamu replaces only the names you gave a
replacement, where the text writes them as the dictionary does; read the whole copy before you
share it.

`analyse` is **Analyse this pseudonymised copy…**: the copy, as `copy` shows it, is frozen as a
text of its own and only that text is sent, then analysed as `interview` analyses a transcript
([above](#analysing-an-interview-screening-a-project-interview-projects-screen)), with its options
(`--question`, `--theme`, `--prompt`, `--model`, `--dry-run`, `--allow-send`, `--ceiling`).
`--check-identifiers` is **Check for indirect identifiers…**. `--shown` and `--made-with` work as
for `export`. The job is tied to the project.

```bash
kalamu-cli projects pseudonyms interviews analyse "Interview 3" --question "Credit between traders"
kalamu-cli projects pseudonyms interviews analyse "Interview 3" --check-identifiers --dry-run
```

### Settings (`settings`)

`kalamu-cli settings` lists every setting the app keeps, with its value, its label in the app and
what it takes. `kalamu-cli settings set <name> <value>` changes one, as the app's control would:

```bash
kalamu-cli settings set concurrency 4                    # Pages sent at the same time
kalamu-cli settings set requests_per_minute.gemini 15    # Requests a minute, at most
kalamu-cli settings set default_ceiling_usd 2.50         # Stop a job at (USD)
kalamu-cli settings set month_ceiling_usd none           # Stop all work in a month at (USD)
kalamu-cli settings set pause_past_estimate on
```

Values are kept as the app keeps them: pages at once between 1 and 8, a limit a minute of at most
10,000 (`0` or `none` for no limit), an amount in whole cents (`none`, `0` or less for no ceiling).
`theme` and `language` (**Theme** and **Language of the interface** in **Settings › General**) can
be changed too, but only for the window: messages from `kalamu-cli` stay in English, though `language` also
chooses the language a synthesis or a next interview's brief is written in without `--language`. Consent to send
your files to a provider is given in the app only; `run --allow-send` agrees for one run. A few
listed settings have no control in the app (the formats and folder New job starts from, the export
choices) and are not changed here either.

### Keys (`keys`)

`kalamu-cli keys` lists each provider with where its key comes from: an environment variable, the
system keychain, none, or none needed (an offline engine). The other actions do what **Save**,
**Test** and **Remove** do in **Settings › API keys**:

```bash
kalamu-cli keys save gemini      # asks for the key without showing it
kalamu-cli keys test gemini      # asks Gemini which models the key opens
kalamu-cli keys remove gemini
```

`keys save` reads the key typed at the prompt, which is not shown, or from standard input in a
script (`kalamu-cli keys save gemini < key.txt`): never as an argument, which your shell's history
would keep. The key is checked as the app checks it (a space or an invisible character pasted with
it is refused) and saved where the app reads it: Credential Manager on Windows, the Keychain on
macOS, your desktop's keyring on Linux. `keys test` sends the key to that provider only, which
answers with the models it opens; nothing else is sent and nothing is paid. `--no-keychain`
refuses `keys save` and `keys remove`. The key of a server of your own is saved with the server
(see below).

### Your own servers (`servers`)

`kalamu-cli servers` lists the servers you added, in the app or here, with each model and what its
trial showed it can do. The other actions do what **Settings › Ollama and other servers** does:

```bash
kalamu-cli servers find http://192.168.1.20:11434              # what answers there, and its models
kalamu-cli servers add http://192.168.1.20:11434 --name "Lab"  # find, try every model, save
kalamu-cli servers add http://localhost:11434 --name Ollama --model glm-ocr
kalamu-cli servers try Lab                                     # try its models again
kalamu-cli servers try Lab --address http://192.168.1.30:11434 # a new address, tried again
kalamu-cli servers remove Lab
```

`servers find` asks the server for its models and tries nothing. `servers add` finds the server,
tries each model (or those named with `--model`), and saves the server with the models that earned
a task: as in the app, a model is offered only for what its trial showed, never for what you
declare. The trial sends each model Kalamu's own short texts and bundled picture, nothing of yours.
A model that earns nothing is not saved, and a server with no such model is not saved at all.
Trials last only while the command runs, so finding, trying and saving are one command; <kbd>Ctrl</kbd>+<kbd>C</kbd>
stops a trial, and nothing is saved.

`servers try` tries a saved server's models again (`--model` for some, `--drop` to leave one out),
and changes its name (`--name`), address (`--address`), how many pages it reads at once
(`--at-once`) or its key. A new address tries every model again and, as in the app, withdraws the
consent you gave a project's search by meaning to send its text to that server. A model's limits
and prices, under **More choices**, are set in the app.

A server that asks for a key: add `--asks-key`, and `kalamu-cli` reads the key as `keys save`
does, typed unseen or from standard input, never as an argument; it goes with that server only,
saved in the system keychain. `servers try --new-key` replaces it, `--no-key` removes it.
`servers remove` asks first (`--yes` in a script), removes the server's key, and withdraws the same
consent.

### Ollama on this computer (`ollama`)

`kalamu-cli ollama` says whether Ollama answers at its usual address on this computer
(`http://localhost:11434`) and whether it is among your servers, then lists the models Kalamu
suggests for it that it does not have yet, with what each is for and its download size, as
**Settings › Ollama and other servers** does. `kalamu-cli ollama pull <MODEL>` asks Ollama to
download one of them, after checking the disk where Ollama keeps its models has room, and shows its
progress. The download is Ollama's, from ollama.com: Kalamu sends Ollama only the model's name.
<kbd>Ctrl</kbd>+<kbd>C</kbd> stops it; Ollama keeps what came down, and pulling again goes on from there. Then add
the model with `servers add` (or `servers try` if Ollama is already added).

### Offline models (`offline`)

`kalamu-cli offline` lists the files of each offline engine, as **Settings › Offline models** does:
Whisper and Cohere Transcribe for speech, speaker detection, Tesseract and the OCR models for
pages, the small language models and the search by meaning's model, each downloaded or not, with
its size.

```bash
kalamu-cli offline download whisper-large-v3-turbo
kalamu-cli offline remove whisper-large-v3-turbo
```

`offline download` downloads a model from the same pinned source as the app (Hugging Face or
GitHub), checks its size and SHA-256 before it is used, and shows its progress. <kbd>Ctrl</kbd>+<kbd>C</kbd> stops
it; what came down is kept, and the next `offline download` goes on from there. `offline remove`
asks first (`--yes` in a script). Whether the engines use the graphics processor is a setting:
`kalamu-cli settings set ocr_graphics_processor on`.

### Spending (`spending`)

`kalamu-cli spending` adds up what your work cost, as **Settings › Spending** does, by month,
provider, model and project, from the record Kalamu keeps on this computer of every paid call;
`--year 2026` keeps one year. `kalamu-cli spending export` writes each line of that record as a
workbook, `Kalamu spending.xlsx` in the current folder (or the file you name), and a CSV beside it,
as **Export as a spreadsheet…** does. A workbook already there is replaced only with `--replace`,
and a file of yours beside it is never replaced: the CSV then takes the next free name.

### The data folder (`storage`, `copies`)

`kalamu-cli storage` shows what **Settings › Storage** shows: the data folder, what each part of it
takes and what its disk has free. Its actions:

- `storage unused` counts the stored answers no job uses any more (those of deleted jobs);
  `storage clear-unused` removes them, as **Clear unused results** does, after asking (`--yes` in a
  script). Asking for those pages again would be paid for again.
- `storage clear-listening` removes the copies of recordings converted for listening, as **Clear
  the copies for listening** does; they are made again, for nothing, when needed.

`kalamu-cli copies` lists the **Safety copies** of the job database and the second place the newest
also goes to. `kalamu-cli copies bring-in <FILE>` brings in a copy from another folder, as **Open a
copy from another folder…** does: it is checked first, and a file that is not a job database, was
made by a newer Kalamu or is damaged is refused. Opening it in place of your job database is done
in the app, which restarts on it. Moving the data folder stays in the app.

`kalamu-cli copies second-place <FOLDER>` does what **Also keep a copy in another folder…**
does: it checks the folder (refusing one inside the data folder, or one the system removes with
the app), says who syncs it as its path tells, asks you (`--yes` in a script), then keeps the
newest copy there from now and sends it at once. `--check` only checks; `--none` gives the second place up (the copy there
stays). While a project is marked **Keep on this computer**, no copy leaves it: the command is
refused.

### Diagnostics and version (`diagnostics`, `about`)

`kalamu-cli diagnostics` lists what a diagnostics file would hold, and `kalamu-cli diagnostics save
[FILE]` writes it (`kalamu-diagnostics.zip` by default), as **Save a diagnostics file…** does in
**Settings › About**: the app's recent logs, every line cut down the same way, the versions and
your settings. It never holds your documents, prompts, answers, keys, user name, or your servers'
names and addresses, and Kalamu sends nothing: attach the file to your report yourself. It lacks
what only the window knows (its webview, the offline engines it found).

`kalamu-cli about` shows this version, the data folder and the logs folder, and names a newer
release when the model list in use names one (run `models --refresh` first to have the newest
list).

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
`job_created`, `warning`, `set_aside`, `frozen`, `left_out`, `estimate`, `progress`, `job_finished`, `job`,
`renamed`, `deleted`, `text`, `written`, `model`, `pipeline`, `pipeline_saved`,
`pipeline_deleted`, `pipeline_exported`, `pipeline_imported`, `prompt`, `prompt_saved`,
`prompt_deleted`, `prompt_reset`, `prompts_exported`, `prompt_imported`, `workflow`,
`workflow_saved`, `workflow_deleted`, `workflow_exported`, `workflow_imported`, the events of
`runs` (`run`, `run_started`, `step_started`, `progress` with the run and step, `step_approved`,
`run_resumed`, `run_ended`, `run_cancelled`, `run_deleted`, `job_step`), those of a digital
library (`library_volume`, `library_collection`, `library_progress`, `library_failed`,
`library_fetched`, `library_unread`),
the events of `projects` (`project`,
`project_view`, `document`, `collection`, `memo`, `tied`, `untied`, `match`, `preferred`, …),
those of a project's search (`search_document`, `search_done`, `search_prepared`,
`search_index_rebuilt`), search by meaning (`meaning_status`, `meaning_model_chosen`,
`meaning_progress`, `meaning_prepared`, `meaning_document`, `meaning_done`, `answer_estimate`,
`answer`, `neighbour`, `meaning_space_removed`) and themes (`theme`, `absent_guide_theme`,
`theme_matrix`, `theme_synthesis`, `next_interview_brief`), descriptions (`description`,
`match`, `several`, `document_alone`, `reference_alone`, `references`, `filled`, `unfilled`), the
dictionary (`field`, `row`, `dictionary`, `evidence`, `entry`, `split`, `reviewed`, `apart`,
`request`, `proposal`, `forgotten`) and pseudonyms (`replacement`, `replacements`, `suggested`,
`pseudonymised_copy`, `left_as_written`), export profiles (`profile`, `profile_saved`,
`profile_problem`, `profile_checked`, `profile_deleted`, `profile_shared`, `profile_imported`,
`answer_field`), a table of contents' items (`unit`, `units`, `units_made`, `seed_problem`,
`unit_removed`), those of comparisons and samples
(`compare_estimate`, `rest_estimate`, `reviewed`, `scores`, `comparison`, `agreement`, `diff`,
`selection_comparison`, `review_sample`, `review_sample_removed`), `catalog`, `setting`,
`setting_saved`, `key`, `key_saved`, `key_works`, `key_removed`, `spending`, `spending_total`,
`storage`, `storage_part`, `unused_results`, `unused_cleared`, `listening_cleared`, `copy`,
`copy_brought_in`, `second_place`, `second_place_checked`, `second_place_set`,
`second_place_given_up`, `server`, `server_found`, `found_model`, `model_tried`, `model_gone`,
`model_left_out`, `server_saved`, `server_removed`, `ollama_here`, `ollama_suggestion`,
`pull_progress`, `pull_done`, `pull_stopped`, `offline_engine`, `offline_model`,
`offline_processor`, `download_progress`, `model_downloaded`, `download_stopped`,
`model_removed`, `diagnostics_entry`, `about` or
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

A job run without a pipeline says `"pipeline":null`; one made by `interview`, `projects screen`
or `pseudonyms analyse` names its `project` instead. `run --project` says each document left out
and the job tied; `run --library` says the volume, the fetch's progress and the pages kept:

```json
{"event":"left_out","document":"Interview 9","why":"missing"}
{"event":"tied","job":"3f2a91c0-…","project":"…","collection":null,"documents":["…","…"]}
{"event":"library_progress","progress":{"done":12,"failed":0,"total":20}}
{"event":"library_fetched","folder":"…/libraries/5be1c0d2a9e3f417","pages":20,"failed":0,"stopped":false}
```

`run --dry-run` ends with one `estimate` line, `text` writes one `text` line per file:

```json
{"event":"estimate","name":"Letters","pipeline":"…","files":12,"estimate_usd":0.42,"pace":"fast","needs_consent":["Google Gemini"],"estimate":{"rows":[…],"total_usd":0.42,"total_economy_usd":0.21}}
{"event":"text","job":"3f2a91c0-…","file":"letter.pdf","source":"…","setup":"Gemini 4 Hydrogen","original":false,"text":"--- Page 1 ---\n\n…"}
```

`compare with`, `sample rest` and `sample compare` say the price first, then make the job as
`run` does; `compare diff` writes one line with the differences:

```json
{"event":"compare_estimate","job":"3f2a91c0-…","provider":"gemini","model":"gemini-4-carbon","files":1,"estimate_usd":0.02,"cached_pieces":3,"read_again_pieces":0,"retired":[],"needs_consent":[],"estimate":{"rows":[…],"total_usd":0.02,"total_economy_usd":0.01}}
{"event":"job_created","job":"9b1c22e4-…","name":"Letters (compared)","from_job":"3f2a91c0-…","setups":["Gemini 4 Hydrogen","Gemini 4 Carbon"],"files":1,"estimate_usd":0.02}
{"event":"diff","job":"9b1c22e4-…","file":"letter.pdf","setup":"Gemini 4 Hydrogen","with":"Gemini 4 Carbon","differences":1,"spans":[{"kind":"same","text":"Le gouverneur est "},{"kind":"removed","text":"venu"},{"kind":"added","text":"parti"}]}
```

`runs start`, `runs approve` and `runs resume` say each step's start, its job's `progress` with the
run and the step, and end with one `run_ended` line:

```json
{"event":"step_started","run":"7c41e2d9-…","step":1,"job":"5d0b9e13-…"}
{"event":"run_ended","run":"7c41e2d9-…","name":"Box 12","status":"needs_you","cost_usd":0.12,"steps":[{"step":1,"name":"Extract","state":"review","needs_you":true,"job":"5d0b9e13-…","error":null},{"step":2,"name":"People and places","state":"waiting","needs_you":false,"job":null,"error":null}]}
```

The exit code tells a script how the command ended:

| Code | Meaning |
| --- | --- |
| `0` | Done: the job finished, or the list or export succeeded. |
| `1` | An error: the database, an input file, a job stopped by an error (such as a missing API key), or an export that could not be written. |
| `2` | The command or its arguments were not understood, or the requested export format produces no files for that job. |
| `3` | The data folder is in use (by Kalamu or another `kalamu-cli`), awaits a move, or cannot be found. |
| `4` | Sending needs your consent: re-run with `--allow-send` (or `--yes`). |
| `5` | Refused: a project marked **Keep on this computer**. |
| `6` | The job ended unfinished: some pieces failed, or it was cancelled. |
| `7` | The job is paused: a spending ceiling, its estimate, or Kalamu paused it. |
| `8` | Not found: the pipeline, job, model, prompt, task or export format does not exist. |
| `9` | A workflow run waits for you: check a step's results, then `runs approve`. |
| `130` | Stopped with <kbd>Ctrl</kbd>+<kbd>C</kbd>: the job is paused and can be resumed; a download or a library's fetch is stopped, what came down kept. |

## Not in this version

The map of a project's documents, a workflow step made from a prompt alone (make it a pipeline
with `pipelines new` first), running a pipeline or a workflow straight from an exported file
(import it, then run it), a set-up's own label and its
other **New job** options (names to spell, translation, the page before), interactive
reviews, a table of contents' items read in a new job (**Extract the text** and **Analyse** under
**Items**), preparing a photograph, several images of your own read as one document with their
pages' labels (a library's volume is), a server model's limits and prices, and switching a moved data
folder stay in the desktop app.
