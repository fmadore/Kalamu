Kalamu 2.4.0 follows a literature review from the first screening to the bibliography: **answers with
the passages that show them**, **a comparison table**, and **the works a publication cites**, ready for
Zotero. It finds **articles reprinted across a project**, takes in **transcripts you already have**, and
works offline on **recordings and texts in African languages**.

It also corrects faults of 2.3.0 that may have touched your files: read *If you used 2.3.0* first. For
what 2.3.0 brought, see the [2.3.0 release](https://github.com/fmadore/Kalamu/releases/tag/v2.3.0).

## If you used 2.3.0

| What went wrong | What to do |
| --- | --- |
| **A document kept on this computer could leave it.** When it was in another project too, that one could send its text to a model online: for a synthesis, an interview brief, an answer from a search, names to merge, or the search by meaning | Nothing: Kalamu now refuses, and names the project that keeps the document. What was sent cannot be called back |
| **A job could start without its ceiling.** *Stop at (USD)*, once typed, went back to its default when you left New job, for Settings say, and came back | On the page of a job still under way, look for *Pauses at …, its ceiling*. If it is not there, the job has none |
| **A corrected transcript lost its times and its speakers.** One corrected word took its whole part out of the subtitles, and the speakers' names out of the other files | Export those transcripts again |
| **Sentences are missing from a recording made too low**, transcribed offline | Transcribe it again in a new job, with the same model. Only the parts with ten seconds or more without a word are heard again |
| **Gemini Transcribe 1 left minutes out of a long recording**, when speakers were not labelled | Transcribe it again in a new job, with the same settings. The parts that have one time for several minutes are paid for again |
| **A PDF's own text was misread** before it was corrected or translated: words run together, Arabic from its last letter to its first | Open those jobs. Where the text is wrong, start a new one, which is paid for |

## What is new since 2.3.0

### A literature review, from the screening to the bibliography

([#683](https://github.com/fmadore/Kalamu/pull/683))

- **Answers with the passages that show them.** *Answer with supporting passages* is a new kind of answer
  in your own analyses. Kalamu looks for each quotation in the text, gives its page, and sets apart an
  answer that no passage supports
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-answers-with-their-passages.md)).
- **What you kept goes on to the next step.** *Reviewed selection*, in a project, gives the documents you
  kept to a saved pipeline. You first see what will be read, what it costs and where it is sent. The record
  of what went on stays with the project, and next month only what is new or changed is read
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-a-pipeline-on-a-reviewed-selection.md)).
- **Comparison table**, in a project: a row for each document, a column for each question, and from every
  answer a way back to the author's own words. Nothing is sent
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-a-literature-review-matrix.md)).
- **Extract bibliographic references**, in New job: the works that an article, a book or a thesis cites.
  You check each beside its page, then write them all in one file for Zotero, EndNote or LaTeX (RIS,
  BibTeX, CSL JSON). Nothing is looked up, and nothing is completed
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-the-works-a-publication-cites.md)).

### In your projects

