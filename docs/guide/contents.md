---
title: Make a detailed table of contents
nav: Table of contents
lede: A newspaper issue, an archival file or a book scanned in one piece becomes a list of its articles or items, each with its pages.
description: Divide a digitised newspaper issue, archival file or book into its articles or items, with pages, authors and summaries, and work on each on its own.
---

[Français](fr/contents.md)

A PDF of sixty pages may hold thirty letters, or an issue with twenty articles. **Detailed table
of contents** goes through it page by page and gives one entry for each article or item: its
title, its pages, and what you ask about it. Once you have corrected the list, you can read,
analyse or export each item as if it had been scanned on its own.

![A table of contents made from a newspaper issue](../store/screenshots/windows/en/09-contents.png)
*A newspaper issue, one entry per article with its pages.*

## Start the job

In **New job**, add the file and choose **Detailed table of contents**. *What kind of document is
it?* offers three ready-made prompts:

| Prompt | What each entry has, besides its title and pages |
| --- | --- |
| **Newspaper or magazine issue** | The authors and a summary. |
| **Archival file, item by item** | The kind of document, its date, who wrote it and to whom, a summary, and the names in it. |
| **Book, report or thesis** | Its level (part, chapter or section), its authors and a summary. |

To ask for something else, change these fields under **Prompts**, as you would
[those of an analysis](prompts.md#the-fields-of-an-analysis).

- **One file for each issue, archival file or volume.** Photographs can be read as the
  [pages of one document](prepare-files.md#naming-the-pages-of-a-document-of-photos). If you
  mean to work on the items one by one afterwards, put them together in a single PDF first.
- **Two models share the work.** One reads each page, which is the hard part. A second, chosen
  under **Combine the pages with**, brings the pages together into entries. That is easier, so a
  small and cheap model usually does it well, from the same provider or another.
- **Try a few pages first.** For a long document, tick the box under *Try a sample first*, and
  look at the result before you run the whole.

## Correct the entries

In the review, the entries stand beside the scan. Click one to see its first page. When you turn
the pages, the entries of the page shown are marked, and *Read on this page* gives what the first
model noted there.

Three things are worth checking before the rest: an article that continues on a later page, two
that share a page, and where each item begins. An archival file needs the closest look, because a
letter has no headline: a model can run two together.

**Correct the entries** opens the list. Change a title, the pages or any other field, choose
**Add an entry** for one the model missed, or take one out. What the model wrote is kept
underneath, as everywhere in Kalamu.

## Work on one item at a time

When the list is right, press **Items**, then **Make items from the entries**. Each entry becomes
an item with its title, pages and fields. The items are then yours to arrange, and correcting the
entries afterwards does not change them:

- **Correct** changes an item's title and its pages, written in reading order as the document
  numbers them: `1, 3-5, 8 (left)`.
- **Join with the next** puts an article and its continuation together.
- **Split** divides an item that is really two, at the page you choose.
- **Add an item** and **Remove** do what they say.

An item is made of whole pages. When two articles share a page, each takes all of it, and the list
tells you which. A model that reads one then also sees the other.

Select the items you want, and:

- **Extract the text** starts a job that reads only their pages, each item as a file of its own;
- **Analyse** asks your questions of each item, and not of the whole issue;
- **Export** writes each item's pages as a PDF in a folder you choose, with a list of the items as
  an Excel workbook, a CSV and JSON.

For now, only the items of a PDF can be read or exported on their own.

## The files it writes

The table of contents is written beside the original, in the formats you ticked: `.md` and `.docx`
with a heading for each entry, `.xlsx` and `.csv` with one row for each, `.txt` and `.json`. They
hold your corrections. [File formats](../formats.md#tables-of-contents) describes each one.
