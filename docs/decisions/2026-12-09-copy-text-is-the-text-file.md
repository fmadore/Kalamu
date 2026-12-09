# 2026-12-09 · The review's *Copy text* copies the `.txt` file's text

## Context

The maintainer asked for a way to copy a page's text from the review without selecting it by
hand. The review already holds the text it shows (`corrected_text`, else `ai_text`, speakers'
names applied), but the `.txt` export writes more than that field: a transcript's lines set out
from their timed segments, with times when the job asks for them, the `--- Page N ---` lines
between pages, `[Not read: …]` where a piece failed. Copying the field would have made a second,
slightly different notion of "plain text".

## Decision

- **One plain text.** *Copy text* asks Rust (`plain_text`, `Engine::plain_text`) for exactly
  what the `.txt` exporter writes from `export_document`: of the piece shown alone (one part, so
  no page line, as a document of one page has none), or of the whole document, under the set-up
  being read. Only the file's last line break is left out, so a paste does not add an empty
  line.
- **A small menu for the whole document.** The main text has a menu of its own only on a
  selection, so the whole document is the second choice of a narrow arrow beside the button,
  offered where the document has more than one piece. No shortcut: <kbd>Ctrl</kbd> <kbd>C</kbd>
  (<kbd>⌘</kbd> <kbd>C</kbd>) belongs to the selection, and another chord was not worth learning
  for an action one click away. The button is reached by Tab after the search.
- **The clipboard is promised the text during the click.** WebKit lets a script write to the
  clipboard only while the click is handled, which waiting for Rust outlasts; `copyLater`
  (`menu.ts`) hands the clipboard a `ClipboardItem` whose text comes when Rust answers, and
  writes the text afterwards only where that is not offered.

## Consequences

- A change to the `.txt` export changes what is copied, with no second place to keep in step.
- Each copy builds the document as an export does (reading the store, not writing): for a very
  long document that takes as long as writing its `.txt`, which the toast follows.
- The button is one more control in the text review's header: at 1280 px wide, the English
  review of a recording now wraps onto two rows, as the French one already did (#387).
