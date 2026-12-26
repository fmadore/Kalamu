# Eleven more faults fixed, and large projects made lighter, before 2.3.0

**Date:** 26 December 2026
**Context:** fourteen issues opened as [the faults of the second
audit](2026-12-26-eight-faults-a-second-audit-found.md) were being fixed: eleven more faults
(#632 to #636, #641 to #646), all in 2.2.0 too, and three measurements of large projects (#637 to
#639). Each fault was reproduced by a failing test before it was fixed.

## Decisions

- **A safety copy opened in the database's place takes its own log or none.** SQLite replays whatever
  log lies beside a database, and its own check passes afterwards. A copy was staged under one fixed
  name, so a log left there by a restore that a crash had stopped was replayed onto the next copy
  (#632). Each restore now stages under names of its own. What was asked for stays written in the
  folder until the copy is in place: stopped between setting the database aside and placing the copy,
  the next launch began an empty database without a word, and now finishes.
- **An answer belongs to one search, by an identifier** (#633). The passages and the answer kept for the
  way back were found by the question alone, so the same question asked in another collection showed the
  first one's answer. The engine keeps the passages of a project's last eight searches, in memory only,
  since one that ends late must not take the place of the one shown, and refuses an answer asked of
  any other.
- **A loop is looked for once the speakers are known** (#634). Whisper's habit of writing one line over
  and over was cut back before anybody was named and whatever the time between the lines, so three
  people's *Oui.* became one. It is now looked for inside one speaker's words, with no pause of more
  than two seconds.
- **An offline answer is whole when it says why it ended** (#635), as every finished answer of
  `llama-server` does (`finish_reason`). Without it the page fails and says that its answer stopped before
  its end, as a cloud answer cut short already did, and the server is started afresh for the next page.
- **A result is known by its job, its set-up and its file** (#636). Merged, two files that one set-up had
  read in one job shared a key: the word search opened the wrong one, and the document's page did not
  open at all.
- **A reading is put into the text as the changes asked for before it leave it**, not into the text on
  the screen (#641). Chosen before the first was saved, a second one took it back. One whose own words
  were changed meanwhile is not used, and that is said.
- **Parts of a recording are compared by the minutes they hold, never by their number** (#642). Two models
  may have cut it otherwise. A model that did is scored over the whole recording once what was reviewed
  covers all of it, and is not scored there otherwise.
- **A comparison's reference names every job it comes from**, with the day each was frozen and what each
  gave (`against.from`, #643). A comparison made from a comparison named the first alone.
- **A file is written through a short one of its own**, made only where none stands (#644). `x.pdf.pending`
  replaced a researcher's file of that name, and a name of 248 letters became too long with it.
- **Figures alone are a place in a table's list of items**, for `units` and `run --units` alike (#645,
  #646). `delete 3`, on a list of two, went on to the identifiers and removed the item whose own began
  with 3. An identifier or a title made of figures is written `id:3012` or `title:1957`.
- **What is looked up for every document is looked up in an index made once.** A document's collections
  were found by going through every place in every collection (#637), and each file added by going
  through every document, with a write to the disk each (#638). A folder now also goes in as one
  transaction, whole or not at all.
- **The vectors of a project's pages are compared as they are read** (#639). The search by meaning
  loaded all of them before it compared the first. The index lends them one at a time, and the closest
  three of each document are kept: the ranking and its scores are the same, to the last bit.

  | Measured, on 10,000 documents or 1,000 of 100 pages | Before | After |
  | --- | ---: | ---: |
  | Descriptions exported, ten collections | 693 ms | 95 ms |
  | Timeline, five collections compared | 348 ms | 85 ms |
  | 10,000 files added | 709 to 919 ms | 124 ms |
  | A search by meaning over 100,000 pages | 585 ms, 300 MB | 360 ms, 1 MB |

  In a Linux container, with the four crates concerned optimised and the rest not: they compare the two
  versions, and say nothing of a researcher's computer.
- **A quick decision's page draws 200 rows at a time**, as [the other long
  tables](2026-11-10-fourth-round.md) do (one line of #584): its answers, and the files any job wrote,
  which are four for each file of a quick decision. Every file is sorted, drawn or not. A row opened
  stays open, by its file, and is counted in the places a screen reader is told (`rowPlaces`, which the
  documents' table uses too). The engine was not slow: it reads the 3,000 answers in 0.2 s, unoptimised.

  | Measured on 3,000 files, in Chromium | Before | After |
  | --- | ---: | ---: |
  | The job's page opened | 5.0 s | 1.0 s |
  | Its elements | 151,515 | 7,972 |
  | Sorted by file name | 850 ms | 95 ms |
  | Sorted by an answer | 350 ms | 83 ms |

  The preview in a development build, with three files written for each, in the same container. In
  WebKit, the Mac's engine, it is tested and was not timed.

## Consequences

- No new column, and no stored record changes. The JSON lines of `compare scores` gain `against.from`;
  each result in those of the searches and of `document` gains its `file_name`.
- **Nothing already transcribed is redone.** The cache serves the same answer for the same settings. To
  have a recording read again as it is now: delete its job, *Clear unused results*, and transcribe it
  again, or change a setting.
- A comparison's scores are worked out as it is opened, so an earlier one shows the right ones; figures
  noted down or exported from it may differ.
- A script that gave `units` an identifier made only of figures writes `id:` before it.
- A source whose own name is longer than about 230 of the 255 characters a system allows can still not
  have a job's results written beside it, and the error says so: `.provenance.json` has to follow.
- The command line's tests read their arguments on a thread with the program's own stack (`STACK`).
  Describing that many subcommands takes most of the 2 MB a test has in a debug build, and one test had
  just grown past it.
- None has been tried by hand on a real Windows PC or a real Mac. A real `llama-server` finished a
  translation and an analysis with this build, on Linux; an answer it cuts short, and the speakers of an
  offline transcript, are tried in tests only.
