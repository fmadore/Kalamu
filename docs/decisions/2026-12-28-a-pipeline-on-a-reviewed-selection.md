# A saved pipeline on a reviewed selection

**Date:** 28 December 2026
**Issue:** [#671](https://github.com/fmadore/Kalamu/issues/671)

## Context

A screening or a quick decision leaves a project with documents kept and set aside. Going on with the ones
kept was possible: filter by the tag, tick them, start a job. What was lost was why those. A month later
nothing says which documents went in, on whose decision, in which reading, or what stayed out.

Some of it was lost without a word at the time. A document kept but never read into text was missing from the
job. One the model had answered *relevant*, and nobody had decided, looked like one it had not answered. A
text corrected after the screening went on under an answer given to another text.

## Decision

- **Its own page, not one more dialog.** *Reviewed selection* is a section of the project, there once a
  document is kept or set aside. The lists can be long, and a reading is chosen in them.
- **Only a decision sends a document on.** A model's answer is shown beside it and named as such. A decision
  by hand is told from one that thresholds gave, whose memo says which.
- **One place for each document, and the lists add up.** To be read, no reading chosen, cannot be read,
  already read, undecided, set aside. A document that failed is never counted with those set aside.
- **What is read is named before.** The corrected text of the document's preferred or only reading, or its own
  file. With several readings and none preferred Kalamu asks: the reading chosen becomes the preferred one, so
  the search and the exports follow it too. The choice is not kept in the record alone, where it would
  disagree with the rest of the project.
- **What was shown is what is approved.** The selection has a fingerprint, made of the decisions, the inputs
  and their own fingerprints, the pipeline's and the question's. It is worked out again at the click. When it
  differs, nothing is made and the selection is shown again. The command line gives the same fingerprint as a
  code: `--approve` takes no other.
- **Left out on purpose.** Documents kept that cannot go hold the start back until they are settled, or until
  the researcher says to go on without them.
- **The record belongs to the project.** It outlives its job and is carried in a project file. It holds the
  names and fingerprints as they were, so a later tag, title or reading does not rewrite it. It holds no path
  of the computer.
- **The same again.** The last selection given to the same pipeline is the one compared with: added, changed,
  no longer going on. A document whose text and pipeline are unchanged is left out as already read, by that
  selection's job or by one before it, and given again only on asking. A pipeline whose prompt, model or
  settings changed reads everything again, and the page says so.
- **The engine's guards stay where they are.** A project kept on this computer and the consent to send are
  asked by the engine when the job is made, started and resumed
  ([kept](2026-11-28-a-project-kept-on-this-computer.md)). The page says it earlier, in its own words.
- **Nothing starts by itself.** A tag changed starts no job.

The rules live where they belong: what a selection is and how two compare in `core`, what the project knows in
`projects`, what a pipeline takes in `engine`, and the two brought together in `kalamu-shell`, which the app and
the command line both call.

## Consequences

- The job database has a new table, `handoffs`. A project file saved with it is refused by earlier versions,
  as after any change of schema.
- A preview reads what is stored and the files' sizes and dates. On a project of 2,000 documents it takes about
  two seconds in a build that is not optimised, between four and five the first time, when it writes the texts it freezes.
- A document without a reading is offered to New job, to be read into text first.

## Left out

- The items of a table of contents, the rows of a register, the dictionary's version and an export of the project
  as steps. The issue keeps them for later.
- A step of a workflow made of a reviewed selection. A workflow's step reads what the step before it made, and
  its check is of a text, not of a choice among documents.
