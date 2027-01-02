---
title: Extract bibliographic references
nav: References
lede: The bibliography of an article, a book or a thesis becomes a list that you check beside its pages, then open in Zotero.
description: Turn the printed bibliography of an article, a book or a thesis into references for Zotero, EndNote or LaTeX, each checked beside the page it is printed on.
---

[Français](fr/references.md)

**Extract bibliographic references** reads the works a publication cites, as it prints them: who
wrote each one, when, its title, where it appeared, its pages, its DOI if there is one. You check
them beside the page, then write them all as a BibTeX, RIS or CSL JSON file.

Nothing is looked up. A DOI that is not printed stays empty, and a mistake in the bibliography stays
one until you correct it.

![A reference beside the page it was read from, with the reason to check it on an amber ground](images/en/references.png)
*A page of a bibliography and the references read from it. In amber, why one is worth a look.*

## Start the job

1. In **New job**, add your publications, one file for each, and choose **Extract bibliographic
   references**.
2. Under **Read only the bibliographies**, press **Find their pages**.
3. Look at the pages beside each file's name. Where they are wrong, press **Choose pages…** and type
   them, as in `24-31, 60`.
4. Choose the model, look at the estimate, and press **Start**.

![New job with three publications: the pages of two bibliographies are found, the third file has no text](images/en/references-pages.png)
*Two bibliographies found. The third file is a scan without text, and its pages are yours to type.*

- **Finding the pages sends nothing.** Kalamu looks in the text each file has for a heading such as
  *References*, *Works cited* or *Bibliographie*, and for the pages that follow it. It may take a page
  too many, or miss a bibliography printed without a heading.
- **Pages are counted from the start of the file.** The number printed on a page may be another.
- **If you choose none, every page is read.** The job costs more, and a work named in a note may be
  taken for one of the list.
- **Each page goes with the last reference of the page before**, so that one cut by the page break is
  put back together. The pages of a file are read one after another for that reason.
- **A Word, LibreOffice, RTF or HTML file marks no pages.** It is read in passages, and each reference says which
  passage it is in. An EPUB is read chapter by chapter, and each reference says which chapter it is in.
- **For faded print, extract the text first.** Correct it, then choose **Use this text in a new job**
  and **Extract its references**.

## Check the references

In the review, each reference stands beside its page: the words as printed, and the parts read from
them. Click a part and type to correct it, with a semicolon between two names. Every change is saved
at once, and the message that says so lets you undo it.

Begin with those to check. <kbd>F</kbd> goes to the next one, on whatever page it is, and
<kbd>Shift</kbd> <kbd>F</kbd> to the one before. Each says why:

| It says | Look at |
| --- | --- |
| *Missing: Title*, or another part | A work of that kind has one. The model may have passed over it |
| *Authors: a dash, read as those of the reference before* | The dash stands for the authors above. The names Kalamu takes for them are under it |
| *Date: not among the printed words* | The model wrote what the page does not say |
| *DOI: not in the form it should have* | A figure or a letter may be misread |
| *May be several references read as one* | Where the second begins, to split it there |
| *Number 14 of the list is missing before it* | The page: a reference was passed over |
| *Its end may be missing* | The next page, which was not read |
| *The model says: …* | What the model itself was unsure of |

When it is right, press **Mark as checked**. **Mark as reviewed**, at the top, says so of the whole
page.

What was read wrong can be put right:

- **A note or a running head taken for a reference**: **Leave out**. It stays in the list, and out of
  your files.
- **Two references read as one**: in the **…** menu, **Split in two…**, then click the first word of the
  second.
- **One reference read as two**: **Join to the reference before**, in the same menu. If Kalamu joined
  two over a page break by mistake, press **Not the same reference**.
- **A reference the model missed**: **Add a reference**, typed as it is printed. You then fill in its
  parts.

What the model read is kept underneath. The arrow beside a part puts its own value back, and **Back to
model output** shows the whole page as it was.

In a project, the pages that hold such references are listed under **To check**, as [**References to
check**](projects.md#what-to-check).

## Open them in Zotero

On the job's page, **References** says how many were read, in how many documents, and how many are
still to check. **Check them** opens the first.

Choose a format under **Write them as**, then press **Export…**.

| Format | Opens in |
| --- | --- |
| **BibTeX** (`.bib`) | Zotero, JabRef, LaTeX |
| **RIS** (`.ris`) | Zotero, EndNote, Mendeley, most library catalogues |
| **CSL JSON** (`.json`) | Zotero, Pandoc. Of the three, it keeps the most |
| **Spreadsheet** (`.xlsx` and `.csv`) | Excel, LibreOffice, Numbers |

One file holds the references of the whole job, as you corrected them, without those you left out. In
Zotero, **File › Import…** opens it.

- **A table is written beside it.** It has a row for each reference: the publication that cites it, the
  page, the words as printed, and why it was to check. Those you left out are there too. Its `key` is
  the citation key of the other file, so you can come back from any entry to its page.
- **References still to check are written as well.** Kalamu says how many they are.
- **What a format has no place for**, such as the letter of *2019a* in BibTeX, is named after the
  export, and stays in the table.
- **Exporting again asks no model.** It gives the same file, with your latest corrections.

Each publication has files of its own too, written when the job ends and again after your corrections, in
the formats ticked under **Results**: BibTeX and a spreadsheet, unless you choose others. [Output
formats](../formats.md#references) says what each one holds.

## What is left to you

- **A work cited by two of your publications is there twice**, once for each, with its page. Zotero finds
  such duplicates and merges them.
- **Works cited in footnotes alone are not read.** This task reads a list of works. For an article whose
  references are in its notes, write [an analysis of your own](prompts.md#one-row-per-entry).
- **What the page leaves out stays out.** Kalamu completes no reference from a catalogue.

From a terminal, `kalamu-cli references` lists, corrects and exports them: see [References in a
publication](command-line-jobs.md#references-in-a-publication-references).
