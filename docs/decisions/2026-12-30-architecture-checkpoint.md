# Architecture checkpoint of 30 December

**Date:** 30 December 2026

## Context

Eleven pull requests since 2.3.0 (#663 to #693) brought evidence with its passages, a comparison table,
bibliographic references, imported transcripts, African speech and languages, reused passages, and a
hundred thousand lines. The whole was read again before anything is added: by scans (what is written twice,
what nothing uses, the longest functions, work that grows as the square of a job), and by four readings side
by side with the code, three of the [specification](../specification.md) and one of every path that calls a
model. Each finding was checked in the code before anything was changed. A reader who had seen none of the
changes then went over them: six faults more, two of them made here, each put right with a test that failed
before.

## A document of a project kept on this computer is kept in every project

A document can be in two projects, one of them kept on this computer. A job on it was refused from either,
by its content. A theme's synthesis, the next interview's brief, an answer from the passages found, the
preparation of the search by meaning and a dictionary's proposals were not: they asked whether the project
they are asked in is kept, and nothing else. **The other project could send the text of a kept document, in
2.3.0 too**, where the [privacy policy](../privacy.md) promises it cannot.

- What is sent for a project outside a job says what it was read from (`ReadFrom`), and `kept.rs` refuses it
  when some of it comes from a kept project's document: before the estimate, before a kept answer is shown,
  and before each attempt, whatever it waited for. What was read from a job deleted since may have been read
  from any document of the project, and is refused as the whole project is.
- **Refused, never left out.** An answer written without the document would look complete. The sentence names
  the document, the project that keeps it and the provider; leaving the document out is the researcher's to do.
- A dictionary's proposals are refused when they are asked, and a job made before its project was kept is
  refused at each start.
- A recording paired with an imported transcript tells the transcript's project, the moment it is paired: a
  job sending it is paused. So does one that comes with the same subtitles imported a second time.

It went unseen because every test asked the kept project itself. `tests/kept/shared.rs` asks the other one.

## What the cache serves is one rule

`served.rs` says what a stored answer serves, for a job's piece, an estimate and a request made outside a job
alike: another model under the same name, an answer cut off short, a table lost, something its provider
would give now, or nothing said, and the answer is asked for again and kept beside the first, in a slot of
its own. A test goes through every short history of runs.

**A recording transcribed again is heard again where the first transcript lacks something.** Two decisions of
29 December ([quiet recordings](2026-12-29-quiet-recordings-heard.md),
[minutes left out](2026-12-29-minutes-a-model-leaves-out.md)) said that a new job gives what the earlier
transcript lacks. With the same model it did not: the cache gave the earlier one back.

- `Provider::gives_more_now` says it from what an answer shows: for the engines on this computer, voices
  looked for before quiet passages were raised, and no word for ten seconds or more, longer than people who
  talk together stop; for Gemini Transcribe 1 without speakers, one time for more than thirty seconds.
- A field in the set-up's options was tried first. It would have given every transcript a new key: whole ones
  would have been heard, and paid for, twice.
- **What an answer lacks never stops other work.** A job reads none of its finished pages again, so one that
  goes on asks nothing of their model. A comparison asks again only a model that may be asked, and takes the
  answer as it is without a key, without consent, or for a project kept on this computer since.

## A request made outside a job has what a job's page has

A passage corrected, a region read again, a synthesis, a brief and an answer from the passages were each
called along a path of their own. What they share is `single.rs`: one call at a time for an answer, so that
the same asked twice is paid once; quitting waits for an answer already asked for; an answer kept needs no
key. They say which model wrote them. The month's ceiling counts them once answered, and not while in flight
as it counts a job's pieces: what one of them costs is little.

## Work that grew as the square of a job

For each document, a start, a resume, a comparison, a project's page or a job attached to it went over every
page, link or document again. Each now reads what it needs once and looks it up (`Recorded`,
`Job::sources_by_id`, `Held`). Release builds, Linux x86-64, 5,000 documents of one page, two set-ups:

| | Before | After |
| --- | --- | --- |
| Whom a start sends to | 335 ms | 218 ms |
| The same, one page having failed | 239 ms | 142 ms |
| A comparison made from finished work | 1,573 ms | 1,460 ms |
| What a job would bring to a project | 312 ms | 29 ms |
| A job started from a project, tied to it | 195 ms | 85 ms |
| The project's page read | 213 ms | 147 ms |

What is left grows with the pages. A comparison is hardly quicker: its time goes to the database, where each
piece is written. Two timings join the others, ignored unless asked for
(`large_job_started_again_and_compared`, `a_large_project_screened`).

## Other changes

- **The speaker labels run by RTen** and tract is gone ([decision](2026-12-30-speaker-labels-by-rten.md)).
- **A dictionary field's merges can be asked of a model on this computer.** A request of up to 100,000 tokens
  was refused by a model that reads 16,500, and a kept project's names may go nowhere else. The rows are cut
  by what the model reads, half of it left for the answer and for names that hold more tokens than counted;
  what a company's service is sent does not change. Measured on lists of names with three tokenizers: scripts
  that models cut nearly letter by letter (Ethiopic, N'Ko, Tifinagh) are counted so.
- **Written once.** Half a line in a hundred was written twice, most of it in the golden files and the two
  languages' texts. What was worth one place has it: in `core`, a line's words, a passage's time, numbered
  lines sent and read back, a voice's words joined into turns; and as much in the other crates. Ten functions
  nothing called are gone.
- **Styles.** Some 540 declarations were repeated from component to component, and 128 said over what
  `app.css` already said. They are there once, `classes.test.ts` holds them, and every screen was compared
  before and after. A button that is on is now always drawn the same way, where five components had each
  their own.
- **Long functions.** The two longest of the library crates, what makes no sense in a model list and the
  themes gathered from the analyses, are a file each, cut into the parts they were made of.
- **The specification**: some sixty sentences no longer said what the app does.

## Looked at and left alone

- The two longest functions of the command line are a `match`, one arm a command: cutting them would only
  move the arms.
- The providers' batch services, the speech engines' trait and the store's narrow queries read alike and
  differ where it matters: one place for each would need a parameter for every difference.
- `JobStore` stays one trait, for the reason given on
  [22 December](2026-12-22-the-rest-of-the-december-checkpoint.md).

## Left for later

- The app timed on a real Windows PC and a real Mac, and two unused programs left out at the next llama.cpp
  pin ([#551](https://github.com/fmadore/Kalamu/issues/551)).
- `run/opened.rs` (`prepare`) and `group.rs` (`process_group`) are the longest functions left in the engine,
  at some two hundred lines.
- How loud a recording is during minutes without words, which would tell silence from speech missed.
- A subtitle file imported twice, each time with another recording, is one document, which knows the first
  recording alone: of a kept project, the second is not known as its own.

## To try on the candidate, on Windows and on a Mac

1. A document in two projects, one kept on this computer: from the other, a synthesis, an answer from the
   passages and the search by meaning with a cloud model are refused and name the document.
2. A quiet recording transcribed by 2.3.0, transcribed again with the same model: its speech is there.
3. A long interview with speaker labels: the turns 2.3.0 gave, in about half the time. RTen has labelled
   speakers on Linux alone so far, but for two small networks in the tests.
4. *Stop waiting* on a theme's synthesis; then the window closed while an answer is awaited: Kalamu asks.
5. A field of a few hundred names, its merges asked of Gemma 4 E4B, about eighty at a time
   ([decision](2026-12-30-names-that-sound-alike.md)): most of what it calls certain or likely is right.
6. A glance at each screen, light and dark: buttons that are on, lists, tables, the tools over a scan.
