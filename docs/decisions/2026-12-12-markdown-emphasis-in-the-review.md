# 2026-12-12 · Markdown emphasis in the review

## Context

On the Mac test day of 6 December 2026 (A7, issue #388), the review showed LightOnOCR-3's text
with its Markdown marks: "\*Dakar, le 3 mai 1957\*", a date the page prints in italics.

The facts:

- **LightOnOCR-3 answers in Markdown and cannot be asked otherwise.** Its model card: called
  with an empty prompt it writes "all textual elements of the page as markdown"; with
  `grounding`, which Kalamu uses for the blocks' places, each block is Markdown after its
  placeholder, tables and charts as HTML tables; "other instructions are out of distribution".
  GLM-OCR takes only its own instruction (`Text Recognition:`) and also writes Markdown, and
  Mistral OCR's endpoint returns Markdown with HTML tables. The cloud models Kalamu prompts are
  told "Write plain text: no Markdown, no `#`, `*` or `**`".
- **Kalamu keeps an OCR engine's Markdown as its text.** `offline/vision/answer.rs` and
  `providers/mistral.rs` keep the answer as written, only placeholders and Mistral's image links
  taken out (as `providers/own/markers.rs` takes out a picture's echoed marker); the regions'
  words drop the marks (`core::plain_words`). The text file, Word and the search read the text
  as stored.
- **The review already reads one mark as formatting**: a line written as a heading
  ("# The Daily Nebraskan", Mistral OCR) is set in bold with its `#` hidden, the marks kept in
  the text, the files and the editor (`apparatus.ts`, `headingOf`).

## Decision

- **The review reads emphasis as it reads headings.** Words between `*` or `_` (once: italics;
  twice or three times: bold) are set in italics or bold, their marks kept in the page and
  hidden, in every view that shows a text through `MarkedText` (the review, its comparison, the
  scores' foot). Nothing stored changes, so the results already kept are shown right too, from
  every engine that writes Markdown.
- **Only marks that are certainly emphasis count**: a pair on one stretch of a line, wrapping
  whole words (no letter or digit just outside, no space just inside), with no HTML between.
  An asterisk or underscore inside a word ("snake_case", "M\*\*\* Dupont", "3\*4"), beside a
  space ("2 \* 3"), alone (a footnote mark) or in a table's cells stays as written. A pair that
  a place of variation runs into is left as written, as for a heading.
- **Not chosen.** Asking the model for plain text: LightOnOCR-3 takes no such instruction.
  Taking the marks out in the offline engine before the result is stored: it would lose the
  page's italics, which the researcher may want, treat one engine apart from Mistral OCR and
  GLM-OCR, and leave every result already stored as it is.

## Consequences

- The text file, Word and the correction editor still show the marks, as they show a heading's
  `#`. Whether the plain-text exports should write Markdown as plain text (and Word as italics
  and bold) is a separate choice for every Markdown engine, left to the maintainer
  (Word decided on 13 December: [it sets them](2026-12-13-word-sets-emphasis.md)).
- Tests: `src/lib/apparatus.test.ts` reads the issue's line, LightOnOCR-3's and Mistral OCR's
  bold, and the asterisks and underscores of printed pages that must stay.
