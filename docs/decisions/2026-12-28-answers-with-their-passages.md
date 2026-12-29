# Answers with the passages that show them

**Date:** 28 December 2026
**Issue:** [#670](https://github.com/fmadore/Kalamu/issues/670)

## Context

An interview's analysis and *Which of these speak of my question?* already quote the text, and Kalamu finds
each quotation in it. A researcher's own questions could only ask for a *reason*, which is the model's word.
For a literature review that is not enough. An article discusses surveys and rests on interviews; a book
review reports the finding of the book. A summary of either reads well and is wrong, and nothing on the
screen leads to the sentence that says so.

Three things were missing: the kind of field could not be chosen in the field editor, an answer left with no
quotation was only counted, and the table of quotations gave an answer no name that lasts.

## Decision

- **The same kind of field, asked the other way round.** *Answer with supporting passages* is the field that
  quotes the text (`FieldKind::Cited`) with `answer: true`: the entry's first field is the answer, and the
  model is told to give none that it has no words for. The interview's and the screening's fields are as they
  were, and a prompt written before is sent as it was, its answers still cached.
- **A match verifies wording only.** Every text of the interface, the guide and the files says that the words
  are in the text, never that they support the answer. *Confirm* is the researcher saying so. A change to the
  answer or its passages takes it back.
- **An answer with no passage is shown apart, not hidden.** It is kept with the words the model gave as the
  text's. *Put back* keeps it among the others. Before, *2 were left out* was all there was to read.
- **Asked again once.** An answer none of whose quotations is found was refused and asked again as any broken
  answer is, up to four calls in all. A model that corrects a badly read page as it copies it does so every
  time: the document failed, with every call paid. It is now asked again once, and the second answer kept, all
  of it set apart.
- **A place is never made up.** Words that stand in several places, with no sign of which the model meant,
  are marked. So is a passage whose text was corrected since the analysis. Two parts of a long text that
  overlap give the same passage once.
- **Names that last.** Entries are numbered in their field, a number staying with its entry whatever is
  corrected or removed. An answer's identifier is made from the text read, the reading and that number; a
  passage's from the text read and its place. The matrix of
  [#675](https://github.com/fmadore/Kalamu/issues/675) will link to them.
- **Two tables.** One row for each answer and passage, and a second table for what the first cannot show:
  answers with no passage, words that are not the text's, parts not read. They come from one function
  (`cited/links.rs`) that every format reads.
- **A file with no words yet is said, not failed.** `resolve_setups` answers `NeedsText` for a scan, a PDF or
  a recording given to such a prompt, and *Start* stays off. The engine refuses the job when it is made, and
  the command line before it asks for consent.
- **One ready-made analysis**, *Evidence for a literature review*, with the two questions that expose the
  mistakes above: how a source is used, and whose a finding is. The whole-document analysis of a publication
  stays, for sorting and describing.

## Consequences

- An analysis whose answers lack a passage, or hold one of uncertain place, is under *To check* as *Passages
  to check*.
- Results of jobs made before keep their place and are numbered when they are read. What their left-out
  answers said was not kept, so they are only counted.
- A confirmed answer counts as a correction of its document: it is a line of the same layer.
- The fields of an answer beside its first (*Role*, *Whose*) come with a ready-made prompt or from a file of
  fields. The editor shows them and does not change them.

## Left out

- Saying whether a passage supports an answer by asking a second model. It would be one more opinion shown
  as a check.
- Quoting a scan directly. A place in a picture cannot be verified word for word.
- In a REFI-QDA project, a passage is still coded by its answer's words. Codes for each question will need
  the theme matrix to know this kind of field.
