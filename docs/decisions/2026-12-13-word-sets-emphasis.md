# 2026-12-13 · The Word file sets a model's emphasis

## Context

Since 12 December the review sets the words an OCR model wrote between Markdown emphasis marks
in italics or bold and hides the marks ([decision](2026-12-12-markdown-emphasis-in-the-review.md)).
The files still wrote the text as stored, so a Word file read "\*Dakar, le 3 mai 1957\*" where
the page prints a date in italics. Whether the files should follow the review was left to the
maintainer, who chose: Word is a format that has italics and bold, so it should use them.

## Decision

- **The Word file sets emphasis as the review does.** Words between `*` or `_` once are italic,
  between two or three bold, and their marks are left out of the file. A page's line breaks and
  paragraphs are kept as before.
- **One rule, written once in `core`.** `kalamu_core::emphasis` is the review's rule
  (`emphasised` in `src/lib/apparatus.ts`) in Rust: only marks in pairs on one line, wrapping
  whole words, with no HTML between, count. A footnote's asterisk, an underscore inside a word
  and an asterisk beside a space stay as written. Its tests read the same lines as
  `apparatus.test.ts`, so the two cannot drift unnoticed.
- **Nothing stored changes**, and the correction editor still shows the marks.

## Not chosen, and left

- **The text file keeps the marks.** Taking them out would lose the page's italics with nothing
  in their place; the maintainer has not asked for it.
- **Markdown keeps them**: they are Markdown.
- **A heading's `#` is still written as it is in the Word file.** Setting it as a Word heading
  is the natural next step and was not asked for.
- Tables an OCR model writes as HTML are untouched.

## Consequences

- A researcher who wants the marks in a Word file no longer gets them; the text and Markdown
  files have them.
- Tests: `crates/core/src/emphasis.rs`, and `word_sets_the_emphasis_a_model_wrote` in
  `crates/export`.
