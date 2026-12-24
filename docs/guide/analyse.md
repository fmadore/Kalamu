---
title: Analyse texts, interviews and registers
nav: Analyse
lede: The same questions asked of every document, with answers in fields you define, each to be checked beside its source.
description: "Summaries, names, themes with quotations checked word for word, and registers read as tables: put the same questions to every document with Kalamu."
---

[Français](fr/analyse.md)

## Analyse texts

An analysis asks the same questions of every document and returns the answers in fields you
define: a summary, the people, places and organisations named, the tone with a reason, themes
from your own list. It reads text files, Word files, PDFs, and the results of earlier jobs.

Ready-made analyses cover common needs, among them:

- a summary with keywords;
- people, places and organisations;
- the question, argument, methods and findings of a scholarly publication, for a literature
  review;
- **Image description and keywords**, for photographs, posters, maps and other images with
  little or no text: what is visibly there, the kind of image, and keywords.

In New job, the step *Which analysis should the model make?* shows each of them with a
sentence saying what it does, and under the one chosen, what it fills in.

Under **Prompts**, the field editor lets you write your own: name each field, say what kind of
answer it takes (a text, a list, a choice from your own list), and describe what you want.

Each text is sent whole, so it must fit in what the model reads at once: about 11,000 words for
the offline Gemma 4 models, far more for the cloud models. A text that does not fit is named
above **Start** in New job, and Start stays off until you choose another model or split the
text, for example: *long-text.txt is too long for Gemma 4 E2B: about 48,000 words, where it
reads about 11,000 at once. Choose another model, or split the text into shorter documents.*
Nothing is sent and no job is made. An interview is read in parts instead (below).

![An analysis: fields with their answers beside the document](images/en/analysis.png)
*An analysis, field by field, with the document it was read from.*

### An interview

An interview is analysed from its transcript. In the transcript's review, choose **Use this
text in a new job**, then **Analyse this interview**. One box asks **What is your research
about?**: a sentence or two helps the model pick out what matters to your work, and it may be
left empty. Tick **Keep this for my next interviews** to find it there next time. The model and
estimated cost are shown on one line; press **Analyse**. Closed without analysing (with
**Cancel** or <kbd>Esc</kbd>), the dialog keeps what you typed until you open it again, as long
as Kalamu stays open.

![Analyse this interview: the research question, the model, the estimated cost and your own themes](images/en/interview-dialog.png)
*Analyse this interview, with More choices open: the model and your own themes.*

Under **More choices** you can choose **Analysis approach** (**Themes and quotations** by
default, **Local terms and code-switching**, **Interactional and reflexive notes**, **Life
history and social ties**, **Group discussion and consensus**, or **Check indirect identifiers**), change the model, and type **Your own themes or interview
guide**, one theme per line (optionally with an inclusion definition after a dash or colon,
such as `Land tenure — how plots are inherited or disputed`). You can also tick **Include a
counter-reading pass (looks for tensions, counter-examples and silences against each theme)**. Each theme in the answer then says whether it comes from your list
or emerged from the interview, and a theme of yours the interview does not take up is listed as
missing rather than backed with weak quotations. An interview too long for the model to read at
once is read in parts, then brought together; Kalamu says so beside the cost.

The answer gives a summary, themes, keywords, named people/places/organisations (added to your project dictionary) and passages worth quoting, each with who speaks
and when: [Check an analysis](review.md#check-an-analysis) says how to check it. Beside the
transcript, Kalamu writes a Markdown memo (each quotation with its speaker and time), a JSON
file, and two tables, each as a spreadsheet for Excel (`.xlsx`) and as a CSV: the answer's
`.analysis.xlsx` and `.analysis.csv`, and `.analysis.quotations.xlsx` and
`.analysis.quotations.csv`, one row per quotation, with a column saying whether you added it.
The formats you chose in Settings are written as well.

![An interview's analysis beside its transcript: themes, where each comes from, and quotations with speaker and time](images/en/interview-review.png)
*Each theme says whether it comes from your guide, and each quotation can be heard where it is spoken.*

From a terminal, `kalamu-cli interview` does the same on a finished job: see [Analysing an
interview](command-line-jobs.md#analysing-an-interview-interview).

### A register or a directory as a table

An analysis set to *One row per entry* reads each page of a directory, a register or a list
into one row per entry, in the columns you define (surname, trade, address; date, name,
place). You check and correct each row beside its page and export one spreadsheet.

#### Entries that run over a page

Each page is read on its own unless you ask otherwise. When an entry begins at the foot of one
page and ends at the head of the next, or a clerk writes "the 14th of the said month" because
the month stands on the page before, tick **Read each page with the page before**, under
**Entries that run over a page** in New job. It is offered only for an analysis set to *One row
per entry*.

- **What it does.** Each page after the first is sent with the last entry read on the page
  before. A first row that is the rest of that entry is marked as continuing it. A value the page
  leaves incomplete stays in its column exactly as written; the full value goes beside it as
  *Inferred*, with the words it comes from, and only when those words are found in the page
  before's entry or in another entry of the same page. An inference whose words cannot be found
  is left out, and the review says how many were left out.
- **What it sends.** Each page goes to your model as usual, with that one entry as text: the
  model's own reading of the page before, never your corrections. Nothing of another document is
  sent: each file starts afresh.
- **What it costs.** About 360 more tokens a page, sent and written; New job shows what that
  adds to the job's price before you start. The pages of one document are read one after
  another, so a long register takes longer, though several documents are still read side by
  side. In **Cheaper** mode, these pages are still sent immediately, one by one, at the usual
  price rather than as a batch, since each page needs the answer to the one before it.
- **What is read again.** A page already read with the same entry before it comes from the
  cache and costs nothing. If a page is read again (it failed the first time, say), the page
  after it is read again only when that page's last entry now reads differently; at worst, every
  page after it.
- **In the review**, a line above the rows says what the page was read with (the first page, the
  page before, or why it was read alone). A continued entry says *Continues the last entry of
  page 3*; **Not a continuation** takes the mark away, **Mark as continuing the page before**
  puts it back. Under a cell, *Inferred* shows the full value and its words; the cross beside it
  removes it. Your changes are kept apart from the model's answer, like every correction.
- **In the table**, each text column gets an `(inferred)` column beside the others, then
  `inferred_from` (the column, the page and the words) and `continues` (the page whose last
  entry the row continues). A register read without the choice is exported as before.
- **One row per entry.** Beside the table, a second one ending in `.joined.xlsx` (or
  `.joined.csv`) puts each entry a page break cut back into one row: `pages` and `positions`
  say where its parts stand, and each text cell gives them in the pages’ order. Nothing is
  mended: a word cut by the break stays in two pieces. The first table keeps every row as it
  stands on its page. An entry continues only where the review says it does, so a mark you
  take away there parts the two rows here.
