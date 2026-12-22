# A test pass on Windows

A checklist for trying the packaged app on a Windows PC before a version is tagged: what the
roadmap's *Next* gathers as "to try by hand", what was written since the last pass, and the live
runs that touch the researcher's own accounts. CI builds and tests everything here, but none of
it has been opened in an installed copy. The first pass, before 1.8.0, is in
[Results](#results); the second, for 1.10.0 on `v1.10.0-rc1` and `rc2`, is there too. 1.11.0's
pass left no results here, so its [Part G](#part-g-what-1101-and-1110-added-3-hours) is still
owed. The fourth, for 1.12.0 on `v1.12.0-rc1` to `rc3`, is in Results with what it left
untried. The fifth, for 1.13.0 on `v1.13.0-rc2` and `rc3`, left no results here, so its
[Part I](#part-i-what-1130-added-3-hours) is owed too. This is the sixth, for 1.14.0 on
`v1.14.0-rc1`: [Part J](#part-j-what-1140-added-3-hours) is what 1.14.0 added and comes first,
then Part I, then the steps of [Part H](#part-h-what-1120-added-4-hours) the fourth pass did not
try, then Part G, then Parts A to F as 1.10.0's pass left them. A step that passed on
`v1.10.0-rc2` or on `v1.12.0-rc3` and that nothing since has touched may be left out, and
Results says so; the steps no pass has tried are still owed. [What each step can close](#what-each-step-can-close) says which open
issue each step settles. The Mac's
share is in [mac-test-day.md](mac-test-day.md).

Each step has a letter and a number, which the results name. Tick each box, and write what went
wrong in [Results](#results) as you go: the screen, what was done, what was expected, what
happened. A screenshot of anything odd costs nothing.

**What CI now does of it.** Since 25 November the *App driven* workflow builds a test build of
the app on Windows x64 and ARM64 and drives it against a stand-in provider on every pull request
that touches the shell or the engine and on every release candidate
([decision](decisions/2026-11-25-app-driven-in-ci.md)): a job from New job to its files, a
correction found after a restart, a project saved to a file and opened, a paused job resumed
after a restart, a batch collected after a restart, and since 22 December a job stopped at its
ceiling, a project kept on this computer and the diagnostics file. It drives the built
executable, not the
installed copy. A step marked **CI** below is done there whole and need not be done by hand;
one marked **CI, in part** says what CI does and what is still yours. Of the 126 steps, 1 is
done whole by CI (A9) and 11 in part (A1, A3, B3, F6, F22, G11, G14, H2, H3, H5, H6): **125 are
left by hand**, 11 of them shorter.

## Before starting

- [ ] **A validation build of `main`**: a hyphenated tag (`v<version>-rc1`, the version the
  files of `main` give) pushed, and the release workflow finished, as
  [development.md](development.md#releases) says. Its draft holds the installer for this PC's
  architecture (`arm64` on the Snapdragon, `x64` on an Intel or AMD PC) and
  `kalamu-samples.zip`.
- [ ] **Installed from File Explorer**, over the copy already there, by you or by Claude with
  computer use: never from a terminal Claude started (see below). Settings → About gives the
  version.
- [ ] **A test folder**, `Downloads\kalamu-test-pass`, with the sample files unzipped into
  `samples`, and for the records part a few pages of a real directory and a real register.
  Everything the pass writes goes there.
- [ ] **An interview of yours**, an hour or so, with its recording if you have it, for C9 and
  F12: the sample `interview.wav` lasts 20 seconds, too short for themes. And **a long text**,
  over 12,000 words in one `.txt` file, for B15.
- [ ] **Room for the models on the computer**: EmbeddingGemma 2 (310 MB) for B10, and Gemma 4
  E2B (4.3 GB, about 5 GB of free memory while it runs) for B15 and F12.
- [ ] **Keys**, each with a low spending cap, pasted by you into Settings → API keys: Gemini
  and Mistral for Parts B to E, OpenAI and Claude as well for Part F.
- [ ] **Ollama**, for G8 to G10, installed by you with two small models pulled (one that reads
  images, one that does not), and for G9 a second computer on the same network running it.
- [ ] **For Part I**: a few photographs of pages taken with a phone, one sideways and one of a
  book lying open; three or four pages of a real register whose entries run over the page; a
  Zotero collection of a few items with their PDFs, exported once as BibTeX and once as CSL
  JSON, with those PDFs; a recording of 30 MB or more (a WAV of five minutes does); and a USB
  stick, H12's.
- [ ] **For Part J**: Ollama running on this computer with `gemma4:e2b` pulled (it reads
  pictures and thinks) and room for one more small model; a recording of 20 minutes or more
  for J8 (yours, in `mine`); a screening project of a few documents already read, for J7 (F18's
  will do).
- [ ] **A spreadsheet** (Excel or LibreOffice Calc), and for Part D **Narrator**
  (Ctrl + Windows + Enter).

## If Claude runs the pass

Claude takes control of this PC from the Claude desktop app and works through the whole list:
computer use on the screen (File Explorer, Kalamu's window, the spreadsheet), and its own
terminal for reading files. It starts as a fresh session: this checklist and the brief below
are all it needs. It downloads the validation build's installer and samples into
`Downloads\kalamu-test-pass` (`gh release download`), installs Kalamu, runs every step it can,
and writes the results.

**One trap, which the brief names:** the Claude desktop app is itself a Store package, so a
program started from its terminal sees a private copy of `AppData\Local`. An installer run
from the terminal installs into that copy and the real Kalamu stays as it was: Claude installs
by opening the installer in File Explorer, on screen. For the same reason it never reads
Kalamu's job database or install folder from its terminal (an old copy answers). It reads what
Kalamu writes beside the sources, in `Downloads\kalamu-test-pass`, and the data folder
`AppData\Local\Kalamu Data` (settings, logs, the models' speeds), which has no private copy.

**What stays yours:**

- **Keys and passwords.** You paste each key into Settings → API keys when Claude asks, and
  type any password Windows asks for. Claude never types either.
- **System settings**: networking off and on for F8 and H9, another Windows account for F9, `powercfg` as administrator for H10, contrast themes and text size for H15, and the USB stick plugged and unplugged in H12, H13 and I9.
- **Your own material**: the photographs, the register, the Zotero files and the long recording of Part I, put into `Downloads\kalamu-test-pass\mine`.
- **Your own job database**: damaging it and putting it back in G2, and Ollama on the second
  computer in G9.
- **Narrator's voice**, which Claude cannot hear: D6. It does the keyboard half of Part D.
- **The providers' own pages** in Part F, unless you are signed in to them in Chrome and let
  Claude read them there with Claude in Chrome. Otherwise Claude reads what Kalamu's log says
  it deleted, and you look at the page.

**What you agree to once, in the brief:** the consent dialog at the first send to each
provider, sends of the sample files under the brief's limits, and *Clear unused results* (A4),
which deletes stored answers for good. Take a line out of the brief to keep that step yours.

**The brief to paste**, in the Code tab opened on `Downloads\kalamu-test-pass`:

```text
This is a test pass of Kalamu, a desktop app for researchers (https://github.com/fmadore/Kalamu), my own project, on this Windows PC. Take control of the computer with computer use and run the whole pass; I am nearby for the few things that are mine.

1. Read docs/windows-test-pass.md from the repository's main branch (https://raw.githubusercontent.com/fmadore/Kalamu/main/docs/windows-test-pass.md), and its section "If Claude runs the pass" first.
2. Download the validation build <tag> into this folder with `gh release download <tag> --repo fmadore/Kalamu` (the installer for this PC's architecture, SHA256SUMS and kalamu-samples.zip), check the installer against SHA256SUMS, and unzip the samples into samples\.
3. Install Kalamu by opening that installer in File Explorer with computer use, never from your terminal: your terminal sees a private copy of AppData, and an install from it would not reach the real Kalamu. Then check Settings → About gives the build's version.
4. Ask me to paste the keys into Settings → API keys (Gemini and Mistral first; OpenAI and Claude before Part F). You never type a key or a password.
5. Work through Part J first, then Part I, then the steps of Part H that Results lists as not tried on 1.12.0, then Part G, then Parts A to F in order, leaving out the steps that passed on v1.10.0-rc2 or v1.12.0-rc3 and that nothing since has touched (say which in results.md). Use only the files in samples\ and, for Parts I and J, in mine\. Check results by reading the files Kalamu writes beside them and Kalamu's logs, never Kalamu's database.
6. Write results.md in this folder after each step, not at the end: the step's letter and number, then passed, failed or not tried. For a failure: what you did, what you expected, what happened, and a screenshot in problems\. For "not tried": why.
7. I agree now to: the consent dialog at the first send to Gemini, Mistral, OpenAI and Claude, for the sample files only; any job the checklist asks for whose estimate, which you read before starting, is under $0.25, up to $3 in all; and Clear unused results in step A4. Ask me for anything beyond that.
8. Ask me for what the checklist keeps mine: system settings (networking, another account, powercfg as administrator, contrast themes and text size), the USB stick of H12, H13 and I9, Narrator's voice, the providers' web pages, the damaged database of G2 and the second computer of G9.
9. Change nothing outside this folder, Kalamu and its own data, and install nothing else: Ollama and its models are already installed for G8 to G10, H2 and Part J, and in J4 Kalamu may have Ollama download one suggested model of under 1 GB. For H16 and H17 you may read public IIIF manifests from Gallica, the Bodleian or the Internet Archive and fetch up to 20 pages from each.
At the end, summarise what failed, what you could not try, and what passed, in that order.
```

## Part A: launch and shell (30 minutes)

- [ ] **A1. The window** opens at launch. The sidebar, New job and Settings show without error,
  and Settings → About gives the validation build's version. **CI, in part**: the window opens,
  with the sidebar and New job, at every launch of the flows; Settings, and the installed
  copy's version in About, are still yours.
- [ ] **A2. The window hidden for a whole job**: start a Tesseract job on
  `daily-nebraskan-1911-issue.pdf`, close the window at once. The job runs on from the
  notification area, whose icon shows it; a notification says it finished, with Kalamu's icon;
  the window opens again from the icon with the job done.
- [ ] **A3. A job that waits, in the sidebar**: start the same job again under another name,
  pause it, and open Settings. The sidebar's foot, under *To resume*, names the job with how
  far it got and **Resume**; resume it from the keyboard; the row goes, a message says the job
  resumed, and the focus lands on the job in the list. With two jobs waiting, the one stopped
  last is shown and the other is under *1 more*. In a short window the sidebar scrolls by
  itself and the page does not. Then start it a third time and
  quit Kalamu while it runs (*Quit now*); at the next launch the interrupted job is there with
  **Resume**, and finishes without reading again the pages already done. **CI, in part**: a job
  paused part way, Kalamu quit and opened again, resumed from *To resume* with the pointer,
  finishes having asked for each page once. Still yours: the keyboard, the focus and the
  message, two jobs waiting, the short window, and *Quit now* while the job runs.
- [ ] **A4. Clear unused results** in Settings → Storage says what it will
  remove and removes it; the jobs listed still open their reviews.
- [ ] **A5. The review's scan outside full screen** (#192, fixed in 1.9.0): open a text review
  in a window small enough for the scan to need a scrollbar, and resize the window slowly
  through the point where the scrollbar comes and goes. The scan settles; it never redraws
  without end, and the processor's use falls back to nothing.
- [ ] **A6. A webview that cannot be made**, whose message now comes from a newer library
  (`rfd` 0.18.0): start Kalamu from a terminal opened from the Start menu, not Claude's, with
  `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` set to a folder that does not exist. A native message
  says why Kalamu cannot start and names the logs folder; Kalamu ends.
- [ ] **A7. The welcome** (#208): under a Windows account where Kalamu has never run (F9's
  will do), or before any key is pasted and nothing offline is installed, Kalamu opens on
  Settings with *Welcome to Kalamu*: *Use a model on this computer* leads to the offline models,
  *Add a key from an online provider* to API keys. Once Tesseract's French is downloaded, close
  and reopen: Kalamu no longer opens on Settings, and the sidebar's ready line counts the offline engines
  without naming Whisper.
- [ ] **A8. The guide from the app** (#211): *Read the guide* in the welcome, the Glossary and
  Settings › About opens the guide in the browser in the interface language; switch Kalamu to
  French and it opens `/guide/fr`.
- [ ] **A9. An empty project** (#212): a new project with no documents says what to do first in
  place of its table; its search and *What to check* say what will come there. **CI**: the
  project flow checks all three before adding a job.
- [ ] **A10. The fields in French** (#210), after C3: with the interface in French, C3's
  review, its prompt's fields in New job and the dictionary show *Résumé*, *Thèmes* and the
  choices in French; the exported `.csv` keeps the English keys.

## Part B: written since 1.8.0, without a key (3 hours)

- [ ] **B1. PAGE XML**: on A2's Tesseract job, write *PAGE XML* among the formats. One
  `.pNNNN.page.xml` per page appears beside the ALTO file; each is well formed, names its page's
  size, and its `TextEquiv` holds the page's text. Correct a word in the review and write the
  files again: that page's file holds the correction, its words keep their places, and the
  other pages' files are the same bytes as before.
- [ ] **B2. Text regions with a touchpad**, not tried in the first pass: *Show text regions*
  on the same review, pinch to zoom and drag with two fingers; the regions follow the scan.
- [ ] **B3. Project search**: put the Tesseract jobs in a project and search it. `Lincoln OR
  Omaha` finds pages with either; a word of two letters standing alone (`of`) is found; each
  match is marked where the text shows it. The first search after updating says the index is
  being prepared, once. **CI, in part**: a search with `OR` finds a page read by a job and
  marks the word. Still yours: Tesseract's jobs, the word of two letters, and the index
  prepared after an update.
- [ ] **B4. What to check, the sample**: in the project's *What to check*, draw 5 pages at
  random. They are listed apart, as drawn at random and never as a problem, with the seed
  shown. Close and reopen Kalamu: the same five. Type the seed by hand in a second project
  holding the same documents: the same five again.
- [ ] **B5. What to check, kept aside and set aside**: keep one item aside with a note, and set
  a result aside from the list. Both are still so after Kalamu is closed and reopened. Ask the
  model again for the page of the item kept aside (a correction is not a new answer): it is
  listed again, marked as kept aside with an earlier answer.
- [ ] **B6. What to check, the manifest**: *Export the list* into the test folder. The JSON
  and the CSV hold every item in scope, the five drawn among them with the seed, and the note
  of B5.
- [ ] **B7. Several images as one document**: New job → Extract text with
  `bulletin-page.jpg` and `dodington-1755.jpg` as the pages of one document, Tesseract. Move a
  page before starting; the results are one document, its pages in the order chosen.
- [ ] **B8. The newest models**: in New job, OpenAI's default is GPT-6.2 Sol, and GPT-6.2 Astra
  is offered; GPT-6.1 Sol and GPT-6 Astra are not, but a saved pipeline that names one still
  shows it, marked, with its replacement a click away. Gemini 4 Neon is listed between Hydrogen,
  still Gemini's default, and Carbon, and marked costly. Listing models by tier works across
  providers.
- [ ] **B9. The look of small things**: an error message beside a correction in blue and a
  highlighted match are told apart at a glance; an empty value in a table reads as empty, and
  the apparatus of a comparison keeps its bracket and colon.
- [ ] **B10. Search by meaning, on the computer**: in Settings → Offline, download
  EmbeddingGemma 2. In B3's project, Search → *Meaning*, choose it and *Prepare the text*: the
  estimate says it costs nothing, no consent is asked, and the progress shows. Pause it part
  way, close and reopen Kalamu, and go on: it goes on where it stopped. Ask in your own words
  for something a page speaks of without using its words, and once in French: passages are
  listed with their documents, and each opens where it stands. Search opens on *Words* in a
  project where *Meaning* was never chosen (it keeps the last choice per project), and *Words*
  still works. Note how long preparing took.
- [ ] **B11. The map**: the project's *Map* shows one point per document, grouped by collection
  or by tag; choosing a point lists its nearest documents beside it, and the list is reached
  and read from the keyboard. Before the text is prepared, the screen says what to do first.
- [ ] **B12. A region of your own**: on a Tesseract review, nothing new shows until *Show
  regions*. Then *Draw a region*: drag a box on the scan, write what is there; move it, resize
  it, remove it and bring it back with Undo. A slip (a click with no drag) keeps nothing and
  shows no error; Escape leaves the drawing. Close and reopen the review: the region is there.
  The same in the review of an analysis and of a table of contents.
- [ ] **B13. A model's region moved**: move and resize one of Tesseract's blocks; *Put back the
  model's box* returns it to where Tesseract placed it.
- [ ] **B14. A region read again, and the exports**: on a region you drew, *Read this region
  again…* with Tesseract: the dialog shows the part to be read and what it costs (nothing, on
  the computer), and the answer is a proposal; use it, then undo it. Write ALTO, PAGE XML and
  the searchable PDF: your region and the block you moved are in them, where you put them, and
  the PDF's text is found there by searching it.
- [ ] **B15. A text too long for the model**: with Gemma 4 E2B downloaded, New job → Analyse
  texts with the long `.txt`, the prompt *Summary and keywords* and Gemma 4 E2B. Where the cost
  is, a sentence says the text is too long for the model chosen, Start is off, and no job is
  made; nothing ran. With *Interview: themes and quotations* the text is read in parts instead
  (the estimate says so). With a cloud model in its place the job starts (stop it at once, or
  leave this half for Part C).

## Part C: with a Gemini or Mistral key (3 hours)

Cents in all. Each first send to a provider shows the consent dialog, which the brief agrees
to for the sample files.

- [ ] **C1. Mistral OCR's estimated lines**, fixed after the first pass: an extraction of
  `daily-nebraskan-1911.pdf` with Mistral OCR, then *Show text regions*. A paragraph's
  estimated lines are several, of a line's height, dashed; PAGE XML written from it holds those
  lines and no words, ALTO holds both.
- [ ] **C2. A records analysis**: *Directory or list, one row per entry* on the directory's
  pages. New job's diagram shows the records steps and the table is ticked (`.csv` in 1.9.0,
  `.xlsx` after the plain-first round); the cost after the run
  is near the estimate before it. Then *Register, one row per entry* on the register's pages,
  on handwriting: note any entry left out or carried down from a heading.
- [ ] **C3. Agreement between set-ups**: an analysis of `daily-nebraskan-1911.pdf` with *Summary
  and keywords* and three set-ups (two providers, or three models). The job's page shows how
  far they agree field by field over the whole job, each set-up under its siglum.
- [ ] **C4. A name pointed at** (#194): in that analysis's review, point at a name in a list
  field. It is brought into view in the text beside it and marked.
- [ ] **C5. A translation**: *Translate a text* on `bulletin.txt` into English. The review
  shows each page of the source beside its translation; the files are `.translated.en`.
- [ ] **C6. A translated transcript's subtitles**: transcribe `interview.wav` (French) with a
  cloud model, *Use this text in a new job* → Translate into English, then write `.srt` and
  `.vtt`. Each cue keeps the time and speaker of the line it translates.
- [ ] **C7. An image described**: New job with `dodington-1755.jpg` and `bulletin-page.jpg`
  alone and *Analyse*: *Image description and keywords* is chosen by itself; text-only models
  are not offered.
- [ ] **C8. The dictionary's proposed merges**: in the project, run two analyses that list
  names (*People, places and organisations*) on the two newspaper files, open the dictionary
  and ask for proposed merges on a field. Proposals name rows to merge with their documents;
  accept one and refuse one; nothing changes until accepted. With a field of a few hundred rows
  (only with a larger corpus of yours), note whether names far apart in the alphabet are
  proposed together (a surname first and last, initials, two transliterations).
- [ ] **C9. Analyse this interview**: transcribe your interview with a cloud model that labels
  speakers, name the speakers, then *Use this text in a new job* → **Analyse this interview**.
  One box, the model and its cost in one line, one button; type a sentence about the research,
  tick *Keep this for my next interviews*, and Start. The review shows a summary, themes,
  keywords and passages worth quoting, each theme a card with its quotations, their speaker
  and time. **Listen** opens the transcript at that turn and plays it. Read five quotations
  against the transcript: each is there word for word, said by the speaker named. Note how many
  quotations the result says were left out. Edit an entry, remove a quotation and an entry,
  and undo each. Open the dialog on another transcription: the description kept is offered.
  Note the cost against the estimate, and whether the themes are of use to you. Then open the
  dialog once more and, under *More choices*, choose Gemma 4 E2B: when the transcript is over
  about 11,000 words, a sentence where the cost was says it is too long for that model, with
  how many words each holds, and Start is off; choosing a cloud model brings both back. The
  same in French.
- [ ] **C10. The interview's files**: the Markdown memo names each quotation's speaker and
  time, the `.json` gives each quotation's place, and `.analysis.quotations.csv` has one row
  per quotation. A quotation you removed is in none of them.
- [ ] **C11. A passage corrected by a model**: in a text review, select a sentence, right-click
  and *Correct with a model…*; the dialog names the model, what is sent and the cost. The
  answer is shown against the selection: accept one, edit one before accepting, discard one,
  and undo an accepted one. While a model answers, Escape stops the wait and leaves the dialog
  open, saying an answer on its way may still be charged; a second Escape closes it. The job's
  cost has risen by the passage's.
- [ ] **C12. An item added to a list**: in C8's analysis review, add a name the model missed to
  a list field. It is marked as yours, and it is in the `.csv`, the project's dictionary and
  the project's search.
- [ ] **C13. Search by meaning with a cloud model**: in a second project holding the same
  documents, Search → *Meaning* with Gemini Embedding 2 or Mistral Embed. Before anything is
  sent, the estimate shows and a dialog names the provider and what is sent, for this project
  and this model; refuse it once (nothing is sent), then agree. Ask B10's questions: note
  whether the first passages are the same as EmbeddingGemma 2's. The cost kept after preparing
  is near the estimate.
- [ ] **C14. A region read again by a cloud model**: on `dodington-1755.jpg`, draw a region
  round two lines of handwriting and *Read this region again…* with a Gemini or Mistral model:
  the dialog shows the part cut from the page and its cost; the answer reads those lines only.
  On a model's own region, the answer takes the place of that region's words in the page's
  text; undo it. The page's own reading is unchanged throughout.

## Part D: keyboard and Narrator (30 minutes)

Claude does each from the keyboard; the Narrator half (D6) is yours.

- [ ] **D1. The two language pickers** (New job's languages, and Tesseract's language data in
  Settings → Offline), fixed after the first pass: with text typed in the box, Escape closes
  the list, keeps the text, and the list stays closed.
- [ ] **D2. An empty reading** in a comparison's review reads "(no text)", set apart from the
  models' text; taken into the text it leaves one space, not two.
- [ ] **D3. Text regions from the keyboard**: a region chosen with the arrows shows its text.
- [ ] **D4. What to check from the keyboard**: draw a sample, type a seed, keep an item aside
  with a note, open an item's review and come back with Back, all without the pointer.
- [ ] **D5. The sidebar's Resume** from the keyboard (with A3).
- [ ] **D6. With Narrator on** (yours): D1 to D5 and D7, the job's menu and a name's menu; each
  control is named and its state read out; a region is read with its text; a proposal (a
  passage's, a region's) is announced when it arrives.
- [ ] **D7. The newest screens from the keyboard**: draw a region with *Draw a region* pressed
  twice, move and resize it with the arrows, write its text, remove it and undo; open the
  passage menu on a selection with the menu key or Shift+F10; in an interview's review, reach
  each card, *Listen* and a quotation's *Remove*, and undo from the message that follows; in
  Search, change between *Words* and *Meaning*. Nothing needs the pointer, and the focus is
  never lost.

## Part E: exports in a spreadsheet (15 minutes)

- [ ] **E1. The CSV apostrophe**: open an analysis's `.csv` holding a cell that begins with
  `-`, `+`, `=` or `@` in the spreadsheet. The cell shows the text, not a formula or an error;
  numbers are still numbers.
- [ ] **E2. French Excel** (from the plain-first round, after 1.9.0): the analysis's `.xlsx`
  opened by double-click in an Excel set to French. It opens in columns, the heading row bold
  and kept in view, long text wrapped, a telephone number, a date and a page number as written
  and with no green corner. The `.csv` beside it still opens in one column there: New job and
  the glossary say which to pick.
- [ ] **E3. A records table**: on a page where one row was corrected, one added and one
  removed, `corrected` is set on the changed and the added rows only, in the `.xlsx`, the
  `.csv` and the `.json`; `reviewed` on every row of a reviewed page.
- [ ] **E4. The quotations `.csv`** of C10 opened in the spreadsheet: one row per quotation,
  accents and quotation marks whole, the times readable.

## Part F: live runs with real keys (3 hours, mostly waiting)

A few dollars at most. The providers' own pages are yours to look at, or Claude's through
Chrome where you are signed in.

- [ ] **F1. A batch's files deleted, OpenAI**: an economy-mode extraction of two or three pages
  with GPT-6.2 Sol. Before it is collected, OpenAI's Files page lists its upload; once its
  answers are stored, the upload, the answers and the errors file are gone. Note how long the
  batch took: on 3 November one had answered nothing after 35 minutes.
- [ ] **F2. A batch's files deleted, Mistral**: the same with a Mistral model. Note whether the
  file of its inline requests (about 1 MB for two pages) is among those deleted.
- [ ] **F3. A Claude batch deleted**: the same with a Claude model. Once its answers are
  stored, Anthropic's console no longer lists the batch.
- [ ] **F4. A Gemini batch through a file**: an economy-mode extraction large enough to pass
  20 MB (a PDF of scans of 40 pages or more). It is sent as a file, collected, and its files
  are gone from Google's storage afterwards. A small economy job with Gemini still goes as
  before.
- [ ] **F5. A batch's files after a deleted job**: start one more economy job, delete the job
  while its batch waits, and check at the next launch that its files are gone too.
- [ ] **F6. A records job in economy mode**: the directory's pages with a Gemini or Mistral
  model, collected after Kalamu was closed and reopened. **CI, in part**: an extraction sent as
  a Gemini batch, answered while Kalamu was closed and collected at the next launch, against the
  stand-in. Still yours: a records analysis, and a real provider's batch.
- [ ] **F7. GPT-6.2 Sol and Astra on real pages**: an extraction of `dodington-1755.jpg`
  (handwriting) and `daily-nebraskan-1911.pdf` with each; the cost near the estimate; note how
  the handwriting reads against Gemini 4 Hydrogen's.
- [ ] **F8. Offline with networking off** (yours to switch): a Tesseract extraction, a Whisper
  transcription of `interview.wav` and a LightOnOCR-3 page, each to its end with the network
  off; `provenance.json` names the device each ran on.
- [ ] **F9. A Whisper transcription from an accented data folder**: under a Windows account
  whose name has an accent, so that Kalamu's data folder has one, with voice detection on. It
  finishes and `provenance.json` says `"vad": true`. Skip it if no such account is at hand.
- [ ] **F10. The offline engines on a graphics processor**, on a PC that has one (the Intel
  Arc laptop, or one with an NVIDIA or AMD card): LightOnOCR-3 and Whisper on the same page and
  recording, with the seconds a page took shown in Settings.
- [ ] **F11. An answer stopped by a filter**, if one occurs: the review and the error say it
  was the provider's filter, not the output limit. Do not try to provoke one.
- [ ] **F12. The interview analysis, model by model**: your interview analysed by each
  provider's default model (Gemini, OpenAI, Claude, Mistral) and by Gemma 4 E2B on the
  computer, as five jobs or one job of several set-ups. For each, note the quotations given,
  those left out as found nowhere, the cost against the estimate, and whether the themes are of
  use. An hour's interview is near what Gemma reads at once: note whether it is refused before
  Start, and how long it takes if not.
- [ ] **F13. Search by meaning, each cloud model**: prepare a small project with Gemini
  Embedding 2, with one of OpenAI's two and with Mistral Embed, each in a project of its own.
  For each, the cost kept against the estimate, and against the provider's own usage page;
  whether Gemini's cost shows at all (its answer may not say the tokens billed); and whether
  Mistral refuses a call as too large (its limit for one call is a guess).
- [ ] **F14. Gemini 4 Neon on real pages**: with F7's two files, the cost near the estimate,
  and the handwriting against Hydrogen's.
- [ ] **F15. EmbeddingGemma 2 on a graphics processor**, with F10's PC: B10's project prepared
  there; the same questions give the same first passages as on the processor.
- [ ] **F16. A long interview in parts**: a transcript of two hours analysed with a cloud
  model whose limit it passes, and with Gemma 4 E2B on the computer. Before Start the dialog
  says in how many parts it will be read; the cost against the estimate; the themes brought
  together name each quotation once; no quotation is left with words the transcript does not
  have. Then with your own themes under *More choices*: each theme says where it comes from,
  and one the interview never takes up is listed as not found.
- [ ] **F17. A quotation of your own**: in F16's review, a passage selected in the transcript,
  **Add as a quotation**, the theme chosen. It shows as added by you, goes into the memo and
  the quotations table (`added_by`), and Undo takes it back.
- [ ] **F18. Which documents speak of my question**: in a project of twenty documents already
  read, some of them on your question and some not, **Which of these speak of my question?**
  with a cloud model. Note the answers you agree with, the passages against the pages they
  name, and the cost against the estimate. Filter by answer, **Keep** and **Set aside**,
  **Export the whole table** and open the `.xlsx`.
- [ ] **F19. Photographs taken twice and blurred**: a real batch from a reading room, 100
  photographs or more, added to New job. Note how long the check takes, each pair it calls
  the same page and each photograph it calls blurred against what you see, and what it
  missed. Nothing is sent for this step.
- [ ] **F20. A sample first**: a PDF of 40 pages or more in New job, **Try on 3 pages**. Note
  which pages are read, then **Run the rest** from the job's page: the cost against the
  price shown, and on the provider's usage page that the three pages were not sent again.
  Then **Compare with another model** on the sample, and the rest with that one.
- [ ] **F21. A long document screened**: F18's project with a document of 200 pages or more
  added, **Read the new documents against this question**. Only the new document is paid;
  its answer against what you know of it; its passages against the pages they name.
- [ ] **F22. A project carried to another computer**: a project with corrections, tags and a
  dictionary saved with **Save to a file…**, without the originals and then with them. Open
  each file on the Mac (and one saved on the Mac here): every correction, review mark and
  tag is there, the pages show when the originals were included, the exports work, and the
  other projects are untouched. Open the same file twice. Open the `.kalamu` in a text
  editor and search it for your API key: it is not there. **CI, in part**: a project of one job
  saved with **Save to a file…**, without the originals, and opened again on the same computer as
  a second project, with its document and its job. Still yours: corrections, tags and the
  dictionary carried, the originals, the Mac, the same file twice, and the key.

## Part G: what 1.10.1 and 1.11.0 added (3 hours)

1.10.1 was published without a pass, so its share is here with 1.11.0's. G8 to G10 need
[Ollama](https://ollama.com) and its models downloaded beforehand (several GB), and G9 a second
computer on the same network; they cost nothing. The roadmap's *A server of the researcher's
own* lists what the first run must settle: write it down as you go.

- [ ] **G1. Safety copies** (#275): a moment after launch, **Settings › Storage › Safety
  copies** lists a *Daily copy* with its date and size; **Show in File Explorer** opens the
  `backups` folder. **Open this copy…** → **Open and restart**: Kalamu restarts on the copy, a
  job made after it is gone, and the database it replaced is listed as *Set aside*. Open that
  one the same way to come back: the job is there again.
- [ ] **G2. A damaged job database** (#275): quit Kalamu, keep a copy of `jobs.sqlite` from the
  data folder, then overwrite its first kilobyte with zeros (in the installer's copy: the Store
  copy's data folder is virtualised). At launch, before the window opens, a message offers the
  newest copy; accepting restarts on it, and the damaged file is in `backups`, set aside, not
  deleted. Put your copy back afterwards.
- [ ] **G3. Closing with changes not saved** (#271): a correction typed in a review and not
  saved, then the window's close button: Kalamu asks first, and cancelling keeps the text. The
  same with Alt+F4, with a preset's prompt edited, and with a workflow changed; and once with a
  job running as well, where both questions must make sense together.
- [ ] **G4. Right-to-left text** (#272): an Arabic page of your own read with Gemini, then its
  review, a correction in the editor, a search in its project, and an Arabic recording's
  transcript if you have one. Each line starts on the right and reads in order; Latin words and
  numbers inside it keep their place.
- [ ] **G5. Pages sent at the same time across files** (#269): **Settings › General › Pages
  sent at the same time** at 4, then New job with a folder of ten photographs and a cloud model.
  Several photographs are in flight at once (the progress moves by more than one), never more
  than four.
- [ ] **G6. A project deleted with its originals** (#274): open a project file saved with its
  originals, then delete the project. The question names the original files Kalamu copied in;
  afterwards they are gone from the data folder, and the jobs under Jobs show them as missing.
  Your own files elsewhere are untouched.
- [ ] **G7. Finding a model** (#297): in New job, open the model list and type `neon`, then
  `mistral`, then a name with an accent typed without it. The list narrows as you type, a
  heading with no model left goes, the arrow keys and Enter choose, Escape empties the field and
  then closes the list. Each model's short summary is shown whole, and nothing moves under the
  pointer; the chosen model's full description is under the field. The same in French.
- [ ] **G8. Ollama on this computer** (#283): with Ollama running and a small model that reads
  images and one that does not pulled, **Settings › Ollama and other servers** → **Add a server**,
  the **Address** `http://localhost:11434`, **Connect**. It says *Ollama* with its version, *on this
  computer*, and lists both models; tick them, **Try and add**. Once saved, the fields filled in
  give way to the two trials' results and **Done** (rc2). The model that read the trial's picture is
  offered in New job for reading pages, the other only for analyses, corrections and translations.
  Read `bulletin-page.jpg` and analyse `bulletin.txt`: no consent is asked, and `provenance.json`
  names the server. Write down whether a model without thinking accepted the request, and Ollama's
  exact words for a text too long (an analysis of `daily-nebraskan-1911.pdf`'s text on a model given
  a small **Reads up to** under **More choices**).
- [ ] **G9. Ollama across the network** (#283): Ollama on a second computer, reachable on the
  network (`OLLAMA_HOST=0.0.0.0`), added by its `http://` address. The warning about an
  unencrypted address shows. The first job asks consent once, naming the server and its host.
  Change the address: the next job asks again, and so does a job paused before the change when
  resumed. While a job runs on it, removing the server or changing its address is refused.
- [ ] **G10. A model too small, and a model updated** (#283): a model the trial refuses says
  why and is not offered; `ollama pull` of a newer version of a model already added, then a new
  job with it: write down what Kalamu says, if anything.
- [ ] **G11. Check a project file** (#246, 1.10.1): **Check a project file…** on a `.kalamu`
  file saved with its originals and on one without. It reads the file without opening it, says
  which documents will have to be found again, and changes nothing. Then a file damaged by hand
  (a few bytes changed in a copy): it is refused in a sentence. **CI, in part**: a file saved
  without its originals is checked whole and names the document to find again, a damaged copy
  is refused, and nothing is opened. Still yours: a file with its originals.
- [ ] **G12. An export beside a table of yours** (#237, 1.10.1): **Export descriptions** into a
  folder, open the workbook in Excel, change a cell, save, and export again under the same name.
  The new files are `name (2).xlsx` and `name (2).csv`, the message says so, and your edited
  workbook is untouched.
- [ ] **G13. Menus on a right click** (#233, 1.10.1): in a text review, a right click on a
  region of the scan offers what its card offers and **Copy its text**; in a comparison, on a
  difference, **Use this reading**. A region's card dragged by its grip moves out of the way,
  and the caret shows in its text box. With a touchpad too.
- [ ] **G14. The diagnostics file** (#289): **Settings › About** → **Save a diagnostics file…**
  lists the files before saving; **Save…** writes the zip. Open it: the logs are there, each
  path keeps only its last two parts and your user name is nowhere (search the files for it),
  no key shows, and `about.json` names Windows, the copy (*installer* or *Microsoft Store*),
  WebView2's version, FFmpeg's and llama.cpp's. The same from the Store copy. **CI, in part**:
  the zip is written with the logs and `about.json`, which names Windows; the user name, the
  key and the text read are nowhere in it. Still yours: the installed copy and the Store copy,
  and the versions named.
- [ ] **G15. A crash's names** (#289), on the installer's copy: in PowerShell,
  `$env:KALAMU_PANIC_TEST=1; & "$env:LOCALAPPDATA\Kalamu\Kalamu.exe"` (or wherever it was
  installed). The app ends at once. `panic.log` in the logs folder holds the crash, a line
  `anchor kalamu_lib::logging::record_panics at 0x…`, and frames with addresses. Then unzip the
  release's `Kalamu_<version>_<arch>-symbols.zip` beside `Kalamu.exe`, run it the same way, and
  write down whether the new record names its frames (`kalamu_lib::setup::folders`…). Remove
  `kalamu.pdb` afterwards. Close PowerShell, or `Remove-Item Env:KALAMU_PANIC_TEST`, before
  starting Kalamu again.

## Part H: what 1.12.0 added (4 hours)

What [#319](https://github.com/fmadore/Kalamu/pull/319) gathered on 28 November, each from its
decision's *Untried*: a project kept on this computer, spending, a provider's limits and a lost
connection, storage, text size, a library's address. The diagnostics file is G14 and G15
above. Have ready: a USB stick you can empty (H12, H13), Ollama running with a small model for
H2 (G8's), and a Gemini key. The sends here stay under the brief's limits: H6 stops itself at
two cents.

**Install over your 1.11.0 first**, with your own job database, before anything else: H1 is
that update.

- [ ] **H1. The update of a real database** (#281): the first launch of the candidate over
  1.11.0 brings the job database up to migration 28 and counts its earlier spending. Write down
  how long the window takes to open. **Settings › Spending** lists earlier months, with the note
  *Spending before … was counted from the jobs and projects Kalamu held that day*; pick two
  jobs of one month in Jobs and check their costs are inside that month's total. Safety copies
  (G1) lists a copy made *before the update*.
- [ ] **H2. Keep on this computer** (#282): a project with two documents (`bulletin-page.jpg`,
  `bulletin.txt`), then **Keep on this computer** on its page. A notice under the title says
  since when and what reads its documents; the list of projects marks it **On this computer
  only**. New job opened from the project offers only engines on this computer (Tesseract, the
  OCR models, Gemma, Whisper, and G8's Ollama): no Gemini, Mistral, OpenAI or Claude, in the
  **Provider** list, nor in the model list with **List models by Tier** (look at the whole
  list, not only the model chosen). A saved pipeline naming Gemini, applied there, moves to an
  engine on this computer. Read the page with Tesseract: its `provenance.json` says the project
  was kept. **CI, in part**: the notice and the mark in the list. Still yours: every list of
  engines and models, the pipeline, and `provenance.json`.
- [ ] **H3. Refused wherever it is asked** (#282): New job opened from Jobs, not from the
  project, with a copy of `bulletin-page.jpg` renamed, and Gemini. Start is refused before any
  consent dialog with *“…” is kept on this computer: Gemini would send its files elsewhere…
  Nothing has been sent.* The same for a job of that project made with Gemini before it was
  kept: **Retry** or **Resume** is refused in the same words; refused from the sidebar's
  **Resume**, the words there go once the lock is lifted (H5). The search by meaning's choice of
  model and the dictionary's proposals offer only engines on this computer. **CI, in part**:
  the same page renamed, added from New job, is offered no Gemini, with the reason, and nothing
  is sent. Still yours: the jobs made before, and the search by meaning and the dictionary.
- [ ] **H4. The review and a sample offer only what is accepted** (#282): in the review of
  H2's Tesseract job, ask a passage again and read a region again: only engines on this
  computer are offered, with a line saying why. A sample drawn in the project: its next steps
  (the rest of the sample, a comparison) offer the same.
- [ ] **H5. Lifting the lock, and a kept project saved** (#282): **Lift the lock** asks first
  (its question says the documents could then be sent once a model there is chosen); cancel,
  then lift: Gemini is offered again. **Keep on this computer** again: the notice gives today's
  date. Save the kept project to a file and open it again: the opened project is kept too.
  **CI, in part**: the question asked, refused, then accepted. Still yours: Gemini offered
  again, and the kept project saved and opened.
- [ ] **H6. Stop at (USD)** (#281): New job, `daily-nebraskan-1911-issue.pdf` with Gemini, and
  at Start **Stop at (USD)** `0.02`. Before the ceiling is reached, the job's page shows it with
  what is spent so far. The job pauses with *Paused by Kalamu: this job has cost …, which
  reached its ceiling of $0.02*, the figure the same as **Spent** in the facts strip once the
  pages already sent have come back (rc2). Quit Kalamu and open it again: the job is still
  paused, with the same notice. **New ceiling (USD)** at or below **Spent** is refused (*Set a
  ceiling above …*, naming that figure); one above it → **Resume with this ceiling**, or
  **Resume without a ceiling**: it goes on and no page is paid twice (the ledger's lines in H7
  count each page once). Once it is done, the facts no longer say *Pauses at …*. **CI, in
  part**: the pause at the ceiling, its notice after a restart, a ceiling too low refused, and
  the job resumed without one, each page asked once. Still yours: the figures shown, a higher
  ceiling, and the ledger.
- [ ] **H7. Settings › Spending** (#281): **Stop a job at (USD)** set there appears at Start in
  New job; **Pause a job whose cost runs well past its estimate** is ticked. The month shows
  H6's job **By provider** and **By project**; a Tesseract job is counted apart under **Not
  priced** (so many calls), never as $0.000, and the export writes its lines with `priced` `no`
  and no cost, those 1.12.0-rc1 wrote at $0 included.
  **Export as a spreadsheet…** writes `Kalamu spending.xlsx` and its CSV: open both in Excel.
  Delete H6's job: the month's total does not change.
- [ ] **H8. Requests a minute, at most** (#284): **Settings › API keys**, Gemini's **More
  choices**, **Requests a minute, at most** `2`. A Gemini job of six pages: pages finish about
  two a minute, none fails, and the job ends *completed*, not *with errors*. Empty the field
  afterwards.
- [ ] **H9. A lost connection** (#284, yours: networking off): a Gemini job of ten pages; turn
  Wi-Fi off after the first pages. The job pauses with *Paused by Kalamu: Gemini could not be
  reached…*, no piece is marked failed. Turn Wi-Fi on: it resumes by itself within a minute,
  and ends with every page read once.
- [ ] **H10. The computer kept awake** (#284): while a job runs, in PowerShell as administrator
  (yours) `powercfg /requests` lists Kalamu under SYSTEM; once it ends, it does not. Close the
  lid during a long Tesseract job and open it after a minute: write down whether the job went
  on or picked up where it was.
- [ ] **H11. Storage** (#288): **Settings › Storage** names the data folder, its
  total, what is free, and each part with what clearing it costs. **Show in File Explorer**
  opens the data folder itself, not the folder that holds it; in **Safety copies**, its
  button opens `backups` (rc2). Play `interview.wav` in a review, then **Clear the copies for listening**:
  it says what it freed.
- [ ] **H12. Moving the data folder** (#288): **Move the data folder** → **Move…** onto the
  USB stick: the question gives the size and what is free, **Copy**, then the restart. Jobs,
  projects, prompts, models and settings are all there; Storage shows the new place; the old
  folder is still on C:. Quit, unplug the stick, start Kalamu: write down exactly what it asks.
  A destination inside OneDrive warns that a synced folder can damage the job database. Move
  back to C: afterwards. Once more from the Microsoft Store copy.
- [ ] **H13. A full disk** (#288): fill the stick until a few MB are left and choose it as the
  folder New job writes its files to; a Tesseract job of the newspaper. It pauses with *Paused
  by Kalamu: the disk that holds … is full*, nothing failed; free space, **Resume**: it ends.
- [ ] **H14. Text size** (#287): Ctrl and + four times, Ctrl and − twice, Ctrl and 0: each
  change says the size (from 80% to 150%, *the largest* at the top), and 0 goes back to 100%.
  The size is kept after a restart. **Settings › General › Appearance and language**: **Size of the
  interface** and **Size of the text being read**, the second changing only the review's text.
  At 150% in a window 640 pixels wide, New job, a review, a project and Settings hold together:
  nothing cut off or on top of something else.
- [ ] **H15. Contrast themes and Windows' text size** (#287, yours: the system settings):
  Windows Settings › Accessibility › Contrast themes, **Night sky** then **Desert**. In each,
  the selected item in the sidebar, the focus ring, a review's differences, the badges of
  Jobs and the progress bar can be seen. Then Accessibility › Text size at 125%, without a
  contrast theme: write down whether Kalamu's text grows.
- [ ] **H16. A volume from a library** (#286): New job, **Extract text**, **Add from a
  digital library (IIIF)**, a Gallica manuscript's manifest
  (`https://gallica.bnf.fr/iiif/ark:/12148/<ark>/manifest.json`), **Read the address**. The
  rights are shown before anything is fetched; the pages carry their labels (`NP`, `f. 1r`…)
  and thumbnails. Pages 1 to 5, **Fetch 5 pages**: one document in the volume's order, named
  after it. Read it with Tesseract: `provenance.json` names the manifest and each canvas.
- [ ] **H17. A second library, and a fetch stopped** (#286): the same with a manifest of the
  Bodleian or the Internet Archive, 20 pages, **Stop** pressed halfway: the counter stops
  within a few pages, *Stopping…* is said meanwhile, and no document is added until **Add the
  … pages fetched** is pressed. Fetched again: only the missing pages are asked. From a
  project's page, **Add from a digital library (IIIF)** adds the volume as one of its
  documents. An `http://` address is read in `https`, by design (a library's address is
  always asked in `https`); `https://localhost/…` is refused in a sentence that wraps inside
  the dialog, at 100% and at 150%.

### What each step can close

An issue closes once its steps here, and its share of the [Mac day](mac-test-day.md), pass or
are written in the release notes' *Known limitations* with a follow-up issue.

| Issue | Steps on Windows | On a Mac |
| --- | --- | --- |
| [#281](https://github.com/fmadore/Kalamu/issues/281) Spending | H1, H6, H7 | G3 |
| [#282](https://github.com/fmadore/Kalamu/issues/282) A project kept on this computer | H2 to H5 | |
| [#283](https://github.com/fmadore/Kalamu/issues/283) A server of the researcher's own | G8 to G10 | |
| [#284](https://github.com/fmadore/Kalamu/issues/284) Limits and a lost connection | H8 to H10 | G4 |
| [#286](https://github.com/fmadore/Kalamu/issues/286) A library's address | H16, H17 | G5 |
| [#287](https://github.com/fmadore/Kalamu/issues/287) Text size | H14, H15 | G1 |
| [#288](https://github.com/fmadore/Kalamu/issues/288) Storage | H11 to H13 | G2 |
| [#289](https://github.com/fmadore/Kalamu/issues/289) Diagnostics | G14, G15 | D5, D6 |
| [#148](https://github.com/fmadore/Kalamu/issues/148) The shell | A1 to A9 | Part A, D4 |
| [#144](https://github.com/fmadore/Kalamu/issues/144) Offline engines | B and C's offline steps | D1 to D3 |
| [#53](https://github.com/fmadore/Kalamu/issues/53) A photograph's preparation | I3, I4, J6 | H3 |
| [#54](https://github.com/fmadore/Kalamu/issues/54) The page before | I5 | |
| [#214](https://github.com/fmadore/Kalamu/issues/214) Pseudonyms | I7 | H5 |
| [#217](https://github.com/fmadore/Kalamu/issues/217) References from Zotero | I6 | H4 |
| [#323](https://github.com/fmadore/Kalamu/issues/323) An answer from passages | I8 | H6 |
| [#51](https://github.com/fmadore/Kalamu/issues/51) Screening | J7 | |
| [#361](https://github.com/fmadore/Kalamu/issues/361) Compare from finished work | J2 | |
| [#367](https://github.com/fmadore/Kalamu/issues/367)–[#375](https://github.com/fmadore/Kalamu/issues/375), [#410](https://github.com/fmadore/Kalamu/issues/410)–[#413](https://github.com/fmadore/Kalamu/issues/413) Ollama at work and without a terminal | J4, J5 | |
| [#381](https://github.com/fmadore/Kalamu/issues/381) Second place resend | J10 | |

#281, #282, #284 and #286 to #289 were closed after 1.12.0 went out, with the steps the fourth
pass left untried (H9, H10, H12, H13, H15) still owed here: a fault one of them finds gets an
issue of its own. For the five issues of Part I, the first increment is what 1.13.0 ships: its
steps close that part, and what each decision lists as left becomes an issue of its own.

[#270](https://github.com/fmadore/Kalamu/issues/270) waits for a provider's real answer to a
per-minute limit, which neither H8 nor the weekly live check provokes on purpose. The research
workflows' issues (#38, #47 to #52, #84, #85, #167, #213) each have a first part built: the
steps of Parts B and C that try it close that part, and what is left of each becomes an issue
of its own.

## Part I: what 1.13.0 added (3 hours)

What reached `main` between 1.12.0 and the checkpoint of 4 December
([decision](decisions/2026-12-04-checkpoint-before-1-13.md)), each from its decision's
*Untried*: none of it has been opened in an installed copy. Have ready the material of *Before
starting*, a Gemini key, and Gemma 4 E2B downloaded. The sends stay under the brief's limits.

**Install over your 1.12.0 first**, with your own job database: I1 is that update.

- [ ] **I1. The update of a real database**: the first launch of the candidate over 1.12.0
  brings the job database up to date (the pseudonyms and the photographs' preparations are
  added); the window opens with every job and project there. **Settings › Storage › Safety
  copies** lists a copy made *before the update*. **Settings › About** gives the candidate's
  version, and under it *To cite Kalamu in a publication, give the version above and its DOI:*
  with `10.5281/zenodo.24730622`, a link that opens the browser.
- [ ] **I2. New job: the model, then the prompt**: Extract text on `bulletin-page.jpg`. The
  step *Which model should do the work?* comes before *Which prompt should the model follow?*;
  each prompt is a choice with a sentence under it, one already chosen. With Tesseract or
  Mistral OCR the prompt step says there is nothing to choose. Analyse texts: the step asks
  *Which analysis should the model make?*, in one menu when there are more than ten.
  **Read or change these instructions in Prompts** opens Prompts on the chosen prompt; change a
  word, save, **Back to New job**: the form is as it was left, files included. Leaving Prompts
  with a change not saved asks first. **Compare with another model**, then **Choose separately
  for each model** and **Choose once for every model**. In French too. Then retake the Store's
  scene 8 in both languages ([store-listing.md](store-listing.md#screenshots)): it is also
  the guide's picture of New job, and shows 1.12.0's form.
- [ ] **I3. Turn or crop a photograph** (#53): New job, Extract text, your photographs. On
  the sideways one, **Turn or crop…**, **Turn right**, **Crop the edges** with the box dragged
  by a corner, then moved with the arrow keys and sized with Shift and the arrows; what is cut
  off stays visible, greyed. **Keep**: the row says *1 page turned or cropped* and the message
  offers **Undo**. On the open book, **Two pages side by side** and **Where the two pages
  meet** moved off the middle. **As photographed** puts a page back; **Cancel** and Esc save
  nothing. Read both with Tesseract: the review shows each page as it was read, upright and
  cropped, the book as two pages; `provenance.json` lists each prepared page with its file and
  what was done; the photographs on the disk are unchanged (same size and date).
- [ ] **I4. A preparation kept, and only what changed read again** (#53): a new job with the
  same two photographs and Gemini: the rows already say they are prepared, without asking.
  Run it, then a third job with one photograph's crop changed: the job's page shows one page
  read and the other taken from what was already read, at no cost. ALTO XML and PAGE XML of the
  cropped page: opened in a viewer, or read as text, the coordinates are within the
  photograph's own size, not the crop's.
- [ ] **I5. A register read with the page before** (#54): New job, Analyse texts, your
  register's pages as one document, an analysis set to *One row per entry*, Gemini. Under
  **Entries that run over a page**, tick **Read each page with the page before**: the estimate
  rises a little. Run it: the pages are read one after another. In the review, a line above
  the rows says what each page was read with; an entry carried over says *Continues the last
  entry of page …*; **Not a continuation** takes the mark away and **Mark as continuing the
  page before** puts it back; a completed value shows *Inferred* under its cell with the words
  it comes from, and its cross removes it. The table's `.xlsx` has the `(inferred)` columns,
  `inferred_from` and `continues`. Pause the job after its first page and quit; resumed, no
  page is read twice (Settings › Spending counts each once). Write down whether what was
  inferred is right: no real model had read a register this way.
- [ ] **I6. Fill descriptions from Zotero** (#217): a project with the PDFs of your Zotero
  collection. **Fill descriptions from Zotero** → **Choose the file…**, the BibTeX file: each
  document is matched by **Same file name**; with the CSL JSON file, by **Same title**. The
  preview shows the **Creator**, **Date**, **Web address** and **Citation**; a part typed
  before is *Kept: yours*; what was left alone is listed below (no reference, several
  references, an entry not read). **Fill N descriptions**, then **Undo** before closing: the
  descriptions are as before. Fill again and keep it: a document's page shows the parts, with
  accents right. Write down any reference of yours that Kalamu could not read.
- [ ] **I7. Pseudonyms** (#214): a project whose analysis listed people (the interview of C9,
  or `bulletin.txt` with *People, places and organisations*). In the dictionary,
  **Pseudonyms**: the column **Replace with** appears. On a name, **Suggest**, **Save**; a
  second name with a replacement typed. On a document's page, the card **Pseudonymised copy**
  → **Show the pseudonymised copy**: every spelling gathered in the entry is replaced and
  marked, and listed under *What was replaced*; a click on a marked name leaves it as written
  there, a second click replaces it. **Export the pseudonymised copy…** writes a text file
  named `… (pseudonymised)` holding the copy and nothing else. The review of the document
  still shows the real names. **Save the replacement table…** writes a workbook and a CSV;
  the dictionary's own export and a project saved to a file hold no replacement (search the
  files for a pseudonym). In a project kept on this computer, the copy is made and exported.
- [ ] **I8. An answer from the passages found** (#323): in a project prepared for the search by
  meaning (B10's), ask a question in **Meaning**, then **Write an answer from these
  passages**. The panel names the provider, how many passages from how many documents and how
  many characters go, and *About $…*; nothing is sent before **Write the answer**. With
  Gemma 4 E2B: it says nothing is sent, and costs nothing. With Gemini: the consent dialog if
  it is the first send; each sentence is followed by its quotations, each opening the review
  on its words; **Passages sent** are listed; **Copy the answer** pastes into Notepad with the
  passages' documents and pages. The same question again: *Asked before: the answer kept is
  shown again, at no cost.* A question the documents do not speak of: *The passages found do
  not answer this question.* **Settings › Spending** shows the answer's cost with the project.
  In a project kept on this computer, only engines on this computer are offered.
- [ ] **I9. A copy in a second place** (#304, yours: the USB stick): **Settings › Storage ›
  Safety copies** → **Also keep a copy in another folder…**, your OneDrive folder. Before
  anything is written Kalamu names OneDrive and says what the copy holds; **Keep a copy
  there**. `Kalamu safety copies` appears in it with one copy, Settings shows its date and
  size, and **Show in File Explorer** opens it. The next day, or with the PC's date moved on
  (yours), the copy is replaced, not added to. Then the USB stick as the folder: quit, unplug
  it, start Kalamu: no error at launch, and Settings says the folder cannot be reached; plugged
  in again, the next launch sends the copy. **Stop keeping a copy there** leaves the copy
  where it is. While a project is kept on this computer, a second place is refused, in a
  sentence naming the project. Once more from the Microsoft Store copy.
- [ ] **I10. A copy opened from another folder** (#304): **Open a copy from another folder…**
  with the copy I9 left in OneDrive: Kalamu checks it and lists it among its copies; opened,
  after asking, Kalamu restarts on it and the database as it was is *Set aside*. A file that
  is not a copy of Kalamu's (a `.txt` renamed `.sqlite`) is refused in a sentence. Open your
  own database's newest copy afterwards.
- [ ] **I11. What the reviews fixed**: transcribe your recording of 30 MB or more with an
  OpenAI model: it is converted and transcribed, where 1.12.0 failed it at every attempt;
  `provenance.json` names the conversion. **Settings › General**, *Pages sent at the same
  time*: `50` typed is kept as `8`. **Settings › Ollama and other servers**: change G8's server's
  address and back: Kalamu asks for its key again rather than sending the old one (a server
  without a key: nothing asked). New job's Mistral models list Z.ai GLM 5.4 and no GLM 5.3,
  and DeepSeek V4.1 Flash is offered for a scanned page; read `bulletin-page.jpg` with each.

- [ ] **I12. What the Mac day fixed** (#378 to #382, #387), on Windows: Settings › Offline
  models with only Whisper Base and Gemma 4 E2B downloaded. New job › Transcribe audio ›
  Whisper (on this computer) chooses Whisper Base; the menu marks the others *(not
  downloaded)*. Choose one: *Start* waits, saying it is not on this computer yet, with
  **Download in Settings**. The same for Language models (on this computer) in Analyse texts.
  A Whisper job started, then Kalamu closed and the model removed: the job's page says
  *Paused by Kalamu* with the model's name, never *Interrupted*. After a Whisper job, New job
  comes back to Whisper and its model; after Tesseract in French, to French. A job's "…" menu,
  a name's menu and its *Rename* box, and the passage menu (Shift + F10) are their content's
  height. **Settings › Storage › Safety copies** with the USB stick nearly full (less than
  1 GB free): the message says no copy was put there and that 1 GB must stay free, never *A
  copy is now kept there too*. H12's moved folder with the stick unplugged: the question at
  launch has **Quit** first and chosen; Enter or the window's cross quits. In French: *1
  segment sur 1*, *Texte de … documents comparés sur …*, *Arrêter à ($US)*.

## Part J: what 1.14.0 added (3 hours)

What reached `main` between `v1.13.0` (9 December) and `v1.14.0-rc1`, each from its decision:
a comparison made from finished work, Ollama found and fed without a terminal, the review's
*Copy text*, Gemini Transcribe 1, and the fixes of the Mac day's second half and of the Ollama
runs by hand. Ollama was tried by hand on a test build of `main`
([decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#tried-by-hand-again-10-december-2026)),
never in an installed copy, and Gemini Transcribe 1 has had no live call. Sends stay under the
brief's limits; the Ollama steps cost nothing.

**Install over your 1.13.0 first**, with your own job database: J1 is that update.

- [ ] **J1. The update**: the first launch of the candidate over 1.13.0 opens with every job
  and project there; **Settings › About** gives 1.14.0 and the DOI line. **Settings ›
  Spending** shows a line **On this computer, nothing to pay** where the month holds a
  Tesseract or Ollama job, never *$0.000*.
- [ ] **J2. Compare with another model, from a finished job** (#361,
  [decision](decisions/2026-12-09-compare-from-finished-work.md)): a finished extraction of two
  or three pages with Gemini, one page corrected and one marked as reviewed. **Compare with
  another model** from the job's page, then from the job's menu in the sidebar (right click,
  the menu key and its ⋯ button). The dialog: the model first, *Other settings* holding the
  prompt and *Thinking*; *Documents* offers **Only the documents you corrected or reviewed
  (N)** first; before Start, *About $… for …* for the new model only and *The results of … cost
  nothing*. The same model asked the same is said before Start. Choose Mistral OCR and Start:
  the earlier model's pages are not paid again (Settings › Spending), and the job's error
  rates say *Measured against the text you corrected or marked as reviewed in “…”, as it stood
  on …*, the job's name a link. Correct the earlier job again: the scores do not move. Then
  with `gemma4:e2b` on Ollama: *Nothing to pay for …: it runs on this computer.*, and the
  page's scores come without leaving and reopening it. From a project, select two documents
  read by one job: **Compare with another model** is offered; with documents of two jobs, it
  says why not. Make the same comparison twice: the second's files do not write over the
  first's.
- [ ] **J3. Copy text, and the job page's latest result**
  ([decision](decisions/2026-12-09-copy-text-is-the-text-file.md),
  [decision](decisions/2026-12-09-latest-result-as-corrected.md)): in a review of a document of
  several pages with a correction, **Copy text** and paste into Notepad: the page shown, with
  the correction, as the `.txt` writes it, with no empty line after it. The arrow beside it,
  **Copy the whole document’s text**: every page, with page lines. The button is reached by Tab
  after the search. On the job's page, the latest result shows the corrected text under *As
  corrected in the review*.
- [ ] **J4. Ollama without a terminal** (#374): with Ollama running and no server added,
  **Settings › Ollama and other servers** says *Ollama is running on this computer.*; **Add it**
  fills the name and address and lists the models with their size. Under **Download a model**, the
  list is chosen by the computer's memory; **Download** a model of under 1 GB (an embedding model
  will do), **Stop** it part way: *Stopped. Ollama keeps what it downloaded*; **Download** again
  goes on from where it stopped, then *… is on this computer. Kalamu tries it now.*, and the list
  says what it does.
- [ ] **J5. Ollama's models at work** (#367 to #375, #410 to #413): New job with `gemma4:e2b`
  reading `bulletin-page.jpg`. *Thinking* offers *None (suggested)* and *High*; the cost reads
  *nothing to pay, on this computer*; after the first page, New job says how long a page takes
  on this server. `provenance.json`'s `read_on` names the server, the model's digest, its
  quantisation and Ollama's version. Pause while a page is read: the job pauses within seconds
  (Ollama's log shows the request ended). In a terminal of yours, `ollama cp` another model onto
  `gemma4:e2b`'s name: the next job asks first, with **Start anyway** and **Try again first**,
  and the trial again says what the model now does; `ollama pull gemma4:e2b` puts it back. The
  search by meaning in B10's project with J4's embedding model, marked *On this computer,
  through …: nothing leaves it*, then *Write an answer from these passages* with
  `gemma4:e2b`. **Save a diagnostics file…** lists Ollama's version and what it holds in
  memory, without the server's address.
- [ ] **J6. One preparation for several photographs** (#53): New job, Extract text, three of
  your photographs. **Turn or crop…** on the first, **Turn right**, then **Do the same for the
  2 other photos**: *Changes kept for … and 2 other photos*, and Undo. On a multi-page image
  file (a multi-page TIFF or pages fetched from a digital library), **Do the same
  for pages**, from 2 to 4: the hint names the pages; a first page after the last is refused in
  a sentence; pages changed outside the range keep their own. **Turn or crop…** reads as a
  button in its row (#394).
- [ ] **J7. Screening** (#51): New job, Analyse, the screening prompt: the research question is
  asked right under the analysis chosen, and Start waits for it (*Write your research question
  under the analysis chosen.*). In a project already screened, read one document again with
  another model and prefer that reading: the screening says *1 document was read again since it
  was read against “…”* and offers **Read them against this question**, which pays for that
  document only. An answer shows across its row, not in the Document column.
- [ ] **J8. Gemini Transcribe 1** ([decision](decisions/2026-12-10-gemini-transcribe-1.md)):
  New job, Transcribe audio, your recording of 20 minutes or more with Gemini. With **Label
  speakers** on, the note under it says *Cut at pauses into … pieces of about 12 min*; off,
  pieces of up to an hour; the diagram counts the same pieces, and changes as the model does.
  Run it with speakers: the transcript reads straight across each cut, speakers named
  throughout, the cost near the estimate. `provenance.json` names Gemini Transcribe 1. Then
  **Analyse this interview**: its files are named after the recording, not after the
  transcript's `.txt`. Write down any word lost or repeated at a cut.
- [ ] **J9. Smaller things**: in **Prompts**, **Delete** and **Reset to default** each ask
  first, naming the prompt, and cancelling keeps it (#388). New job's diagram for **Try on 3
  pages** numbers the pages the sample reads (#215). H6's ceiling at `0.02` with **Pages sent at
  the same time** at 8: the job stops near the ceiling, counting the pages in flight, not
  far past it (#383). A dialog or menu closed gives the focus back to the button that opened it.
  In French at 1280 × 800 (#387): the counts, a screening job's name and the review's header fit.
- [ ] **J10. The second place again** (#381): I9's second place set, then the copy there deleted
  by hand in File Explorer: at the next launch Kalamu sends it again. While a project is kept on
  this computer, the refusal is said at once. After H12's move back to C:, the folder the data
  left says how to come back to it, never as an error.

## The sign-off

A version is published only after this pass, by an approval given on GitHub, not here: the
`release` environment's ([development.md](development.md#releases)). Once the pass is written up,
tag the candidate's commit `v<version>` (or a later commit that changes only documentation,
such as these results and the release notes) and push it. Its run builds the release again
into a draft, then waits at *Publish the release*: in that run, **Review deployments** → tick
`release` → **Approve and deploy**. **Reject** leaves the draft unpublished. The maintainer gives
it; Claude, running the pass, never does.

Approving asserts that:

- the candidate the run's *Release gate* step names (`v<version>-rcN`) is the build this pass
  installed and tried, and the [Mac day](mac-test-day.md#the-sign-off) tried the same one, or
  the release notes say it was not held;
- every step was run or is listed under *Not tried* in [Results](#results), with a reason;
- no failure in Results that should hold the release is left open: each is fixed, which needs
  a new candidate and a new pass of what it touched, or is written in the release notes'
  *Known limitations*;
- the commits since the candidate, which the *Release gate* step lists, change only
  documentation.

A version published without a candidate (the run started by hand with "publish vX.Y.Z without a
candidate") had no pass to sign off; its release notes say so at their top.

## Results

One line per failure, and an issue for each real problem. The first pass's steps are named as
that pass numbered them, in order within each part; its checklist is in the file's history.

### 14 December 2026, 1.15.0-rc1 to rc3 on the Snapdragon (Windows 11 ARM64)

The `v1.15.0-rc1` ARM64 installer (`SHA256SUMS` `d05d8c64…8ce0a`, build attestation verified) was
installed silently over the maintainer's 1.14.0 copy and driven over WebView2 CDP with local
Ollama `0.40.21` (`gemma4:e2b`, `embeddinggemma:latest`) and saved API keys, followed by a
targeted verification of the three UI fixes on `v1.15.0-rc2` (`SHA256SUMS` `d2e02f53…72da`,
build attestation verified) and of the five `#466` local audio transcription fixes on
`v1.15.0-rc3` (`SHA256SUMS` `367cb5db…d163`, build attestation verified, installed silently over
`rc2`). About $0.023 of live Gemini 4 Hydrogen calls in all (theme synthesis, next-interview
brief, search-by-meaning answer and unanswerable check).

**Passed**:

- **Upgrade & clean startup**: automatic pre-update safety copy (`jobs-before-update-2026-12-14`),
  schema migrations 36–39 cleanly applied, 106 jobs and 5 projects intact, Settings › About shows
  `Version 1.15.0` and Zenodo DOI `10.5281/zenodo.24730622`.
- **Pre-1.15 checkpoint (#465) checklist** (all 12 items): cached theme synthesis returned at no
  cost with all word-for-word `sentences[].quotes` intact; simultaneous double next-interview
  brief deduplicated to 1 API call and 1 Spending ledger entry ($0.0056); search-by-meaning answer
  live on Gemini 4 Hydrogen ($0.006, confirming `cacheControl: { "mode": "OFF" }` on the normal
  endpoint), cached on repeat ($0), unanswerable refusal wording (#388), and Ollama cancellation;
  three rapid concurrent `save_settings` persisted across clean `quit_app` and cold restart;
  whole-project `.qdpx` export schema-ordered (`CodeBook → Variables → Cases → Sources → Notes`)
  with fieldwork variables and analytic memos; Windows OneDrive synced-folder detection on both
  `check_data_move` and `check_second_place`; `$state.raw` live updates across sidebar, jobs list,
  review speakers, `CitedEdit::AddEntry`, Themes matrix, Words/Meaning search and pseudonymised
  copy; off-thread `list_jobs` + `project_view` + `dictionary_view` (545 rows) in 34 ms with
  12 ms max frame gap; French server *More choices* (`7 680`, invalid `99999` error and focus
  return); `expand_paths`, YouTube oEmbed title, Ollama discovery, Bodleian IIIF manifest (84
  pages) and thumbnail sniff; `LLVM_MINGW_SHA256` verified against llvm-mingw `20261020`;
  `panic.log` untouched, zero console/page errors.
- **New features since 1.14.0**: five anthropological interview presets (EN/FR), speaker roles,
  `Theme — definition` guide and counter-reading pass, researcher-added entries, fieldwork vs.
  archival metadata, local analytic memos and Markdown export, Themes matrix, kept-here
  enforcement (#463) across synthesis, brief, interview dialog and pseudonymised snapshots,
  graceful **Pause** → **Stop now** (#388, stopping offline `llama-completion` in 0.7 s),
  French default prompts with *Duplicate in French* (#435), custom page labels (#52, `f. 12v` →
  `f. 13r`/`f. 13v`/`f. 14r` in review and exports), Markdown emphasis in `.docx` (`<w:i/>`,
  `<w:b/>`, raw stars stripped, `#` kept) while `.txt` keeps raw marks (#388), input checks on
  prepared pages (#53, spread cleared after fold, low-DPI warning after tight crop), project-file
  image preparations and *Find the files…* fingerprint relinking (#213), RIS reference import
  (#217), persistent pseudonymised exclusions and stale-export refusal (#214), translated
  failed-piece reasons, no-key server connect refusal (#388), skip link on first Tab, 640 × 560
  New job with zero overflow, and catalogue revisions 14–15 (Gemini 4 Carbon replacing Argon;
  GPT-6 >272k note).

- **Local audio transcription fixes on `rc3` (#466)**: `whisper-large-v3-turbo` with
  `translate: true` stripped on job creation (and refused in `Whisper::process`), and a live
  offline `whisper-base` transcription of `interview.wav` with comma-containing vocabulary
  (`Ki-Zerbo, Joseph`, `Madore, Frédérick`, `Ouagadougou`) completed in 2.0 s writing clean
  `.txt` and `.srt` with no `U+FFFD` characters, no prompt echoes and zero console/page errors;
  all five fixes also covered by unit tests and green across CI (`macos-latest`, `windows-11-arm`,
  `windows-latest`, `ubuntu-24.04`, `webkit`, `frontend`) and `App driven` (all 3 platforms).

| Area | What happened on `rc1` | Fix (verified on `rc2`) |
| --- | --- | --- |
| Prompts (FR) | With the French translation banner shown above, the instructions textarea shrank so its text overlapped *Requête envoyée avec chaque page* | `PromptsView.svelte` sets `flex-shrink: 0` on `.editor > *` and `min-height: 12rem` on `.grow`; verified on `rc2` (166 px textarea, 12 px gap, zero overlap) and covered by `e2e/prompt-translation.spec.ts` |
| Audio review › Speakers | In the two-column review at 1280 × 860, adding the speaker Role `<select>` squeezed the Name `<input>` to ~55 px | `SpeakerList.svelte` uses `@container` queries (`max-width: 30rem` puts the label above Name + Role); verified on `rc2` at both 1280 × 860 (stacked label, full `Adama Sawadogo` visible) and 900 × 860 (3-column layout, zero overflow), covered by `e2e/interview-analysis.spec.ts` |
| Interview dialog | Selecting a local model (e.g. `Gemma 4 E2B`) showed `Estimated cost: $0.000` instead of *nothing to pay, on this computer* | `InterviewDialog.svelte` and `interviewStart.svelte.ts` read `nothing_to_pay` as `ScreeningDialog.svelte` does; verified on `rc2` (*rien à payer, sur cet ordinateur*) and covered by `e2e/interview-analysis.spec.ts` |

**Not tried**: Mac-only and Linux-only items (#389, #87); offline OOM retry under real memory
exhaustion (#380); `gemini-4-hydrogen` batch endpoint with `cacheControl: { "mode": "OFF" }`;
opening whole-project `.qdpx` in NVivo / MAXQDA / ATLAS.ti (#285); and maintainer-only hardware /
external-drive steps already listed under 1.14.0.

### 11 December 2026, 1.14.0-rc2 and rc4 on the Snapdragon (Windows 11 ARM64)

The `v1.14.0-rc2` ARM64 installer, checked against `SHA256SUMS` (along with `kalamu-samples.zip`
and `Kalamu_1.14.0_arm64-symbols.zip`) and installed silently over the maintainer's 1.13.0 and
own job database, driven against the installed app with local Ollama `0.40.21` running and saved
API keys, followed by a targeted re-check on `v1.14.0-rc4` (`SHA256SUMS` `45efcb83…2f0b`,
installed silently over `rc2`). About $0.24 of cloud calls in all ($0.032 Mistral OCR 4.1,
$0.033 OpenAI GPT-6.2 Sol, $0.071 OpenAI GPT-6.3 Astra, $0.103 Gemini Transcribe 1).

**Passed**: J1 (update safety copy, 89 jobs and 5 projects intact, DOI in About, local models
under *On this computer, nothing to pay* in Spending); J2 (compare from job page, sidebar menu
and project selection, zero re-billing of cached Gemini pages, frozen scores unchanged after later
edits, Ollama comparison and live score update); J3 (*Copy text* with no trailing newline, *Copy
the whole document's text*, *As corrected in the review* on the job page); J4 (local Ollama
detected and added in one click, `embeddinggemma:latest` downloaded, stopped mid-way, resumed and
tried); J5 (in part: `gemma4:e2b` streaming, `read_on` digest and `timing` in `provenance.json`,
mid-page pause cancelling Ollama in 0.5 s, changed-digest prompt after `ollama cp`, local search
by meaning and answer, diagnostics zip without server address); J6 (in part: outlined *Turn or
crop…* button #394, *Do the same for the 2 other photos* with Undo, *Do the same for pages* on a
4-page TIFF with range check); J7 (in part: research question under analysis, full-row answer
#406, re-read offer after Tesseract); J8 (live Gemini Transcribe 1 on 35-minute CERFI recording:
3 of 3 pieces in 38 s for $0.098, four speakers labelled, interview analysis named after the
recording; `#384` verified on `interview-two-speakers.wav`, 11 of 11 turns with speakers labelled
for $0.005); J9 (Prompts delete/reset dialogs #388, sampled page numbers #215, $0.02 ceiling at
concurrency 8 pausing at exact $0.020 #383, Escape focus return, French 1280 × 800 fit #387); J10
(kept-project refusal and re-send after deleting the second-place copy); plus previously untried
checks I12 (Tesseract and French remembered on cold restart), A6 (missing WebView2 native
message), G15 (`kalamu.pdb` resolving Kalamu's Rust frames), B3, B8 and G3.

| Part | Step | What happened | Fix |
| --- | --- | --- | --- |
| J5 | New job right rail | With *nothing to pay, on this computer* (Ollama and Tesseract), the model name and pace note wrapped into a narrow vertical column | `StartPanel.svelte` wraps the cost onto its own row when needed; Playwright check in `e2e/model-load.spec.ts` |
| J6 | New job file list | Beside the outlined *Turn or crop…* button (#394) and page-status text, photograph filenames collapsed to ~2 characters wide at 1280 px | `FileList.svelte` lets the action controls wrap beneath the filename cleanly; Playwright check in `e2e/prepare-pages.spec.ts` |
| H14 | 640 px @ 150% | *Export descriptions* modal clipped off the right edge at 640 × 560 and 150% text size | `Dialog.svelte` and `ExportDialog.svelte` size within the viewport with scroll; Playwright check in `e2e/text-size.spec.ts` |
| J7 | Screening cost wording | Screening dialog showed `Estimated cost: $0.000` for local Ollama `gemma4:e2b` | `ScreeningDialog.svelte` shows *nothing to pay, on this computer*; Playwright check in `e2e/screening.spec.ts` |
| J9 | Ceiling file counter | When a job paused at its ceiling (`5 of 12 pieces`), the `Files` row briefly lagged at `4/12` | `JobDetail.svelte` flushes `readProgress` immediately on pause or end (untracked, so filtered lists never loop) |

**rc4 verification (11 December 2026)**: all fixes above passed on the installed `v1.14.0-rc4`
ARM64 build — *New job*'s right rail renders `gemma4:e2b`, its pace note and Tesseract 5 at full
width (`287 px`) above *nothing to pay, on this computer*; `sideways-page-75.jpg` renders on one
line (`238 px`) above *Turn or crop…*; *Export descriptions* fits inside `640 × 560` at 150% text
size with zero overflow (`Close` and `Export…` inside the viewport); the screening dialog displays
*nothing to pay, on this computer* for local models (no `$0.000`); a renamed copy of
`dodington-1755.jpg` was blocked from cloud providers by content hash (H3); and **GPT-6.3 Astra**
passed a live API extraction on `sideways-page-75.jpg` (`gpt-6.3-astra` only in the picker,
replacing `gpt-6.2-astra`; 18.1 s, 4,029 input / 970 output tokens, `$0.071` billed against
`$0.072` estimated, 3,762 characters of French prose, zero errors).

Faults left open (none holds 1.14.0): after removing an older Ollama server and re-adding Ollama,
historical Spending entries for the removed server display its raw server id (`own-36a21ed8`) and
`Not priced`; at Gemini Transcribe 1's 12-minute cuts, speaker numbering restarts per piece and a
short phrase at the boundary can repeat once; two different models screening the same question show
stacked re-offer banners without naming which model each banner belongs to.

**Not tried**: J10's move back to `C:` notice (requires moving the data folder to an external
drive / H12); maintainer-only and hardware-dependent steps from Parts A to I (A7, D6 Narrator,
F1–F3/F5 provider dashboards, F8–F10/F15, F22 Mac, G2 damaged database, G9 second PC, H9/H10/H12/
H13/H15, I9 USB/date checks, Store MSIX copy in G14/I9). Six Store and guide screenshots
(`08-new-job.png`, `10-offline.png` and `sample-first.png`, EN and FR) were retaken at 1920 × 1080
(1280 × 720 at 150%, light theme, folded sidebar).

### 30 November to 1 December 2026, 1.12.0-rc1 to rc3 on the Snapdragon (Windows 11 ARM64)

The installer's copy, over the maintainer's 1.11.0 and own job database, driven by Claude with
computer use. **rc1** (30 November): H1, H6 to H8, H11, H14, H16, H17 and G8's reading passed in
whole or part; faults fixed in rc2 (#322): New job from a kept project offered cloud models
(H2), the ceiling's notice behind **Spent** (H6), a Tesseract job priced at $0.000 (H7), the
library's error not wrapping and **Stop** doing nothing during a fetch (H16, H17), **Show in
File Explorer** opening the parent folder (H11). **rc2** (1 December): H2, H3, H5, H6, H7, H11,
H17 and G8's analysis passed; four small faults fixed in rc3 (#326): the scroll carried from
screen to screen, **Remove** deleting a key at once, Start's missing reason for a model that
needs a language, the set-up card cutting names. **rc3** (1 December): those four fixes passed,
in English and French, and Gemini 4 Carbon's estimate follows its December price (#324).

Faults left open: Gallica answers 403 to a manifest (H16, a known limitation); the model list's
`updated` date stayed 24 November when #324 changed two prices; changing the interface's
language puts Settings back at its top; each fetched page reads *1 1*, *2 2* (H17). None holds
the release.

**Not tried**, the maintainer having stopped the pass after rc3's fixes: H9, H10, H12, H13 and
H15 (the maintainer's system settings and USB stick); H3's renamed copy, the search by meaning
and the dictionary in a kept project; H4's sample; H5's kept project saved and opened; H11's
copies for listening; H14 in a 640-pixel window; G1 to G7 and G9 to G15 (G15 needs Kalamu
started from the maintainer's PowerShell); Parts A to F. So #284, #287, #288 and #289 stay
open.

### 22 November 2026, 1.10.0-rc2 on the Snapdragon (Windows 11 ARM64)

The `v1.10.0-rc2` validation build's ARM64 installer, checked against `SHA256SUMS` and
installed silently through the Windows shell over rc1, driven by Claude with computer use on
the laptop's screen (made the main display: the external screen cannot be seen from the
session). The rc1 fixes were tried first, then the rest of the pass, in the maintainer's data
and in the second data folder of the screenshots. About $0.80 of Gemini, OpenAI, Anthropic and
Mistral calls in all, $0.34 of it GPT-6.2 Sol runs to provoke an empty answer.

**Passed**: every rc1 fix tried: *Clear unused results* counts first; WebView2's absence
reported by Kalamu's own message, in the system's language, naming the logs folder; a later
job's files carry its set-up's label; *Download in Settings* brings the missing Tesseract
language; Mistral's `#` hidden; the region card away from its region; the Undo toast still
there at 10 s and taken by Ctrl+Z; *Add an existing job* within its width; the Map's close
points spread; *Export the whole table*; the workflow's step names in French; an rc1 project
file opened with each job finished and counted as the card counts them; the interview's
Markdown memo and quotations table; Escape in the interview dialog closing the list first and
the draft kept; GPT-6.2 Sol's wholly empty analysis refused with its reason instead of kept
(it answers that issue at medium thinking). And A1, A10, B1, B4, B5 (in part), B6, B7, B10
(EmbeddingGemma 2 prepared, paused, resumed after a restart, about 2½ minutes for 376
passages on the processor), B11, B12, B13, C2 on print, C5, C6, C7, C9 in part, C11, C12, C14
in part, D1, D3, E3, the readings of GPT-6.2 Sol and Gemini 4 Neon on the 1755 page and a
newspaper page (F7, F14), and OpenAI's and Anthropic's batches collected within minutes.

| Part | Step | What happened | Fix |
| --- | --- | --- | --- |
| B15 | Text too long, offline model | *Summary and keywords* on 47,621 words with Gemma 4 E2B: no warning, Start on; a job made whose piece failed, with Retry and Resume offered | Every analysis that sends its text whole is measured against the model's limit: New job names the text above Start, which stays off, and the engine refuses such a job before anything is recorded |
| F2 | Mistral batch | Mistral OCR's batch refused (HTTP 400), its HTML error page shown as the message under each file | Mistral's batches go as an uploaded JSON Lines file, never inline (two photographed pages passed the 2.5 MB an inline request may hold); an HTML, empty or over-long error body becomes one sentence naming the provider and the status |
| C | Comparison | At 1280 × 720 the readings popover's top runs under the pane's sticky bar | Placed again as the pane scrolls the stepped-to words into view; an end-to-end test at 1280 × 720 |
| B, C, F | Estimates | Three models on a newspaper page and the 1755 page $0.27 against $0.12; the interview analysis $0.024 against $0.013; a strip read again with Claude priced as a whole page | Each model's own thinking on a page (Gemini 4 far more, GPT-6.2 far less), a PDF's small print priced as dense from its text layer, the interview's longer answer, a region as its share of the page: the measured cases now within 0.9–1.25 |
| C3 | GPT-6.2 Sol | Its empty answer at low thinking asked again four times the same way (about $0.14), and the error says "Try again" | A wholly empty answer is asked again one thinking level up (low, medium, high at most), the kept answer records its level, and the failure names the levels tried |
| — | Interface | *What to check* opened Claude's item on Gemini's entries; a name added by hand labelled as written by a model in search; the move hint over the region; "2 of 3 pieces" for 6 while running; a project file's jobs listed minutes late; no Save in view in the correction editor at 1280 × 720 | An item opens on its own set-up; a hand-added name is *Written by you*; the hint moves to the foot; all pieces counted from the start; the job list read again after opening a file; Save and Discard kept in view; and a handwritten page's passage starts on a new prompt, *Handwritten document or manuscript* |
| C9, C10, C6 | Exports | The interview analysis writes no `.xlsx`; its memo prints an empty "Guide themes not found" heading; an `.srt` cue of 0.27 s | The interview writes its tables as `.xlsx` too; an empty heading is left out of the memo; subtitles cut into cues of even length, at least a second, alike in `.srt` and `.vtt` |

**Not tried**: A2, A3, A5, A7–A9, B3, C3, C4, C8 and E2 again (passed in rc1, unchanged); B2
(touchpad); B8's saved pipeline; B9; B14's exports; C1's exports; C9's guide and French
halves; C13; D2; D6 (Narrator); E1 (no such cell in the tables made); the deletion of batch
files at the providers (F1, F3); F4–F6, F8–F13, F15–F21 (networking, another account, the
maintainer's own interview and materials); F22 on the Mac. The five screenshots that no longer
matched were retaken in both languages, at 1280 × 720 logical on the laptop's screen at 150 %
(1920 × 1080).

### 21 November 2026, 1.10.0-rc1 on the Snapdragon (Windows 11 ARM64)

The `v1.10.0-rc1` validation build's ARM64 installer, checked against `SHA256SUMS` and
installed silently through the Windows shell, driven by Claude with computer use on the
laptop's screen (the external screen sat behind system overlays its screenshots could not
see). The pass ran on the maintainer's data, then in a second, empty data folder used for the
Store and guide screenshots. About $2.80 of Gemini, OpenAI, Claude and Mistral calls in all.

**Passed**: A1, A2 (the notification-area icon and toast not seen), A3 and D5 (Resume from the
keyboard), A5, A8, A9, B3, C3, C4, C8, C13 with Gemini Embedding 2, E2 (the `.xlsx` in French
Excel), the photograph check on made retakes, the screening dialog, its rows, Keep and export,
a project file saved and opened on Windows (no key in it), a sample of three pages and its
page, the interview analysis with the researcher's own themes, the Map, a drawn region, the
first-send consent for each provider, and every guide link from the app in both languages.

| Part | Step | What happened | Fix |
| --- | --- | --- | --- |
| A4 | Clear unused results | Asked without saying how many answers or how much space, then said there was nothing to remove | Counted first: "nothing to remove" without asking, or so many answers of about so much |
| A6 | WebView2 missing | Tauri's own English "Could not find the WebView2 Runtime" came first; Kalamu's message never showed | WebView2 checked before Tauri starts, through Kalamu's message |
| B, C | Estimates | Newspaper pages cost about 3.4 times the estimate; the screening dialog showed $0.018 for $0.20 billed | Thinking and dense pages counted, each document of an analysis priced; the screening dialog's first estimate to try again |
| C3 | GPT-6.2 Sol | An analysis of a 4,800-word issue came back with every field empty, stored as a success | Refused and asked again, then failed with the reason |
| C9, C10 | Interview files | No Markdown memo and no quotations `.csv` | Written whatever the usual formats, those added |
| C | Comparison | A difference of "(no text)" against "(no text)"; the readings popover cut at 1536 × 864 | Blank differences left out; the popover kept inside the pane |
| F22 | Project file | Its jobs came back "Waiting" with Resume; 7 jobs in the dialog, 6 on the card | Each job's status kept, rc1 files repaired; jobs counted as the card counts them |
| — | Two jobs, one file | A LightOnOCR job's files replaced a Tesseract job's on the same PDF | A later job adds its model's label to its file names |
| — | Interface | *Add an existing job* cut on the right; the Undo toast gone in seconds; Escape lost an interview's text; the Map under the window's edge and its points on one another; English prompt and step names in French; *Download in Settings* without the language; Mistral's `#` shown; the region card over its region; *Export this table* exporting every row | Each fixed; the export button says *Export the whole table* |

**Not tried**: A6 again after its fix, A7, A10 in full, B1, B2, B4–B10, B12–B15 in full, C1,
C2, C5–C7, C11, C12, C14, Part D, E1, E3, E4, and Part F except F20 and F22 in part. LightOnOCR
took over four minutes a page: it runs on the processor on a Snapdragon by design.

### 17 November 2026, 1.8.0-rc1 on the Snapdragon (Windows 11 ARM64)

The `v1.8.0-rc1` validation build's ARM64 installer, installed over an earlier GitHub copy,
driven by hand through the interface. About $0.09 of Gemini and Mistral calls in all.

**Passed**: A1, A2 (WebView2's own message first, then Kalamu's naming the logs folder, in the
system's language rather than the interface's), A3 (the window reopened with the job done), B1
with the mouse and the arrow keys, B3, B5 on the four-page *Daily Nebraskan* issue's Directory
of Advertisers (59 rows; a cell corrected, a row added and one removed; `.csv` and `.json` with
`file`, `page` and `position`), B8, C1, C2 (`page_resolution` in `provenance.json`; ALTO not
written by default, so not read), C3, D1, D2, D4, and E as far as the file goes (`'=`, `'+` and
`'@` written, `-2201` kept a number).

| Part | Step | What happened | Fix |
| --- | --- | --- | --- |
| B2 | Text regions, Mistral OCR | Mistral writes each paragraph on one line, so the estimated lines were one per paragraph, the block's full height, and the words tall slivers across it | Estimated lines wrap a paragraph into the lines its block's shape holds, in the review and in ALTO |
| B5 | Records, cost | Estimated $0.019, cost $0.038: the estimate priced a records analysis as one whole read | Priced page by page, as it runs |
| B5 | Records, New job | "How it works" said "Read whole, as one piece" and "One row per document"; `.csv` unticked | The records steps of their own; `.csv` ticked |
| B5 | Records, export | `corrected` is set on every row of a corrected page, as [formats.md](formats.md) says, where this checklist expected the changed rows alone | To decide |
| C1 | `.xlsx` refused | The refusal went on to say Kalamu reads Excel | Excel taken out of the sentence |
| C3 | Language data deleted | "In use by a job" stayed after the job ended, Remove disabled until another tab was opened | The list follows the end of a job |
| D3 | Language pickers | With text in the box, Escape emptied it and the whole list opened again (WebView2 clears a search box on Escape, which reopened the list) | Escape closes the list and keeps the text |
| D4 | Readings | An empty reading was labelled "om." | "(no text)", set apart from the models' text |
| E | CSV in Excel | French Excel opens a comma-separated file in one column, so the apostrophe could not be seen at work there | To decide |

**Not tried**: the notification and the notification-area icon in A3, and the touchpad in B1
(the external screen, in HDR, could not be seen from the session driving the test); A4 (it
deletes stored answers for good: left to the maintainer); B4 and D5 (Narrator); B6 and B7 (no
register scan, no page that fails); C4 and C5; all of Part F (OpenAI's first-send consent left
to the maintainer, and the providers' Files pages are on the maintainer's accounts).

Afterwards, in the repository:

- the roadmap's *Next*: the lines tried struck from the "to try by hand" lists, with what was
  found; [#148](https://github.com/fmadore/Kalamu/issues/148) and
  [#144](https://github.com/fmadore/Kalamu/issues/144) closed once only their Mac lines are
  left, which move to item 3;
- item 4 (economy mode) with the batch files' live run, and
  [live runs](decisions/2026-11-03-live-runs.md) with its costs;
- then the 1.8.0 release notes, its *What's new* in [store-listing.md](store-listing.md), and
  the release steps in [development.md](development.md#releases).
