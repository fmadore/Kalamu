# LibreOffice files

**Date:** 28 December 2026
**Issue:** [#590](https://github.com/fmadore/Kalamu/issues/590), its first step

## Context

An interview typed in LibreOffice (`.odt`) had to be saved as a Word file before Kalamu could analyse,
translate or correct it, or check the quotations of a chapter written there. The reader of Word files
already kept notes, text boxes and tables.

## Decision

- **An `.odt` is read wherever a `.docx` is**: as a file of a job, and as a draft whose quotations are
  checked. `core` lists the extensions once for both, which the file choosers, a folder's walk and
  `kalamu-cli` take from it.
- **One set of rules, two readers.** What makes a text of a word processor's file is written once
  (`media`'s `written`): the paragraphs in the order they are read, the tables a line per row, `[^1]` where a
  note is called and the notes after the text, endnotes numbered on from footnotes, which paragraphs are set
  apart as quotations. `word` and `open_document` only say what each file's own marks mean. Nothing changes
  in how a Word file is read.
- **What is not read is counted beside the file**, for Word files too: *2 pictures and 3 comments not read*,
  plainly and not as a warning, since every word is read. Text a revision deleted is left out, as Word and
  LibreOffice show it once accepted, and so are the numbers a list gives its paragraphs, which are not in the
  file.
- **No new crate**: the zip and XML readers that Word files need read these. Nothing is extracted to disk, a
  file that unpacks to more than Word files are allowed is refused, and one locked with a password says so.
- **How it was read is recorded**: `open_document` in the preprocessing of `provenance.json`, and in the key
  its answers are kept under.
- **RTF, EPUB and saved web pages are left for later** (#590). The guide says to save an `.rtf` or an older
  `.doc` as one of the two.

## What it was tried on

45 public `.odt` files from Zenodo, saved by LibreOffice 6.0 to 26.8 on Windows, macOS and Linux and by
Microsoft Word, among them English, French, German, Spanish, Arabic and Persian texts, and one made by pandoc.

- No word LibreOffice's own export to plain text holds is missing, apart from the numbers of lists.
- Each was saved by LibreOffice as a Word file and both were read: the same words, with as many notes,
  pictures and comments, and the same quotations but for one paragraph of one file.

## Consequences

- Cells merged in a table keep their places in an `.odt` (the columns after them stay in line), where a Word
  file holds a single cell.
- A project file holding a job made from an `.odt` opens only in this version or a later one, which an older
  Kalamu says.
- The next kind of file is one more module beside `open_document`, giving `written` its paragraphs.
