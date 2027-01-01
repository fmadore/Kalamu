---
title: Projects
lede: A project keeps a body of sources together with everything made from them, whichever job made it.
description: Keep documents and all their readings together, sort them by your research question, keep a project on your computer, and see what is left to check.
---

[Français](fr/projects.md)

A project holds **documents**. A document is one source (a PDF, a folder of photographs, a recording) with every
transcription, extraction and analysis made of it.

![A project: its documents with the readings made of each](../store/screenshots/windows/en/02-project.png)
*A project's documents, each with its extractions, transcriptions and analyses.*

Around the documents, a project has its own [descriptions](describe-sources.md), [search](search.md),
[dictionary](dictionary.md) and [themes](themes.md), and says [which model reads it
best](review.md#the-models-of-a-project). It can be [saved as one file](project-files.md), to move it or to share it.

Each project in the sidebar and on the **Projects** page has a **⋯** menu (also opened by a right-click, Control-click on a Mac, or Shift+F10): **Rename** changes its name inline, **Archive** (or **Restore** when archived projects are shown) hides or brings it back, **Save to a file…** packs it into one file, and **Delete project** removes it after asking. Nothing is sent.

## Documents and collections

![A new project with no documents yet: the button Add files, the menu Add, and what each is for](images/en/empty-project.png)
*A new project starts by asking for its documents; the other sections fill themselves.*

### Put documents in

- **Add files** takes files, read or not. The menu **Add**, beside it, has **Add a folder**, [**Add what is
  new…**](#add-what-is-new) and [**Add from a digital library
  (IIIF)**](prepare-files.md#a-volume-from-a-digital-library), which can also fill in the description the library gives.
- **Add an existing job** brings in work you have already paid for. You can also drag a finished job from the sidebar onto
  the project, or tick several in **All jobs** and choose **Add to a project…**.

A document takes the name of its file. A file saved from a website is often named after its address,
such as `burkina-faso-une-attaque-a-djibo.pdf`: its document is then called *Burkina faso une
attaque a djibo*. **Rename**, beside the title on the document's page, gives it the title you want.

### Add what is new

The folder you added often goes on growing: the photographs of your next visit, the next recordings. When you open the
project, Kalamu looks in the folders its documents came from, and a line above the table says how many new files are there.
It adds nothing by itself.

1. Choose **Add what is new…**, beside that line or in the menu **Add**. The new files are listed folder by folder, all
   ticked.
2. Untick those you do not want. They stay where they are and are not said to be new again. **Show the files left out** lists
   them, should you change your mind.
3. To read the files at once, choose **Open New job with them, set up as “…” was**. The task, the model, the prompt and the
   settings are those of the project's last job on such files. You see the estimate and click **Start** as usual.
4. Click **Add 5 files**.

What Kalamu lists, and where it looks:

- **A new file** is one that Kalamu reads and the project does not hold. It knows a file by its content, so one you renamed
  or moved is not listed. Neither are its own results, nor the files that were already there when you added the others: you
  did not want them then.
- **A folder you added** is looked through with its sub-folders. When you added files one by one, Kalamu looks at the files
  of their folder only, and only if the project holds most of them, so that it leaves your *Downloads* folder alone.
- **Stop looking here**, **Look here** and **Look in another folder…** change this for one folder.
- When Kalamu cannot open a folder, because it moved or because the system does not let it (on a Mac), **Choose where it
  is…** shows it the way.

Kalamu looks when you open the project or this list, not in between. It sends nothing.

### Arrange them

A document can be in several **collections**, and **tags** work across all of them. Tick some documents and choose
**Organise** to file or tag them together. Above the table, the search box, the filters by tag or by answer, and **Sort by**
narrow the list. **Clear filters** brings it all back.

### Work on several, or on one

Tick documents, and the bar above the table offers **New job with these** and **Run a workflow**. **More** holds **Compare with
another model**, **What to check**, **Which of these speak of my question?** and **Remove from project**.

The **⋯** beside a title, or a right-click on its row (Control-click on a Mac), offers the same for that document alone.
Removing a document asks first. Your original file, the jobs and their results all stay.

### Several readings of one document

A document read twice keeps both readings. Choose **Make preferred** for the one you rely on, and the search, the analyses and
the exports use it. A newer reading never takes its place by itself. **Open review**, under the document's title, opens the
preferred reading, or else one you have started to check, and **All results** lists them all. For a [Quick
decision](quick-decision.md), the results table lists **View answers** beside **Job page** (without **Reviewed** counts or
**Make preferred**), opening the source beside the model's answers and probabilities.

To try a newer model on documents you have already corrected, tick them and choose **Compare with another model**. Only the
new model is paid for. It works when their text was read by one job: [Compare a finished job with another
model](review.md#compare-a-finished-job-with-another-model) explains the rest.

## Which of these speak of my question?

Before you read four hundred reports closely, ask a model which ones matter to you.

![The research question asked of ten documents, with the model and the estimated cost](images/en/screening-dialog.png)
*The question, how many documents will be read, and what it should cost.*

1. Tick documents that have already been read, open **More** and choose **Which of these speak of my question?**
2. Write your research question in a sentence or two, as you would put it to a colleague.
3. Each document comes back as relevant, partly relevant, not relevant or unsure, with the reason and the passages that show
   it. Kalamu keeps a passage only if its words are in the document.
4. Filter the table by answer, read the passages, and choose **Keep** or **Set aside**. Your decision is saved as a tag. The
   model's answer stays beside it, unchanged.

![The project's documents filtered to the relevant ones, each with its reason and passages](../store/screenshots/windows/en/07-screening.png)
*The answers in the table: each document's answer, its reason, and the passages found in its text.*

Later on:

- **New documents.** **Read the new documents against this question** reads only what was added since. A document that has a
  newer reading is offered again too.
- **A changed prompt.** The new answers are kept apart from the old ones, and the filter shows both, with the date each was
  first asked.
- **A record.** **Export the whole table** writes a spreadsheet that says which job and which version of the prompt gave each
  answer.

For files outside a project, the same question is in New job: choose **Analyse texts**, then **Does it speak of my
question?** To sort recordings or pictures by several closed questions at once, see [Quick decision](quick-decision.md).

## Continue with what you kept

You have kept sixty reports out of four hundred. Now give them to a [pipeline you
saved](workflows.md#pipelines-a-set-up-you-can-start-again), an analysis for example. Kalamu shows what it will read before
anything is made or sent, and keeps a record of what went on. You can do the same again next month, or show a colleague exactly
what was read and on whose decision.

![The reviewed selection: the saved pipeline, the counts of documents kept, set aside and undecided, and the list to be read](images/en/reviewed-selection.png)
*Whose decision each document carries, what the model answered, and what will be read.*

1. Open **Reviewed selection**, in the project's side panel. It is there once a document is kept or set aside.
2. Choose a **Saved pipeline**, then under **Documents of** the whole project or one collection.
3. Open the lists below it. Every document is in one of them:

| List | What is in it |
| --- | --- |
| **To be read** | The documents that go on, each with what is read of it: the text of one of its readings, as you corrected it, or its own file. Pages that failed are named |
| **Kept, read several times: choose a reading** | Kalamu does not choose for you. **Use this reading** makes one the document's preferred reading |
| **Kept, but cannot be read** | Each with the reason: no text yet, a file that was moved, a text too long for the model |
| **Kept, already read by this pipeline** | An earlier selection gave it the same text. It is neither read nor paid for again, unless you tick **Read them again** |
| **Undecided** | You have neither kept it nor set it aside. What the model answered is a suggestion, and sends nothing on |
| **Set aside** | These stay behind |

Each row says whether you decided *by hand* or *by the thresholds* of a [quick decision](quick-decision.md#sorting-and-deciding),
and beside it what the model answered. **Changed since this answer** marks a document whose text you corrected, or whose file was
replaced, after the model saw it. You can still **Keep** a document or **Set aside** another here.

4. Read **Before it starts**: the estimated cost, where the texts go, and how many of these documents leave your computer for
   the first time. If kept documents cannot go, settle them, or tick the box that goes on without them.
5. Press **Continue with 58 documents**. The job starts, tied to the project.

If something changed while you were reading (a tag, a correction, the pipeline), nothing starts. Kalamu shows the selection as it
now stands, and waits for you again. Nor does anything start by itself when you keep or set aside a document.

**Next month.** Add the new documents, decide on them, and open the same page. It says how many were added, changed or no longer go
on since the last selection, and reads only what is new. The earlier job and your corrections stay as they are.

**The record.** **What went on before** lists each selection as it was that day: a tag you change later does not change it.
**Export…** writes it as a JSON file, with an Excel workbook and a CSV beside it: one row per document, with your decision, the
model's answer, the text that was read and the job that read it. The job's own page leads back to it with **See the selection**.

Looking at a selection sends nothing and costs nothing. The job sends and costs what its pipeline does.

## Compare documents side by side

Sixty publications have answered the same questions. **Comparison table**, in the project's side panel, sets the answers side
by side: a row for each document, a column for each question. It is the table a literature review is written from, and here
each answer leads back to the author's own words. Opening it sends nothing and costs nothing.

![The comparison table: the documents, what became of each, their answers in columns, and one answer opened with its passages](images/en/comparison-table.png)
*One answer opened under its row, with the passages it rests on.*

1. Open **Comparison table**. It is there once an analysis has read a document of the project:
   [**Evidence for a literature review**](analyse.md#answers-with-the-passages-that-show-them), or any other, your own included.
2. The documents you kept come first. The lists above the table choose others, by collection, by decision or by tag.
   **Analyses compared** sets several analyses side by side.
3. Click an answer to read all of it, with its passages. **Show in the text** opens the review at that passage, and **Back**
   returns to the table as you left it.
4. Look for what you need: a word, an author, an answer chosen under **With the answer…**. **Columns** hides those you do not
   want.

Two answers asked of the same column are looked for in one and the same entry. *Archives* with *Used by the authors* finds the
works whose authors went to the archives, not those that only mention them.

### What became of each document

The **Reading** column says it. Tick one of these above the table to see only the documents it is said of:

| It reads | What it means |
| --- | --- |
| **Reading to choose** | The document was read several times. **Make preferred** chooses the reading that counts in the whole project. **Several readings**, above the table, takes the same model or the same version of the prompt for all of them |
| **Not read**, **Waiting**, **Failed** | This analysis has no answers for it |
| **Incomplete text** | The text that was read lacks pages, and the row names them |
| **Input changed** | You have corrected the text, or replaced the file, since it was read |
| **Earlier prompt** | It was read before you changed the prompt. A question that was not in the prompt yet shows **Not asked** |
| **Not reviewed**, **Reviewed** | Whether you have marked its answers as reviewed |

**No answer** is not a finding. What the model did not see may still be in the text. Read it before you write that an author
says nothing of a subject.

**Read these 3…** takes the documents left to read, and those that changed, to the [reviewed
selection](#continue-with-what-you-kept), with the pipeline that asks the same questions. You see what will be read and what it
costs before anything is sent. The earlier readings stay.

### Your notes, and the files

**Add a memo**, under a title, holds what you think of a work. It stays apart from the answers.

**Export** writes what the table shows, as an Excel workbook with a CSV beside it ([every
column](../formats.md#the-comparison-table)):

- **Comparison table…**: a row for each document, with its citation key.
- **Supporting passages…**: a row for each passage, with its page.
- **With the profile “…”…**: the documents, in the columns of one of your [export
  profiles](describe-sources.md#export-the-descriptions).

The first two give each document the same `document_id`. Join them on it, not on the citation key, which may be missing or used
twice.

## Keep a project on this computer

Some material must not leave your computer: interviews promised confidentiality, records an ethics board restricts. Open
**Project**, at the top, and choose **Keep on this computer**. It takes effect at once and costs nothing.

From then on, only engines on this computer read the project's documents: Tesseract, Whisper, the models you downloaded in
**Settings › Offline models**, and a server of your own running on this computer. A company's service (Gemini, OpenAI,
Anthropic Claude, Mistral) is refused. So is a server elsewhere on the network, a university's included.

- **It shows.** The project's header and its card read **On this computer only**.
- **Nothing else is offered.** New job, the question above, the review, the dictionary and the search by meaning list only
  engines on this computer, and say why.
- **No way around it.** Whatever is chosen, Kalamu refuses work that would send a document of the project elsewhere: a job
  started, resumed or retried, a workflow, a passage asked again in the review. It knows a document by its content, so the same
  file under another name, added from another folder, is refused as well. So are the pictures of a document made of several,
  each on its own or in another order.
- **Its documents are kept in your other projects too.** When a document of this project is also in another one, that other
  project cannot send it either, nor what was read from it: a synthesis across interviews, an answer written from the passages
  found, names proposed for the dictionary, or the search by meaning. Kalamu names the document and says which project keeps it.
- **What is under way stops.** A job that is sending the project's documents pauses, and the preparation of the search by meaning
  stops. What had already gone cannot be called back: its answers are kept.
- **It is on record.** Each result's `provenance.json` says that the project was kept, and since when. A project saved to a file
  opens kept on another computer too.

What was read before stays as it was. A YouTube link cannot be read in such a project, since only Gemini reads one.

**Lift the lock**, also under **Project**, asks first, and reminds you that the documents could then be sent.

## The timeline

**Timeline**, in the project's side panel, sets the documents out by the date in their descriptions. You see where the
collection is thick, and where it has gaps.

- **Bars** counts by year or by decade. Point at a bar to read its count; click it to list its documents.
- A lighter bar is an uncertain date (*circa 1912*, *1912?*, *[1912]*). A document dated over a longer time (*1950-1964*) is a
  line under the bars, counted in none of them.
- **Undated** and **Date not read** list the rest. Kalamu reads dates in English or French, in figures or in words (*3 mai
  1957*, *1950s*, *XIXe siècle*), and never guesses one.
- **Add a collection** and **Add a tag** compare up to five groups on the same years and the same scale. **Share of each group**
  makes groups of different sizes comparable.
- **Show these documents on the timeline**, in the search, adds the documents that hold a word.
- **Export the counts…** writes them as an Excel workbook, with a CSV beside it.

The dates come from the [descriptions](describe-sources.md), which a Zotero file can fill in for many documents at once.

## What to check

**To check** is one list, for the whole project, of the pages and answers that need you. Under **Show**, choose the reasons:

| Reason | What it means |
| --- | --- |
| **Failed** | The page could not be read. **Open job** leads to the button that tries again |
| **Cut off** | The answer stopped early, so the end may be missing |
| **Minutes without words** | A transcript has no words for a minute or more: the recording is silent there, or the model left out what is said |
| **Passages to check** | An analysis that quotes its text gave answers no passage shows, or a passage that stands in several places ([Check an analysis](review.md#check-an-analysis)) |
| **References to check** | A page of a bibliography holds a reference that deserves a look ([Check the references](references.md#check-the-references)) |
| **Translation to check** | A page of a translation has a passage to read against its original ([The passages to read again](correct.md#the-passages-to-read-again)) |
| **Models disagree** | Two models read the page differently |
| **Input changed** | An analysis read a text you have corrected since |
| **Not reviewed** | Nobody has marked it as reviewed yet |

Each line opens its review at the right page, and **Back to the list** takes you back to where you were. **Keep aside** sets a
page apart for later, with a note to yourself: *ask the archivist*, *compare with the 1932 register*. Quick decisions are not
listed here, as they have no text to mark as reviewed; check them from their job's **Answers** table or **Sort and decide**,
or from **View answers** on the document's page. The list sends nothing and costs nothing.

### Review a sample

Nobody reads ten thousand pages twice. **Draw at random** picks as many pages as you want to review among those that nothing
flags, and so shows how well the rest was read. The pages that were flagged cannot show it: they were picked because
something was wrong with them.

Kalamu gives the draw a number, its **seed**. The same seed draws the same pages from the same documents, so a colleague can check
your work, and an article can cite it. **Export the list** keeps the record: which pages were drawn, and how many were reviewed.

From a terminal, `kalamu-cli projects` organises projects, documents, collections and tags: see [Projects from the command
line](command-line-projects.md#projects-and-their-documents).
