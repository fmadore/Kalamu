---
title: Describe your sources
lede: "A date, an archive and its reference, or who was interviewed and where: written once, and carried into the search, the timeline and every export."
description: Give each document its title, date, archival reference or fieldwork details, by hand or from a Zotero library, and find them in every export.
---

[Français](fr/describe-sources.md)

## Describe your sources

Each document can be described both as an archive would describe it (**Archival description**:
repository, fonds, shelfmark, creator, date, citation, rights) and by its fieldwork context
(**Fieldwork and interview context**: interlocutor, social position or role, field site,
setting and conditions, languages spoken, interpreter, consent and access, interview number).
What all the documents of a project share is given once for the project (open **Project** and choose **Edit**). Under **Project**, **Export descriptions** writes them as three files under the name you choose: a
JSON file (`name.json`), a spreadsheet for Excel (`name.xlsx`) and a CSV (`name.csv`), in
Kalamu's columns or in columns of your own that you can save for the next project, beside each
document's corrected text, review status or analysis answers.

Only the JSON file's name is asked about. If a spreadsheet or a CSV of yours already has that
name in the folder, Kalamu leaves it as it is, writes the table as `name (2).xlsx` and
`name (2).csv`, and tells you so. Files from an earlier export of Kalamu that you have not
changed since are replaced. **Export the whole table**, **Export the list** and the
dictionary's export keep your files in the same way.

### Fill descriptions from Zotero

If your sources are articles, chapters or books already in Zotero, Kalamu can take their
references from a file you export, instead of typing them again. Nothing is sent anywhere,
and no Zotero account is needed: Kalamu reads the file on your computer.

1. In Zotero, right-click the collection (on a Mac, Control-click it) and choose **Export
   Collection…**. Choose the format **BibTeX** and press **OK**, then save the file. BibTeX is
   best: it gives the name of each reference's PDF, so Kalamu finds the document by its file
   name. **RIS** is read too, as Zotero, EndNote and library catalogues write it; Zotero puts
   the PDFs' names in it only when **Export Files** is ticked (it then copies each PDF beside
   the file). **CSL JSON** is read too, but Zotero does not put the PDFs' names in it, so Kalamu can
   only match a reference to a document with the same title (or to a PDF Zotero renamed
   *Author - Year - Title*).
2. On the project's page, open **Project**, choose **Fill descriptions from Zotero**, then **Choose the file…**.
3. Kalamu shows each document it matched, how (**Same file name** or **Same title**), and what
   it would fill: the **Creator** (the authors), the **Date**, the **Web address** (the DOI's
   address, or the URL), a **Citation**, and for archival items the **Repository** and the
   **Shelfmark or call number**. A document still named after its file also takes the reference's title. A part
   you already wrote is kept, and shown as *Kept: yours*. Untick what you do not want.
4. Press **Fill *N* descriptions**. Until you close the window, **Undo** takes out what was just
   filled, except what you have changed since. Afterwards, change a description on its
   document's page as usual.

Below the matches, Kalamu lists what it left alone, so nothing is guessed: documents that fit
more than one reference (describe them by hand), documents with no reference, references with
no document, and entries of the file it could not read. An unreadable entry is skipped on its own;
the rest of the file is still read.

**The whole reference is kept.** Each document filled also keeps its reference whole, with its
citation key, even when every part was already written by you. The document's page says so under
**Reference** (*Reference kept from your library, citation key …*), and **Forget this reference**
takes it off when it was the wrong one, leaving the description as it is. The key is what joins
an analysis back to your library: a `citation_key` column is added to the project's table of
answers and of descriptions, an export profile can place it (**Citation key**), and each result's
`provenance.json` names it. The descriptions' JSON holds the reference itself, in CSL JSON.
