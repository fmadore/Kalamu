# Tables a model writes in HTML

**Date:** 25 December 2026
**Issue:** [#607](https://github.com/fmadore/Kalamu/issues/607), a comment on it

## Context

Mistral OCR, LightOnOCR-3 and Soma-1X Lite write a page's tables in HTML, which can say that a cell
covers two columns. Kalamu kept the tags as if they were words. The review, the text file and Word showed
`<tr><td>Kayes</td>`, a difference between two models could cut a tag in half, and a search for "td" found
every cell.

A worse fault came to light on the way. Mistral OCR gives a page's tables apart from its text, and leaves
`[tbl-0.html](tbl-0.html)` where each one stood. Kalamu has asked for them in that form since its first
version, and never read them: every table read with Mistral OCR was lost. This was found in the code and in
Mistral's documentation, not by calling the service.

## Decision

- **The stored text stays as the model wrote it**, tags included, and so do the correction editor,
  Markdown and JSON. What is shown and written from it changes.
- **The review, Word and TEI set a table.** In a text file, and with *Copy text*, each row is a line and a
  tab parts its cells: pasted in a spreadsheet, each finds its column. In CSV and Excel a page is one
  cell, where a tab does not show, so ` | ` parts them.
- **Only what is surely a table is read as one.** A table inside another, words that stand in no cell, or
  more than 63 columns (the most Word opens) leave it as written. An answer cut short keeps the rows it
  finished.
- **Tags are no words.** A difference lies in one cell, or is a whole row that only one model read. The
  error rates, the search, *Words in context* and the quotations pass the tags over, and read an entity
  (`&amp;`) as the character it names.
- **Mistral OCR's tables go back where they stood.** A page kept without its tables is not served to a new
  job: it is read again, and the estimate counts it. The jobs that hold it keep it.

## Not chosen

- **Tables drawn with `|`**, as Markdown and some cloud models write them: they read well as they are, and
  a `|` can be a rule printed on the page.
- **Asking Mistral for Markdown tables**: a cell over two columns would be lost.
- **Storing the text without its tags**: Word and TEI could no longer set the table, and an AI's answer is
  never changed.

## Consequences

- One rule in `core` (`table_tags`, `entities`) for the comparison and the search, and its twin in the
  interface (`tableTags.ts`, `tables.ts`). Both sides read the same cases (`tagCases.json`,
  `tableCases.json`), so they cannot drift unnoticed.
- The source beside a correction or an analysis still shows its text as stored, tags included.
- *Use this reading* puts the words of a row in the cells they belong to. It also glued a word it added to
  the next one, in any text: it now keeps the other model's spaces.
- The [review's emphasis](2026-12-12-markdown-emphasis-in-the-review.md) and
  [Word's](2026-12-13-word-sets-emphasis.md) had left such tables as they were.
