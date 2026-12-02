# 2026-12-02 · References from a bibliography file

## Context

A researcher who reads articles and books with Kalamu, with the analysis *Scholarly
publication, social sciences* for instance, already holds each one's reference, correct, in
Zotero. Kalamu left it to be typed again into the source description
([#55](2026-11-03-source-descriptions.md)) or guessed by a model
([#217](https://github.com/fmadore/Kalamu/issues/217), from the review of 20 November). The
issue asks for a file exported from Zotero to fill the descriptions of a project's documents:
each entry matched to a document by its attachment's file name, then by its title, every match
shown and confirmed, nothing guessed silently, a file only, no account, nothing sent.

Kalamu already offers description values from outside once: a IIIF manifest's shelfmark,
repository, creator, date and rights, ticked by default, filling only the parts the document
leaves empty ([28 November](2026-11-28-iiif-a-volume-from-a-librarys-address.md)). A reference
is the same kind of offer, for many documents at once.

The reference projects (`iwac-ai-pipelines`, `zmo-ai-pipelines`, `Live-translation`) read no
bibliography file: nothing to port. What Zotero writes was read in its own export translators
(`BibTeX.js`, `RIS.js`, and the CSL JSON export built on `Zotero.Utilities.itemToCSLJSON`, in
`zotero/translators` on 2 December 2026).

## Decision

### Two formats: CSL JSON and BibTeX

Zotero exports CSL JSON, BibTeX, BibLaTeX, RIS and Zotero RDF, among others. The first increment
reads **CSL JSON** and **BibTeX** (BibLaTeX's fields too, since the same parser reads both):

- **CSL JSON** carries the fields best: authors split into family and given names (a corporate
  author as one `literal`), the date as parts, the container, the DOI, the archive and its
  location, and the item's citation key (`citation-key`, else an `id` that is not an address).
  It is JSON, read with `serde_json` as the rest of Kalamu is. It carries **no attachments**:
  Zotero's CSL JSON export leaves them out, so its references are matched by title only.
- **BibTeX** is what most researchers know, and Zotero's export writes, for every attachment,
  its **path on the computer** in the `file` field (`title:path:type`, `\` before `:`, `;` and
  `\`), whether or not *Export Files* is ticked, in UTF-8 by default and with a citation key
  always. It is the format that lets a reference be matched by its PDF's name, which is the
  match the issue puts first. BibLaTeX (`date`, `journaltitle`, `location`) is read by the same
  parser.
- **RIS later**: Zotero's RIS export writes an attachment's path (`L1`) only when *Export Files*
  is ticked, copying every PDF beside the file; without it, a RIS file can be matched by title
  only, as CSL JSON is, which CSL JSON does with better fields. **Zotero RDF never**: an XML
  serialisation of Zotero's own model, much harder to read for nothing more.

The format is told from the bytes, not the file's extension: JSON starts with `[` or `{`, BibTeX
has an `@type{` entry. Anything else is refused with a sentence naming the two formats and how
to export them.

### Reading: an entry that cannot be read costs that entry alone

- **CSL JSON**: the file must be JSON (a list of items, or one item); a file that is not is
  refused whole, since nothing in it can be trusted. Each item is then read on its own: one that
  is not an object, has neither a title nor an author, or gives a field Kalamu reads in the
  wrong shape (an author list that is not a list of names, a date that is neither parts nor
  text) is **set aside**, with its place in the file and why, and the others are read. Nothing
  half-read is offered.
- **BibTeX**: the file is cut into entries at each line that starts with `@`, which is where
  Zotero and every other exporter starts one, so an entry whose braces never close, or whose
  fields cannot be read, is set aside with its place and citation key, and the next entry is
  read as if nothing happened. `@comment`, `@preamble` and `@string` are passed over. Values in
  braces, in quotes, numbers and bare month names; `#` joins; braces that protect capitals
  taken out; `\&`, `\%`, `\$`, `\#`, `\_` and the common accents (`{\'e}`, `\"{o}`, `\c{c}`,
  `\o`, `\ss`…) turned back into their characters, since a file from another tool, or Zotero
  set to another character set, writes them so; `--` as an en dash in pages.
- A name is *family, given* or *given family*, `and` between names; one in braces whole, or a
  single word as Zotero writes a corporate author, is kept as one name.
- An attachment's path is cut into its file name by hand at both `\` and `/`, never through the
  `Path` of the system running Kalamu: a file exported on Windows names `C:\Users\…\file.pdf`,
  on a Mac `/Users/…/file.pdf`, and either may be read on the other. A `file://` address is
  decoded (`%20`). Only the file names are kept, never the paths, which name the researcher's
  folders.
- Bounds: a file of at most 50 MB, read whole into memory, and at most 20,000 references.

### Matching: shown, confirmed, never silent

For each document of the project, its candidates are:

1. **By the attachment's file name**: a reference one of whose attachments has the document's
   file name, compared folded (capitals, accents and punctuation set aside, as
   `core::list_items::folded` compares names), so the same name written in composed or
   decomposed accents, as Windows and macOS each keep it, is the same.
2. **By title**, only when no file matched: the reference's title folded equals the document's
   title, its file name without the extension, or that name without the `Author - Year - `
   Zotero puts before the title when it renames a PDF (with the title as Zotero cuts it at 100
   characters).

One candidate is a **match**; two or more found the same way are **several references for one
document**, shown with their titles and left for the researcher to describe by hand. A reference
may fit two documents (two copies of one PDF): both are matches. The dialog then lists the
**references with no document** and the **documents with no reference**, and the entries set
aside, so nothing goes unsaid. Nothing is ever matched on a likeness short of equal names.

### What a reference fills, and what it never overwrites

The parts of the fixed description (#55) a reference gives:

| Part | From the reference |
| --- | --- |
| Creator | its authors, `Family, Given; …`, or its editors when it has no author |
| Date | its date as given: `2019`, `2019-03`, `2019-03-05`, or the text given |
| Web address | `https://doi.org/<DOI>` when it has a DOI, else its URL |
| Citation | authors. year. title. container volume (issue): pages. place: publisher. DOI |
| Repository | its archive (CSL JSON `archive`) |
| Shelfmark | its location in the archive, else its call number |

and, besides the description, **the document's title** becomes the reference's title when the
document still carries the name Kalamu gave it (its file's name), never when the researcher
renamed it.

- **A part the document already has is kept**, whatever the reference says, and the preview
  shows both, *Kept: yours*. A part the document takes from the project (the project's
  repository) is filled with the reference's, since a reference is about that document; the
  preview says it replaces the project's value for this document. Replacing what the
  researcher wrote is left to them, by hand on the document's page.
- **Preview before anything is written**: every match with its reference, how it was found
  (*Same file name*, *Same title*), each part it fills, each part kept, and the new title. Each
  match is ticked, and the researcher unticks what they do not want; a match that would fill
  nothing is shown and not ticked. **Fill N descriptions** writes the ticked ones.
- **A way back**: once written, the dialog says how many descriptions were filled and offers
  **Undo**, which takes out each part it wrote and gives back each title it changed, *only
  where they are still what it wrote*, so an edit made meanwhile is never lost. After the
  dialog closes, the parts are the researcher's like any other, changed by hand.
- **Provenance**: a document's description is in its results' `provenance.json`, so the files
  already written are written again for the documents changed, as for any description edit.

### Where each part lives

- **A new crate, `kalamu-references`** (`crates/references`), depending on `core` only: the two
  parsers, with no I/O beyond the bytes handed to them; the match against a project's
  documents; and the description a reference offers. A parser of two outside formats is not the
  domain's (`core`), nor `projects`', which organises and never reads a foreign file; as with
  `kalamu-iiif`, a crate of its own keeps it beside its tests and its fixtures. It needs no new
  dependency: `serde_json` and `unicode-normalization` are the workspace's already.
- **`projects` plans and writes the fill**, knowing nothing of references:
  `Projects::fill_plan` says what a set of fills (a document, description parts, a title) would
  change, part by part; `fill_descriptions` writes them by the same rule and returns what it
  wrote; `unfill_descriptions` takes back what is still as written. The rule that a part
  already the document's is kept, and a renamed title too, lives there once.
- **The shell wires them**: `commands/references.rs`, three commands. `read_references` reads
  the file the researcher chose, parses it, matches it to the project's documents and returns
  the preview; `fill_references` writes the ticked fills; `unfill_references` undoes them. The
  preview is the shell's type, made of the two crates' parts.
- **No migration**: the description and the title are columns the documents already have.

### What the researcher sees

On a project's page, beside **Export descriptions**: **Fill descriptions from Zotero**. It
opens a dialog that says, in plain words, to export the collection from Zotero as *BibTeX* or
*CSL JSON*, that the file is read on this computer and sent nowhere, then **Choose the
file…**. The preview, **Fill N descriptions**, then **Undo** or **Close** (French: **Remplir
les descriptions depuis Zotero**, **Choisir le fichier…**, **Revenir en arrière**). Nothing else in the project
changes; someone who never uses Zotero never sees more than one more button.

The privacy policy is unchanged: nothing is sent, and what is kept (the description's parts
and the title) is what the researcher could already type; the file's paths are not kept.

## Consequences

- `AGENTS.md`'s table gains `references`; `crates/core/tests/architecture.rs` holds it.
- The guide in both languages (*Projects*, *Describe your sources*), with how to export from
  Zotero; the specification's *source description* paragraph and the roadmap's line.
- Tests: parser tests on files written by hand in Zotero's shapes (`crates/references/fixtures/`:
  accents in UTF-8 and in LaTeX, a corporate author, several attachments, Windows and macOS
  paths, a reference with no attachment, a malformed entry between two good ones, BibLaTeX's
  date); matching tests; `projects`' fill, plan and undo against a real store; interface tests
  of the dialog's helpers; an end-to-end spec of the dialog against the mock.

## Left for later

- **The reference kept whole, and its citation key, in the descriptions export and the
  analysis's table**, so a table joins back to Zotero (the issue's third point). It needs a
  place of its own on the document (a column, so a migration), which this increment avoids.
  Until then the key is shown in the preview only.
- RIS (with *Export Files*), and replacing a part the researcher wrote, which the preview could
  offer part by part.
- Choosing among several references for one document in the dialog, rather than by hand.
- Filling the project's shared parts (`source_defaults`) from a collection's references.

## Untried

No file exported by the current Zotero has been read: the fixtures follow Zotero's translators
as read on 2 December. **By hand, on Windows and on a Mac**: export a Zotero collection whose
items have PDFs as BibTeX and as CSL JSON; add the same PDFs to a project; **Fill descriptions
from Zotero** with each file. The BibTeX file should match the PDFs by name, the CSL JSON one by
title (a PDF renamed by Zotero included); check the parts filled, a part typed before kept,
**Undo**, and a BibTeX file exported on one system read on the other.
