# Which model reads a project best

**Date:** 29 December 2026
**Issue:** [#588](https://github.com/fmadore/Kalamu/issues/588)

## Context

Error rates against the researcher's review were given one job at a time, and a comparison answers only for
the pages it was run on. After a few months a project holds the answer in its reviewed pages, and nobody can
see it.

Rates set side by side also mislead. One model read clean typescripts, another stained letters: the difference
is then the pages', not the models'.

Gathering transcripts showed a fault in the rates already given. A transcript was compared as it is written,
times and speakers' labels included. A turn timed a second later, or a speaker the researcher had named,
counted as words misheard, and a model that labels nobody was charged with every label.

## Decision

- **A view, not a new kind of work.** *Models* is a section of the project, there once a model has read text
  from one of its documents. It is worked out each time from the stored results. It calls no model, sends
  nothing and stores nothing.
- **One table for each task**: extracting text, transcribing, correcting. A translation has no one right text,
  so translations are left out, and so are transcripts asked for in another language than the one spoken.
- **A row is what was asked**: the model, its prompt, that prompt's wording, and the options that shape the
  answer (reasoning, temperature, line breaks, several pages a call, the page's image, names given, speakers,
  times). A prompt reworded since is another row, dated. The languages named do not part two rows, or a
  project in three languages would show each model three times.
- **A page checked serves every model that read it**, whichever job it was checked in. Its right text is the
  newest correction, or else the newest text marked as reviewed. It counts once for a row, from the row's
  newest job. It must be the same content of the same file, and the same kind of text: a correction of running
  text is no right text for a reading asked to keep the page's lines, nor a transcript for one that also
  describes the picture.
- **Two models are told apart only on the pages both read.** The sentence over the table, *Ahead* and the
  column of the same pages rest on those alone. The rates over all the pages of a row stand beside how many
  they are, and are never ranked. Nor are more than two models ranked together: each pair may share other
  pages.
- **Ten pages at least.** Under ten, a row says *Few pages*, and *Ahead* is not given: one page hard to read
  decides.
- **The cost is what was billed**, for a page or for an hour of a recording. An answer taken from the cache
  counts for what it cost the first time, or a model tried twice would look cheaper than it is.
- **A transcript is scored on the words said.** The times and the speakers' labels that open its turns are
  taken out of both texts first. This holds for a job's page, a comparison and this table alike, since one
  code makes their rates.

The engine works the table out (`Engine::model_scores`), with the code that scores a job. The app and the
command line show the same one, and either writes it as a workbook with a CSV beside it.

## Consequences

- **The rates of transcription jobs already made change**, on their own pages too: they are worked out when
  they are shown, never stored. They can only be fairer to the words. A name put on the wrong turn no longer
  counts, so a rate says nothing of who was heard speaking.
- No change to the job database.

## Limits

- The right text is a correction of one model's own reading. A mistake of that model that the researcher
  missed counts against the others.
- A prompt that asks for another text than the correction (spelling made modern, abbreviations written out) is
  counted wrong wherever the two differ.
