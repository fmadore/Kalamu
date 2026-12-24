---
layout: guide
title: Projects
order: 5
lede: A project keeps a body of sources together with everything made from them, whichever job made it, and gives you a search, a dictionary of names and a list of what still needs checking.
description: Organising documents in projects, searching them, reconciling names and reviewing in Kalamu.
---

[Français](fr/projects.md)

![A project: its documents with the readings made of each](../store/screenshots/windows/en/02-project.png)
*A project's documents, each with its extractions, transcriptions and analyses.*

## Documents and collections

A project holds **documents**. A document is a source (a PDF, a folder of photographs, a
recording) with every transcription, extraction and analysis made of it.

![A new project with no documents yet: Add files, Add a folder and Add an existing job](images/en/empty-project.png)
*A new project starts by asking for its documents; the other sections fill themselves.*

- **Add files** before reading them, or open **Add** beside it to choose **Add a folder** or
  **Add an existing job** for jobs you already ran: nothing is paid again.
  You can also drag a finished job from the sidebar onto a project.
  To add one job, open its **⋯** menu or right-click it (Control-click on a Mac). Check the
  job name at the top and choose a project under **Add to a project**. The menu acts on
  that job alone. To add several, tick their rows in **All jobs** and use **Add to a project…**
  above the table. Both lists omit archived projects. Adding jobs sends nothing to a model
  and costs nothing. [From the command line](command-line-projects.md#jobs-tied-to-documents),
  give `kalamu-cli projects link` the project and one or more job IDs.
- Under **Add**, **Add from a digital library (IIIF)** reads a digitised volume from its IIIF manifest, as in
  [New job](first-job.md), and adds it as one document. The
  dialog also offers the manifest's description (repository, shelfmark, creator, date, rights
  and the manifest's address), each value saying where in the manifest it came from: untick
  what you do not want. The values ticked fill only the parts of the document's description you
  left empty. Fetching is allowed in a project kept on this computer: it sends none of the
  project's documents, and the volume, once added, is read only by engines on this computer.
- Group documents in **collections**; one document can be in several. **Tags** work across
  collections. Use the search box, tag or answer filter and **Sort by** above the table to narrow
  the list, and **Clear filters** to reset active filters. To file several documents at once, tick
  them and choose **Organise** above the table to add them to a collection, remove them from the
  current collection, or add and remove tags.
- **Start a job on a selection**: tick some documents and choose **New job with these** or **Run
  a workflow** above the table. Open **More** beside them for **Compare with another model**,
  **What to check**, **Which of these speak of my question?**, or **Remove from project** (which
  removes them from the project while keeping your files, jobs and results).
- **To act on one document**, choose **⋯** beside its title or right-click the row
  (Control-click on a Mac). With the title or **⋯** focused, press `Shift+F10` or the menu key.
  The menu acts only on the document named at the top, even when other rows are ticked.
  - **Open document** and **What to check** show the document and its review list without
    sending anything or incurring a charge.
  - **New job** and **Run a workflow** open the settings before you decide whether to start.
    Both are unavailable for a missing file or a YouTube link.
  - **Remove from project** asks first and keeps your original file, jobs and results.
    Removal is local and free.
- **Ask which documents speak of your question**: select documents that have already been read,
  open **More** above the table and choose **Which of these speak of my question?**, and type your
  research question (if you close
  the dialog without starting, Kalamu remembers your question until you reopen it). Each
  document comes back rated as relevant, partly relevant, not relevant, or unsure, with an
  explanation and verbatim passages with page numbers. Filter the table by rating, check the
  passages, and click **Keep** or **Set aside**: your decision is saved as a tag while the
  model's rating stays untouched.

  The tag uses the interface language (*Kept* or *Set aside* in English, *Gardé* or *Écarté* in
  French), and your decision persists if you switch languages in Settings or share the project
  file with a colleague working in the other language. If a document carries both tags, Kalamu
  shows **Kept and set aside: choose one** beside the buttons; clicking either settles it.
  **Export the whole table** writes a spreadsheet whose `job_id` and `prompt_fingerprint`
  columns record which job and prompt version produced each answer. When you add documents
  later, **Read the new documents against this question** screens only the new ones. A
  document read again since (another reading preferred, or a text file corrected by a model) is
  listed too: its answer is for the earlier text, and the button then reads **Read them against
  this question**, which screens it again with the others; its new answer replaces the old one in
  the table. A correction made by hand in the same reading does not count. If you
  edited the prompt since first asking, Kalamu stores the new answers separately and lists both
  runs in the filter with their "first asked" date.

  The same reading is in New job for files outside a project: in **Analyse texts**, choose
  **Does it speak of my question?** and write the question in **Your research question**,
  under it. **Start** waits for the question. Every model compared is asked the same one.
- Open a document and choose **Open review** just below its title. Check the task and model
  shown there. Kalamu offers the preferred reading first, then a reading with reviewed pages.
  If several qualify, **Choose a reading** lets you decide. **All results** takes you to the
  full list. Opening a saved reading costs nothing, sends nothing and leaves your preference
  alone. If the original is missing, you can still read the saved text.
- When a document has been read several times, **mark the result you rely on** as preferred.
  Search, exports and analyses then use that one.
- **Compare a selection with another model**: tick documents, open **More** above the table and
  choose **Compare with another model**. It works when their text (the result you marked as
  preferred, or the only one) was read by one job: the comparison is made from that job, on the
  documents you ticked, as from the job's page
  ([Compare a finished job with another model](review.md#compare-a-finished-job-with-another-model)).
  Only the new model is sent the documents and paid for. When the documents were read by
  different jobs, read more than once with none preferred, or not read into text yet, the item
  stays in **More**, dimmed, and says why when you point at it or choose it.

![The research question asked of ten documents, with the model and the estimated cost](images/en/screening-dialog.png)
*Which of these speak of my question? The question, how many documents will be read, and what it should cost.*

![The project's documents filtered to the relevant ones, each with its reason and passages](../store/screenshots/windows/en/07-screening.png)
*The answers in the table: each document's answer, its reason, and the passages found in its text.*

From a terminal, `kalamu-cli projects` organises projects, their documents, collections and tags
with the same code: see [Projects from the command
line](command-line-projects.md#projects-and-their-documents).

## Keep a project on this computer

For material that must not leave your computer (interviews promised confidentiality, records an
ethics board restricts), open **Project** at the top of the project and choose **Keep on this
computer**. It takes effect at once and costs nothing. From then on the project's documents are read only by engines
on this computer: Tesseract, Whisper, the vision and language models you downloaded in
**Settings › Offline models**, and a server of your own at an address on this computer (`localhost`).
A company's service (Gemini, OpenAI, Anthropic Claude, Mistral) and a server elsewhere on the
network, a university's included, are refused.

- The project's header and its card in the list of projects read **On this computer only**, and a
  notice under the project's title says since when it is kept.
- New job opened from the project, **Which of these speak of my question?**, the dictionary's
  proposals and the search by meaning offer only engines on this computer. So do the review, when
  you ask a model to correct a passage or read a region again, a sample's page, for the rest
  of the sample, and **Compare with another model**, from a job's page or a selection: they say *The project “…” is kept on this
  computer: only engines on this computer are offered.*, and when none of them can do it, they say
  so instead of offering a model. A workflow started from the project whose steps send elsewhere
  cannot be started there: change its steps to engines on this computer.
- The same holds for the project's files chosen from anywhere else: added to New job from their
  folder, or a text read from them, New job says *These files are documents of “…”, a project
  kept on this computer, or texts read from them: only engines on this computer are offered.*,
  and a workflow given them cannot be started with steps that send elsewhere.
- Whatever is chosen, Kalamu refuses work that would send a kept project's documents elsewhere,
  and says so: a job started, resumed or retried, a workflow, a passage or a region asked again
  in the review, the rest of a sample. It recognises a document by its file's content too, so
  the same file added to New job from elsewhere, or under another name, is refused as well. A
  job that mixes documents from a kept project and another project is refused. Nothing is sent
  when it refuses.
- What was read before you locked the project stays as it was. A job you add to the project
  afterwards can no longer send anything once it is in the project.
- A job that is sending the project's documents when you lock it pauses, and preparing the search by
  meaning stops. What had already gone cannot be called back: its answers are kept.
- A YouTube link in a kept project cannot be read, since only Gemini reads one.
- Each result's `provenance.json` records that its project was kept, and since when. A project
  saved to a file opens kept on another computer.

**Lift the lock** (also under **Project**) asks first, and says that the documents could then be sent to a company's
service or a server on the network once a model there is chosen.

## Save a project to a file

Under **Project**, **Save to a file…** writes the whole project as one file ending in `.kalamu`: to open it on a
new computer, to give it to a colleague who shares the checking, or to keep a copy somewhere
safe. The file holds the text read from your documents, your corrections, what you marked as
checked, the tags, the descriptions and the dictionary, and how you turned, cropped or split
your photographs with **Turn or crop…**. It never holds your API keys. Your
scans and recordings are left out unless you tick **Include the original files (scans,
recordings)**; Kalamu shows how large the file will be before it writes it.

![Save this project to a file: what the file holds, what it never holds, and its size](images/en/project-file.png)
*What goes into a project file, and what never does.*

Before the file is finished, Kalamu checks each file it puts in against the fingerprint taken
when it was read. When an analysis, a translation or a correction read the corrected text of
an earlier result, Kalamu kept that text as it was then; if one of these texts is no longer in
Kalamu's data folder, or has changed since, the save stops and says which document and which
job it concerns. Nothing is written in that case: a file you saved earlier under the same name
stays as it was. An original file that cannot be found, or has changed, is left out, and
the dialog says how many. Once the file is written, and before it takes its name, Kalamu reads
it back and checks it, as **Check a project file…** does: the save ends with "The project is
saved in … and checked: everything in it can be opened." A file that does not check is not
kept, the save says it could not be written, and a file you saved earlier under the same name
stays as it was.

### Check a project file

Before you rely on a project file as your only copy, or before you move to a new computer,
choose **Check a project file…** in the list of projects, then the file. Kalamu reads it on
your computer, without opening it as a project: nothing is sent, nothing is changed, and no
project is added. It first gives a short verdict, such as "This file is whole: everything in it
can be opened.", then says:

- which version of Kalamu saved it, and how many documents and jobs it holds;
- whether every corrected text the jobs read is in it and intact; a file saved by Kalamu 1.10.0
  may lack one, and the check names it with the jobs that read it;
- how many original files are in it and intact, whether it was saved without them, and how many
  could not be put in it;
- which documents will show as **File missing** on another computer, because their files are
  not in it;
- which original files would take another name on this computer, because the system does not
  accept their name as it is or another file already has it.

If a part of the file no longer matches what was saved (a copy cut short, a damaged disk), the
check says "This file is damaged" and names that part: ask for the file again, or save it again.
A file saved by a newer version of Kalamu, or that holds anything Kalamu does not save in a
project file, is refused as when opening it.

### Open a project file

On the other computer (Windows, macOS or Linux), choose **Open a project file…** in the list of
projects. It opens as a new project beside the others: nothing you already have is changed.
When the file holds the original files, Kalamu copies them into its data folder, in a folder
of the new project's own. **Delete project** (at the foot of the **Project** menu) removes that
folder with it, with any result files jobs wrote there, and says so before you confirm; the jobs
the file brought keep their results in Kalamu and show those originals as missing. Files you keep
elsewhere are never touched.

Kalamu opens only what a project it saved can hold: a file that carries anything other than the
kinds of file Kalamu reads, or holds anything Kalamu does not save in a project file, is refused.
A document whose file on this computer is not the one that was read, or is in a network folder
(`\\server\folder`), shows **File missing** until you say where the file is
([below](#find-missing-files-again)). A network folder you opened the project file from is read
as usual.

The project's jobs go on writing their results beside the originals. Those that wrote in a folder
of the other computer write in the project's own folder instead: on a job's page, **Show in
folder** opens it.

The way photographs were turned, cropped or split comes with the project, so the next jobs on
them read them prepared as before, and the message shown after opening says how many pages it
brought. If this computer had already prepared one of those photographs its own way, its own
preparation is kept and the file's is left out: nothing you prepared here is changed.

Anyone who has the file can read everything in it, so look after it as you do the documents. A
file saved by Kalamu 1.10.0 may lack a corrected text that an analysis, translation or correction
read: it still opens, and the message shown after opening names each text missing and the jobs
that read it. Their results are kept, but the text they read is not there.

### Find missing files again

A document shows **File missing** when its file is no longer where it was added: the project
came from another computer without its original files, or the files were moved or renamed. Its
results, your corrections and the exports of tables are all kept, but its pages cannot be shown
in the review nor read again. The project's page then says how many documents miss their file,
with **Find the files…**:

1. Press **Find the files…**, then **Choose a folder…**, and choose the folder where the files
   are now, or one above it.
2. Kalamu looks through that folder and its sub-folders, on your computer, for files with exactly
   the same content as the missing ones, whatever their names: a file renamed or moved into
   another folder is found. It counts the files as it goes; **Stop** ends the search and shows
   what it found until then. A very large folder, or one with folders nested very deep, is
   looked through only in part, and Kalamu says so: choose a folder closer to the files.
3. Kalamu shows what it found (**Found: …**), the files that have a missing file's name but not its
   content (**Same name, other content: not used**), which it never uses, and what is still
   missing. Nothing has changed yet.
4. **Use this file** (or **Use these 3 files**, for three) points the documents at the files found, and the jobs that read them
   too: the review shows their pages again, and **Retry failed pages** or a new job reads them.
   For what is still missing, choose another folder.

Kalamu only reads the files to compare their content: it never moves, copies, renames or
changes them, and sends nothing.

## Describe your sources

Each document can be described both as an archive would describe it (**Archival description**:
repository, fonds, shelfmark, creator, date, citation, rights) and by its fieldwork context
(**Fieldwork and interview context**: interlocutor, social position or role, field site,
setting and conditions, languages spoken, interpreter, consent and access, interview number).
What all the documents of a project share is given once for the project (open **Project** and choose **Edit**). Under **Project**, **Export descriptions** writes them as three files under the name you choose: a
JSON file (`name.json`), a spreadsheet for Excel (`name.xlsx`) and a CSV (`name.csv`), in
Kalamu's columns or in columns of your own that you can save for the next project, beside each
document's corrected text, review status or analysis answers.

Only the JSON file's name is asked about. If a spreadsheet or a CSV of yours already has that
name in the folder, Kalamu leaves it as it is, writes the table as `name (2).xlsx` and
`name (2).csv`, and tells you so. Files from an earlier export of Kalamu that you have not
changed since are replaced. **Export the whole table**, **Export the list** and the
dictionary's export keep your files in the same way.

### Fill descriptions from Zotero

If your sources are articles, chapters or books already in Zotero, Kalamu can take their
references from a file you export, instead of typing them again. Nothing is sent anywhere,
and no Zotero account is needed: Kalamu reads the file on your computer.

1. In Zotero, right-click the collection (on a Mac, Control-click it) and choose **Export
   Collection…**. Choose the format **BibTeX** and press **OK**, then save the file. BibTeX is
   best: it gives the name of each reference's PDF, so Kalamu finds the document by its file
   name. **RIS** is read too, as Zotero, EndNote and library catalogues write it; Zotero puts
   the PDFs' names in it only when **Export Files** is ticked (it then copies each PDF beside
   the file). **CSL JSON** is read too, but Zotero does not put the PDFs' names in it, so Kalamu can
   only match a reference to a document with the same title (or to a PDF Zotero renamed
   *Author - Year - Title*).
2. On the project's page, open **Project**, choose **Fill descriptions from Zotero**, then **Choose the file…**.
3. Kalamu shows each document it matched, how (**Same file name** or **Same title**), and what
   it would fill: the **Creator** (the authors), the **Date**, the **Web address** (the DOI's
   address, or the URL), a **Citation**, and for archival items the **Repository** and the
   **Shelfmark or call number**. A document still named after its file also takes the reference's title. A part
   you already wrote is kept, and shown as *Kept: yours*. Untick what you do not want.
4. Press **Fill *N* descriptions**. Until you close the window, **Undo** takes out what was just
   filled, except what you have changed since. Afterwards, change a description on its
   document's page as usual.

Below the matches, Kalamu lists what it left alone, so nothing is guessed: documents that fit
more than one reference (describe them by hand), documents with no reference, references with
no document, and entries of the file it could not read. An unreadable entry is skipped on its own;
the rest of the file is still read.

**The whole reference is kept.** Each document filled also keeps its reference whole, with its
citation key, even when every part was already written by you. The document's page says so under
**Reference** (*Reference kept from your library, citation key …*), and **Forget this reference**
takes it off when it was the wrong one, leaving the description as it is. The key is what joins
an analysis back to your library: a `citation_key` column is added to the project's table of
answers and of descriptions, an export profile can place it (**Citation key**), and each result's
`provenance.json` names it. The descriptions' JSON holds the reference itself, in CSL JSON.

## Search a project

Choose **Words**, enter the words and pick a collection or the whole project. Open **Filters**
for matching options, tags, tasks, review status and other readings. Active choices stay
visible when you close the panel. **Reset filters** keeps the words and collection. After
opening a passage, use **Back** to return to the match.
To rebuild the local index, expand **How Kalamu prepares the text for search**.

**Search** finds every passage across the project's documents that matches your words in the
text as you corrected it. Capitals, accents, and Arabic diacritics are ignored. Search for words
anywhere on a page or within a few words of one another, and filter by collection, tag, task, or
review state. Clicking any match opens its source at that exact passage. With **Also search
what models wrote about them: analyses and tables of contents** ticked, matches in those answers
are labelled **Written by a model**, and entries you added yourself are labelled **Written by
you**.

Search runs locally on your computer and sends nothing. Alongside every search, Kalamu reports
what was searched and what was not (unread documents, failed pages), so an empty result is never
mistaken for absence.

### A word in context

In **Search**, choose **Words in context** to list every place a word stands, one line each with
the words before and after it: a concordance. It is for questions of use (who is called an *imam*,
and when does *laïcité* appear?), where **Words** is for finding a passage.

1. Type the word under **Words in context** and click **List**. `*` stands for any letters
   (`imam*` finds *imams* and *imamat*), several words are looked for side by side, and `OR` in
   capitals between two words finds either.
2. Open **Options** to **Ignore accents**, **Tell capitals apart**, look for **Words near each
   other**, or show more words on each side. **Early print spellings** takes *u* and *v*, *i* and
   *j*, *ſ* and *s* as one letter, and joins words broken across lines.
3. Click a line to open the review there. **Back** returns to the line.

Accents count here, unlike in **Words**, because *ou* and *où* are not the same word; and only
whole words are listed.

- **Over time** draws how often the word occurs for every 10,000 words, by year or by decade, from
  the date in each document's description. A document with no date, or one that covers several
  bars, is not drawn, and the screen says how many occurrences that leaves out.
- **By document** gives each document's count, its number of words and its rate.
- **Words often beside it** lists the words that stand within five words of it more often than
  elsewhere on the same pages.
- **Export the lines…** writes every line, and **Export the counts…** the table by document, each
  as an Excel workbook with a CSV beside it. Their headings are in English.

Each document is read once, so that a page read by two models is not counted twice: in its
preferred reading, or in the only one it has. A document with several readings and none preferred
is left out and named under the count: choose one there to include it. To count in translations
or summaries instead, change **Text read** under **Options**. At most 1,000 lines are shown, taken
from each document in turn; everything is counted, and the export has every line.

A count is only as good as the text: a word a model misread is not found. Check a few lines
against their pages before you cite a number.

### Check your quotations

Before you send a chapter off, **Quotations** in **Search** checks what it quotes against the
project's documents. No model is asked, nothing is sent, and your draft is only read.

- **One quotation**: paste it and click **Check it**. Write `[...]` where it is cut.
- **A whole draft**: click **Check a Word draft…** and choose the `.docx`. Kalamu checks every
  passage of five words or more between quotation marks, and every paragraph set apart as a
  quotation, in the text and in the footnotes and endnotes.

Each quotation gets one of four verdicts:

| Verdict | What it means |
| --- | --- |
| **Exact** | Every word, in order. Capitals, punctuation and spaces are not compared. |
| **Close** | A few words differ. |
| **Differs** | Clearly this passage, changed in several places. |
| **Not found** | In none of the texts read. It may come from a work outside the project, or from a page not read or misread. |

For **Close** and **Differs**, your draft and the source are shown one above the other with the
words that differ underlined; ▵ marks words left out. When the note or the parenthesis after the
quotation gives a page, Kalamu compares it with the page found. If a document's pages are all
numbered a few apart from its file's, as after a cover and a preface, it says so rather than
report each one.

**Open in the review** shows the passage beside its page: a word that differs may be your slip, or
the model's. **Export the list and a report…** writes a workbook, a CSV and a Word report to work
from, with headings in English.

A quotation you translated yourself is not found in the original's text. To check it against a
translation made in Kalamu, choose that task under **Text read**.

## Search by meaning, and the map

Keyword search finds exact wording. **Meaning** finds passages that discuss your topic in
different words: searching for *disputes over land* can surface a passage about *the quarrel
about the plot beside the market*.

Because it relies on numerical representations (embeddings) computed from your text, you prepare
a project once:

1. In the project's **Search**, choose **Meaning** and select a model. EmbeddingGemma 2 runs
   locally after a one-time download in **Settings › Offline models**, sending nothing and
   costing nothing. Gemini, OpenAI, and Mistral are faster and inexpensive; before sending
   anything, Kalamu asks for confirmation and explains that the corrected text of your project's
   documents (and each search query you type afterwards) will be sent to that provider. An
   embedding model of an Ollama server of your own is offered here too, once it has passed its
   trial in **Settings › Ollama and other servers**: on this computer it sends nothing off it and
   costs nothing; on the network, Kalamu asks first, naming the server and its host
   ([Ollama and other servers](other-servers.md#for-the-search-by-meaning)).
2. Kalamu displays an estimated preparation cost before you start. Start preparation; you can pause at
   any time and resume where you stopped.
3. Type a question or description. Documents are ranked by their closest passage regardless of
   length, and clicking any passage opens its source at that spot.

After you correct text, Kalamu says how many pages changed and offers to update them. It never
does so by itself with a paid model.

**Images, audio & video (offline).** When a project uses EmbeddingGemma 2 and you have downloaded
**EmbeddingGemma 2 — images, audio & video** (555 MB) in **Settings › Offline models**, the set-up
also offers **Prepare images, audio & video** to embed project photographs, PDF pages, 4-minute
audio windows and video files (their audio track with Kalamu's bundled audio-only FFmpeg, or
sampled video frames when a full FFmpeg build is present) locally in the same 768-dimension space
(nothing leaves your computer, originals are never modified, and you can pause and resume at any
time). Tick **Include images, audio & video** in the search filters to rank them beside text; each
match is labelled **Image** (with its page), **Audio** or **Video** (with its time range). The
default text search and the document **Map** remain unchanged.

![A search by meaning: a question in plain words, and the closest documents with their passages](../store/screenshots/windows/en/05-search.png)
*A question in your own words finds passages that say it in theirs, each with how close it is.*

The **Map** shows each document of the project as a point, near the documents it resembles,
grouped by collection or tag. Choose a point to see its nearest documents in the list beside
it. Read it as a way in, not as a result: positions are approximate, the axes mean nothing,
and a long document's point is an average of everything in it. Documents that sit almost on
one another are drawn a little apart, in a small ring; zoom in to see them at their own places.

![The map of a project grouped by collection, one document chosen with its nearest documents](images/en/map.png)
*The map: a document chosen, and the documents nearest to it.*

### An answer from the passages found

Under the results of a search by meaning, **Write an answer from these passages** asks a model
for a few sentences that draw the passages together. Nothing is sent until you press it and then
**Write the answer**; a search by meaning you never ask for an answer sends nothing more than
before.

- **What is sent, and to whom.** Your question and the passages closest to it (twelve at most,
  up to 16,000 characters in all), numbered, to the model you choose among those that analyse text. No
  document title, file name or project name is sent. The panel names the provider and says how
  many passages, from how many documents, and how many characters go. The provider may not be
  the one that prepared the search by meaning: the first time you send anything to it, Kalamu
  asks for your agreement as it does for a job. A model on this computer sends nothing.
- **What it costs.** The panel shows the estimate before you send (*About $…*); a model on this
  computer costs nothing. What the answer cost is shown with it and recorded in
  **Settings › Spending**, with the project. Once this month's spending reaches the ceiling set
  there, nothing is sent. The same question over the same passages with the same model is shown
  again at no cost (*Asked before: the answer kept is shown again, at no cost.*).
- **How to read it.** Each sentence is followed by its quotations, each opening the review on
  its words; the **Passages sent** are listed beneath, each opening the review where it begins.
  Kalamu checks that every quotation stands word for word in its passage. A sentence whose
  quotations could not be found is never shown as part of the answer: it is listed apart,
  under **Sentences that could not be checked**, and should not be relied on.
- **When the passages do not answer**, the panel names the model that said so: *(model) said
  the passages found do not answer this question.* This is the model's judgement, not Kalamu's.
  It does not mean the documents never speak of it: try other words, a search by words, or
  **Which of these speak of my question?** to have every document read.
- **When no quotation could be checked**, the model wrote an answer but none of its quotations
  stands word for word in the passages, and the panel says *(model) wrote an answer, but none of
  its quotations stands word for word in the passages, so none of it is shown.* Its sentences
  are listed under **Sentences that could not be checked**. Another model, or the question
  asked in other words, may give an answer that can be checked.
- **Copy the answer** copies its sentences with the numbers of their passages, and the passages
  with their document, page or time and the words quoted.

> The answer is written only from the passages listed, not from every document, nor from what
> the model knows. It is not kept with the project yet: copy it if you need it. There is no
> chat: a new question is a new search.

The word search, the search by meaning and its answers can also be run from a terminal, with the
same index and the same consent rules: see [Searching a
project](command-line-projects.md#searching-a-project) on the command line.

## The timeline

**Timeline**, in the project's side panel, draws the documents by the date in their descriptions:
where the collection is thick, and where it has gaps.

- **Bars** counts by year or by decade. Point at a bar, or go from one to the next with the arrow
  keys, to read its count; click it or press Enter to list its documents.
- A lighter bar is an uncertain date: *circa 1912*, *1912?*, *[1912]*. A document dated over a
  longer time (*1950-1964*) is a line under the bars, not counted in any of them.
- **Undated** and **Date not read** list the rest. Kalamu never guesses a date: it reads what the
  description says, in English or French, in figures or in words (*3 mai 1957*, *May 1957*,
  *1950s*, *XIXe siècle*), and otherwise leaves it to you.
- **Add a collection** and **Add a tag** compare up to five groups, one plot under another on the
  same years and the same scale. **Share of each group** makes groups of different sizes
  comparable.
- **Show these documents on the timeline**, above the matches of **Words** and under a word in
  context, adds the documents that hold the word.
- **Export the counts…** writes them as an Excel workbook with a CSV beside it.

The dates come from [the descriptions](#describe-your-sources), which a Zotero file can fill for
many documents at once. Nothing is sent.

## The dictionary

The people, places, organisations and terms your analyses listed are gathered in the project's
**Dictionary**. The same person is often spelled several ways (a transliteration, initials,
surname first); the dictionary lets you gather those spellings into one entry under the label
you choose.

![A project's dictionary of names, with proposed merges](images/en/dictionary.png)
*The dictionary: spellings gathered into entries, with merges a model proposed.*

- You can merge entries by hand, or use **Ask a model to propose merges**. A proposal is only ever
  a proposal: you accept it, change it or turn it down, and two names you decided to keep
  apart are not proposed again.
- Exports can give analysis answers as the model wrote them or under your dictionary's labels.
- A new analysis can be given the names already in the dictionary, so it spells them your way.

### Translations for a glossary

A row can carry the translation you want for it, one per language. Open its details, choose the
**Language** under **Translations**, type the **Translation** and press **Save**. When you then
translate documents of the project, New job's [Glossary](tasks.md#translate-a-text) takes them
all at once, each with every spelling of its entry. They are kept with the dictionary, so they are
in its export and in a [project file](#save-a-project-to-a-file). Writing them sends nothing.

### Pseudonyms

An ethics board, a data repository or a publisher may ask for interview transcripts with the
names replaced. The dictionary can do the search and replace for you, name by name, and show you
every place it did so.

1. In the dictionary, click **Pseudonyms**. A column **Replace with** appears. Click **Pseudonyms**
   again to hide it; nothing you set is lost.
2. Click a name to open its details, type its **Replacement** (*Person 1*, *Town 2*) and click
   **Save**. **Suggest** fills in the kind of name and the next free number; nothing is sent
   anywhere. Every spelling gathered in the entry is replaced, and its label too. **Remove the
   replacement** takes it away.
3. On the page of a document of the project, the card **Pseudonymised copy** appears once the
   dictionary has a replacement. Click **Show the pseudonymised copy**: the copy is made from the
   text the project reads the document in (the reading you made preferred, your corrections and
   the speakers' names included), and every name it replaced is marked where it stands and listed
   under *What was replaced*. Click a marked name to leave it as written at that place (a person
   called Rose, and a rose in the garden); click it again to replace it. In a language written
   without spaces, such as Chinese, Japanese or Thai, a short name can also stand inside a longer
   word: look at what was replaced. Kalamu keeps these
   choices for the document's text, so the copy shows them again the next time you open it.
4. A surname or a first name may still stand in the copy on its own. The card lists these words
   under *Parts of a replaced name still in the copy*, with how often each appears, and underlines
   them in the text. Kalamu does not replace them by itself, since someone else may bear the same
   name. **Replace with Person 1** replaces a word too: it becomes a spelling of that name in the
   dictionary, for every document of the project, and you can still leave it as written where it is
   someone else.
5. Click **Export the pseudonymised copy…** to save it as a text file. The file holds the copy's
   text and nothing else.

The document, its text and your corrections are never changed: the copy is made again each time
you open it, from the text and the dictionary as they are.

The file you export is always the copy you read. If the dictionary changed after the copy was
shown (a name given a replacement, two entries merged, a spelling taken out, a replacement
changed or removed, a name left as written from another window), the export is refused: the copy
is shown again, as the file would hold it, for you to read before you export it. A name you left
as written holds only on the text you chose it on: once the text is corrected, or the dictionary
reads that name another way, it is replaced again and the card says so (*A name you had left as
written is replaced again…*), so look at the copy again.

> **A pseudonymised copy is not anonymous.** Kalamu replaces only the names you gave a
> replacement, and only where the text writes them as the dictionary does (capitals, accents,
> apostrophes and line breaks aside, and also when a hyphen cuts a name at the end of a line or a
> note's number touches it). It does not find a name written another way, a name the
> dictionary does not hold, or the details that point to someone without naming them: a job, a
> village, a relative, a date. Read the whole copy before you share it. A recording still carries
> the voices: shared beside its transcript, it tells who is speaking.

The replacements, and the names you left as written, are kept on this computer, in Kalamu's job
database. They are not in the dictionary's export, nor in a project saved to a file; deleting the
project or the document deletes them. **Save the replacement table…**, shown
with the pseudonyms, writes them out on request (an Excel workbook and a CSV beside it): that file links
every pseudonym to the real name, so keep it apart from the copies you share.

Now on a document's **Pseudonymised copy**, you can also choose **Analyse this pseudonymised
copy…** or **Check for indirect identifiers…** (to check professions, offices, kin links or dates
that may still point to someone). Kalamu freezes the copy shown and sends only that to the model
you pick, under the document's title with its names replaced: never the original file's name or
place, nor a name you replaced. The results take the same name, beside the original, and their
`provenance.json` names neither the original nor its project. A project kept
on this computer still stays kept: its copies and pseudonymised snapshots can be made and
exported locally, and can only be analysed with an offline model or local server on this
computer.

## Themes across interviews and analytic memos

![Project Themes matrix comparing reconciled themes across interviews, showing guide and emerged badges, absent guide themes and QDA export buttons](images/en/themes.png)
*Themes across interviews: compare guide and emerged themes case by case, inspect verbatim quotations, or export a REFI-QDA project (`.qdpx`).*

The **Themes** section of a project brings together every interview analysis in a **Case × Theme**
matrix reconciled through your project dictionary, and lists guide themes left absent rather
than backing them with weak quotes. Click any cell or theme to inspect its verbatim quotations
(with speakers and turn ranges), jump directly to its review, or export the matrix and
quotations to Excel/CSV or the whole project as `.qdpx` (**Export project (.qdpx)…**).

- **Synthesise across interviews…** asks a chosen model (offline or cloud, after consent and a
  cost estimate) to write a cross-case synthesis of one theme's quotations, checking every
  sentence word for word against the passages sent; tick **Contrast and check tensions
  (counter-reading)** to highlight counter-examples and disagreements.
- **Prepare next interview…** summarises what is covered across analysed interviews and proposes
  follow-up probes for under-explored guide items and emergent leads.
- **Analytic memos & fieldnotes** appear on each document page and on each theme or quotation in
  **Themes**. Memos are stored locally in the job database and project files, exported as
  Markdown (**Export memos (.md)…**), and included as project notes in whole-project `.qdpx`
  exports; they are never read or altered by models unless you type them into an analysis prompt
  yourself.

## What to check

In **To check**, choose the reasons you want to see. **Reset filters** restores the initial
reasons without changing the documents in scope. For a failure, **Open job** takes you to the
retry controls. Opening the list or job costs nothing and sends nothing. Retrying may send
pages to the chosen provider and incur charges.

**To check** is one list, across the whole project, of the pages and answers that need
you: those that failed or were cut off, those two models read differently, analyses read from
a text you corrected since, and what is not yet reviewed. Each line opens its review at the
right page, on the model's reading it names: in a comparison, that reading is the one shown
first, which you correct and mark as reviewed, the others compared with it. Nothing is sent to
a model to build it. **Back to the list** (or **Back**) finds the list as you set it, the
keyboard on the line you opened, or on the next one when reviewing took that line off the list.

For a large project that cannot be reviewed in full, draw a **random sample** of pages to
review, of a size you choose. The sample is drawn from a seed that Kalamu shows, so a
colleague can draw the same pages, and you can export the list as a record of what was
checked.
