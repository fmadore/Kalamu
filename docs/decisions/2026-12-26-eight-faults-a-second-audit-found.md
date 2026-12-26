# Eight faults a second audit found, fixed before 2.3.0

**Date:** 26 December 2026
**Context:** an audit of the whole repository, days before the tag of 2.3.0, named eight faults. Each
was reproduced by a failing test before it was fixed. 2.2.0 has all of them but the second, which
came with the rule that a job never writes over a file of the researcher's
([decision](2026-12-24-faults-an-audit-found.md)).

## Decisions

- **Agreeing for one run ends with that run**, for the search by meaning as for every other call.
  `--allow-send` is now held by the command that was given it (`Meaning::consent_for_now`) and let go
  when that ends, for the open app too, which does the work of a command handed to it.
- **What a job wrote is known by a list, no longer by dates.** A file beside a job's
  `provenance.json` and not changed since passed for the job's, so one of the researcher's own with
  an earlier date, copied or unpacked there, was replaced. The record now lists each file written
  with it, its fingerprint and its size (`files`). Under a name a job gives, a file no list knows, or
  one changed since, is the researcher's.
- **An Undo that puts a whole record back goes when that record changes again.** The review's Undo
  restores a document's corrections as they stood before the change, so a mark or a name corrected
  since was lost with it, twelve seconds long and by Ctrl+Z alone. It is withdrawn as soon as another
  correction of the document is asked for (`withdrawUndo`), and a region's as soon as that region
  changes; any other message leaves it. Restoring only the item would keep it longer, but needs a way
  back of its own for each kind of change. The page labels' Undo in *New job*, which goes page by
  page, leaves a label typed since.
- **A quotation is exchanged only where the text holds its words.** In a REFI-QDA file every
  quotation after a Windows line break was placed too far, as the breaks were rewritten and the
  places were not: they are now moved together. A document whose file no longer holds the words
  quoted at their places is left out, since another text would be coded.
- **Every document of a project is in its REFI-QDA file, or named with why it is not.** One that no
  analysis answered was missing without a word when it was a text file, or read more than once. It
  goes in with the text it is read in, chosen as for an analysis (`Projects::document_texts`).
- **A list is corrected in the answer that stands for the whole.** For an interview read in parts, a
  name renamed, added or removed in the review was kept with the first part, which nothing shows.
- **A job's names are settled by whole file names, the record's included.** Beside `scan.pdf`, a file
  called `scan.provenance.pdf` wrote its `.json` result over the record of the first. The later
  source of the two is numbered, whichever comes first, and names that meet nothing stay as they
  were.
- **A page fetched from a library is never replaced.** When a library changed its manifest, a page
  took the place of the one fetched before under the same number, on which jobs and their corrections
  rest. A page is now known by its canvas and its image: one that moved keeps its file, and a new one
  whose name is taken is named by its fingerprint too (`p0001-9f86d081884c.jpg`).

## Consequences

- No new column, and no stored record changes. `provenance.json` gains `files`, absent from earlier
  ones.
- A deleted job's results written before 2.3.0 are in no list: a new job on the same file leaves them
  and writes under its model's name. The names of the jobs still kept come from the store, as before.
- Another computer's results in a shared folder, which no job kept here wrote, are still replaced:
  they are a job's, and in its list.
- Names corrected in the review of a long interview read in parts have to be corrected again. What was
  kept with the first part is left where it is: nothing says that it still suits the whole answer.
- Each fix has a test that fails without it. None has been tried by hand on a real Windows PC or a
  real Mac, and no REFI-QDA file in the programs that import it, which
  [#285](https://github.com/fmadore/Kalamu/issues/285) waits for.
