Kalamu 2.3.0 reads a project's texts as a whole (**a word in context**, **your quotations checked**,
**a timeline**), gives translations **a glossary**, exports **TEI**, keeps **the whole Zotero
reference**, and works offline in more languages and scripts: **recordings and print from Central
Asia**, **handwritten German**, **printed Arabic and Urdu**, **older Hebrew print**, and **texts in
African languages**. For what 2.2.0 changed, see the
[2.2.0 release](https://github.com/fmadore/Kalamu/releases/tag/v2.2.0).

## What is new since 2.2.0

### Read a project's texts as a whole

Nothing is sent and no model is asked
([#570](https://github.com/fmadore/Kalamu/pull/570),
[decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-23-reading-a-corpus.md)).

- **Words in context**, in the project's **Search**: every place a word stands, with the words
  around it, how often it occurs over time and in each document, and the words often beside it.
- **Quotations**, in the same place: one passage, or every quotation of a Word draft, checked
  against the project's documents and marked **Exact**, **Close**, **Differs** or **Not found**,
  with the page it is on.
- **Timeline**: the project's documents by the date in their descriptions, collections and tags
  compared. A date Kalamu cannot read is listed, never guessed.

### Translate, export and decide

([#571](https://github.com/fmadore/Kalamu/pull/571),
[decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-23-finishing-shipped-features.md))

- **A glossary for translation**: the terms whose translation you choose, typed in New job or
  filled from the project's dictionary. Each page is sent only the terms found on it.
- **TEI XML**, written by rule from what Kalamu already knows: pages, lines, speakers, times,
  unclear readings and your description of the source.
- **The whole Zotero reference kept** with each document it fills, and its citation key in tables,
  export profiles and `provenance.json`.
- **A register's entries that run over a page**, on one row in a second table.
- **Check the thresholds on a sample…**, in a quick decision: decide some files by hand without
  seeing the model's answer, and see how often two thresholds are wrong.

### Offline, in more languages and scripts

Error rates are Kalamu's own, on small samples: try a few of your pages or minutes first.

- **Recordings from Central Asia** ([#575](https://github.com/fmadore/Kalamu/pull/575),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-23-central-asian-languages.md)):
  **GigaAM Multilingual v2** (828 MB) transcribes Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen, and
  sixteen languages of the Caucasus, Russia and Europe. On sentences read aloud, 4 to 12% of the
  words were wrong; interviews were not measured.
- **Print from Central Asia**: Tesseract reads Kazakh, Kyrgyz, Uzbek in both scripts, Tajik,
  Uyghur, Mongolian and Pashto.
- **Four downloads for one script each** ([#577](https://github.com/fmadore/Kalamu/pull/577),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-23-specialist-ocr-models.md)):
  **Historic German Handwriting 1B** (Kurrent), **Nuqta OCR 0.8B** (printed Arabic), **Urdu Nastaliq
  OCR 2B** (modern print) and **Hebrew (older print)** for Tesseract.
- **Texts in African languages**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-26-afriqueqwen-8b-offline.md)):
  **AfriqueQwen 8B** (5.0 GB, for a computer with 16 GB of memory), by McGill NLP, translates, corrects
  and analyses texts in twenty of them. Of eighteen short texts it translated thirteen, most of them
  better than Gemma 4 E4B or 12B, above all from Yoruba and Zulu. Five came back empty or untranslated,
  four of which it translated once the prompt named their language: the
  [guide](https://kalamu.frederickmadore.com/guide/offline/#texts-in-african-languages) says how.
- **Good for:** and **Licence:** on every offline model, in Settings and `kalamu-cli models`.

### Scans read as they land

- **`kalamu-cli watch`** reads each new file of a folder with a pipeline, as your scanner saves it, until
  you press Ctrl+C. **`run --only-new`** does it once, for what the pipeline has not read yet. The app
  itself still never starts a job on its own
  ([#589](https://github.com/fmadore/Kalamu/issues/589),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-25-a-folder-watched-from-the-command-line.md)).
- **`--turn` and `--split-double-pages`**, for `run`, `runs start` and `watch`, turn the images of a folder
  scanned on its side, and read its double pages as two
  ([#607](https://github.com/fmadore/Kalamu/issues/607),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-25-every-page-turned-from-the-command-line.md)).

### On a server of your own

- **Soma-1X Lite on your own server** writes ALTO XML, PAGE XML and a searchable PDF, as the one Kalamu
  downloads: its trial now finds that it **says where its text sits**. Choose **Try again** beside a
  model you added earlier ([#84](https://github.com/fmadore/Kalamu/issues/84),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-25-soma-on-a-server-of-ones-own.md)).

Everything above is also in `kalamu-cli`. The [guide](https://kalamu.frederickmadore.com/guide/)
explains each feature in English and French, and the
[privacy policy](https://kalamu.frederickmadore.com/privacy) (effective 26 December 2026) says what
each sends and keeps: a glossary's terms go to the translation's provider with the page, and the
new models are downloaded from Hugging Face.

## Changed and fixed

### The first launch, and what users reported

- **The first launch opens on *Welcome to Kalamu***, which shows where your material would go and what
  it would cost. No version since 1.10.0 showed it: Kalamu opened on New job, where nothing could run
  yet.
- **A server that starts only when it is asked** is waited for, up to three minutes. *Connect* gave up
  after ten seconds and said that nothing answers
  ([#606](https://github.com/fmadore/Kalamu/issues/606)).
- ***Compare with another model*** opens on a model the job has not used. It could open on the one the
  job had just used, and refuse it only once you pressed *Start*
  ([#607](https://github.com/fmadore/Kalamu/issues/607)).
- **A searchable PDF, ALTO or PAGE XML that a model cannot give** is said to be left out, in New job, on
  the job's page and by `kalamu-cli`. It was missing without a word. The job's page offers the workflow
  that gives it ([#607](https://github.com/fmadore/Kalamu/issues/607)).
- **A workflow step read by Tesseract** asks for the documents' **Language**. The list was headed
  *Translate into*.
- **The tables that Mistral OCR reads are in the text.** Every version so far lost them, and left
  `[tbl-0.html](tbl-0.html)` where each one stood. Earlier jobs keep what they hold; a new job with the
  same model and settings reads those pages again, which is paid for
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-25-tables-a-model-writes-in-html.md)).
- **A page's table shows as a table**, in the review, in Word and in TEI, when the model marks it as one:
  Mistral OCR, LightOnOCR-3 and Soma-1X Lite do. The marks (`<tr><td>`) stood in the text, and counted as
  words in a search or a comparison. A text file has a line for each row and a tab between two cells
  ([#607](https://github.com/fmadore/Kalamu/issues/607)).
- ***Use this reading*** no longer glues a word it adds to the next one.
- **Letters from another alphabet are pointed out**, such as a Cyrillic letter in a Yoruba word, which looks
  right and which no search finds. The review names the words, and so does `kalamu-cli`. Choose the job's
  **Language**: with *Detect automatically*, only words that mix alphabets are named
  ([#607](https://github.com/fmadore/Kalamu/issues/607)).

### Faults found by an audit

Earlier versions have them too
([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-24-faults-an-audit-found.md)).

- **A pseudonymised copy no longer carries the person's name**: it was sent, and its results
  written, under the document's own title or file name. The copy now also replaces names cut by a
  hyphen at a line's end or touched by a note's number, and lists the surnames and first names left
  standing alone, with a button to replace each.
- **A cell typed just before *Mark as reviewed*** is kept. It was lost, though it stayed on screen.
- **A file of your own is never replaced by a result.** A `letter.txt` you had written beside
  `letter.pdf` was replaced by the first job that wrote text there. The job now writes beside it,
  under its model's name.
- **A new question set, export profile, workflow or pipeline** no longer takes the place of one of
  the same name: it is numbered, and for a pipeline Kalamu asks first.
- **Text files saved by older Windows programs** keep their accents, and **Word files** are read with
  their notes, text boxes and no-break hyphens. Files that held none of these read as before, so
  nothing is paid for again.
- **The spending ceiling holds in the cheaper mode**: a job sends what the ceiling leaves room for,
  and the rest once that is back, as its page says. The month's ceiling counts the batches every
  job has out.
- **The cheaper mode wastes less.** When the connection drops while pages are sent, the job pauses
  and goes on by itself; its pages failed before. One odd answer from a provider's server no longer
  gives a whole batch up, and a job deleted while its batch is sent has it stopped at the provider:
  both were billed, their answers never read. A page sent again on its own keeps its glossary.
- **An answer you pay for is kept, or counted.** One that had ended when the connection dropped is
  kept, and a long analysis by a Mistral model is no longer stopped after 15 minutes: both were
  billed and lost. An answer with no text, a text your own server read only in part and a video too
  long for one answer now count in the cost.
- **Very long requests are priced as they are billed.** Eight models cost about twice as much above
  200,000 or 272,000 tokens, which the estimate, the ceiling and *Spending* did not count.
  Photographs in an analysis are now estimated as pictures, and a price typed alone for a model on
  your own server is used.
- **A Word file is priced by its text**, not by the size of its file, which counts its pictures. In the
  cheaper mode, a short one in which there was nothing to find failed after it was paid for.
- **Nothing to pay** is said in words for a model on your computer in *Proposed merges*, a workflow's
  steps and the rest of a sample, no longer as *about $0.000*.
- **Opening Settings no longer starts a server you pay for.** *Ollama and other servers* asked every
  saved server which models it has, which woke one that starts when it is asked. A job with failed
  pages and the diagnostics file did too. Only servers on your computer or its network are asked now.
- **A quotation is always the speaker's words.** A synthesis or a brief across interviews could quote
  what an earlier model had written of a passage. In a new job, a Word file is cited by its
  paragraphs: without empty lines between them, the whole file counted as one passage.
- **A draft's quotations** are all checked after a name such as *‘Abd al-Qādir*, and a long one that
  is exact is no longer said to differ because it runs over a page.
- **A theme's synthesis stays with its theme** when you open another while it is being written.
- **A bibliography file is read as its author wrote it**: BibTeX's abbreviations, *and others*, two
  entries on one line, and unpublished works in RIS. Merging two documents keeps the reference.
- **The record of a pipeline or a workflow** names a quick decision's questions, a translation's
  glossary and the names to spell, and copies each prompt to the letter.
- **An accent written apart from its letter is joined to it.** Some models write *ó* as two characters
  here and there, which a search, a word count or a table took for another spelling. A comparison and
  the error rates no longer count it as a difference, and a quotation written that way is no longer
  left out.
- **A caption beside a picture** is kept in Mistral OCR's text. What your own server transcribes is
  recorded with its language's code and the format its answer came in.
- **Arabic and Hebrew read the right way in the files Kalamu writes.** Chrome and Edge found an Arabic
  word of a searchable PDF only when it was typed backwards. ALTO and the review now place a block's
  words from its right edge, and a Word file says which paragraphs read right to left.
- **A searchable PDF keeps its pages.** Some PDFs came out white. One changed since it was read is
  refused with the reason, as its text could lie over other pages.
- **ALTO gives each page of a TIFF its own size**, not the first page's.
- **Subtitles in Japanese, Chinese and Thai** are cut into cues a screen can hold. A long line was one
  cue, gone before its end.
- **A TIFF that its scanner marked as lying on its side** is read upright, as a phone's photo is. It was
  read sideways. Earlier jobs keep their readings; a new job reads such a page again, which is paid for.
- **You can draw a region on a photo split where its two pages meet** (*Two pages side by side*, under
  *Turn or crop…*), and have it read again. Kalamu said that the page was not in the file.
- **Lines on a photo you turned, cropped or split** match its text better in the review, where the
  model placed only blocks and Kalamu works out the lines. In ALTO and PAGE XML, those of a turned
  photo ran across its text. If you moved such a line yourself, check it: it may now stand for other
  words.
- **More of your files are read.** Two kinds of TIFF failed on every page (colour JPEG, and colours
  stored one after the other), and a recording made in a browser (WebM), which does not say how long
  it lasts, could not be converted.
- **A long text saved on Windows is cut at its paragraphs** before it is corrected or translated, not
  wherever a line ends. A **Word file** too long for its model is refused before it is sent.
- **The search by meaning prepares documents made of several images**, which it skipped.
- **A set-up moved to this computer**, in a project kept on it, keeps what you chose: speakers, times,
  English, thinking and the page before.
- **Keep on this computer stops a job that is already sending** the project's files, and the
  preparation of its search by meaning. Both went on to their end.
- **A text or a recording changed while its job runs** is refused, no longer sent as the file you
  added.
- **What you typed is not lost when you leave a screen**: the changes to an analysis, the names of
  the speakers and the guide of the next interview are kept, or Kalamu asks first.
- **A question turned into another kind and back** keeps its choices, and what each one means.
- **Closing Kalamu while a project is prepared for the search by meaning** asks first, as it does for
  a job.
- **A list of servers that cannot be read** is said, in the app and by `kalamu-cli`. Your servers
  vanished without a word.
- **Moving Kalamu's data** stops at a file or a folder it cannot read, and names it. It was left
  behind in silence.
- **A shared file that is refused** (prompts, a pipeline, a workflow) leaves none of its prompts
  behind.
- **A quick decision's sort stopped half-way** changes nothing. What it had decided looked like your
  own decisions, which a later sort leaves alone.
- **On the screens**: a job's page that cannot be read says why, files added twice are listed once,
  *Documents like this one* says when it fails, the keyboard keeps its place after *Clear*, and pages
  fetched from a library have their own line in *Storage*.
- **In a project**, the documents table is no longer cut off in a narrow window, and a long tag wraps.
  A screen reader says why each page is in **To check**, and finds **Search**, **Timeline** and
  **Map** by their heading. A workflow step that only waits its turn no longer looks like a warning.
- **Logs and the diagnostics file** can no longer hold a document's title or words from it.
- **What you delete leaves the search**: a job deleted with `kalamu-cli` at once, and the vectors of
  a picture or a recording with its document.
- **A copy of your results never replaces a file unasked.** *Export the answers* asks first.
  `kalamu-cli export` names the files already there and writes nothing: a script that exports again
  into the same folder now needs `--replace`.
- **`kalamu-cli` keeps the computer awake** during a job, as the app does. New: **`pause`** and
  **`cancel`** stop a job that the open app runs, and a job renamed or deleted in a terminal changes
  in the window at once. **`--wait-for-connection`** goes on by itself once the provider answers again.
- **Also in `kalamu-cli`**: a file whose name is not UTF-8 is named instead of ending it, a pipeline
  run again from its file adds its prompt once, a server's key can be piped in while Kalamu is open,
  and its diagnostics file on Windows holds the right logs after the data folder has moved.
- **Project files are checked more closely** before they are opened: update before you open one
  that someone else sent you. A project opened on another computer writes its results in its own
  folder when the one it wrote in is not there.

### Faults found by a second audit

Version 2.2.0 has them too
([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-26-eight-faults-a-second-audit-found.md)).

- **Undo no longer takes back a later correction.** In the review, it put all of a document's corrections
  back as they were, so a name or a mark you had corrected since was lost with it. It now goes as soon as
  you correct something else there.
- **What you correct in the lists of a long interview is kept in its answer.** For one read in parts, a
  name you renamed, added or removed stayed as the model wrote it, in the review and in the files. Such
  corrections have to be made again.
- **A REFI-QDA project marks the words you quoted.** In a text saved on Windows, each quotation was placed
  too far, by one character for every line before it. A document whose file has changed since it was read
  is left out, as its quotations would fall on other words.
- **A project's REFI-QDA file holds every document.** Those you had not analysed could be missing without a
  word. They are there with their text, and the documents that cannot be in the file are named, with the
  reason.
- **A page fetched from a library stays the page you worked on.** When the library changed its volume, a
  page could be replaced by another, under the results and the corrections made on it.
- **Two files whose results would share a name**, such as `scan.pdf` and `scan.provenance.pdf`, no longer
  write over each other's.
- **`--allow-send` agrees for one command**, in the search by meaning as everywhere else. It went on
  agreeing while the app stayed open.

### Eleven more, and large projects

Version 2.2.0 has these faults too
([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-26-eleven-more-faults-and-large-projects.md)).

- **A document made of two files that one job had read** (*Merge into this one*) opens again. Its page and
  the search by meaning said that *This screen stopped working*, and the word search opened the wrong file
  of the two ([#636](https://github.com/fmadore/Kalamu/issues/636)).
- **The same reply given by several people** stays one line for each in a recording transcribed offline.
  Three *Yes.* in a row became one, of the first speaker. Transcripts you already have keep what they hold
  ([#634](https://github.com/fmadore/Kalamu/issues/634)).
- **A page that an offline model did not finish** fails and says so. Its beginning was kept as the whole
  page, without a word ([#635](https://github.com/fmadore/Kalamu/issues/635)).
- **Two readings chosen one right after the other** in the review (*Use this reading*) both stay. The second
  took the first back ([#641](https://github.com/fmadore/Kalamu/issues/641)).
- **A recording that two models cut into different parts** is compared minute for minute. Twelve minutes
  could be scored against twenty-four, and right words counted as errors. Open such a comparison again: its
  scores and what it lists to check may change ([#642](https://github.com/fmadore/Kalamu/issues/642)).
- **A comparison made from another comparison** names each job its reference comes from, with its date. It
  named the first one alone ([#643](https://github.com/fmadore/Kalamu/issues/643)).
- **An answer written from a search by meaning** stays with its own passages. The same question asked in
  another collection could show the first one's answer
  ([#633](https://github.com/fmadore/Kalamu/issues/633)).
- **Opening a safety copy that a power cut stops half-way** is finished at the next launch. Kalamu started
  with an empty list, your database set aside beside the copies, and the next copy opened could mix in what
  the first one held ([#632](https://github.com/fmadore/Kalamu/issues/632)).
- **Results with a very long name** are written, and a file of yours named like the one Kalamu writes
  through (`letter.pdf.pending`) is no longer replaced
  ([#644](https://github.com/fmadore/Kalamu/issues/644)).
- **`kalamu-cli units`** refuses a number its list does not reach. On a list of two, `delete 3` could remove
  an item whose identifier starts with 3. An identifier or a title made only of figures is now written
  `id:3012` or `title:1957`. The command suggested for a table with no items yet is one that runs
  ([#645](https://github.com/fmadore/Kalamu/issues/645),
  [#646](https://github.com/fmadore/Kalamu/issues/646)).
- **Projects of thousands of documents** are quicker to fill, to compare by collection and to export, and a
  folder is added whole or not at all. The search by meaning with images needs far less memory: for
  100,000 pages, it took 300 MB at each question ([#637](https://github.com/fmadore/Kalamu/issues/637),
  [#638](https://github.com/fmadore/Kalamu/issues/638),
  [#639](https://github.com/fmadore/Kalamu/issues/639)).
- **A quick decision on thousands of files** opens and sorts quickly. The job's page drew every answer
  and every file written, four for each of yours. Both lists now show 200 rows, and *Show 200 more*;
  sorting still covers every file ([#584](https://github.com/fmadore/Kalamu/issues/584)).

### Thirteen more, from a third audit

Version 2.2.0 has these faults too
([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-27-four-faults-a-third-audit-found.md)).

- **A project kept on this computer** keeps each picture of a document made of several. One of its pages
  read alone, or its pages in another order, could be sent to a company's service, and so could one of the
  project's pictures put into a new document.
- **A prompt, an export profile or a set of questions** can be exported from the Mac App Store's version,
  which now asks for the folder first, as it does for every other file. Nothing was written.
- **The same names in two fields of the dictionary**, people and places say, are proposed for merging in
  each. Only one of the two proposals was listed ([#648](https://github.com/fmadore/Kalamu/issues/648)).
- **A reference whose abstract has a line starting with `@`**, as the name of an account does, is read with
  the others of its BibTeX file. It was set aside ([#649](https://github.com/fmadore/Kalamu/issues/649)).
- **A searchable PDF in Arabic or Hebrew script** leaves its place to a region you drew. What was left of
  the line ran across it ([#650](https://github.com/fmadore/Kalamu/issues/650)).
- **Escape**, when Kalamu asks before closing, answers that question alone. The dialog beneath closed too
  ([#651](https://github.com/fmadore/Kalamu/issues/651)).
- **A workflow started from a project** has every step's results in the project. When much happened at once,
  a step's could be in Jobs alone ([#654](https://github.com/fmadore/Kalamu/issues/654)).
- **The small model that finds speech in a recording** is checked before use, as the others are. If it is
  damaged, the whole recording is read, as without it
  ([#655](https://github.com/fmadore/Kalamu/issues/655)).
- **The answers in a project file** serve the jobs that came with it. A later job, in any project, could be
  given one of them for its own model's, whoever had made the file. A new job on the documents of an opened
  project now asks its model again, and is paid for: its estimate says how much.
- **A name written against `ﷺ` or `ﷻ`**, without a space, is replaced in a pseudonymised copy, and so is a
  name whose vowel marks a PDF writes in shapes of their own. Both stayed readable: export again the copies
  you made of such texts.
- **A comparison that has to read a page again** asks for your consent first. Where the model on your own
  server had changed under the same name, the page was sent without asking, even from a project you had
  since kept on this computer.
- **The search by meaning** shows that its preparation has ended, even with its set-up folded. *Pause*
  could stay there.
- **The search by word** finds a word however its letters are drawn: Arabic in the shapes some PDFs store
  or stretched to fill its line, `ﬁ` in one piece, the long *s* of early print, `XIXᵉ`, a word with a soft
  hyphen in it. It found none of these, in a project or in the review, where it also marked the wrong
  letters after an emoji or a word in Adlam
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-03-project-search.md)).
  Each project's texts are prepared again at its first search, on your computer.

### Also

- **The Microsoft Store package** declares `kalamu-cli` as an alias of the app, not as a hidden
  second application, which the Store refused
  ([#574](https://github.com/fmadore/Kalamu/pull/574)).
- **A model on your own server** is offered pictures only for the tasks that showed it can read
  them ([#569](https://github.com/fmadore/Kalamu/pull/569)).
- **The files a model on your own server wrote** name that server as you named it. Markdown, Word and
  TEI files gave Kalamu's own code for it (`own-…`).
- **A model too large for the computer** is asked about before its download whatever its engine, and
  Settings › Storage counts the decision models as models
  ([#576](https://github.com/fmadore/Kalamu/pull/576)).
- **A page translated or corrected into nothing** fails and says so. It was kept as done, with an
  empty file. **A translation that comes back as it was**, word for word, is pointed out in the review
  and by `kalamu-cli`
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-26-a-translation-that-comes-back-empty.md)).
- **`kalamu-cli run --pipeline`** refuses `--question-set` typed beside it, which it ignored in
  silence, and **`--vocabulary`** takes *Émile* and *émile* as one term, as New job does.
- **French wording corrected**, thanks to @vashisht-k
  ([#595](https://github.com/fmadore/Kalamu/pull/595)).
- **For whoever maintains Kalamu**: an offline engine is described in one place, and the largest
  files are split ([#572](https://github.com/fmadore/Kalamu/pull/572),
  [#576](https://github.com/fmadore/Kalamu/pull/576)).

## Download

- **Microsoft Store**: installs without a warning, updates itself, and includes `kalamu-cli`:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H). A new version
  reaches it some days after this page.
- **Homebrew (macOS Apple Silicon)**: `brew install --cask fmadore/tap/kalamu`.
- `Kalamu_2.3.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_2.3.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_2.3.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later; signed
  and notarised). Open it and drag Kalamu to Applications.
- `Kalamu_2.3.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their derivatives).
  Install it with `sudo apt install ./Kalamu_2.3.0_amd64.deb`, which also installs what it needs.
- `Kalamu_2.3.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try the
  app with.
- `Kalamu_2.3.0.msixbundle` and the two `.msix` packages are the Store submission, for testing; the
  two `-symbols.zip` files name the frames of a crash report on Windows. Nobody needs them to use
  Kalamu.

Every installer includes `kalamu-cli`. Installing 2.3.0 over an earlier version keeps your jobs,
settings, presets and keys. The job database gains two columns, after a safety copy; the word
search's index is made again at the first search, which takes about half a minute for 100,000 pages.

## Known limitations

Those of [2.2.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.2.0.md#known-limitations)
still hold, with these:

- **The three OCR models for one script** return text without its place on the page, so no ALTO, PAGE
  XML or searchable PDF, and can write text that is not on the page. Nuqta is for print: on
  manuscripts it skips lines and invents others. The Urdu model was not measured on old books.
- **GigaAM** was measured on sentences read aloud, not on interviews or dialects, and refuses a
  language it does not know.
- **AfriqueQwen 8B** reads no page images, and was not taught to follow instructions as the other
  language models were. It can give a text back empty, and the page fails, or untranslated, and the
  page says so. It was tried on a processor, not on a graphics card.
- **A glossary** is a request to the model, which may not follow it on every page: check it in the
  review. The estimate does not count the few words it adds.
- **Quotations** are looked for in the texts read, so one you translated yourself, or from a page
  misread, is **Not found**.

## Included software

Unchanged since
[2.2.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.2.0.md#included-software). Downloaded
on demand and not in the installers: GigaAM Multilingual v2 (MIT), Historic German Handwriting 1B
(CC BY-SA 4.0), Nuqta OCR 0.8B, Urdu Nastaliq OCR 2B and HeOCR R8b (Apache 2.0), and AfriqueQwen 8B
(CC BY 4.0).
