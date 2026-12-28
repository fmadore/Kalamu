# The works a publication cites

**Date:** 28 December 2026
**Issue:** [#664](https://github.com/fmadore/Kalamu/issues/664)

## Context

A researcher who follows an article's bibliography types it into Zotero, or has a program guess it from the
text. The usual programs fail where this work is done: a scan, a bibliography in French or Arabic, a journal
with rules of its own. A vision model reads such a page well. What it gets wrong looks right: a DOI nobody
printed, a dash turned into a name, two works read as one.

Records already read a page as rows and hold each to its columns. Missing were the pages to read (a
bibliography is two pages of thirty), what a row means to a reference manager, and why a row is worth a look.

## Decision

- **A set of records whose columns say which part of a reference they hold** (`ReferencePart`: authors, date,
  title…). The review, the files and *To check* go by those parts, never by the prompt's name. A researcher's
  own version, with columns renamed, added or taken away, is a bibliography too. No new kind of answer is
  asked of the providers.
- **A task of its own in New job**, *Extract bibliographic references*, over that analysis. The issue allowed
  a prompt among the analyses: nobody would have looked for it there.
- **Pages are chosen in each file**, and the choice is the job's (`SourceFile::chosen_pages`): every task that
  reads page by page takes one, not this one alone. The pages of a bibliography are looked for in the text the
  file has: its heading, then the pages after it that are dense in years. No model is asked, and what is found
  is shown before *Start*. On 27 open-access PDFs in six languages, 23 of them with a list of works, the pages
  proposed were the right ones, or a page or two too many, in 20. A misprinted heading was missed, and two
  whole issues of a journal gave some of their lists. A bibliography with no heading is found only where it
  ends the document.
- **Always read with the page before.** A page break cuts a reference in most bibliographies. The choice that
  records offer (*Read each page with the page before*) is made here, and a text's pages or passages are read
  the same way.
- **Said, never mended.** A part whose words are not among those printed is flagged and kept. The dash of a
  repeated author stays the dash, and the names it stands for are shown beside it as inferred. In BibTeX, RIS
  and CSL JSON, which have no place for a dash, those names are written and the reference is flagged. Nothing
  is looked up.
- **Reasons to check are worked out when shown, never stored.** They come from what the reference says now, so
  a part corrected takes its reason away. *Mark as checked* is the researcher's word for a reference that is
  right as it stands.
- **Changes are kept beside the model's rows**, as for any record. Left out, joined and divided are marks: the
  model's rows stay, and *Back to model output* returns to them.
- **A citation key is made once**, from the page as the model read it. It does not follow a corrected title,
  so a key used in a manuscript still leads to its reference. In a job of several documents a key ends with
  its document's number, and is the same in a document's own file and in the job's.
- **Every bibliography file comes with its table.** The table has the citing document, the pages, the words
  printed and the reasons, joined to the other file by the key. What a format cannot hold is counted and
  named, never put into a note.

## Consequences

- *Extract bibliographic references* makes nine tasks in New job. Its analysis is also among those of a
  workflow's step.
- The pages chosen are written in `provenance.json` (`preprocessing`).
- Bibliography files brought in by *Fill descriptions from Zotero* are read better: the editors of a book in
  RIS (`A3`) and LaTeX's named letters were passed over.
- A PDF made searchable by OCRmyPDF had, for Kalamu, no text. It has one now, for every task that looks for
  it.
- Records run from the command line, or in a workflow, now write a spreadsheet by default, as New job does.
- How well a model reads a bibliography is counted, not guessed: the live check reads two invented
  publications (`samples/cited-article.pdf`, `cited-scan.jpg`) and counts apart the references left out, the
  rows that are none, those given twice and the parts not as printed
  ([Live checks](../development.md#live-checks)). It spends money, so it is run by hand, and has not been yet.

## Left out

- **Works cited in footnotes, and archival sources.** They need another reading: a note is prose, with *ibid.*
  and *op. cit.*
- **The same work found in two publications.** Each is an occurrence with its page. Zotero merges them well,
  and merging here would lose where each was read.
- **Completing a reference from Crossref or a library's catalogue.** It sends what is read to another service,
  so it would ask each time and show each value beside the one printed.
- **Writing into Zotero.** A file asks for no account and no key.
- MODS and EndNote's XML: both programs read RIS.
