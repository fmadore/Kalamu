---
title: Running and following jobs
nav: Jobs
lede: Run a pipeline on files, folders, a project's documents or a library's volume, have each new scan in a folder read as it lands, follow and resume the job, and take its text and results where you need them, from a terminal.
description: "Run OCR, transcription and analysis jobs from a terminal with kalamu-cli: run, watch, jobs, status, resume, retry, text, export, references, compare and sample."
---

[Français](fr/command-line-jobs.md)

What [the command line](command-line.md) says once holds here: how jobs and pipelines are named,
consent and keys, what a job costs and how <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses one.

## Running a job (`run`)

`run` is **New job**'s **Start**: it reads the files you give it, prints their warnings and the
estimate, asks for consent where needed, then follows the job until it ends.

```bash
kalamu-cli run --pipeline Letters scans
kalamu-cli run -p Letters --name "Box 12" --out results --ceiling 2.50 scans
```

- `--pipeline <PIPELINE>` (`-p`): a saved pipeline, by name in any case or by id
  ([Models, pipelines and workflows](command-line-pipelines.md#pipelines-pipelines)). Without it,
  the job is made from `--pipeline-file` or from the choices you type ([below](#a-job-without-a-pipeline)).
- `--pipeline-file <FILE>`: run straight from an exported pipeline JSON file (as `pipelines export`
  writes) without adding it to your saved pipelines library.
- `--like <JOB>`: read the files as this job read its own ([below](#like-an-earlier-job)).
- `--files-from <LIST>`: read the files listed in a text file too ([below](#files-from-a-list)).
- `--project <PROJECT>`: tie the job to a project; the files you give become its documents
  ([below](#files-for-a-project)). Without files, read [the project's own documents](#a-projects-documents---project).
- `--name <NAME>`: the job's name; by default the pipeline's, or with `--like` its first file's, its
  folder's or its list's.
- `--out <FOLDER>`: write the results into this folder, rather than where the pipeline says
  (beside the files read, or the pipeline's own folder).
- `--ceiling <USD>`: the most the job may spend, in US dollars, above zero; **Stop a job at (USD)**
  in **Settings › Spending** otherwise.
- `--allow-send` (`--yes`, `-y`): agree, for this run only, to send the files to providers you have
  not agreed to in the app.
- `--only-new`: read only what the pipeline has not read yet ([below](#only-what-is-new)).
- `--wait-for-connection`: when the provider cannot be reached, wait and go on once it can, as the
  app does, rather than end with the job paused (exit `7`). `resume` and `retry` take it too.

A pipeline saved with several models (a comparison, made in **New job** with **Compare with
another model** and saved, or made with `pipelines new --model … --model …`) runs every one of them
on the same files: the estimate prices each, consent is asked once for every provider it names, and
the ceiling holds for the whole job. Each model's files are named after its label.

### Files and folders

Give files, folders, or both. A folder is read as **New job** reads one dropped on it: walked eight
levels deep, each folder's files in order (`page-2` before `page-10`), without macOS's `._`
metadata files. A file or folder that gives the task nothing to read is set aside and named, and the
job goes on with the rest; when nothing is left, nothing is made (exit `2`). Paths that do not
exist, named together (exit `8`), or a file that cannot be read stop `run` before any job is made.

To read a folder or list of images as one naturally ordered multi-page document (as **Read as one
document** in **New job**), pass `--as-one-document` (with optional `--document-name <NAME>` and
`--first-label <LABEL>`, e.g. `f. 1r`, counted on across the remaining pages). To run a new job
over the analytic items of a table of contents job (as **Items › Extract the text / Analyse**),
pass `--units <JOB>` (with optional repeatable `--unit <ITEM>`, `--setup` and `--source`). An item is
named as [`units`](#a-table-of-contents-items-units) names it.

On macOS and Linux, bash and zsh expand wildcards such as `scans/*.pdf` before `kalamu-cli` sees
them. On Windows, PowerShell passes a wildcard to a program as it is written, so give the folder
itself, the files one by one, or expand them first:

```powershell
# PowerShell on Windows
kalamu-cli run -p Letters --out results scans
kalamu-cli run -p Letters --out results (Get-Item scans\*.pdf).FullName
```

```bash
# bash or zsh on macOS and Linux
kalamu-cli run -p Letters --out results scans/*.pdf
```

### Files listed in a file (`--files-from`) {#files-from-a-list}

Windows takes about 32,000 characters in one command, which a few hundred files fill. Write longer
choices in a text file, one file a line, and give the list with `--files-from`, alone or beside
other files:

```bash
kalamu-cli run --task quick_decision --questions "Press" --files-from new-articles.txt
kalamu-cli projects add press --files-from new-articles.txt
```

- A line is a file, a folder or a YouTube link, as you would type it. One that is not a whole path
  is looked for from the folder you are in. Blank lines, and quotation marks around a line, are
  passed over. So is the list's own name, which `ls > list.txt` writes in it.
- A tab after a file, then a title, names its document when the files go to a project
  ([below](#files-for-a-project)). A spreadsheet of two columns saved as *Text (Tab delimited)* is
  such a list.
- `-` reads the list from the standard input, as another command prints it.
- The list may be in UTF-8, in UTF-16 as Windows PowerShell writes it, or in Windows-1252 as Excel does.
  So may any other text or JSON file you give a command.
- A job made without a pipeline is named after the list.

`projects add`, `runs start`, `transcripts check`, `transcripts import`, `ocr check` and `ocr import` take `--files-from` too.
[`decide --list`](#keeping-and-setting-aside-at-a-threshold-decide) writes such a list of the files
a quick decision keeps.

### Sideways images and double pages (`--turn`, `--split-double-pages`) {#sideways-and-double-pages}

Models misread a page that lies on its side. `run` names the ones it finds
(`letter.jpg: warning, sideways (page 1)`), with `--dry-run` too. When a whole folder was scanned that way,
turn its images as the job reads them, and split the open books among them:

```bash
kalamu-cli run -p Letters --turn 90 --split-double-pages scans
```

- `--turn <DEGREES>`: turn every image clockwise, by `90`, `180` or `270` degrees from how its file
  shows. Kalamu remembers it with each image, as **Turn or crop…** does in **New job**: later jobs read
  it turned too, and giving the option again changes nothing. `--turn 0` puts the images back.
- `--split-double-pages`: read each double page as two, as **Split double pages** does. A double page is
  an image or a PDF page clearly wider than it is high, once turned. Single pages are read whole.
- `--fold <PERCENT>`: where the two pages of an image meet, in percent of its width from the left, when
  that is not the middle: `--fold 48`.

A photograph you turned or cropped in the app is read as you prepared it, with or without these options:
they keep the part you chose, and a double page you read whole. With `--dry-run`, or when no job is made,
nothing is remembered.

The pages of a PDF can be split, in the middle, but not turned yet: `run --turn` stops and names the PDF.
Turn those in a PDF editor. To crop, or to turn only some pages of a document, use **Turn or crop…** in the
app.

### Only some pages (`--pages`, `--bibliography-pages`) {#only-some-pages}

`--pages` is **Choose pages…** in **New job**: the other pages are neither sent nor paid for.

```bash
kalamu-cli run -p Letters --pages 24-31,60 thesis.pdf
kalamu-cli run -p "Works cited" --bibliography-pages --pages "scanned.pdf=212-219" articles
```

- `--pages <PAGES>`: these pages of every file, counted from its start. `<FILE>=<PAGES>` gives those of one
  file, by its name, and `<FILE>=all` reads it whole. Repeat the option for several files.
- `--bibliography-pages`: the pages each file prints its bibliography on. They are looked for in its text, as
  **Find their pages** does, and nothing is sent for that. `run` says which they are, and under which heading,
  before anything is read, with `--dry-run` too.
- When no bibliography is found in a file, as in a scan without text, no job is made (exit `2`): give its pages,
  as above. With `--only-new`, that file alone is left out and named (exit `6`).

A job that reads its files whole, such as a summary or a transcription, takes neither option (exit `2`).

### Only what is new (`--only-new`) {#only-what-is-new}

For a folder you keep adding to: `--only-new` leaves out the files the pipeline has read already.
Give the same command again each week, and only that week's scans are read and paid for.

```bash
kalamu-cli run -p Letters --only-new scans
```

- A file is known by what it holds. Renamed or moved, it is not read again; changed, it is.
- A job started in the app with the same models and prompts counts too. A sample does not, nor does
  a job you deleted.
- What Kalamu wrote from those files is left out as well.
- A file whose job stopped part-way is left to that job, which the command names with the way to go
  on with it.
- A new file that cannot be read is named, and the others are read (exit `6`). When nothing is new,
  no job is made (exit `0`).
- The job is named after its files, or by `--name`.

`--only-new` needs a saved pipeline (`--pipeline`) or an earlier job (`--like`). With `--project`, it reads
the project's documents that the pipeline, or that job's set-up, has not read yet.

### Like an earlier job (`--like`) {#like-an-earlier-job}

When a job gave what you wanted, `--like` reads other files the same way, without saving a pipeline first: the
same task, models, prompt, settings and formats, and results in the same place unless you give `--out`.

```bash
kalamu-cli run --like 3f2a91c0 scans/box-13
kalamu-cli run --like 3f2a91c0 --project interviews --only-new   # the documents it has not read
```

The job is named by the first characters of its id, as `jobs` lists it. Its ceiling is not taken: give
`--ceiling`, or Settings' applies. No other choice of model, prompt or setting goes with `--like`: to change
one, save a pipeline.

### YouTube links

A public YouTube link (`https://www.youtube.com/watch?v=…`) can stand in for a file when the
pipeline's task reads videos: a transcript, or an analysis such as *Visual description, scene by
scene*. Gemini reads the video from its link, as with **Read a YouTube video** in the app. A video
has no folder of its own, so give `--out` or a pipeline that saves to a chosen folder. Its title is
not looked up: the video is named after its id.

### A job without a pipeline

`run` also takes **New job**'s choices directly: `--task`, `--model`, `--prompt`, `--reasoning`,
`--label`, `--language`, `--pace`, `--format`, plus `--vocabulary` / `--vocabulary-file`,
`--translate`, `--diarize` / `--no-diarize`, `--no-timestamps`, `--speakers` for transcriptions,
`--page-before` for records analyses, `--with-page` for text correction, and `--glossary <FILE>`
for translation (a text file, one term a line as in **Glossary**), as
[`pipelines new`](command-line-pipelines.md#making-a-pipeline) takes them and checked the same way.
Without `--model`, the job starts with the model **New job** would choose for the task and these
files, among those you can use (a key saved, an offline model downloaded). The job is named after
the folder, or the first file, as **New job** names it; `--name` changes it. `--model` repeated runs
several models on the same files, as **Compare with another model** does. `--pipeline` and these
choices cannot be given together.

```bash
kalamu-cli run --task text_extraction --prompt handwritten --language fr --dry-run scans
kalamu-cli run --model gemini-helium --model gemini-4-carbon --prompt printed --out results scans
```

### The cheaper mode

With a pipeline whose pace is `economy` (**Speed and price › Cheaper** in **New job**), `run`
prints the estimate at the batch price, sends the pages to the provider's batch service, says how
many pieces it sent, and waits for the answers, which can take up to a day. You need not keep the
terminal open: press <kbd>Ctrl</kbd>+<kbd>C</kbd> and the batch stays with the provider.
`kalamu-cli resume <JOB>` later collects the answers without sending those pages again, and so does
opening Kalamu.

### Only the estimate (`--dry-run`)

`--dry-run` reads the files, prints their warnings and what the job would cost, model by model, and
which providers would still need your consent, then stops: no job is made and nothing is sent. A
project kept on this computer is refused here as it would be when run.

### A project's documents (`--project`)

`run --project <PROJECT>` reads a project's documents instead of files, as **New job with these**
does with the documents chosen on the **Projects** page. The job is made for the project and tied
to it before it starts, so its results show on each document's page. Without more, every document
of the project is read; choose some as that page lets you:

- `--document <DOCUMENT>`: one document, by its title, its file's name or the first characters of
  its id; repeat it for several.
- `--collection <COLLECTION>`: the documents of a collection. The job is then tied to the project
  in that collection, as when you start it from the collection's page.
- `--tag <TAG>`: the documents with this tag, in any case; with `--collection`, those of the
  collection with the tag. It cannot be given with `--document`.

```bash
kalamu-cli run -p Letters --project interviews --collection "Box 12" --dry-run
kalamu-cli run -p Letters --project interviews --document "Interview 3" --document "Interview 7" --out results
```

Each document is read from its original, where it was added. A document whose file is no longer
there ([`projects find-originals`](command-line-projects.md#a-project-as-one-file) looks for it)
and a YouTube video (run it by its link) are left out and named. `--project` cannot be given with
`--text-of` or `--library`.

### Files for a project (`--project` with files) {#files-for-a-project}

Name files and a project, and one command does what took three: the files become documents of the
project, and the job is tied to them.

```bash
kalamu-cli run -p Letters --project "Box 12" --make-project scans
kalamu-cli run -p Letters --project press --collection "December" --files-from new-articles.txt
```

- `--make-project`: make the project when none has that name, and the collection named by
  `--collection` too. Without it a name that is not found is refused (exit `8`), so that a slip of the
  keyboard makes no second project.
- A file that is already a document of the project is not added again: the job is tied to that document.
- A document is called after its file. When the name was made from a web address, as in
  `burkina-faso-une-attaque-a-djibo.pdf`, its words become the title: *Burkina faso une attaque a
  djibo*. To choose the titles yourself, write them in [the list](#files-from-a-list). A title you
  gave in Kalamu is never replaced.
- Nothing is made when the job is not: with `--dry-run`, without your consent, or for a project kept
  on this computer when the job would send its files (exit `5`).

`runs start` takes the same options.

### A volume from a digital library (`library`, `--library`)

`kalamu-cli library <ADDRESS>` reads a IIIF manifest, as **Add from a digital library (IIIF)** does
in **New job**, and says what it holds: the volume's title, its pages and their sizes, its rights
and the description it offers (a shelfmark, a date); for a collection, its volumes and their
addresses. Nothing is fetched.

`run --library <ADDRESS>` reads the volume. Its pages are fetched into Kalamu's data folder
(`libraries/`), a few at a time and at about 3,000 pixels on their long side within what the
library allows, made one document in the manifest's order, each page keeping its label, then read
by the job.

```bash
kalamu-cli library https://iiif.example.org/manifest/ms-12.json
kalamu-cli run -p Letters --library https://iiif.example.org/manifest/ms-12.json --pages 1-20 --out results
```

- `--pages <LIST>`: fetch only these pages, by their place in the manifest (`1-20,25`).
- `--many-pages`: more than 300 pages are fetched only with it, or with your answer at a terminal.
- The document is named after the volume's title, or `--name`.
- The pages lie in Kalamu's data folder, so the results need a folder of your choice: `--out`, or
  a pipeline that saves to one.
- <kbd>Ctrl</kbd>+<kbd>C</kbd> stops the fetch (exit `130`): the pages being fetched finish, every
  page that came is kept, and the same command goes on from them without asking the library for
  them again. `--dry-run` fetches the pages too, since the estimate counts them.

Only public `https://` addresses are asked, never this computer or the local network. The library
sees your computer's address and what you read, as when you visit its site; none of your files is
sent to it. Using the images within the library's terms remains your responsibility.

### A sample first (`--sample`)

`--sample <PAGES>` is **Try a sample first**: only so many pages of each document, the first ones,
or with `--spread` pages spread through each document, as **Try on a few pages first** chooses them.
It is for a task that reads page by page, and is refused for a recording. Once you have looked at
the sample, [`sample rest`](#samples-sample) reads the rest without paying for these pages again.

```bash
kalamu-cli run -p Letters --sample 3 --spread scans
```

### Quick decisions (`--questions`, `--questions-file`)

A quick decision asks closed questions of each file (*Is this page handwritten?*, *What kind of
document is it?*, *How legible is it?*) and keeps, for each picture or page, the probability of each
answer rather than a text. It runs on Google's **Gemini Decision 2**, with a Gemini key (reading
pictures, PDF pages, texts, audio recordings in pieces of up to 20 minutes, video files up to 50 MB
whole, and public YouTube links); or with `--model d1-2b` on Liquid AI's **d1-2B** on this computer
(texts and pictures), `--model d1-omni-2b` on **d1-Omni-2B** (adding audio recordings in pieces of
up to 4 minutes — strong on sound events and spoken-language ID, weaker on long spoken passages),
or `--model nemotron-3.5-decision-8b` on NVIDIA's **Nemotron 3.5 Decision 8B** (text-only, 16 GB+,
permissive OpenMDW-1.1 licence),
once `kalamu-cli offline download d1-2b`, `d1-omni-2b` or `nemotron-3.5-decision-8b` has fetched it: nothing is sent or paid,
and `--resolution` does not apply to them ([Working offline](offline.md#quick-decisions-on-this-computer));
or on a decision model of a server of your own that passed its trial
([Quick decision](quick-decision.md#on-a-server-of-your-own)), named with `--model
<SERVER-ID>/<MODEL>` as `kalamu-cli servers` and `models` list it: nothing to pay, no
`--resolution`, at most 64 questions, and pictures and PDF pages only for a model whose trial
read the picture.

`--task quick_decision` (or `quick-decision`) asks a question set saved in Kalamu (in the app's
**Prompts** › **Question sets**, or with `kalamu-cli questions`), named with `--questions <SET>`:
its name, in any case, or its id. Or it takes its questions from a file of question sets as Kalamu
exports it (`kalamu-questions`), given with `--questions-file <FILE>`: the file's first set, or the
one `--question-set <NAME>` names, in any case, when it holds several. Give one or the other, not
both. Pictures, PDFs, texts, audio recordings, video files and YouTube links are read, files and
folders as above, or a project's documents with `--project`.

```bash
kalamu-cli run --task quick_decision --questions "Archive pages" scans
kalamu-cli run --task quick_decision --questions-file pages.json --dry-run scans
kalamu-cli run --task quick_decision --questions-file pages.json --question-set "Archive pages" --resolution low --out results scans
kalamu-cli run --task quick_decision --model d1-2b --questions "Archive pages" scans
kalamu-cli run --task quick_decision --questions "Archive pages" --model own-1a2b3c4d/d1-2b scans
```

- Each picture and each page of a PDF is one request, a text one request whole. A PDF's page is
  sent as its picture alone, without the text layer it may carry.
- `--resolution <LEVEL>`: how finely Gemini reads pictures and pages, `low`, `medium` (the default) or
  `high`; a server's decision model has no such levels. A higher resolution reads small writing better and costs more: the estimate counts 280,
  560 or 1,120 tokens a page, plus the questions sent with each request, at $0.10 a million tokens;
  nothing is billed for the answers.
- At the end, each file's answer to each question is printed with its probability: for a yes or no,
  the page most likely to say yes; for a choice, the likeliest option; for a scale, the likeliest
  level and the mean level. With `--json`, a `decision` line per file carries the combined answers
  and every page's probabilities. `kalamu-cli text <JOB>` prints the same lines again for a finished job
  (`--source` for one file).
- The job's record names the question set its questions came from. Asking the same questions under
  another name reads the answers already paid for: the name is not part of what the cache compares.
- The results are a table (`csv`, and `xlsx` for Excel), one row per file with a column per answer
  and per probability, and the probabilities of every page (`json`); all three are written unless
  `--format` names some.
- `pipelines new` takes `--questions`, `--questions-file`, `--question-set` and `--resolution` too: the questions
  are kept in the pipeline, and `run -p` asks them again.

### Keeping and setting aside at a threshold (`decide`)

`decide <JOB>` is **Sort and decide** on a finished quick decision's page
([Quick decision](quick-decision.md#sorting-and-deciding)): the files sorted by one question or
several, kept at or above one threshold, set aside below another, the rest left to check.

```bash
kalamu-cli decide 3f2a91c0 --question handwritten --keep-at 0.8 --set-aside-below 0.3 --dry-run
kalamu-cli decide 3f2a91c0 --question kind=letter --keep-at 0.8 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question legible --keep-at 2.5 --set-aside-below 1.5 --list check
kalamu-cli decide 3f2a91c0 --question handwritten --keep-at 0.8 --set-aside-below 0.8 --list kept --out kept.txt
```

- `--question <KEY>` names the question by its key, as the question set writes it. `--question
  KEY=OPTION` measures one option of a choice, by its probability; `--question KEY=no` the *no* of a
  yes or no, to keep the files the answer excludes. For a yes or no, a file of several pages is
  measured by its page most likely to say yes; for a scale, the thresholds are mean levels, from 1
  to the number of levels. Thresholds out of range or crossed are refused, with exit code 2.
- [Several questions](#several-questions-at-once) sort the files together.
- A file with no answer, every page refused or failed, is always left to check; so is a file with a
  page not read, unless one already read is enough: for a yes or no, a page that says yes.
- `--dry-run` prints the three counts (*Kept: 812 · To check: 97 · Set aside: 3,104*) and tags
  nothing; with `--json`, a `file` line for each file with its value, its group and the decision
  its document carries, then a `counts` line.
- `--list kept`, `check` or `set-aside` prints one group's files, one path a line, and tags
  nothing. `--out <FILE>` writes them to a file, which `run --files-from` reads
  ([an example](command-line-scripts.md#screen-then-read)); add `--replace` to write over one
  already there. Once they are tagged, [`projects continue`](command-line-projects.md#continue)
  gives them to a pipeline and records what went on.
- Without them, the kept files' documents are tagged *Kept* and the set-aside ones *Set aside*, in
  the interface language of `settings` (the tags a screening gives), and the sort is recorded as a
  memo on the job in each project (question, option, thresholds, counts, date, the exact model).
  The job's files must be a project's documents (`run --project`, or
  [`projects link`](command-line-projects.md#jobs-tied-to-documents)); otherwise `decide` says so,
  with exit code 2. A decision given by hand is left as it was unless `--overwrite-by-hand`;
  the files to check keep theirs unless `--clear-to-check`. When the answers came from more than
  one exact model, a note says so first.
- `--sample <FILES>` adds to the memo what a sample of that many files, decided by hand, says of
  the thresholds (see `calibrate` below). With `--compare-with <FILE>`, the memo also records the
  inter-rater agreement against a colleague's CSV or TSV decisions file.
- Nothing is sent and nothing is spent.

### Several questions at once {#several-questions-at-once}

Repeat `--question` to sort by several, as **Sort by another question too** does: here the articles
set in one of five countries that also speak of a pilgrimage.

```bash
kalamu-cli decide 3f2a91c0 --question in_five_countries --question pilgrimage --keep-at 0.7 --set-aside-below 0.3
kalamu-cli decide 3f2a91c0 --question kind=letter --question kind=telegram --any --keep-at 0.7 --set-aside-below 0.3
```

- A file is kept when every question keeps it, and set aside as soon as one sets it aside. With
  `--any`, it is kept as soon as one keeps it, and set aside when every one does. Otherwise it is
  left to check.
- Give each threshold once for all the questions, or once for each in their order:
  `--keep-at 0.7 --keep-at 2.5`.
- The counts are said for each question alone, then for all of them. The memo and `--json` hold them
  too, each question with its thresholds.

### Checking the thresholds on a sample (`calibrate`)

`calibrate <JOB> --question <KEY>` is **Check the thresholds on a sample…**
([Quick decision](quick-decision.md#checking-the-thresholds-on-a-sample)). It draws the files to
decide, reads the decisions you gave them by hand, and says what each threshold gets right.

```bash
kalamu-cli calibrate 3f2a91c0 --question handwritten --to-decide --out decide-these.txt
kalamu-cli projects decide letters keep "Letter 12"                       # then each of the others
kalamu-cli calibrate 3f2a91c0 --question handwritten --most-wrong 5
kalamu-cli calibrate 3f2a91c0 --question handwritten --question kind=letter --most-wrong 5
kalamu-cli calibrate 3f2a91c0 --question handwritten --export-sample blank.csv
kalamu-cli calibrate 3f2a91c0 --question handwritten --compare-with colleague.csv
```

- `--sample <FILES>` is how many files are drawn (**Files to decide**); `--to-decide` prints those
  you have not decided yet, one path a line, or writes them with `--out` (and `--replace`). The model's
  answers are not shown with them.
- `--most-wrong <PERCENT>` is the share of wrong files the suggested thresholds may leave (5 by
  default); `--keep-at` with `--set-aside-below` says what thresholds of yours get right.
- With [several questions](#several-questions-at-once), decide each file for all of them together.
  Kalamu suggests one pair of thresholds per question; pass `--keep-at` and `--set-aside-below` as
  well to measure your own thresholds beside the suggestion.
- `--export-sample <FILE>` writes a blank blind CSV (`file,decision,source_id`, no probabilities)
  for a colleague, and `--export-decisions <FILE>` writes the same sheet with your hand decisions
  (add `--replace` to overwrite an existing file).
- `--compare-with <FILE>` compares your hand decisions on the sample against a colleague's CSV or
  TSV file, printing exact agreement, Cohen's kappa, the 2×2 counts and every disagreement.
- It tags nothing, sends nothing and costs nothing; `decide` applies the thresholds.

### A finished job's text (`--text-of`)

`--text-of <JOB>` reads a finished job's text as you corrected it instead of files, frozen as
**Use this text in a new job** freezes it: corrections made later do not reach the new job, and the
files are not read again. It is for a pipeline whose task reads text: an analysis, a correction, a
translation. `--setup <SETUP>` names the model of a comparison whose text to read, and
`--source <FILE>` one file of the job. The results go beside the original files unless the pipeline
or `--out` names a folder.

```bash
kalamu-cli run -p Summary --text-of 3f2a91c0
```

## Watching a folder (`watch`) {#watch}

`watch` reads each new file that lands in a folder, as soon as it is whole, until you press
<kbd>Ctrl</kbd>+<kbd>C</kbd>. It is for a scanner whose program saves every scan into the same
folder, or for recordings you copy there as you go. The app itself never starts a job alone.

```bash
kalamu-cli watch scans --pipeline Letters
kalamu-cli watch scans -p Letters --out results --ceiling 10 --existing
```

It first says who the files are sent to and what it may spend, and asks once for your consent where
it is needed. Then it waits. The files that land together are read in one job, which it follows as
`run` does and which is in **Jobs** like any other.

- `--existing`: also read the files that are in the folder already and that the pipeline has not
  read yet, for what landed while no watch was running. Without it, they are left as they are.
- `--ceiling <USD>`: the most that all its readings together may spend: the watch ends there
  (exit `7`). Without it, **Stop a job at (USD)** in **Settings › Spending** is that limit.
- `--settle <SECONDS>`: how long a file must stay as it is before it is read, 5 seconds by default.
  Give more than the time between two pages to a scanner that adds each page to the same file.
- `--turn`, `--split-double-pages`, `--fold`: prepare each scan as
  [`run` does](#sideways-and-double-pages), for a scanner that saves its pages on their side.
- `--bibliography-pages`: read only the pages each new publication prints its bibliography on, as
  [`run` does](#only-some-pages). One where none is found is named, and not read.
- `--out <FOLDER>`: write the results into this folder, rather than where the pipeline says. They may
  also lie beside the scans: what Kalamu wrote is never read in its turn.
- `--allow-send`: agree, for as long as the watch runs, to the providers the pipeline sends to when
  it starts. Were the pipeline changed to another one, the watch would end rather than send there.

**What does not end it.** A page that fails, a file that cannot be read, or one of a project kept on
this computer is said, and the watch goes on with the next. A lost connection, or a disk taken out,
is waited for until it is back, and another `kalamu-cli` until it has finished.

**What ends it.** <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses the job being read and ends the watch
(exit `130`); `resume` goes on with that job. The watch also ends when a job is paused for you to
decide, or when nothing more could be read: the pipeline deleted, a key missing, a consent
withdrawn.

You can open and close Kalamu while it waits: with Kalamu open, the app runs each job. The computer
may sleep between two files, and what landed meanwhile is read when it wakes. On Windows, end the
watch before you update Kalamu, whose program it keeps in use.

A pipeline whose pace is `economy` is refused, since its answers can take a day: read the whole
folder now and then with [`run --only-new`](#only-what-is-new) instead.

## Following jobs (`jobs`, `status`, `resume`, `retry`)

These do what **Jobs** and a job's page show and offer.

```bash
kalamu-cli jobs                    # every job, newest first
kalamu-cli status 3f2a91c0         # one job in full
kalamu-cli resume 3f2a91c0 --ceiling 5
kalamu-cli retry 3f2a91c0
```

- `jobs` lists every job, newest first, with its short id, its state (and why Kalamu paused it,
  where it did), its finished and total pieces, its cost and its name.
- `status <JOB>` shows one job's full id, task, state, piece counts, cost and ceiling, models and
  source files. The file names and model labels it lists are those `text`, `export` and `compare`
  take. It also names the pages to check: an answer cut off before its end, a transcript without its
  speakers, with odd times or with minutes without words, a translation that came back as it was or has
  [passages to read again](#translation), and words in
  [letters of another alphabet](review.md#what-can-go-wrong-and-how-kalamu-tells-you). `run`,
  `watch`, `resume` and `retry` name them when the job ends, and count what was cut off after what
  failed (*4 of 4 pieces done, 0 failed, 1 cut off*). For a job made from the
  [documents kept](command-line-projects.md#continue) in a project, it names the selection.
- `resume <JOB>` is **Resume**: a paused, interrupted or unfinished job goes on where it stopped.
  What was read comes from what Kalamu kept, and is never sent or paid for twice. `--ceiling <USD>`
  gives the job a new ceiling, and `--allow-send` agrees to its providers for this run.
- `retry <JOB>` is **Retry failed pages**: the pieces that failed are put back and the job is
  followed to its end, with `resume`'s options and refusals. The files of the documents they belong
  to are written again; those of the other documents stay as they are. A job with no failed pieces
  is refused (exit `2`).

A job paused by <kbd>Ctrl</kbd>+<kbd>C</kbd> (exit `130`), at its ceiling or past its estimate
(exit `7`) is resumed with `resume`, or with **Resume** in the app.

## Stopping a job the app runs (`pause`, `cancel`)

While Kalamu is open, it runs every job, those started from a terminal too. These do what **Pause**
and **Cancel** do on the job's page, from any terminal or a script.

```bash
kalamu-cli pause 3f2a91c0
kalamu-cli cancel 3f2a91c0
```

- `pause <JOB>`: the pages in progress finish first, and are kept. Given again while they finish,
  it is **Stop now**, which ends the work on this computer or on one of your servers at once.
- `cancel <JOB>`: the pages already sent finish first, and are paid for.

Both return at once, before the job has stopped: `status` says when it has. What was read is kept,
and `resume` goes on with the rest. A job that is not running is refused (exit `2`).

With Kalamu closed, a job runs only while the `kalamu-cli` that started it follows it:
<kbd>Ctrl</kbd>+<kbd>C</kbd> in its own terminal is the way to stop it.

## Renaming and deleting jobs

- `rename <JOB> <NAME>` is **Rename** on the job's page. The files the job wrote keep their names.
- `delete <JOB>...` is **Delete**, for one or more jobs, all or none: their results leave Kalamu,
  and a batch still waiting at a provider is stopped there first so that it is not billed. The
  files the jobs wrote stay on the disk. It asks first, or takes `--yes`.

```bash
kalamu-cli rename 3f2a91c0 "Box 12"
kalamu-cli delete 3f2a91c0 7b1e0d44 --yes
```

## A job's text (`text`)

`text <JOB>` writes a job's text on the standard output, as **Copy text** copies it in the review:
what its `.txt` files hold, your corrections and speakers' names included, with page markers in a
document of several pages. Nothing is sent and no file is written. With several files, each is
headed `==> name <==`.

```bash
kalamu-cli text 3f2a91c0 > box12.txt
kalamu-cli text 9b1c22e4 --setup "Gemini 4 Carbon" --source letter.pdf
```

- `--source <FILE>`: one file of the job, by its name as `status` lists it.
- `--setup <SETUP>`: the model whose text to write, in a job that compares several (needed then).
- `--original`: the text of the file itself as Kalamu read it, for a text, Markdown, CSV, Word,
  LibreOffice, RTF, EPUB or HTML file, rather than a result.

## Exporting results (`export`)

`export <JOB> <FORMAT>` writes a job's results from what is stored, with the corrections you made in
the app, as the job's page writes its files ([Exporting and citing](export.md)). Nothing is sent.

```bash
kalamu-cli export 3f2a91c0 docx --to results
kalamu-cli export 3f2a91c0 alto --to results --source letter.pdf
```

- `<FORMAT>`: `txt`, `markdown`, `docx`, `json`, `srt`, `vtt`, `csv`, `xlsx`, `searchable-pdf`,
  `alto`, `page-xml` or `tei`; for a [bibliography](#references-in-a-publication-references), `bibtex`, `ris`
  or `csl-json` too. Formats that need the place of words or blocks (`searchable-pdf`, `alto`,
  `page-xml`) are written only when the job's model recorded it, or when the job corrects an
  extraction that did. A format that does not apply to the job's task (subtitles for a text
  extraction) is refused.
- `--to <FOLDER>`: the folder to write into; the current folder by default.
- `--source <FILE>`: one file of the job alone, by its name as `status` lists it, under the name it
  has when the whole job is written.
- `--replace`: replace the files already in the folder under the same names. Without it, `export`
  names them and writes nothing (exit `2`).

The files take the names the app gives the job's own files: the source's name, the model's label
when the job compares several, and the task's ending, such as `letter.corrected.txt`,
`letter.analysis.csv` or `letter.translated.fr.docx`. Two sources whose names meet in the folder
are numbered there, `scan` then `scan (2)`, and a file the job read is never replaced. `export`
writes only the format you name: no `provenance.json` beside it, and the job's own files are left as
they are.

## Comparing models (`compare`)

These do what a job's page offers once it has finished: **Compare with another model**, its error
rates and the review's side-by-side reading ([Checking results](review.md#compare-models)).

### Another model on a finished job (`compare with`)

`compare with <JOB> --model <MODEL>` is **Compare with another model** on a job's page: a new job
that reads the job's files with another model, or with the same model asked otherwise (`--prompt`
for another prompt, `--reasoning` for another **Thinking** level). The same model asked the same way
is refused.

```bash
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --estimate
kalamu-cli compare with 3f2a91c0 --model gemini-4-carbon --reasoning low
```

- By default, as the app's dialog offers first, only the files you corrected or marked as reviewed
  are compared (**Only the documents you corrected or reviewed**). `--all` takes every file, and
  `--file <FILE>`, repeated, the ones you name.
- The earlier job's models are copied as they ran, and what they read comes from what Kalamu kept:
  only the new model is paid for. `--estimate` prints the price and stops, with nothing made or
  sent.
- The earlier job's corrections are frozen as the comparison's reference when it is made, so its
  error rates are measured against them.
- The new job joins the projects the earlier job's documents are in, then runs and is followed as
  `run` follows a job. `--name` and `--ceiling` work as for `run`; a provider you have not agreed to
  needs `--allow-send`, and a project kept on this computer is refused before anything else.

Documents chosen together on a project's page are compared with
[`projects compare`](command-line-projects.md#comparing-chosen-documents-projects-compare).

### Error rates, agreement and differences

```bash
kalamu-cli compare reviewed 9b1c22e4
kalamu-cli compare scores 9b1c22e4
kalamu-cli compare scores 9b1c22e4 --file letter.pdf
kalamu-cli compare agreement 7b1e0d44
kalamu-cli compare diff 9b1c22e4 --file letter.pdf --setup "Gemini Helium" --with "Gemini 4 Carbon"
kalamu-cli compare diff-files reading-a.txt reading-b.txt
```

Nothing is sent by any of these.

- `compare reviewed <JOB>`: the files of a job you corrected or marked as reviewed, and how many
  pages: what a comparison made from it is scored against.
- `compare scores <JOB>`: the character and word error rates (CER, WER), model by model, over the
  whole job and file by file, as the job's page shows them, against the pages you corrected or
  marked as reviewed (for a comparison made from finished work, against the reference frozen when
  it was made, each job it came from named; `against.from` with `--json`). `--file <FILE>` gives
  one file's, with how far the models differ page by page, as the review's **Scores**; for a
  recording, part by part, each told by its times, and over the whole recording for two models that
  cut it otherwise. For text read from pages and recordings.
- `compare agreement <JOB>`: how far the models of an analysis agree, field by field: for a choice,
  the share of documents given the same answer and Cohen's kappa; for a list, the overlap of the
  items. Nothing for a job of one model.
- `compare diff <JOB> --setup <SETUP> --with <SETUP>`: where two models of a job read one file
  differently, their texts as you corrected them compared word by word, as the review sets them side
  by side. `--file` names the file when the job read several. What only the first reads is marked
  `[-…-]`, what only the second `{+…+}`; curly and straight quotes count as the same, as do the two
  ways a computer writes an accented letter.
- `compare diff-files <LEFT> <RIGHT>` does the same for two text files of your own.

## Samples (`sample`)

After a job run with [`--sample`](#a-sample-first---sample), these do what its page offers. Each
says its price first; `--estimate` stops there, with nothing made or sent. The pages the sample
read come from what Kalamu kept, at no cost. The new job joins the sample's projects and is
followed as `run` follows a job; `--name`, `--ceiling` and `--allow-send` work as for `run`, and a
project kept on this computer is refused before anything else.

```bash
kalamu-cli sample rest 3f2a91c0 --estimate
kalamu-cli sample rest 3f2a91c0
kalamu-cli sample compare 3f2a91c0 --model gemini-4-carbon
```

- `sample rest <JOB>` is **Run the rest with** one of the sample's models: every page of its
  documents, the pages it read taken from what Kalamu kept. `--setup <SETUP>` chooses the model
  when the sample ran several. The new job is named "… (every page)". A job that is not a sample is
  refused.
- `sample compare <JOB> --model <MODEL>` reads the sample's pages again with another model, beside
  its own and asked the same thing. As the app's dialog offers first, only the files you corrected
  or marked as reviewed are compared when there are any; `--all` takes every file. The new job is
  named "… (compared)".

Drawing review pages at random in a project is
[`sample review`](command-line-projects.md#the-review-list-and-a-random-sample).

## Subtitle files as transcripts (`transcripts`) {#transcripts}

`transcripts` [imports a transcript you already have](transcribe.md#import-a-transcript-you-already-have)
from `.srt` and `.vtt` files. No model is asked and nothing is sent.

```bash
kalamu-cli transcripts check interview.srt
kalamu-cli transcripts import interview.srt --recordings-beside --project "Interviews"
kalamu-cli transcripts pair e7bcdde3 interview.mp3
kalamu-cli run --text-of e7bcdde3 --pipeline "Interview into English"
```

- `check <FILE>…` says what each file holds: how many subtitles, the first and the last, who speaks, what
  would not be kept, and the recording beside it. A subtitle that cannot be read is named with its line
  (exit `6`). Nothing is kept.
- `import <FILE>…` makes one finished job of the files, or none when one of them cannot be read. `--name
  <NAME>` names it. `--project <PROJECT>` puts the transcripts in a project, and `--collection
  <COLLECTION>` in a collection of it. `--language <CODE>` notes the languages spoken.
- `--recording <RECORDING>` pairs one file with its recording, and `--recordings-beside` pairs each file
  with the one of its name in the same folder. A recording too short or too long for its subtitles is paired
  too, and said to be: `check` says it first.
- Names written before the words that come back are read as speakers. `--speaker <NAME>`, repeated, says who
  they are instead, and `--no-speakers` leaves every name among the words.
- `pair <JOB> <RECORDING>` gives a transcript its recording later, and `pair <JOB> --none` takes it away.
  `--source <FILE>` says for which file, when the job has several.

## PAGE and ALTO XML extractions (`ocr`) {#ocr}

`ocr` [imports PAGE XML and ALTO XML extractions](extract-text.md#import-page-alto-xml) offline,
with optional scan or PDF pairing. No model is asked and nothing is sent.

```bash
kalamu-cli ocr check folio-01.page.xml folio-02.page.xml
kalamu-cli ocr import folio-01.page.xml folio-02.page.xml --name "Folio 1" --scan folio.pdf --project "Archive"
kalamu-cli ocr import issue.alto.xml --scans-beside
kalamu-cli ocr pair 3f2a91c0 folio.pdf
kalamu-cli export 3f2a91c0 alto --to out/
```

- `check <FILE>…` inspects each XML file without storing anything: format and schema version,
  page/region/line/word counts, creator metadata, reading order and script direction, first and
  last lines, format-loss notes, and any scan/PDF found beside it (with page-count or proportion
  warnings). Malformed XML names the element and line (exit `6`).
- `import <FILE>…` makes one finished placed-extraction job (all or none). Multiple single-page XML
  files combine into one ordered document by default (pass `--document-name <NAME>` to name it, or
  `--separate` to keep each file as its own document). `--name <NAME>` names the job, `--language
  <CODE>` notes languages, and `--project <PROJECT>` / `--collection <COLLECTION>` adds it to a
  project.
- `--scan <FILE>` (repeatable for page images) pairs a PDF or scans with the imported document, and
  `--scans-beside` pairs each document with matching scan(s) found beside the XML.
- `pair <JOB> <SCAN>…` pairs a scan, PDF or ordered page images later, and `pair <JOB> --none`
  removes the pairing (`--source <FILE>` picks one document when the job has several).

## Analysing an interview (`interview`)

`interview <JOB>` is **Analyse this interview** on a finished job's transcript, as you corrected
it, frozen as the dialog freezes it ([What Kalamu can do](analyse.md#an-interview)). The set-up, the
question, the formats and the name come from the same code as the app's dialog.

```bash
kalamu-cli interview 3f2a91c0 --question "How young traders find their first customers" --theme "Savings groups" --theme "Help from the family"
kalamu-cli interview 3f2a91c0 --prompt interview_life_history --project interviews --counter-reading --dry-run
```

- `--question` is **What is your research about?**; `--theme`, repeated, is **Your own themes or
  interview guide**; `--counter-reading` is **Include a counter-reading pass**.
- `--prompt` is the **Analysis approach**: `interview` (the default), `interview_emic`,
  `interview_interactional`, `interview_life_history`, `interview_focus_group` or
  `quasi_identifiers`, or a description you kept in the app, which holds its own question.
- `--project` ties the job to a project, as when the dialog is opened from it.
- `--setup <SETUP>` reads one model's text in a comparison, `--source <FILE>` one file of the job.
- `--model` chooses the model (the dialog's first choice otherwise), and `--language` the languages
  to answer in (the text's own otherwise).

The text is sent to the model's provider. `--dry-run` prints the estimate and stops; `--name`,
`--ceiling` and `--allow-send` work as for `run`. A transcript too long for the model is refused
before anything is sent: choose another with `--model`. The job is followed to its end as `run`
follows one.

A project's documents screened against a question are
[`projects screen`](command-line-projects.md#screening-documents-projects-screen), and a
pseudonymised copy analysed is
[`projects pseudonyms analyse`](command-line-projects.md#pseudonyms).

## A table of contents' items (`units`)

`units <JOB>` lists a table of contents' **Items**, each article, letter or item as pages of its
document, numbered as the review's list numbers them, and does what that list does. Pages are
written as Kalamu reads them, in reading order: `1, 3-5, 8 (left)`. Nothing is sent.

```bash
kalamu-cli units 5d0b9e13                       # the items, their pages, pages they share
kalamu-cli units 5d0b9e13 seed                  # Make items from the entries, once
kalamu-cli units 5d0b9e13 edit 3 --title "Letter from Kankan" --pages "4-5"
kalamu-cli units 5d0b9e13 add --title "Notice" --pages 9
kalamu-cli units 5d0b9e13 join 4                # item 4 and the one after it
kalamu-cli units 5d0b9e13 split 6 --at 2        # item 6 keeps its first two pages
kalamu-cli units 5d0b9e13 delete 7
kalamu-cli units 5d0b9e13 export items --unit 3 --unit 4
```

- `--source <FILE>` names the job's file when it read several, `--setup <SETUP>` the model when it
  compared several.
- `seed` is **Make items from the entries**: one item per entry of the corrected table of contents,
  with its title, pages and fields; the entries it could not place are named. It works once:
  afterwards the items are yours, and correcting the entries does not change them.
- `edit` is **Correct** (the title, the pages, or both), `add` **Add an item** at the end of the
  list, `join` **Join with the next**, `split` **Split** (the second item starts after the pages the
  first keeps, `--at`), and `delete` **Remove**.
- An item is named by its number in the list, its title or the first characters of its id. A number is
  always a place in the list: when the list has no such place, the command is refused (exit `8`) and
  nothing changes. For a title or an id made of figures, write `title:1957` or `id:3012`.
- `export <FOLDER>` is **Export**: each item's pages as a PDF in the folder, with the list of them
  as an Excel workbook, a CSV and JSON (`<document> units.xlsx`…); every item without `--unit`.
  Files already there are kept and the new ones numbered. Only a PDF's items are cut out for now.

## References in a publication (`references`)

A job with the prompt `references` is **Extract bibliographic references** ([the task](references.md)).
`references <JOB>` lists the works its publications cite, each with its page and why it should be checked, and
does what the review and the job's page do with them. Nothing is sent.

```bash
kalamu-cli run --task analysis --prompt references --bibliography-pages --out bibliographies articles
kalamu-cli references 4c7e12aa
kalamu-cli references 4c7e12aa --to-check --source thesis.pdf
kalamu-cli references 4c7e12aa set traore2004fleuve.1 "title=Le fleuve Niger" "authors=Traoré, M.; Sow, F."
kalamu-cli references 4c7e12aa split sow1997marches.1 --at "Keïta, B. (1998)"
kalamu-cli references 4c7e12aa check traore2004fleuve.1 sow1997marches.1
kalamu-cli references 4c7e12aa export works.bib
```

- A reference is named by its key, the one it has in the files. Correcting it does not change its key. A key
  the job does not have is refused (exit `8`), and nothing changes.
- `--to-check` lists only those to check, and `--left-out` those kept out of the files. `--source <FILE>` keeps
  to one file of the job, and `--setup <SETUP>` names the model when it compared several.
- `set <KEY> <PART=VALUE>…` corrects parts of a reference, by the names its help lists (`title`, `authors`,
  `date`…) or by the column's own. Names are separated by semicolons, and `volume=` empties the volume.
  `put-back <KEY> <PART>…` takes back what the model read.
- `check` is **Mark as checked**, and `leave-out` **Leave out**. `uncheck` and `include` undo them.
- `split <KEY> --at "<WORDS>"` is **Split in two…**, at the words the second begins with. `join <KEY>` is **Join
  to the reference before**, and `separate <KEY>` **Not the same reference**.
- `add "<WORDS>"`, with `--after <KEY>` or `--page <PAGE>`, is **Add a reference**, its words as printed.
  `remove <KEY>` takes out one you added.
- `export <FILE>` is **Export…** on the job's page. The file's ending chooses the format: `.bib`, `.ris`,
  `.json` (CSL JSON), or `.xlsx` for the table alone. The table is written beside the others, as `.xlsx` and
  `.csv`. A table of your own under that name is kept, and the new one numbered.

## A translation against its original (`translation`) {#translation}

`translation <JOB>` lists, page by page, [the passages of a translation to read
again](correct.md#the-passages-to-read-again), each with the original, the translation and a key. It
compares the two texts on this computer: nothing is sent.

```bash
kalamu-cli translation 8d21c5f0
kalamu-cli translation 8d21c5f0 --source rapport-1957.docx
kalamu-cli translation 8d21c5f0 check 4be1a07c 91d3f2aa
kalamu-cli translation 8d21c5f0 export passages.json
```

- `check <KEY>…` is **It is right**, by the keys listed or their first characters: the passage leaves
  the list until its text changes. `uncheck <KEY>…` is **Look at it again**. A key the job does not have
  is refused (exit `8`), and nothing changes.
- `--all` lists the other pages too, with what you found right and what is on the pages you marked as
  reviewed. `--source <FILE>` keeps to one file of the job, and `--setup <SETUP>` names the model when
  it compared several.
- `export <FILE>` is **Save the report…** on the job's page: a `.json` file with every page compared,
  and the passages as an Excel workbook and a CSV beside it. A table of your own under that name is
  kept, and the new one numbered.

## Register checks (`checks`) {#register-checks}

`checks` manages opt-in named check sets and runs pre-export consistency checks locally on a register
job's corrected literal rows, with the same rules and decisions as **Register checks** on the job's
page ([Check register rows before export](analyse.md#register-checks)). Nothing is sent.

```bash
kalamu-cli checks sets save --file parish-checks.json
kalamu-cli checks preview 7b1e0d44 --set "Parish checks"
kalamu-cli checks run 7b1e0d44 --set "Parish checks" --attach
kalamu-cli checks acknowledge 7b1e0d44 9c21ab40 --note "Number 11 skipped in the original ledger"
kalamu-cli checks defer 7b1e0d44 3f8a12e4 --note "Check bound volume"
kalamu-cli checks reopen 7b1e0d44 3f8a12e4
kalamu-cli checks run 7b1e0d44 --export exceptions.json
kalamu-cli checks detach 7b1e0d44
```

- `checks sets` lists saved check sets; `show`, `save --file`, `delete`, `export --to <FILE> <SET>…`
  and `import <FILE>` manage and share them. Changing a saved set's rules or row view bumps its
  version automatically.
- `checks preview <JOB> (--set <SET> | --file <JSON>)` checks column mapping and reports original
  row counts, joined logical entry counts, unread pages and inferred cells before running.
- `checks run <JOB>` runs locally on the job's attached check set (or on `--set` / `--file`), prints
  open findings (or all with `--all`), attaches the set with `--attach`, and writes JSON, `.xlsx`
  and `.csv` exception tables with `--export <FILE>`.
- `acknowledge <JOB> <KEY> --note <TEXT>` requires a non-empty note and keeps the register text
  unchanged; unchanged reruns preserve acknowledgements, while editing a relevant cell or rule
  reopens the finding.

## For QDA software (`qda`)

`qda <JOB> <FILE>` writes an analysis whose fields quote the text for NVivo, MAXQDA or ATLAS.ti, as
**Export as a REFI-QDA project…** does under **For NVivo, MAXQDA or ATLAS.ti** on the job's page
([Exporting and citing](export.md#for-nvivo-maxqda-or-atlasti)). It writes one `.qdpx` file (the
extension is added when the name has another), with each document's text and each quotation as a
passage coded under the analysis, its field and its theme, saying that the model proposed it and
whether you checked it. A document with no answer, or whose file has changed or gone since it was
read, is left out and named with the reason (`left_out`); when none is left, nothing is written
(exit `1`). Nothing is sent.

```bash
kalamu-cli qda 7b1e0d44 interviews-themes.qdpx
```

`--setup <SETUP>` names the model of a comparison when several quote. A job of another task, or a
model whose fields quote nothing, is refused (exit `2`). The whole project's file is
[`projects export qda`](command-line-projects.md#exports).
