---
title: Exporting and citing
lede: Take your checked results where you need them, with a record of how they were made that you can cite.
description: Export to Word, Excel, CSV, searchable PDF, ALTO, PAGE and TEI XML, subtitles or REFI-QDA, with a provenance record to cite in your methods section.
---

[Français](fr/export.md)

There is no export step to remember. You tick the formats under **Results** in New job, and Kalamu writes
the files when the job ends, then again after each of your corrections.

## Formats

Every file holds the text **as you corrected it**. New job offers the formats that suit the task.

| Format | Good for |
| --- | --- |
| Plain text, Markdown | Reading, quoting, any other tool |
| Word | Sharing with colleagues, editing further. Italics, bold and [tables](#a-table-on-a-page) marked by the model are set as such |
| Spreadsheet for Excel (`.xlsx`) | Reading, sorting and filtering a table in Excel, LibreOffice or Numbers |
| Table for other tools (`.csv`), JSON | The same table for R, Python, statistics software or a database |
| Subtitles (`.srt`, `.vtt`) | A transcript with timestamps, or its translation, to lay over a video |
| Searchable PDF | Your PDF with the text behind the picture, so that it can be searched and copied. Made only from a PDF |
| ALTO XML, PAGE XML | The text with its place on the page, for digital libraries, Transkribus or eScriptorium. Needs a model that gives places, or a [correction](correct.md#keep-the-words-in-their-place) of its text |
| TEI XML | A scholarly edition, to go on encoding in Oxygen, FairCopy or TEI Publisher |
| BibTeX (`.bib`), RIS (`.ris`), CSL JSON (`.csl.json`) | The works a publication cites, in [Zotero, EndNote or LaTeX](references.md#open-them-in-zotero). Made only by **Extract bibliographic references** |
| REFI-QDA project (`.qdpx`) | Interviews and coded passages in [your qualitative analysis software](#for-nvivo-maxqda-or-atlasti) |

When several models read the same files, only those that give places have a searchable PDF, ALTO XML or
PAGE XML. New job names the others under **Formats**, and the job's page under **Written**. A button
there opens the workflow
[**Read and correct, keeping positions**](correct.md#keep-the-words-in-their-place), in which Tesseract
gives the places and another model corrects the text.

[Output formats](../formats.md) describes each file field by field.

## Where the files go

The files stand beside your originals, or in a folder you choose in New job, and are named after them:
`letter.txt` for `letter.pdf`. When another job you kept already writes files for the same original, or
when you have a file of your own under that name, the new ones carry the name of their model as well, as
in `letter.lightonocr-3-1b.txt`, so that nothing is replaced. If that name is taken too, a number follows
it.

If a file cannot be written (subtitles for a transcript without timestamps, a searchable PDF whose
original changed since it was read, a folder that cannot be reached), the job ends *Done with errors*, and its page gives the reason under *Some files could not be
written:*.

To write other formats of a finished job from a terminal, see
[Exporting results](command-line-jobs.md#exporting-results-export).

## Tables

Take the `.xlsx` to open a table yourself. Excel in French or German expects semicolons, and may show a
whole `.csv` in one column when you double-click it. In the `.xlsx`, every cell is kept as text, just as it
was read or corrected: a telephone number, a page number or a date in the source's own style is never
turned into something else.

An analysis gives one row for each document; a register or a directory, one row for each entry. In a
register, `corrected` marks the rows you changed or added, and `reviewed` every row of a page you
reviewed. The columns that come with [entries that run over a
page](analyse.md#entries-that-run-over-a-page) are described there.

### A table on a page

A table on a page you read with **Extract text** stays in the page's text, where it stood. Mistral OCR 4.1,
LightOnOCR-3 and Soma-1X Lite mark it as a table, and the Word and TEI files then hold a real one.

In the plain text, each row is a line, with a tab between its cells. Paste those lines into a spreadsheet,
and each value finds its column. **Copy text**, in the review, gives the same lines. The `.xlsx` and `.csv`
of such a job have one row for each page, with ` | ` between the cells of its tables.

To choose the columns yourself, ask for [one row per
entry](analyse.md#a-register-or-a-directory-as-a-table) instead.

## TEI for an edition

The TEI file is written by rule, from the text and from what Kalamu already knows. No model is called and
nothing is guessed. It holds:

- the pages, paragraphs and lines of a document, with the place of each line when the model gave one;
- the turns of a transcript, with who speaks and when;
- a gap or an unclear reading for each `[illegible]` or `[word?]`;
- a header with your description of the source, the model, and what you corrected and reviewed. The
  description of an interview (who speaks, their consent) is left out.

Names, dates and places are not marked. That part of the encoding is yours.

## For NVivo, MAXQDA or ATLAS.ti

An analysis whose answers quote the text, such as **Analyse this interview**, can go on into your
qualitative analysis software, as a REFI-QDA project (`.qdpx`), the open format these programs share.

- **From one job**: on its page, under **For NVivo, MAXQDA or ATLAS.ti**, choose **Export as a REFI-QDA
  project…**. The file holds each document's text and its coded quotations.
- **From a whole project**: under **Themes**, choose **Export**, then **Export project (.qdpx)…**. Every
  document is in the file, one you have not analysed with its text alone. It adds the codes your dictionary brought together,
  the descriptions of your sources as variables, one case for each document, your memos as notes, and your
  collections and tags as sets.

Your corrections count. A theme or a quotation you removed is not there, and one you added is marked as
yours. Every other passage says that a model proposed it, and whether you checked that document's analysis,
so nothing a model wrote passes for your own coding. Nothing is sent and nothing is paid.

A document that cannot be in the file is named once it is saved, with the reason: this analysis gave it no
answer, it is not read into text yet, it was read more than once and you have not chosen a reading, or its
file has changed, moved or gone since it was read. In a text changed since, your quotations would fall on
other words.

Open the file with your program's REFI-QDA import, which makes a new project from it. This export is new and
has not yet been tried in each program. If one shows a passage in the wrong place or refuses the file, please
say so with **Report a problem**.

## Provenance

Every export comes with a `provenance.json`. For each result, it records:

- the provider and the exact model; for a
  [server of your own](other-servers.md#the-exact-model-page-by-page), also the server and the exact version
  that read each page;
- the full prompt and the settings;
- the date;
- whether a person corrected and reviewed the text;
- how the source is described in its project (repository, shelfmark, citation).

Keep it with the files. It lets you, or a reviewer, say exactly how a text was produced, and it makes a
result as reproducible as these models allow.

## Citing your method

For a methods section, export the [pipeline](workflows.md#pipelines-a-set-up-you-can-start-again), with its model, settings and full prompts, as an
appendix. One sentence is then enough:

> The pages were transcribed with *model* (*provider*, *month and year*) using Kalamu *version*, with the
> prompt given in the appendix. *N* pages of *M* were checked against the scans and corrected by the
> author; the uncorrected and corrected texts are both preserved.

If you reviewed a large collection by sample, export the project's review list too. It records which pages
were drawn and how many were checked: see [What to check](projects.md#what-to-check).

From a terminal, `kalamu-cli pipelines export` writes the same record: see [Sharing a
pipeline](command-line-pipelines.md#sharing-a-pipeline).

## Citing Kalamu

Kalamu is open source, under the MIT licence. Cite the version you used and its DOI
([10.5281/zenodo.24730622](https://doi.org/10.5281/zenodo.24730622)), both shown in **Settings › About**, or
use *Cite this repository* on [github.com/fmadore/Kalamu](https://github.com/fmadore/Kalamu).
