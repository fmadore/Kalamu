---
title: Projects from the command line
nav: Projects
lede: Organise a project's documents, save it as one file, search its text by words or by meaning, describe its sources, reconcile its names and write pseudonymised copies, from a terminal.
description: "Organise, search and describe a project from a terminal with kalamu-cli projects: themes, dictionary, pseudonyms, screening and export profiles."
---

[Français](fr/command-line-projects.md)

`kalamu-cli projects` does what the **Projects** page does, with the same code: what you do here
shows in the app, and the other way round ([Projects](projects.md)). What
[the command line](command-line.md) says once holds here: how projects and documents are named,
consent, a project kept on this computer, and costs.

Organising, searching by words, listing a word in context, checking quotations, reused passages, the
timeline, describing, the dictionary and pseudonyms never call a model: they send nothing and cost nothing. Only the search by meaning, a synthesis or a brief across
interviews, the dictionary's proposed merges, a screening, a pipeline run on the documents kept, a
comparison and a pseudonymised copy analysed send anything, and each says what and to whom where it
is described below.

A project, a collection, a memo or a profile is named by its name (any case) or the first
characters of its id, as `projects show` lists them; a document by its title, its file's name or
the first characters of its id.

## Projects and their documents

```bash
kalamu-cli projects                                  # the projects (list --archived for all)
kalamu-cli projects new "Interviews" --description "Bamako, 2024"
kalamu-cli projects show interviews                  # collections, tags, documents, jobs
kalamu-cli projects update interviews --name "Bamako interviews"
kalamu-cli projects archive interviews               # and restore to list it again
kalamu-cli projects delete interviews                # the jobs, results and your files stay
```

`delete` removes the project and how it organised its documents. The original files Kalamu copied
into its data folder when the project was opened from a file are removed with it; files kept
elsewhere are never touched.

### Documents, collections and tags

```bash
kalamu-cli projects add interviews recordings --collection "First visit"   # a folder, or files
kalamu-cli projects document interviews "Interview 3"    # its description and every result
kalamu-cli projects rename-document interviews int3.m4a "Interview 3"
kalamu-cli projects merge-documents interviews int3-copy.m4a "Interview 3"
kalamu-cli projects delete-documents interviews int3-copy.m4a
kalamu-cli projects collections interviews new "First visit"
kalamu-cli projects collections interviews add "First visit" "Interview 3" "Interview 4"
kalamu-cli projects tag interviews Kankan "Interview 3" "Interview 4"
kalamu-cli projects untag interviews Kankan "Interview 4"
kalamu-cli projects rename-tag interviews kankan "Kankan (Guinea)"
kalamu-cli projects decide interviews keep "Interview 3"      # Kept, or set-aside, or clear
```

