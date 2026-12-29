# Subtitle files imported as transcripts

**Date:** 29 December 2026
**Issue:** [#674](https://github.com/fmadore/Kalamu/issues/674), its first increment

## Context

Live Translation, archives and colleagues give transcripts as subtitle files (SRT, WebVTT). To correct,
translate or analyse one in Kalamu, the recording had to be transcribed again, and paid for again.

## Decision

- **An imported transcript is a job without a model, finished as it is made.** The review, *Use this text in a
  new job*, projects, search, exports and project files then need nothing of their own for it. What only a
  model's reading has is refused in the engine: start, retry, comparison, the rest of a sample, a pipeline
  made from it, an error rate.
- **The file is read once, in `core`** (`captions`), for the window and for `kalamu-cli transcripts`. Its
  first words say whether it is SRT or WebVTT, whatever its name.
- **Nothing is moved, joined or left out without a word.** Each subtitle keeps its times, its number or name,
  its line breaks and the voice WebVTT gives it. Overlaps, subtitles out of order, and words after an empty
  line are kept as they are and told; so is what is not kept (below).
- **A file with a subtitle that cannot be read is refused**, naming the subtitle and its line. Read without
  it, the transcript would have a silence nobody could see. Several files are imported together, or none.
- **A name written among the words is only offered as a speaker** (`Fatou: …`, `[Fatou] …`), and the
  researcher unticks what is not one. Kalamu makes up no speaker, no time for a word, and no model.
- **The recording is optional**, given at import or later on the job's page. One of the same name beside the
  file is found by itself. It stays where it is, is only played in the review, and no later job sends it. One
  that ends before the last subtitle, or goes on for more than a minute and a tenth of its own length after
  it, is doubted, and paired only if the researcher insists. No time is moved to make it fit.
- **A correction keeps the times while it has one paragraph for each subtitle.** One that joins or splits some
  loses those of its part: the review says so with an *Undo*, and no subtitle file is written until they are
  back. The rule for a model's transcript, which compares words
  ([decision](2026-12-29-a-corrected-transcript-keeps-its-times.md)), would have to guess which subtitle a
  joined paragraph belongs to.
- **A long file is cut into parts of about ten minutes**, at the longest pause near that place, so the review
  and a later analysis take it as they take a long recording.

## What a file loses

Written back as SRT or WebVTT, a transcript has the same subtitles, times, numbers and line breaks. It does
not have:

- italics, colours, a time for each word, and the place on the screen;
- comments, styles, regions, the title and the language a WebVTT file states at its top;
- an empty line inside a subtitle, at which a player would stop reading;
- the way a name was written: `[Fatou] Bonjour` comes back as `Fatou: Bonjour` in SRT, and as a voice in
  WebVTT.

The import says which of these a file has, and `provenance.json` keeps the count. A translation has the times
of the subtitles it translates, each on one line.

## Consequences

- Exported in its own format beside the file it came from, a transcript is named `interview.kalamu.srt`: the
  researcher's file is never written over.
- A project file with an imported transcript opens only in this version or a later one, which an older Kalamu
  says.
- Dropped among recordings in New job, subtitle files are set aside, with a button that imports them.
- Transcript formats that say more of the speakers can follow once this has been used: each is one more reader
  giving `core` its lines.
