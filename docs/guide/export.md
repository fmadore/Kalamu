---
title: Exporting and citing
lede: Take your checked results where you need them, with a record of how they were made that you can cite.
description: Export to Word, Excel, CSV, searchable PDF, ALTO, PAGE and TEI XML, subtitles or REFI-QDA, with a provenance record to cite in your methods section.
---

[Français](fr/export.md)

## Formats

In **New job**, under **Results**, you tick the formats that suit the kind of result. Kalamu
writes the files beside your originals, or in a folder you choose, and writes them again after
your corrections. When a file cannot be written (subtitles for a transcript without timestamps,
a folder that cannot be reached), the job ends *Done with errors*, and its page lists each file
under *Some files could not be written:* with the reason.

| Format | Good for |
| --- | --- |
| Plain text, Markdown | Reading, quoting, any other tool. |
| Word | Sharing with colleagues, editing further. Words a model wrote between emphasis marks (\*italics\*, \*\*bold\*\*) are set in italics or bold. |
| Spreadsheet for Excel (`.xlsx`) | Reading, sorting and filtering a table in Excel, LibreOffice or Numbers: it opens with a double click, whatever language your spreadsheet is set to. Analyses export one row per document, or one per entry for a register. |
| Table for other tools (`.csv`), JSON | The same table for R, Python, statistics software or a database import. |
| Subtitles | Transcripts with their timestamps, to lay over a video. |
| Searchable PDF | The original PDF with the text behind it, so it can be searched and copied. Made only from a PDF (or a correction of a placed extraction from a PDF): in New job it cannot be ticked when no file chosen is one, and an image beside a PDF gets the other formats only. |
| ALTO XML, PAGE XML | Each word with its place on the page, for digital libraries and editions. Offered on placed extractions and on **Correct existing text** jobs derived from them; your corrections are included. |
| TEI XML | The text of an extraction, a transcription, a correction or a translation in TEI P5, the standard of scholarly editions, to go on encoding in Oxygen, FairCopy or TEI Publisher. |

Exports always use the text **as you corrected it**. The [output formats](../formats.md) page
describes every file field by field.

**What the TEI file holds.** Kalamu writes it by rule from the text and what it already knows: no
model is called and nothing is guessed. A text read off pages has its pages, paragraphs and
lines, and the place of each line when the model gave one; a transcript with times has its
turns, with who speaks and when. A reading marked `[illegible]` or `[word?]` becomes a gap or an
unclear reading. The header gives your description of the source, the model, and what you
corrected and reviewed. Names, dates and places are not marked: that part of the encoding is
yours. An interview’s description (who speaks, their consent) is left out of the header.

**Which table to pick.** Choose the `.xlsx` to open a table yourself. A `.csv` opened with a
double click in Excel set to French or German can show the whole table in the first column,
because those versions of Excel expect semicolons; the `.xlsx` has no such problem. Every cell
of the `.xlsx` is kept as text exactly as it was read or corrected, so a telephone number, a
date written in the source's own way or a page number stays as it is. A table of contents and
a register or directory tick the `.xlsx` for you.

In a register or directory, the `corrected` column marks only the rows you changed or added;
`reviewed` marks every row of a page you reviewed. A register read with **Read each page with
the page before** also has an `(inferred)` column beside each text column, `inferred_from` and
`continues` ([Entries that run over a page](analyse.md#entries-that-run-over-a-page)): what is
written stays in its own column. A second table, `.joined.xlsx` or `.joined.csv`, sets each
entry that runs over a page on one row.

`kalamu-cli export` writes the same files from a terminal, one format at a time: see [Exporting
results](command-line-jobs.md#exporting-results-export).

## For NVivo, MAXQDA or ATLAS.ti

An analysis whose answers quote the text, such as **Analyse this interview**, can go on into
your qualitative analysis software. Either from an analysis's job page (**Export as a REFI-QDA
project…**, under **For NVivo, MAXQDA or ATLAS.ti**) or for the entire project under **Themes**
(**Export project (.qdpx)…**), Kalamu saves a `.qdpx` file, the open exchange format these programs
import. A single-job export holds each analysed document's text and coded quotations; a
whole-project export adds reconciled dictionary codes, archival and fieldwork variables, document
cases, your analytic memos as project notes, and collection and tag sets. Your
corrections count: a theme or a quotation you removed is not there, and one you added is marked
as yours. Every other passage says the model proposed it, and whether you marked that
document's analysis as checked, so nothing a model proposed passes for your own coding. The
file is made from what Kalamu holds: nothing is sent and nothing is paid.

Open it with your program's REFI-QDA import; each creates a new project from it. This
export is new and has not yet been tried in each program: if one shows passages in the wrong
place or refuses the file, say so with **Report a problem**.

## Provenance

Every export comes with a `provenance.json`. It records, for each result:

- the provider and the exact model; for a [server of your own](other-servers.md#the-exact-model-page-by-page),
  also the server and the model's exact version that read each page (`read_on`);
- the full prompt and the settings;
- when it was run;
- whether the text was corrected and reviewed by a person;
- how the source is described in its project (repository, shelfmark, citation).

Keep it with the exported files. It is what lets you, or a reviewer, say exactly how a text was
produced, and it is what makes a result reproducible as far as these models allow.

## Citing your method

For a methods section, a **pipeline** can be exported with its model, settings and full
prompts. A sentence along these lines is then enough, with the files in an appendix or a
repository:

> The pages were transcribed with *model* (*provider*, *month and year*) using Kalamu
> *version*, with the prompt given in the appendix. *N* pages of *M* were checked against the
> scans and corrected by the author; the uncorrected and corrected texts are both preserved.

For a large collection reviewed by sample, export the project's review list as well: it
records which pages were drawn and how many were checked. See
[What to check](projects.md#what-to-check).

`kalamu-cli pipelines export` writes the same record from a terminal: see [Sharing a
pipeline](command-line-pipelines.md#sharing-a-pipeline).

## Citing Kalamu

Kalamu is open source under the MIT licence. Cite the version you used and its DOI
([10.5281/zenodo.24730622](https://doi.org/10.5281/zenodo.24730622)), both shown in **Settings ›
About**, or use *Cite this repository* on
[github.com/fmadore/Kalamu](https://github.com/fmadore/Kalamu).