- **Reused passages.** Choose an article, and see what it shares with the others, word for word or nearly: a
  reprint, an abridgement, a communiqué that several papers carried. You say what each one is. Kalamu never
  says who took from whom. Among 7,582 press articles, half of the searches took 1.4 seconds or less
  ([#693](https://github.com/fmadore/Kalamu/pull/693),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-30-reprints-and-reused-passages.md)).
- **Models** says which model made fewer errors on the pages you corrected, and what a page cost with each
  ([#685](https://github.com/fmadore/Kalamu/pull/685),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-which-model-reads-a-project-best.md)).
- **What is new in the folders** your documents came from is said when you open the project. You add it, or
  not ([#683](https://github.com/fmadore/Kalamu/pull/683),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-what-is-new-in-a-projects-folders.md)).
- **Sort and decide** takes several questions at once: the letters, say, but only those written by hand.
  Each question has its own thresholds
  ([#695](https://github.com/fmadore/Kalamu/pull/695),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-30-screening-from-a-script.md)).
- **Names that sound alike**, such as *Aboubacar Cissé* and *Aboubakar Cissé*, are among the dictionary's
  *Possible variants* ([#695](https://github.com/fmadore/Kalamu/pull/695),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-30-names-that-sound-alike.md)).
- **Words in context** and **Quotations** can be limited to some years
  ([#693](https://github.com/fmadore/Kalamu/pull/693)).

### Recordings and transcripts

- **Import a transcript…** takes the subtitle files (SRT, WebVTT) of Live Translation, an archive or a
  colleague, with their recording if you have it. No model reads them and nothing is sent. You then
  correct, translate, analyse and quote them like any other transcript
  ([#689](https://github.com/fmadore/Kalamu/pull/689),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-subtitle-files-imported-as-transcripts.md)).
- **Recordings in African languages, offline.** Meta's **Omnilingual ASR 1B** (1.0 GB) writes a draft to
  correct, without capitals or punctuation. In Kalamu's trials, 13% of the words were wrong in Swahili, a
  quarter to a third in Hausa, Shona and Wolof, two in five in Yoruba, Igbo and Dioula, and two in three or
  more in Fon, Bambara and Baoulé. Mooré is among its languages, but was not tried
  ([#689](https://github.com/fmadore/Kalamu/pull/689),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-omnilingual-asr-for-african-speech.md)).
- **Where a transcript has no words for a minute or more**, with any model, the review says so: *No words
  from 00:22:02 to 00:25:10*. It may be silence, or speech left out: listen
  ([#690](https://github.com/fmadore/Kalamu/pull/690),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-minutes-a-model-leaves-out.md)).
- **Speaker labels** made on your computer take half the time: 74 seconds instead of 152 for twenty minutes
  of talk ([#694](https://github.com/fmadore/Kalamu/pull/694),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-30-speaker-labels-by-rten.md)).

### Texts and translations

- **Texts in African languages, offline.** Sunbird AI's **Sunflower 9B** (5.7 GB, for a computer with 16 GB
  of memory) translates between English and 67 of them. It knows neither Mooré, Dioula nor Fon. Details can
  be wrong in good English: have a sample checked
  ([#691](https://github.com/fmadore/Kalamu/pull/691),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-sunflower-9b-offline.md)).
- **A translation is looked at beside its original**, on your computer. The review lists what to read again:
  a paragraph left out, 1957 become 1975, a term of your glossary set aside. It does not judge the meaning:
  a *not* left out goes unseen ([#685](https://github.com/fmadore/Kalamu/pull/685),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-29-a-translation-looked-at-beside-its-original.md)).
- **The text a PDF carries** is read with its words apart, and Arabic and Hebrew in their order. New job
  names the pages whose text cannot be read ([#684](https://github.com/fmadore/Kalamu/pull/684),
  [#686](https://github.com/fmadore/Kalamu/pull/686),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-the-text-a-pdf-carries.md)).
- **LibreOffice files** (`.odt`) are read wherever a Word file is, your draft's quotations included
  ([#683](https://github.com/fmadore/Kalamu/pull/683),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-libreoffice-files.md)).
- **Pages that lie on their side** are named in New job. A model reads them with wrong words that look right
  ([#683](https://github.com/fmadore/Kalamu/pull/683),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-28-a-page-on-its-side.md)).
- **A language that the chosen model does not know** names the models that do
  ([#691](https://github.com/fmadore/Kalamu/pull/691)).

### From the command line

Everything above can be done with `kalamu-cli` too. For whoever screens thousands of files from a script
([#695](https://github.com/fmadore/Kalamu/pull/695),
[decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-30-screening-from-a-script.md)):

- **`--files-from <LIST>`** reads the files' names from a text file, or from the standard input. It works
  with `run`, `runs start`, `projects add` and `transcripts`.
- **`run --project <NAME>`** adds the files to the project and ties the job to them, in one command.
  `--make-project` makes the project if there is none.
- **`decide`** takes several `--question`, and `--any` when one of them is enough.
- **`models`** lists the decision models, which it left out.
- **A piece cut off** is counted when the job ends, and named with the reason
  ([#690](https://github.com/fmadore/Kalamu/pull/690)).

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and French. The
[privacy policy](https://kalamu.frederickmadore.com/privacy) (effective 30 December 2026) says what each
one sends and keeps: the two new models are downloaded from Hugging Face, and the comparison table, the
reused passages, the models' errors and the look at a translation send nothing.

## Also changed and fixed

- **Less waiting.** New job takes a folder of thousands of files without slowing down. **To check** opens in
  2 seconds instead of 10 on 10,000 pages read by two models, and a project of 3,000 articles is saved to a
  file in about 1 second instead of 35
  ([#663](https://github.com/fmadore/Kalamu/pull/663),
  [#694](https://github.com/fmadore/Kalamu/pull/694),
  [#695](https://github.com/fmadore/Kalamu/pull/695)).
- **A page read again leaves the job's other documents alone.** Their files were written again, and what you
  had changed in them was lost ([#663](https://github.com/fmadore/Kalamu/pull/663)).
- **The error rates of transcripts go down.** The times and the speakers' names counted as wrong words. The
  rates already shown change too ([#685](https://github.com/fmadore/Kalamu/pull/685)).
- **What you pay for once is not paid for twice.** An answer none of whose quotations is in the text was
  asked for up to four times, each one paid
  ([#683](https://github.com/fmadore/Kalamu/pull/683)). A synthesis, a brief, an answer from a search, a
  passage or a region asked for twice is now sent once, and Kalamu waits for it before it closes
  ([#694](https://github.com/fmadore/Kalamu/pull/694)).
- **A synthesis or a brief can be stopped** while the model answers, with *Stop waiting*
  ([#694](https://github.com/fmadore/Kalamu/pull/694)).
- **A document taken out of a collection** no longer comes back at a workflow's next step
  ([#695](https://github.com/fmadore/Kalamu/pull/695)).
- **A job that is sending an interview's text** stops when `kalamu-cli` has that interview analysed for a
  project kept on this computer. It went on ([#695](https://github.com/fmadore/Kalamu/pull/695)).
- **A scan made searchable by OCRmyPDF** has its text. Kalamu found none
  ([#683](https://github.com/fmadore/Kalamu/pull/683)).
- **A field of hundreds of names** can ask a model on this computer which ones to merge. The request was
  refused as too long ([#694](https://github.com/fmadore/Kalamu/pull/694)).
- **Fill descriptions from Zotero** reads the editors of a book in RIS, and the letters that LaTeX writes by
  name, such as `\ss` for *ß* ([#683](https://github.com/fmadore/Kalamu/pull/683)).
- **In a small window**, ten jobs are in view at 1280 × 800 instead of five or six, and the review's bar
  keeps to one row ([#663](https://github.com/fmadore/Kalamu/pull/663)).
- **On Linux**, two security flaws are closed in the library that reads your keys from the keyring, and
  Shift+Tab moves on after a click ([#691](https://github.com/fmadore/Kalamu/pull/691),
  [#689](https://github.com/fmadore/Kalamu/pull/689)).

## Download

- **Microsoft Store**: installs without a warning, updates itself, and includes `kalamu-cli`:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H). A new version
  reaches it some days after this page.
- **Homebrew (macOS Apple Silicon)**: `brew install --cask fmadore/tap/kalamu`.
- `Kalamu_2.4.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_2.4.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_2.4.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later; signed
  and notarised). Open it and drag Kalamu to Applications.
- `Kalamu_2.4.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their derivatives).
  Install it with `sudo apt install ./Kalamu_2.4.0_amd64.deb`, which also installs what it needs.
- `Kalamu_2.4.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: short recordings, scanned pages, a newspaper issue, a text, and an article with
  its bibliography, to try the app with.
- `Kalamu_2.4.0.msixbundle` and the two `.msix` packages are the Store submission, for testing; the
  two `-symbols.zip` files name the frames of a crash report on Windows. Nobody needs them to use
  Kalamu.

Every installer includes `kalamu-cli`. Installing 2.4.0 over an earlier version keeps your jobs,
settings, presets and keys. The job database gains five tables, after a safety copy, and the index of the
search by word is made again at the first search.

**A project file saved by 2.4.0 is not opened by 2.3.0**: update both computers before you share one.

## Known limitations

Those of [2.3.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.3.0.md#known-limitations)
still hold, with these:

- **References**: how often a model leaves one out or misreads it has not been measured. Check them beside
  their page. Works cited only in footnotes are not read.
- **A PDF's text**: columns come in the order the file writes them, and New job looks at the first ten pages.
  Where the file's font names other letters than it draws, only *Extract text* can read the page.
- **Omnilingual ASR 1B and Sunflower 9B** were tried under Linux and on Windows (Sunflower 9B on an
  Intel Arc graphics card too), not yet on a Mac. The first knows no names, and takes no list of
  names to spell.
- **Reused passages** misses a text in which every few words are misread. When a project holds whole issues
  of a small periodical, mastheads and standing notices crowd the list: *Boilerplate* moves them to the end.
- **A translation's list** says nothing of a paragraph shorter than 60 characters, and little about numbers
  in languages that write them in words, such as Yoruba.
- **LibreOffice files** are read for their words alone, as Word files are. New job counts the pictures and
  the comments left out.

## Included software

Unchanged since
[2.3.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.3.0.md#included-software), but for
**RTen** 0.28 (MIT or Apache 2.0), which runs the speaker labels in place of tract, and Omnilingual ASR.
Downloaded on demand and not in the installers: Omnilingual ASR 1B and Sunflower 9B (Apache 2.0).
