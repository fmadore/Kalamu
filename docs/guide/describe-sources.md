---
title: Describe your sources
lede: "A date, an archive and its reference, or who was interviewed and where: written once, and carried into the search, the timeline and every export."
description: Give each document its title, date, archival reference or fieldwork details, by hand or from a Zotero library, and export them in columns of your own.
---

[Français](fr/describe-sources.md)

A description is yours. No model writes it, and none changes it. It goes with the document everywhere: a
date places it on the [timeline](projects.md#the-timeline), a description narrows a [search](search.md), and
`provenance.json` names the source of every result.

## What a description holds

On a document's page, two groups of fields wait for you. Fill in what you need, and leave the rest empty.

| Group | Fields |
| --- | --- |
| **Archival description** | Repository, fonds or collection, series, box or folder, shelfmark or call number, creator, date, web address, citation, rights |
| **Fieldwork and interview context** | Interlocutor (or pseudonym), social position or role, field site, setting and conditions, languages spoken, interpreter, consent and access, interview number |

Whatever all the documents share, such as the repository or the field site, is written once for the project:
open **Project** and choose **Edit**. A document's own value takes the place of the shared one.

## Fill descriptions from Zotero

If your sources are already in Zotero, export their references to a file and let Kalamu read it. Nothing is
sent, and no Zotero account is needed.

1. In Zotero, right-click the collection (Control-click on a Mac), choose **Export Collection…** and the
   format **BibTeX**, then save the file.
2. In Kalamu, on the project's page, open **Project**, choose **Fill descriptions from Zotero**, then
   **Choose the file…**.
3. Kalamu shows each document it matched, how (**Same file name** or **Same title**), and what it would fill
   in: the creator, the date, the web address, a citation, and for an archival item its repository and
   shelfmark. What you already wrote is kept, and shown as *Kept: yours*. Untick what you do not want.
4. Press **Fill *N* descriptions**. **Undo** takes them back until you close the window.

Below the matches stands what Kalamu left alone, so that nothing is guessed: documents that fit more than one
reference, documents and references without a match, and entries of the file it could not read.

**Which format to choose.** BibTeX gives the name of each reference's PDF, so Kalamu can find the document by
its file. **RIS** is read too, as Zotero, EndNote and library catalogues write it; Zotero puts the names of the
PDFs in it only when **Export Files** is ticked. **CSL JSON** never has them, so only the titles can match.

The other way round, the works your documents cite can go into Zotero: see [Extract bibliographic
references](references.md).

### The reference stays with the document

Kalamu keeps the whole reference of each document it filled, with its citation key. The key joins your results
back to your library: it has its own `citation_key` column in the project's tables of answers and of
descriptions, and each `provenance.json` names it. If a reference was the wrong one, **Forget this reference**,
on the document's page, takes it off and leaves the description as it is.

## Export the descriptions

Under **Project**, **Export descriptions** writes three files under the name you choose: a spreadsheet for Excel,
a CSV and a JSON file. By default, they hold every part of every description, and where each part came from.

For a library's import form, a finding aid or a database, make a **profile**: your own columns, in your order,
under your own headings.

1. Choose **New profile**, then **From every column** or **From Dublin Core terms**.
2. For each column, write a **Heading** and choose its **Value**: something about the document (its title, file,
   collections, tags or citation key), a part of its description, or a text that is the same in every row.
3. A column can also hold a result: how far the document was reviewed, the model that read it, its text as you
   corrected it, or its answer to one field of an analysis.

A profile is kept for all your projects. **Share…** saves it as a file for a colleague, who opens it with **Import
a profile…**.

> When a document has several results for the same task, the column reads the one you marked as
> [preferred](projects.md#several-readings-of-one-document). If you marked none, the cell stays empty: Kalamu does not
> choose for you.

Kalamu never writes over a table of yours. If a spreadsheet or a CSV with that name is already in the folder, and
Kalamu did not make it or you have changed it since, the new one is called `name (2).xlsx`, and Kalamu tells you.
