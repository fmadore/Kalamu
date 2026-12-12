# 2026-12-12 · A page's own label, typed in New job

## Context

A register or a manuscript photographed page by page is cited by its folios (`f. 12v`), a
printed book's preliminaries by Roman figures (`p. iii`), an atlas by its plates. Kalamu named
every page of a document of images by its place in the order (`Page 3`), in the review and in
every file written ([#52](https://github.com/fmadore/Kalamu/issues/52)). `PageFile::label`
existed since the first increment, but only a volume fetched from a library (#286) filled it,
with the canvas's label, and nothing read it but New job's order and `provenance.json`.

The reference projects name pages by number only; there was nothing to port.

## Decision

- **Typed beside each file in New job's order.** *Order of the pages* gains a **Label** field
  per page, kept in the job's source as the order is (`SourceFile::pages`, JSON in the job's
  row: no migration). `settle_pages` keeps it as typed but for its whitespace and control
  characters, made single spaces, and a limit of 80 characters (`ordered::settled_label`); an
  empty label is none. A label is presentation only: it is not in the document's hash, a page's
  identity or any cache key, so typing one reads nothing again.
- **Numbering from a label, in Rust.** The button beside a label (*Number the pages after
  IMG_1.jpg from its label*) asks the engine's `labels_after` for the labels of the pages after
  it: folios recto then verso (`f. 12v`, `f. 13r`), the last number counted on with its zeros
  and closing marks (`p. 9`, `[3]`, `007`), or a Roman figure ending the label as a word (`p.
  iii`, in its case). Anything else is refused with a message, never guessed. *Clear the
  labels* empties them; both offer Undo. A range of rules (gaps, *bis* pages, unnumbered
  plates) was left out: the researcher types over any label.
- **Where a person reads a page's name, the label; where a program reads it, the number with
  the label beside it.** The markers of the text, Markdown and Word files take the label
  (`--- f. 12v ---`); a page of a multi-page file adds its frame (`Letter (2)`) and a split
  spread its half (`f. 12v (left)`, as `PieceRef::label` names halves). The CSV and the workbook
  keep `page` and add `page_label` after it, the JSON adds `page_label` beside each part's
  `label` and each record's `page`, all only when a page has a label, so every file without one
  is byte for byte as before. ALTO gives it as `PRINTED_IMG_NR`, the schema's place for the
  number printed on a page, its `ID` and `PHYSICAL_IMG_NR` unchanged; PAGE XML, which has no
  attribute for it, as a `MetadataItem type="other" name="page label"` of the page. File names,
  XML ids and `#page=` fragments never take a label. Each format escapes it (XML entities, CSV
  quoting and its formula guard), never strips it.
- **The review** names a labelled page *Page 3 · f. 12v* (`PieceView::page_label`), in its page
  list and the tables of contents' and records' reviews.
- **A library's labels are offered, not imposed.** Libraries often label many pages alike
  (Gallica's `NP`, for an unnumbered page), which would make markers useless. The canvas's label
  now goes to the page's `origin` (`PageOrigin::label`), shown greyed in the page's **Label**
  field; *Take the library's labels* copies them in. A library page written before this change
  carries the canvas's label in `label` with none in its origin: `PageFile::own_label` ignores
  it, so such a job, like every job made before, writes its files as it did.

## Consequences

- New strings in English and French, the guide (*Your first job*), `formats.md`, the
  specification, and one line of the privacy policy (labels are kept in the job database and
  written in the result files, never sent).
- Two commands, `labels_after` (pure, in `kalamu_core::ordered`) and the sample data's answers
  for it.
- Left: a label for the pages of a PDF (its own page labels could be read from the file);
  labels in a table of contents' entries and in a records' set-up's *inferred from* and
  *continues* texts, which still give the page's number (the combining step's prompt names pages
  by number, and changing it would change its cache key); labels for a document of images added
  to a project before any job.