- `add` takes files and folders, on the command line or
  [in a list](command-line-jobs.md#files-from-a-list) (`--files-from`), which can give each file its title.
  Each file of a folder that Kalamu reads becomes a document, sub-folders
  included, and Kalamu looks there from then on for [what is new](#new-files). A file named that cannot be
  read stops the command before anything is added; one met in a folder is named, and the others are added
  (exit `6`).
- `merge-documents <PROJECT> <FROM> <INTO>` merges the first document into the second, with its
  results, ties, tags and memos, its description for the parts the second leaves empty, and its
  bibliography reference if the second has none. When one job read both files with the same
  set-up, `document`, `search` and `meaning` name each result's file.
- `delete-documents` takes documents out of the project; their jobs, results and files stay.
- `decide <PROJECT> keep|set-aside|clear <DOCUMENTS…>` is **Keep** and **Set aside** on the
  project's page: one decision tag left on each document, *Kept* or *Set aside* in the interface
  language of `settings` (*Gardé* or *Écarté* in French), whatever language an earlier one was
  given in; `clear` takes it off. A quick decision's files are decided many at once by
  [`decide`](command-line-jobs.md#keeping-and-setting-aside-at-a-threshold-decide).
- `collections <PROJECT>` lists the collections; `new`, `rename`, `delete` (its documents stay in
  the project), `add` and `remove` (they stay in the project) change them.

### What is new in its folders (`new-files`) {#new-files}

`new-files` is **Add what is new…** ([Projects](projects.md#add-what-is-new)): it looks in the folders the
project's documents came from, and lists the files Kalamu reads that the project does not hold.

```bash
kalamu-cli projects new-files interviews                       # what is new, folder by folder
kalamu-cli projects new-files interviews add                   # add it all (--collection to file it)
kalamu-cli projects new-files interviews add recordings/day-2  # only what is new in there, or files by name
kalamu-cli projects new-files interviews leave-out noise.wav   # not said to be new again
kalamu-cli projects new-files interviews look D:/fieldwork     # look there too from now on
kalamu-cli projects new-files interviews stop D:/Downloads     # and there no more
```

- `--left-out` lists the files left out too. Name one after `add` to add it after all.
- `add` ends with exit `6` when a file cannot be read: the others are added, and that one is still new.
- `look` is **Look in another folder…**: the folder is looked through with its sub-folders, and all it holds
  that the project does not is new. `look --as-before` is **Look here**, for a folder listed as not looked in:
  only what came since is new.
- `stop` also works on a sub-folder of a folder looked through.
- The command ends with the one that reads the new files as the project's last job on such files read the
  others, with [`run --like`](command-line-jobs.md#like-an-earlier-job).

Nothing is watched between two commands; [`watch`](command-line-jobs.md#watch) does that for
a folder and a pipeline.

### Jobs tied to documents

A job made with `run` on files is not in a project until it is tied to one, as **Add an existing
job** ties it in the app. A job made with `run --project`, on
[the project's documents](command-line-jobs.md#a-projects-documents---project) or on
[files](command-line-jobs.md#files-for-a-project), is tied already.

```bash
kalamu-cli projects link interviews 3f2a91c0 7b1e0d44     # each file to its document, or a new one
kalamu-cli projects attach interviews 3f2a91c0 --plan     # show what would be tied, tie nothing
kalamu-cli projects attach interviews 3f2a91c0 --choose int3.m4a="Interview 3" --choose int9.m4a=skip
kalamu-cli projects detach interviews "Interview 3" 3f2a91c0
kalamu-cli projects prefer interviews "Interview 3" --task audio_transcription --job 3f2a91c0
kalamu-cli projects prefer interviews "Interview 3" --task audio_transcription --none
```

- `link` ties all the jobs named or none.
- `attach` follows Kalamu's proposal for each file: the document added with that very file, the
  one its text came from, or the same file at the same place, otherwise a new document.
  `--choose FILE=DOCUMENT`, `FILE=new` or `FILE=skip` changes one file's.
- `--collection` puts documents in a collection: with `link`, all those of the jobs; with `attach`,
  the new ones.
- `detach` unties a job from a document (`--file` names the job's file when several are tied to
  it); the job and its results stay.
- `prefer` chooses the result a document is read through for a task, with `--setup` when the job
  ran several models; `--none` prefers none.

### Keep a project on this computer

```bash
kalamu-cli projects keep interviews
kalamu-cli projects lift-lock interviews
```

`keep` is **Keep on this computer** ([Projects](projects.md#keep-a-project-on-this-computer)): from
then on the project's documents are read only by engines on this computer, and every command
refuses work that would send them elsewhere (exit `5`), for jobs already tied to it too. A job the
open app is running on them pauses. Nothing is
sent or read again; the `provenance.json` of its results already written is written again to say
so. `lift-lock` is **Lift the lock**.

### A project as one file

`save` writes the project to one file, as **Save to a file…** does, with `--with-originals` to put
the scans and recordings in it; `--plan` only says what it would hold. `open` opens such a file as a
new project, as **Open a project file…** does; `open --check` only checks it, and ends with exit
code `1` when the file is damaged. Both are refused, before anything is written, when the disk has
too little room.

```bash
kalamu-cli projects save interviews interviews.kalamu --with-originals
kalamu-cli projects open interviews.kalamu --check
kalamu-cli projects open interviews.kalamu
kalamu-cli projects find-originals interviews D:/fieldwork --relink
```

`find-originals` is **Find the files…**: it looks through a folder and its sub-folders for the
missing originals by their content, whatever their names, and lists what it found; `--relink` then
points the project's documents and jobs at them. Nothing is moved, copied or changed in the folder.

### Memos

```bash
kalamu-cli projects memos interviews                                      # the memos
kalamu-cli projects memos interviews new --title "Setting" --from note.md --document "Interview 3"
kalamu-cli projects memos interviews new --from note.md --theme "Trade networks"
kalamu-cli projects memos interviews new --memo 5c0a --from note.md       # replace one's title and text
kalamu-cli projects memos interviews delete setting
kalamu-cli projects memos interviews export memos.md                      # as Export memos (.md)…
```

`--from -` reads the memo from the standard input. A memo on a quotation is written in the app.

### Exports

Each of these writes the file named and, beside it, the same table as `.xlsx` and `.csv`, as the app
does. A workbook or CSV of yours already there is never replaced: the table then goes under the next
free name (`name (2).csv`).

```bash
kalamu-cli projects export descriptions interviews inventory.json --collection "First visit"
kalamu-cli projects export descriptions interviews inventory.json --profile "Archive list"
kalamu-cli projects export answers interviews 7b1e0d44 screening.xlsx
kalamu-cli projects export review interviews review.json
kalamu-cli projects export selection interviews 5b1e0d44 selection.json
```

- `descriptions` is **Export descriptions**: every part with where it came from, or the columns of
  an export profile (`--profile`, made in the app or with
  [`profiles`](#export-profiles-profiles)).
- `answers` writes one analysis's answers, a row per document, with your tags (`--setup` when the
  job ran several models).
- `review` writes the review list of the project, a collection (`--collection`) or documents
  (`--document`, repeated): what needs you, the sample, and what you set aside, with your
  decisions.
- `selection` writes what [`projects continue`](#continue) gave a pipeline, as **Export…** does: one row
  for each document of the selection, those left behind included, with your decision, the model's answer,
  the text that was read, and the job and file it became
  ([its columns](../formats.md#the-selection-manifest-kalamu-selection-manifest-version-1)).

`projects export matrix` and `projects export evidence` write the [comparison table](#matrix).

`projects export qda` writes the whole project for NVivo, MAXQDA or ATLAS.ti, as the **Themes**
tab's **Export project (.qdpx)…** does: one REFI-QDA file (`.qdpx` is added when the name has
another extension), with each document's text, its quotations coded under the dictionary's labels,
its description as variables, your memos, and its collections and tags as sets. A document no
analysis read goes in with its text alone, and one that cannot be in the file is named with the
reason (`left_out`). It is written whole, replacing a file of that name, and refused before anything
is written when the disk has too little room. One analysis job alone is written by
[`qda`](command-line-jobs.md#for-qda-software-qda).

```bash
kalamu-cli projects export qda interviews interviews.qdpx
```

### The review list, and a random sample

`sample review <PROJECT> --size <PAGES>` is **Draw at random** in a project's review list: pages
that nothing flags (1 to 1,000), kept with the project for the review and written in
`projects export review`'s list. Nothing is sent.

```bash
kalamu-cli sample review interviews --size 20
kalamu-cli sample review interviews --size 20 --seed 482913 --collection "First visit"
kalamu-cli sample review interviews --remove
```

`--collection` or `--document` (repeated) draws among those documents only. The same seed draws the
same pages from the same documents: note it to cite the sample, or give a seed read in a manifest or
an article to draw them again (six digits at most). `--remove` is **Remove the sample**.

## Searching a project

These do what a project's **Search** tab does, on the same index and vectors: a search made here
shows the same passages in the app ([Search a project](search.md)).

### By words (`projects search`)

`projects search` finds every passage that holds your words, in the text as you corrected it;
capitals, accents, Arabic vowel marks and the way a letter is drawn (`XIXᵉ` for `XIXe`) are ignored.
`OR` between two words or phrases makes them alternatives. Nothing is sent: the search runs on this
computer.

```bash
kalamu-cli projects search interviews "Friday prayer"
kalamu-cli projects search interviews Kankan market --mode near --near 5
kalamu-cli projects search interviews "mission catholique" OR "mission protestante" --collection "First visit"
kalamu-cli projects search interviews imam --task analysis --generated --review not-reviewed --all-results
```

- `--mode` is **Find**: `phrase` (**The exact phrase**, the default), `all-words` (**All these
  words**) or `near` (**These words near each other**, at most `--near` words apart, 10 by
  default).
- `--collection`, `--tag`, `--task` and `--review` (`any`, `reviewed`, `not-reviewed`) narrow what is
  searched. `--all-results` searches **Every reading** rather than **The preferred one, where
  chosen**; `--generated` is **Also search what models wrote about them: analyses and tables of
  contents**.
- Each match is listed under its document and result. A last line says how many documents were
  searched and how many have nothing read yet, so that finding nothing is not taken for absence.

```bash
kalamu-cli projects prepare-search interviews   # prepare the text before the first search
kalamu-cli projects rebuild-search-index        # empty the index of every project
```

`prepare-search` prepares a project's text ahead of its first search, which would otherwise do it.
`rebuild-search-index` is **Prepare the text again**: the search's copy of your text, for every
project, is emptied and made again from your results and corrections at the next search. Nothing is
lost.

### A word in context (`projects concordance`)

`projects concordance` lists every place a word stands with the words around it, then how often it
occurs by document, by year and by decade, as **Words in context** does
([A word in context](search.md#a-word-in-context)). Nothing is sent.

```bash
kalamu-cli projects concordance interviews "imam*" --context 10 --order after
kalamu-cli projects concordance interviews Kankan market --near 5 --collection "First visit"
kalamu-cli projects concordance interviews laïcité --export laicite.xlsx --export-counts by-document.xlsx
```

- `--near`, `--any-accent`, `--case` and `--old-spelling` are the screen's **Options**. `--order` is
  `document`, `before`, `after` or `found`. `--limit` (100 by default) is how many lines are listed;
  every occurrence is counted.
- `--collection`, `--tag`, `--from`, `--to`, `--task` and `--review` say which texts are read. The two
  dates are written as in a description (`1957`, `"March 1957"`, `1957-03-12`); a document with none
  that can be read is then left out, and counted.
- `--export` writes every line, and `--export-counts` the counts by document, each as a workbook with
  a CSV beside it. With `--json`, the last line also carries the counts by year and by decade and the
  words often beside it.

### Quotations (`projects quotation`, `projects check-draft`)

`projects quotation` looks for one quotation, and `projects check-draft` for every one of a Word,
LibreOffice or RTF draft (`.docx`, `.odt`, `.rtf`), which is only read. Each is said to be exact, close, different or not
found, with its place and the words that differ
([Check your quotations](search.md#check-your-quotations)). Nothing is sent.

```bash
kalamu-cli projects quotation interviews "the market of Kankan was closed [...] that year"
kalamu-cli projects check-draft interviews chapter-2.docx --export chapter-2-quotations.xlsx
```

`--export` writes a workbook, a CSV and a Word report. The exit code is 0 whatever the verdicts: a
script reads them from `--json`.

### Reused passages (`projects reuse`)

`projects reuse` lists the passages a document shares with the others, as **Reused passages** does
([Reprints and reused passages](search.md#reprints-and-reused-passages)), and keeps what you say of
each. Nothing is sent.

```bash
kalamu-cli projects reuse press find "Bulletin 12"
kalamu-cli projects reuse press find "Bulletin 12" --from 1957 --to 1960 --export bulletin-12.xlsx
kalamu-cli projects reuse press find "Bulletin 12" --passage "the delegation left Kankan on Friday morning"
kalamu-cli projects reuse press decide "Bulletin 12" 4f0c2a91b7de likely-reuse --note "same communiqué"
kalamu-cli projects reuse press decisions --export decisions.xlsx
```

- `find` lists 20 passages (`--limit`) and counts them all, each with the words that differ and the
  code `decide` takes. `--least` is **Fewest words in common**, 8 at the least. The options of the
  concordance say which documents are read.
- `decide` takes the options `find` was given, that code, and `likely-reuse`, `boilerplate`,
  `unrelated`, `undecided` or `clear`, which takes back what was said.
- `decisions` lists all you said, and what was said of a text that has changed since.
- `--export` writes a workbook with a CSV beside it.

### The timeline (`projects timeline`)

`projects timeline` counts the documents by the date in their descriptions, by year or with
`--decades`, and says how many are undated ([The timeline](projects.md#the-timeline)). Nothing is
sent.

```bash
kalamu-cli projects timeline interviews
kalamu-cli projects timeline interviews --collection "First visit" --tag market --decades --export years.xlsx
```

`--collection` and `--tag` may be given several times, five groups in all.

### Which model read best (`projects models`) {#models}

`projects models` is **Models**: every model that read the project's documents, with its error rates on
the pages you corrected or reviewed, what a page cost, and each two of them on the pages both read
([The models of a project](review.md#the-models-of-a-project)). Nothing is sent.

```bash
kalamu-cli projects models interviews
kalamu-cli projects models interviews --collection Letters --task text_extraction --export models.xlsx
```

`--collection` and `--tag` take the documents of one collection or one tag. `--task` keeps one table:
`text_extraction`, `audio_transcription` or `text_correction`.

### By meaning (`projects meaning`)

`projects meaning` is the **Search by** › **Meaning** set-up and search
([Search by meaning, and the map](search.md#search-by-meaning-and-the-map)). A model turns each
passage of the project into numbers once, when you prepare the text, and then each question you ask.

```bash
kalamu-cli projects meaning interviews                                   # models, the one chosen, what preparing costs
kalamu-cli projects meaning interviews choose openai/text-embedding-3-small   # nothing sent
kalamu-cli projects meaning interviews prepare --allow-send              # Prepare the text, followed to the end
kalamu-cli projects meaning interviews prepare --media                   # Prepare images, audio & video locally
kalamu-cli projects meaning interviews ask "quarrels over who leads the prayer" --allow-send
kalamu-cli projects meaning interviews ask "crowd outside a mosque" --media
kalamu-cli projects meaning interviews neighbours "Interview 3"           # the documents nearest to one
kalamu-cli projects meaning interviews remove openai/text-embedding-3-small --yes
```

- `choose <MODEL>` makes a model the project's; nothing is sent.
- `prepare` is **Prepare the text** (or **Update**, **Continue**): it embeds what is not prepared
  yet and follows the preparation to its end. With `--media`, it prepares images, PDF pages, audio
  windows and video frames locally with EmbeddingGemma 2's optional multimodal projector.
  <kbd>Ctrl</kbd>+<kbd>C</kbd> is **Pause** after the
  batch in flight (exit `130`), pressed again **Cancel**; what was embedded is kept either way, and
  `prepare` goes on from there.
- `ask <QUESTION>` takes the filters of `search` (`--collection`, `--tag`, `--task`, `--review`,
  `--all-results`), plus `--media` (**Include images, audio & video**) to search prepared images,
  audio and video alongside text.
- `neighbours <DOCUMENT>` lists the documents most like one.
- `remove <MODEL>` is **Remove**: the numbers one model made of the project are deleted, and
  preparing the text again with it would send it again (`--dimensions` names the length of vector
  when the project holds the model at several). It asks first, or takes `--yes`.
- The map of the documents is a screen, in the app only.

**What it sends.** With a model of a company or a server on the network, the project's text is sent
there when you prepare it, then each question when you ask. A model on this computer sends nothing.
The app asks once per project before sending its text (**Agree to send it**) and keeps your answer;
`kalamu-cli` never keeps it: `--allow-send`, or a `y` at a terminal, agrees for that run only. A
project kept on this computer is refused any model that would send its text (exit `5`).

**An answer from the passages.** `ask --answer-with <MODEL>` then does **Write an answer from these
passages** with that model ([An answer from the passages found](search.md#an-answer-from-the-passages-found)):
the passages found are sent to it, its estimate is printed first, then the answer, each sentence with
the passages it rests on; only what Kalamu could check word for word is shown. `--estimate` stops
after the estimate, but the question is still searched, and so still sent to the search's model when
that model is not on this computer.

```bash
kalamu-cli projects meaning interviews ask "who leads the prayer" --answer-with gemini/gemini-helium --estimate --allow-send
kalamu-cli projects meaning interviews ask "who leads the prayer" --answer-with gemini/gemini-helium --allow-send
```

### Themes across interviews (`projects themes`)

`projects themes` lists the **Themes** tab's matrix: each theme with the interviews that raise it
and its quotations, then the guide's themes absent from some interviews
([Themes across interviews](themes.md)).

```bash
kalamu-cli projects themes interviews
kalamu-cli projects themes interviews export-matrix matrix.xlsx          # Export matrix…
kalamu-cli projects themes interviews export-quotations trade.xlsx --theme "Trade networks"
kalamu-cli projects themes interviews synthesise "Trade networks" --model gemini/gemini-helium --estimate
kalamu-cli projects themes interviews synthesise "Trade networks" --model gemini/gemini-helium --counter-reading --allow-send
kalamu-cli projects themes interviews next-interview --model gemini/gemini-helium \
    --question "How did trade change?" --guide guide.txt --lead "the caravans" --allow-send
```

- `export-matrix` and `export-quotations` write a workbook with a CSV beside it, as **Export
  matrix…** and **Export quotations…** do (`--theme` for one theme's quotations). Nothing is sent.
- `synthesise <THEME>` is **Synthesise across interviews…** then **Generate verified synthesis**:
  every quotation of the theme is sent to the model, which writes a synthesis whose quotations
  Kalamu checks word for word. `--counter-reading` is **Contrast and check tensions
  (counter-reading)**.
- `next-interview` is **Prepare next interview…** then **Generate preparation brief**: the themes
  covered, the guide's themes no interview raised, and what you add are sent to the model:
  `--question` (**Research question (optional)**), `--guide FILE` (**Interview guide (one theme per
  line)**, `-` for the standard input) and `--lead`, repeated (**Unexplored leads or field notes
  (one per line)**).

Both print their estimate first, and `--estimate` stops there. They are refused for a project kept
on this computer unless the model is on it (exit `5`), need your consent to send to the model's
provider (`--allow-send` for the run, exit `4` otherwise), stop at **Stop all work in a month at
(USD)**, and are kept: asking the same again shows the same answer at no cost. `--language` names
the language to write in, by its name or code. Without it, the answer is written in the language the
app writes it in, its **Language of the interface** (**Settings › General**): English or Français,
and for **Same as the system**, the first of this computer's languages that Kalamu has, else
English. So the same synthesis or brief asked in the app and here is paid for once.

## Describing sources

### A document's description (`projects describe`)

`projects describe` shows a document's **Source and fieldwork description**, or, with `--shared`,
the parts its project's documents share (**Shared by its documents**), which a document's own
replace ([Describe your sources](describe-sources.md)). `--set PART=VALUE` writes a
part and `--clear PART` empties one, each repeated; the other parts stay as they were. The
provenance of results already written is written again, as **Save description** does.

```bash
kalamu-cli projects describe interviews "Interview 3"                          # show it
kalamu-cli projects describe interviews "Interview 3" --set site=Kankan --set interview_number=3
kalamu-cli projects describe interviews "Interview 3" --clear interpreter
kalamu-cli projects describe interviews --shared --set repository="Archives nationales"
```

The parts are named as follows, in the app's order: `repository` (**Repository**), `fonds` (**Fonds
or collection**), `series` (**Series**), `file` (**Box or folder**), `shelfmark` (**Shelfmark or
call number**), `creator` (**Creator**), `date` (**Date**), `url` (**Web address**), `citation`
(**Citation**), `rights` (**Rights**), `interlocutor` (**Interlocutor (or pseudonym)**),
`interlocutor_role` (**Social position or role**), `site` (**Field site**), `setting` (**Setting and
conditions**), `interview_languages` (**Languages spoken**), `interpreter` (**Interpreter**),
`consent` (**Consent and access**) and `interview_number` (**Interview number**).

### Descriptions from a bibliography file (`projects references`)

`projects references` is **Fill descriptions from Zotero**
([Fill descriptions from Zotero](describe-sources.md#fill-descriptions-from-zotero)): a BibTeX, RIS or CSL
JSON file exported from Zotero is read on this computer and matched to the project's documents, by
an attachment's file name, then by title. Nothing is sent.

```bash
kalamu-cli projects references interviews read zotero.bib                       # what would change; nothing written
kalamu-cli projects references interviews fill zotero.bib --undo-file filled.json
kalamu-cli projects references interviews fill zotero.bib --undo-file filled.json --document "Interview 3"
kalamu-cli projects references interviews unfill filled.json                    # Undo
kalamu-cli projects references interviews forget "Interview 3"                  # Forget this reference
```

- `read` lists each match with what it would fill, part by part (a part you already wrote is
  **Kept: yours**), then the documents that fit several references (describe those one by one),
  the documents and references left alone, and the entries that could not be read. Nothing is
  written.
- `fill` fills every match that changes something, or only those of the documents named with
  `--document`, as the ticked matches of **Fill N descriptions**. A part a document already has is
  never overwritten, and its title only while it is still the name Kalamu gave it. What was written
  is kept in the file `--undo-file` names (a JSON list of documents and the parts written, nothing
  else), so that `unfill` can take it back.
  Each document filled also keeps its reference whole, with its citation key, which
  `projects export` then writes in a `citation_key` column.
- `unfill` is **Undo**, at any later time: it takes out what that fill wrote, except what you have
  changed since.
- `forget` takes the reference kept off one document, its description left as it is.

## The dictionary and pseudonyms

These do what a project's **Dictionary** and its **Pseudonyms** do
([The dictionary](dictionary.md)). Only `dictionary propose` and `pseudonyms analyse`
send anything.

### The dictionary (`projects dictionary`)

`projects dictionary` lists the names the project's analyses listed, field by field (a list field
such as *People*), each row with the documents that name it, how many of the results that read them
listed it (**Listed by**), and whether it is reviewed, kept apart, alike another or given a
replacement. A row is named by its label (any case), one of its spellings, or the first characters
of its entry's id; a field by its key or label, with `--field` when the project has more than one.

```bash
kalamu-cli projects dictionary interviews                                       # every field and row
kalamu-cli projects dictionary interviews list --field people --to-review --collection "First visit"
kalamu-cli projects dictionary interviews evidence "Moussa Traoré"              # Where it was found
kalamu-cli projects dictionary interviews merge "Moussa Traoré" "M. Traoré" --label "Moussa Traoré"
kalamu-cli projects dictionary interviews relabel "Moussa Traoré" "Moussa Traoré (imam)"
kalamu-cli projects dictionary interviews split "Moussa Traoré (imam)" "M. Traoré"
kalamu-cli projects dictionary interviews reviewed "Fatou Sow" "Kankan"         # --undo: Mark to review
kalamu-cli projects dictionary interviews apart "Oumar Tall" "Omar Tall"        # --undo withdraws it
kalamu-cli projects dictionary interviews translate "Haute-Volta" "Upper Volta" --into en   # --none takes it away
kalamu-cli projects dictionary interviews glossary --into en --out glossary.txt
kalamu-cli projects dictionary interviews export "Interviews dictionary.json"
```

- `merge` is **Merge into one entry**: the rows become one entry under `--label` (**Label of the
  entry**; the first row's label when not given), marked reviewed. Rows you kept apart are refused.
- `split` takes spellings out of an entry (**Take “…” out of this entry**); taking them all undoes a
  merge. `relabel` is **Rename**. `reviewed` is **Mark reviewed**, `--undo` **Mark to review**.
  `apart` is **Keep apart**, `--undo` **No longer keep apart from …**.
- `translate` gives a row its translation into a language, as **Translations** in its details does.
  `glossary` writes those of one language as the text `run --glossary` reads
  ([A job without a pipeline](command-line-jobs.md#a-job-without-a-pipeline)), or prints it
  without `--out`.
- `export` is **Export**: the entries as JSON, with every spelling and its entry as a workbook and a
  CSV beside it. The replacements are not in it.

### Proposed merges (`dictionary propose`)

`dictionary propose` is **Ask a model to propose merges**: a field's rows, with their spellings, the
titles of up to three documents naming each and the pairs you kept apart, are sent to the model as
an analysis job of its own, named *Dictionary: merges in …*, whose cost and answers are among the
jobs. Nothing is merged until you accept a proposal.

```bash
kalamu-cli projects dictionary interviews propose --field people --model gemini/gemini-helium --estimate
kalamu-cli projects dictionary interviews propose --field people --model gemini/gemini-helium --allow-send --ceiling 1
kalamu-cli projects dictionary interviews proposals                             # requests and proposals
kalamu-cli projects dictionary interviews proposals accept 3e9a0c1f --label "Moussa Traoré" --leave-out "Traoré"
kalamu-cli projects dictionary interviews proposals dismiss 3e9a0c1f            # Turn down; --undo: Take back
kalamu-cli projects dictionary interviews proposals forget 6b2d                 # Forget: the job stays
```

- `propose` prints its estimate first, and `--estimate` stops there. It is refused for a project
  kept on this computer unless the model is on it (exit `5`), needs your consent to send to the
  model's provider (`--allow-send` for this run, exit `4` otherwise), and follows the job to its end
  as `run` does: `--ceiling` is the job's ceiling, **Stop all work in a month at (USD)** applies,
  and <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses it (`resume` goes on). `--pace economy` is **Cheaper
  mode**, where the provider has a batch service. `--collection` compares only the rows a
  collection's documents list.
- `proposals` lists the requests (how many groups were answered, proposals open) and each proposal
  with a short reference, its label, the model's certainty (**Certain**, **Likely**, **Possible**:
  not a probability) and its reason. `accept` merges its rows, as **Merge** does, under its label or
  `--label`, leaving out the rows named with `--leave-out`.

### Pseudonyms

`projects pseudonyms` lists the rows given a replacement (**Replace with**)
([Pseudonyms](dictionary.md#pseudonyms)).

```bash
kalamu-cli projects pseudonyms interviews                                       # the replacements
kalamu-cli projects pseudonyms interviews suggest Person                        # Suggest: "Person 3"
kalamu-cli projects pseudonyms interviews set "Moussa Traoré" "Person 3"        # --none: Remove the replacement
kalamu-cli projects pseudonyms interviews copy "Interview 3"                    # the copy's text
kalamu-cli projects pseudonyms interviews copy "Interview 3" --names            # each name found, numbered
kalamu-cli projects pseudonyms interviews also "Moussa Traoré" "Traoré"         # Replace with Person 3, the surname on its own too
kalamu-cli projects pseudonyms interviews leave "Interview 3" 4                 # name 4 left as written; --undo
kalamu-cli projects pseudonyms interviews export "Interview 3" "Interview 3 (pseudonymised).txt"
kalamu-cli projects pseudonyms interviews table "Interviews replacement table.xlsx"
```

- `set` gives a row its **Replacement**; every spelling gathered in the entry is replaced, and its
  label too. A replacement that is one of those spellings is refused. `suggest` gives the kind named
  and the next free number; nothing is sent.
- `copy` is **Show the pseudonymised copy**: made from the text the project reads the document in
  (the reading you preferred, your corrections and the speakers' names included), printed, and
  never stored. A document read more than once with no reading preferred is refused until you choose
  one (`projects prefer`). `--names` lists each name found with its number, where it stands and what
  replaces it. After either come the words of a replaced name still in the copy on their own
  (**Parts of a replaced name still in the copy**).
- `also` is **Replace with …** beside such a word: it becomes a spelling of the row, for every
  document of the project. `dictionary split` takes it out again.
- `leave` is clicking a marked name: it leaves the names numbered as written at that place
  (`--undo` replaces them again). Kalamu keeps the choice for that text only, as the app does.
- `export` is **Export the pseudonymised copy…**: a UTF-8 text file holding the copy's text and
  nothing else (no `provenance.json`, which would name the original). The copy written is the one
  made at that moment. To be sure it is the one you read, give it the fingerprints `copy --json`
  printed (`--shown` for `text_sha256`, `--made-with` for `made_with`): it is then refused, as the
  app refuses it, once the text or the dictionary has changed since. `leave` takes `--shown` too.
- `table` is **Save the replacement table…**: a workbook with a CSV beside it, linking every
  pseudonym to the real name. Keep it apart from the copies you share.

The replacements and the names left as written are kept in the job database of Kalamu's data
folder on this computer, beside the dictionary's entries but never in the dictionary's export, a
project saved to a file or a pseudonymised copy. They leave it only in the files `table` writes.
The copy itself is written only where `export` is told to. **A pseudonymised copy is not
anonymous**: Kalamu replaces only the names you gave a replacement, where the text writes them as
the dictionary does. Read the whole copy before you share it.

`analyse <DOCUMENT>` is **Analyse this pseudonymised copy…**: the copy, as `copy` shows it, is
frozen as a text of its own and only that text is sent, under the document's title with its names
replaced, then analysed as
[`interview`](command-line-jobs.md#analysing-an-interview-interview) analyses a transcript, with its
options (`--question`, `--theme`, `--prompt`, `--counter-reading`, `--model`, `--language`,
`--name`, `--dry-run`, `--allow-send`, `--ceiling`). `--check-identifiers` is **Check for indirect
identifiers…**. `--shown` and `--made-with` work as for `export`. The job is tied to the project.

```bash
kalamu-cli projects pseudonyms interviews analyse "Interview 3" --question "Credit between traders"
kalamu-cli projects pseudonyms interviews analyse "Interview 3" --check-identifiers --dry-run
```

## Screening documents (`projects screen`)

`projects screen <PROJECT> [DOCUMENT]...` is **Which of these documents speak of my question?** on
the documents named, or on all of the project's. Each is read in its text as you corrected it (your
preferred reading) and answered relevant, not relevant or unsure, with the passages that show it.
`--question` is **Your research question**. The job is tied to the project, and its answers filter
the project's documents in the app.

```bash
kalamu-cli projects screen interviews --question "What the market women asked of the town council"
kalamu-cli projects screen interviews "Interview 3" "Interview 7" --question "Land disputes" --dry-run
```

A document with no text yet, read more than once with no reading preferred, or too long for the
model is left out and named, as the dialog leaves it out. The texts are sent to the model's
provider; `--model`, `--language` (the languages to answer in), `--name`, `--ceiling`,
`--allow-send` and `--dry-run` work as for [`interview`](command-line-jobs.md#analysing-an-interview-interview),
and a project kept on this computer is refused before anything else (exit `5`). The job is followed
to its end as `run` follows one.

## Continuing with the documents kept (`projects continue`) {#continue}

`projects continue <PROJECT> --pipeline <NAME>` is **Continue with the reviewed selection**
([Projects](projects.md#continue-with-what-you-kept)): it gives a saved pipeline the documents you
kept. It takes two commands. The first shows the selection, the second goes on with exactly what was
shown.

```bash
kalamu-cli projects continue reports --pipeline "Themes of the reports"
kalamu-cli projects continue reports --pipeline "Themes of the reports" --approve 3f9c02ab71de --ceiling 10
kalamu-cli projects continued reports                 # what went on before
kalamu-cli projects continued reports 5b1e0d44        # one selection, document by document
```

The first lists every document under what becomes of it, as the page does, with whose decision it
carries and what the model answered. The estimate, the providers and what changed since the last
selection follow, then a code. Nothing is made and nothing is sent.

`--approve <CODE>` works the selection out again. If it is still the one the code was given for, it
becomes a job, tied to the project and followed to its end as `run` follows one. If anything changed
(a tag, a correction, the pipeline), it is shown again with a new code, nothing is made, and the
command ends with exit `9`.

- `--collection <NAME>`: that collection's documents only.
- `--read texts` or `--read files`: what the pipeline is given of each document, its text as you
  corrected it or the file itself. The texts, for a pipeline that reads texts.
- `--question <QUESTION>`: the question whose answers stand beside your decisions, by its words or by
  the job that asked it; `none` for none.
- `--document <DOCUMENT>`, `--lacking` and `--outdated`: these documents only, or those the
  [comparison table](#matrix) says are left to read or were read under an earlier prompt.
- `--leave-behind`: go on without the documents kept that cannot be read, or that were read several
  times with no reading preferred (`projects prefer` chooses one). Without it they stop the command
  (exit `2`).
- `--again`: give again the documents an earlier selection gave the same pipeline, unchanged since.
- `--name`, `--out`, `--ceiling` and `--allow-send` work as for [`run`](command-line-jobs.md#running-a-job-run).

Give both commands the same options, since the code stands for what they show. A pipeline that would
send the documents of a project kept on this computer is refused (exit `5`).

`continued` lists what went on, the last selection first; name one, by the first characters of its id or
of its job's, to see its documents as they were that day. `status` names the selection a job was made
from.

## Comparing documents side by side (`projects matrix`) {#matrix}

`projects matrix <PROJECT>` is **Comparison table**
([Projects](projects.md#compare-documents-side-by-side)): what the project's analyses answered of each
document, and what became of those they did not read. It reads what is stored. No model is called.

```bash
kalamu-cli projects matrix mosques                    # what became of each document
kalamu-cli projects matrix mosques --with-answers     # its answers too, with their passages
kalamu-cli projects matrix mosques --answer "Sources and data/Kind=Archives" \
  --answer "Sources and data/Role=Used by the authors"
kalamu-cli projects export matrix mosques comparison.xlsx --order year
kalamu-cli projects export evidence mosques passages.xlsx
```

It starts with the analyses of these documents, each with how many it read, and, for the one shown, its
readings and its columns. A document follows on each line.

- `--collection`, `--tag`, `--decision` (`kept`, `set-aside`, `undecided` or `all`): which documents. Those
  kept, or all of them where none is.
- `--analysis <ANALYSIS>`, repeated for several: the analysis that read the most otherwise.
- `--reading <READING>`: the reading that counts where a document was read several times. `projects prefer`
  chooses for one document.
- `--column` or `--without-column <COLUMN>`, repeated: which columns, by their labels.
- `--words <WORDS>`, `--state <STATE>` and `--answer <COLUMN>=<VALUE>` narrow the rows. In a column that
  quotes its text, `<COLUMN>/<FIELD>=<VALUE>` asks what one entry says, and several asked of that column are
  looked for in the same entry. Nothing after the `=` finds the documents without an answer.
- `--order title`, `author` or `year`.

`projects export matrix` and `projects export evidence` write the two files of the table's **Export**
menu, with the same options, so a filtered table can be written again later. `--profile <NAME>` gives the
documents the columns of an [export profile](#export-profiles-profiles) instead.
[What each column holds](../formats.md#the-comparison-table).

To read what is missing, `projects continue` takes `--lacking` (the documents that the pipeline's questions
have not been asked of, or that changed since), `--outdated` (those read under an earlier prompt), or
`--document`, repeated, for documents you name:

```bash
kalamu-cli projects continue mosques --pipeline "Literature review" --lacking
```

## Comparing chosen documents (`projects compare`)

`projects compare <PROJECT> <DOCUMENT>...` says whether documents chosen together on a project's
page can be compared with another model, and from which job: they must all have been read by one
job, with a reading preferred where there are several (`projects prefer`). With `--model` (and
`--prompt`, `--reasoning`), the comparison is made on them and followed, as
[`compare with`](command-line-jobs.md#another-model-on-a-finished-job-compare-with) makes it, with
its `--estimate`, `--name`, `--ceiling` and `--allow-send`.

```bash
kalamu-cli projects compare interviews "Interview 3" "Interview 7"
kalamu-cli projects compare interviews "Interview 3" "Interview 7" --model gemini-4-carbon --estimate
```

## Export profiles (`profiles`)

An export profile is the columns **Export descriptions** writes, in your order and under your
headings, saved in the app's **Export descriptions** window and kept for every project. `profiles`
uses the same profiles: one made here is offered in the app, and the other way round.
`projects export descriptions --profile` writes with one.

```bash
kalamu-cli profiles                                   # the profiles
kalamu-cli profiles new "Archive list" --from dublin-core   # or --from every (the default)
kalamu-cli profiles show "Archive list" --json > list.json  # the profile as a file
kalamu-cli profiles check list.json                   # what keeps it from being saved, if anything
kalamu-cli profiles save list.json --replace          # saved back over itself
kalamu-cli profiles fields interviews                 # the fields a project's analyses answered
kalamu-cli profiles duplicate "Archive list" --name "Catalogue import"
kalamu-cli profiles share "Archive list" archive-list --fixed-texts
kalamu-cli profiles import archive-list.json
kalamu-cli profiles delete "Catalogue import"
```

- `new` makes a profile from the columns a new one starts with, as **New profile** does: **From
  every column** (`--from every`) or **From Dublin Core terms** (`--from dublin-core`), and saves it.
  A name already used asks for `--replace`.
- `show --json` writes the profile itself. Change its columns in a text editor, then `save` it back
  (`--replace` to save over the profile of its name or id, `-` to read the standard input). `save`
  takes a shared file too, and a profile written by hand needs no `id`. Each column is a `heading`
  and a `value`: `{"kind": "title"}`, `{"kind": "part", "field": "creator"}`,
  `{"kind": "fixed", "text": "Fonds Diallo"}`, `{"kind": "text", "task": "text_extraction"}`,
  `{"kind": "answer", "key": "people"}`, `{"kind": "labelled", "key": "people"}` (under the
  dictionary's labels) and the others the app offers. `list_separator`, `missing` and `join_lines`
  are **Between the items of a list**, **What an empty cell holds** and **Line breaks inside a value
  made a space**.
- `check` and `save` refuse a profile as **Save profile** does (no name, no columns, a heading
  missing or used twice, a value Kalamu cannot give), naming the column at fault (exit `2`).
- `fields <PROJECT>` lists the fields the project's analyses answered, by key: what an `answer` or
  `labelled` column names.
- `share` is **Share…**: a file another Kalamu imports (`.json` is added), its fixed texts left
  empty unless `--fixed-texts`, since they may belong to one project; a file already there asks for
  `--replace`. `import` is **Import a profile…**, under a name not yet taken. `delete` asks first, or
  takes `--yes`; files already exported stay as they are.
