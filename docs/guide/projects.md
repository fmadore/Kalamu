---
title: Projects
lede: A project keeps a body of sources together with everything made from them, whichever job made it.
description: Keep documents and all their readings together, screen them against your research question, keep a project on your computer, or share it as one file.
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
A file saved by a newer version of Kalamu is refused as when opening it.

### Open a project file

On the other computer (Windows, macOS or Linux), choose **Open a project file…** in the list of
projects. It opens as a new project beside the others: nothing you already have is changed.
When the file holds the original files, Kalamu copies them into its data folder, in a folder
of the new project's own. **Delete project** (at the foot of the **Project** menu) removes them with it, and says so before you
confirm; the jobs the file brought keep their results and show those files as missing. Files
you keep elsewhere are never touched.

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

The dates come from [the descriptions](describe-sources.md#describe-your-sources), which a Zotero file can fill for
many documents at once. Nothing is sent.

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
