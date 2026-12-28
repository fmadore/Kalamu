# A literature review matrix with links to the evidence

**Date:** 28 December 2026
**Issue:** [#675](https://github.com/fmadore/Kalamu/issues/675)

## Context

After a screening, a researcher compares the publications kept: their arguments, their sources, their
findings. Each analysis already had its table and each document its review. Nothing set them together, and an
export table lost the way back to the words an answer rests on.

A table also hides what it does not hold. An empty cell can mean that the model found nothing, that the
question was not in that version of the prompt, that the scan lacked a page, or that nobody asked.

## Decision

- **A view, not a new kind of work.** *Comparison table* is a section of the project, there once an analysis
  has read a document. It is worked out each time from the stored results. It calls no model and stores
  nothing, so there is no matrix to keep up to date.
- **An analysis is what asked the same questions.** Jobs whose prompts come from one preset (or, for a prompt
  of the researcher's, one saved prompt) and put the same question are one analysis, whatever their models.
  Its versions stay distinguishable: a reading made under an earlier prompt is marked, a column whose wording
  or choices changed says so, and a question a version did not hold reads *Not asked*. Several analyses can
  stand side by side.
- **One reading for each document, never chosen for the researcher.** The preferred one, or the only one.
  With several and none preferred, the row holds the choice in place of the answers. The table can also take
  one model's or one version's readings throughout, for as long as it is open: that prefers nothing.
- **What became of each is a state, and the states add up.** Read, to choose, waiting, failed or not read;
  then, of a document that was read, whether its text was incomplete, has changed, or was read under an
  earlier prompt, and whether the researcher reviewed it. The counts are those of the documents selected.
- **No answer is not a finding.** It is written as such on screen and in the file, with a warning when it is
  opened. The file lists in columns of their own what was not answered, what was not asked and what no
  passage shows.
- **Two answers asked of one column are asked of one entry.** *Archives* and *Used by the authors* are found
  in the same source. Asked of the whole cell, an article that cites an archive and works from interviews
  would pass for one written from archives.
- **Nothing is said to be checked.** An answer opens with the author's words and the way to their place in
  the review, where it is confirmed or corrected. One that quotes nothing says that nothing shows where it
  comes from. The researcher's memos are written from the table and stay apart from the answers.
- **Two files, joined by the document.** The comparison, a row for each document; the passages, a row for
  each. Both have `document_id`, because a citation key can be missing or shared. A saved export profile
  gives the same documents its own columns.
- **What is missing goes through the reviewed selection.** The table names the documents left to read or
  changed, and hands them to [that page](2026-12-28-a-pipeline-on-a-reviewed-selection.md), where the inputs
  and the cost are shown and approved. A document set aside is never among them. Its record then says that the
  researcher named these documents.

What a table holds is worked out in `projects`, with the rows of cited answers shared with the exports in
`core`. `kalamu-shell` adds what only the texts and the pipelines can tell. The app and the command line show
the same table.

## Consequences

- No change to the job database.
- A table is worked out whole for its counts and its filters, and shown fifty documents at a time.

## Left out

- A synthesis of the interpretations that compete, limited to passages the researcher chose, and what the
  documents selected leave uncovered. The issue keeps them for later: the second would say something of these
  documents only, never of the literature.
- The rows of a register: an analysis with *One row per entry* has several rows for one document.
