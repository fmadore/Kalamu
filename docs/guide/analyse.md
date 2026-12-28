---
title: Analyse texts, interviews and registers
nav: Analyse
lede: The same questions asked of every document, with answers in fields you define, each to be checked beside its source.
description: "Summaries, names, themes with quotations checked word for word, and registers read as tables: put the same questions to every document with Kalamu."
---

[Français](fr/analyse.md)

An analysis fills in the same form for every document: a summary, the people and places named, the
tone and the reason for it, themes from your own list. Each field becomes a column in one table for
the whole job. **Analyse texts** reads text, Word and LibreOffice files, PDFs, images, and the results of
earlier jobs.

![An analysis: fields with their answers beside the document](images/en/analysis.png)
*An analysis, field by field, with the document it was read from.*

## Ready-made analyses

In New job, the step *Which analysis should the model make?* lists them, with a sentence on what
each one does and the fields it fills in.

| Analysis | What it fills in |
| --- | --- |
| **Summary and keywords** | What each document says, with its names, figures and dates, and keywords to search by |
| **Scholarly publication, social sciences** | The question, argument, theory, methods, data, case and findings of an article, a chapter or a book |
| **People, places and organisations** | The names each document gives, spelled as in the text |
| **Tone of the document** | Whether it shows its subject in a good or a bad light, how much it gives opinions, and a reason for each |
| **Image description and keywords** | What a photograph, a poster or a map shows, the text written on it, and keywords |
| **Does it speak of my question?** | Relevant, partly, not or unsure, with the reason and the passages that show it: [asked of a whole project](projects.md#which-of-these-speak-of-my-question) |
| **Directory or list** and **Register**, one row per entry | A row for each entry on the page: [below](#a-register-or-a-directory-as-a-table) |
| Six analyses of an interview | Themes, quotations and more: [below](#an-interview) |

[Ready-made prompts](https://kalamu.frederickmadore.com/guide/ready-made-prompts.html) prints each
one in full.

## Questions of your own

Under **Prompts**, copy an analysis and change its fields, or start an empty one. Give each field a
name, say what kind of answer it takes (a text, a list, a choice from your own list), and describe
in a sentence what belongs there. [The fields of an analysis](prompts.md#the-fields-of-an-analysis)
goes through them.

Tick **Ask for a reason** wherever the answer takes judgement. The reason shows you whether the
model read the passage as you would.

## Long texts

Each text is sent whole, so it has to fit in what the model reads at once. That is far more than an
article for the online models, and about 11,000 words for the offline Gemma 4 models. New job names a
text that is too long, and **Start** stays off until you choose another model or split the text. Only
an interview is read in parts.

## An interview

Transcribe the interview first, and check the transcript. Then, in its review, choose **Use this text
in a new job** and **Analyse this interview**.

![Analyse this interview: the research question, the model, the estimated cost and your own themes](images/en/interview-dialog.png)
*Analyse this interview, with More choices open: the model and your own themes.*

**What is your research about?** takes a sentence or two, which help the model see what matters to
your work. You may leave it empty. Tick **Keep this for my next interviews** to find it there next
time. The model and the estimated cost stand on one line; press **Analyse**.

**More choices** holds the rest. **Analysis approach** offers six readings of the same transcript:

| Approach | What it looks for |
| --- | --- |
| **Themes and quotations** | A summary, themes, keywords, names, and the passages worth quoting |
| **Local terms and code-switching** | Terms, idioms and categories kept in their own language, and the moments when the speaker changes language |
| **Interactional and reflexive notes** | Hesitations, evasions and contradictions, how the interviewer framed things, leads not followed |
| **Life history and social ties** | A life in order, its turning points, family and institutions |
| **Group discussion and consensus** | What a group shares, where it disagrees, who is not heard |
| **Check indirect identifiers** | What could still identify a person once names are replaced: an office, a family tie, a date |

Under **Your own themes or interview guide**, write one theme a line, with a definition after a dash
if it needs one:

```text
Land tenure — how plots are inherited or disputed
Help from the family
Savings groups
```

The answer then says whether each theme comes from your list or from the interview, and lists the
themes of yours that the interview does not take up, instead of propping them up with weak
quotations. To have each theme read against itself as well, tick **Include a counter-reading pass
(looks for tensions, counter-examples and silences against each theme)**.

![An interview's analysis beside its transcript: themes, where each comes from, and quotations with speaker and time](images/en/interview-review.png)
*Each theme says whether it comes from your guide, and each quotation can be heard where it is spoken.*

[Check an analysis](review.md#check-an-analysis) says how to check the answer, quotation by
quotation. The names it found go into the project's [dictionary](dictionary.md). To read several
interviews against each other, see [Themes, synthesis and memos](themes.md).

Beside the transcript, Kalamu writes a memo in Markdown (each quotation with its speaker and time), a
JSON file, and two tables for Excel, also as CSV: the answers, and one row for each quotation, with a
column that says whether you added it. The formats you chose in Settings are written as well.

A long interview is read in parts, then brought together; the dialog says so beside the cost. If you
close the dialog without analysing, it keeps what you typed as long as Kalamu stays open. From a
terminal, `kalamu-cli interview` does the same on a finished job: see [Analysing an
interview](command-line-jobs.md#analysing-an-interview-interview).

## A register or a directory as a table

A parish register, a city directory or a list of members is already a table. **Register, one row per
entry** and **Directory or list, one row per entry** read each page into one row per entry, in the
columns you define: date, name, place; or surname, trade, address. You check and correct each row
beside its page, then export one spreadsheet. Any analysis of your own does the same once you tick
[**One row per entry**](prompts.md#one-row-per-entry) in its prompt.

### Entries that run over a page

An entry may begin at the foot of one page and end at the head of the next. A clerk may write "the
14th of the said month" because the month stands on the page before. For such registers, tick **Read
each page with the page before**, under **Entries that run over a page** in New job. Each page is then
sent with the last entry read on the page before.

What it does to the rows:

- The rest of an entry is marked *Continues the last entry of page 3*. If the model is wrong,
  **Not a continuation** takes the mark away, and **Mark as continuing the page before** puts one in.
- A value the page leaves incomplete stays as it is written. The full value goes under it, marked
  *Inferred*, with the words it comes from. An inference whose words cannot be found is left out,
  and the review says how many were. The cross beside one removes it.
- A line above the rows says what the page was read with.

What it writes:

- In the table, each text column gets an `(inferred)` column, then come `inferred_from` (the column,
  the page and the words) and `continues` (the page whose last entry the row continues).
- A second table, ending in `.joined.xlsx` or `.joined.csv`, puts each entry cut by a page break back
  on one row, with its `pages` and `positions`. A word cut in two stays in two pieces. The first
  table keeps every row where it stands on its page.

What it costs, and sends:

- About 360 more tokens a page. New job shows what that adds before you start.
- Only the model's own reading of that one entry is sent, never your corrections, and nothing of
  another document.
- The pages of a document are read one after another, so a long register takes longer. In
  **Cheaper** mode they are sent at once, at the usual price, since each page needs the answer to the
  one before.
- A page read again after a failure has the next one read again only if its last entry changed. A page
  already read with the same entry before it costs nothing.
