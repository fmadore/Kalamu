---
title: Search a project and check quotations
nav: Search and quotations
lede: Find a word with its context, a passage by its meaning, or the source of every quotation in your draft.
description: Full-text search of your documents, words in context, search by meaning with a map, answers with their passages, and quotations checked in a Word draft.
---

[Français](fr/search.md)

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
