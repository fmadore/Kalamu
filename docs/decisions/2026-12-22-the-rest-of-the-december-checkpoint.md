# The rest of the December architecture checkpoint

**Date:** 22 December 2026
**Issue:** [#551](https://github.com/fmadore/Kalamu/issues/551), the items left for later

## Changed

- **`core` holds fewer rules one crate alone uses.** Reading and sorting a quick decision's
  answers, a table of contents' units, a page corrected line by line and a passage corrected from
  the review are now `engine`'s (`decisions/read_rule.rs`, `decisions/sort_rule.rs`,
  `units/rules.rs`, `placed/lines.rs`, `passage/rules.rs`), about 1,200 lines with their tests,
  unchanged. The records the store, the projects and the shells read stay in `core`.
- **`Engine`'s thirty fields are grouped by what they serve**: the models in use (`models.rs`),
  the jobs running (`runs.rs`), the consent given (`consent.rs`) and what is spent
  (`spending.rs`). The providers, the list and its prices, once three locks, are replaced under one:
  a server saved while the list was refreshed could leave prices made from the older of the two.
- **`JobStore` stays one trait.** Its cost was in the tests: four of them each wrote out every
  method to change one, about 1,100 lines. `kalamu_core::test_support::WatchedStore` passes every
  call on and tells each first, so a method added to the trait is added there once. Splitting the
  trait would have given its callers several names for one database and saved nothing more.
- **The server form's rules are held to the shell's.** `cargo test` writes `serverCases.json` from
  the catalogue's own answers, and `servers.ts` is run over it. It found one difference: an address
  whose path differed only in capitals was said to keep the saved key, which the shell then did not
  send.
- **Whether anything installed here can run a job is Rust's to say** (`OfflineStatus.can_work`).
  The interface worked it out from the engines' lists and missed that the OCR and language models
  need the processor's extensions too.
- **An offline model no longer waits while its next page is made smaller.** See below.

## A page drawn at the size it is sent

The offline OCR models read a page at 1,540 to 1,800 pixels, and Kalamu draws it at 300 dpi and
makes it smaller. Measured in a release build on Linux, on the sample newspaper page (4,119 by
5,899 pixels at 300 dpi):

| | Time a page |
| --- | --- |
| Drawn at 300 dpi and written | 0.7 to 1.1 s |
| Read back, made smaller, written | 0.7 to 1.3 s |
| Drawn at once at 1,540 pixels | 0.2 s |

The second row ran while the page held the model's turn, so the model did nothing meanwhile. It now
runs before the turn is waited for, as do a language model's page and a decision model's picture:
Kalamu sends two pages at a time unless Settings says otherwise, so the next one is ready when the
one before it ends. The picture is the same to the pixel, so nothing already read is read again.

Drawing the page at once at the smaller size is not done. It would now spare the processor about
1.5 seconds a page and the model none, unless a page is read in less time than it takes to prepare.
The picture would differ (12 to 13 levels of grey in 255 on average, a slight shift of each
stroke), every page would have to be read again, and whether the models read it as well has not
been measured. What the change above saves on a whole job was not timed.

## Left as it is

- **PDF page sizes in `ExportDocument`.** The exporters remember the sizes of the PDFs they
  measured, by path, length and time, which also serves a comparison's second set-up. Carried in
  each document, the same PDF would be parsed once per set-up.
- **One `assemble` for both shells.** The providers and the engine are already made in one place
  (`kalamu_shell::launch`). What is left differs on purpose: a damaged database, settings that
  cannot be read, and what each shell picks up again.
- **The stand-in's model choices.** `mockChoices.ts` is held to 219 answers recorded from Rust, so
  it cannot drift unseen; replaying them instead would tie each interface test to a recorded case.

## Still to do

- Settings, the review and start-up timed on a real Windows PC and a real Mac (`npm run time:app`
  since 23 December 2026).
- `llama-completion` and `llama-embedding` left out of the archives at the next llama.cpp pin.
