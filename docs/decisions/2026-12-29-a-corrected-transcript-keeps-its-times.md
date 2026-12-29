# A corrected transcript keeps its times

**Date:** 29 December 2026
**Changes:** [Fourth round of work](2026-11-10-fourth-round.md), which left a corrected part without times

## Context

Whisper, Voxtral, OpenAI's models, Gemini Transcribe and the researcher's own servers give a transcript's
lines, with their times and speakers, apart from its text. The researcher corrects the text, where nothing
says which line a word is from, so Kalamu held the times to be out of date and dropped them. One word
corrected was enough: that part of the recording was missing from the subtitles without a word about it; its
speakers were gone from the text, Word, table and TEI files; its translation could not be written as
subtitles, though the guide says that a transcript should be corrected first and translated next; an
interview's analysis no longer knew who spoke. A model that writes the times into its text (Gemini's general
models) lost nothing.

## Decision

- **The researcher's words are laid back on the model's lines**, by comparing the two texts word by word. A
  word kept is in the line it was in. Words written over others are shared out over the lines those were in,
  cut at the end of a sentence when there is one near. Every word the researcher wrote is in one line, and
  none of the model's that they took out.
- **A line keeps its times and its speaker.** A paragraph begun inside a line is a line of its own, in its
  share of the time. A name written at the head of a line of the text says who speaks from there.
- **A sentence added between two lines is a line of its own**, in the silence there. The model heard nobody
  say it, so it has no speaker unless the text names one or it stands beside words that have one.
- **Times written in the text win.** Once the researcher begins paragraphs with `[00:01:30]`, counted from the
  start of the part, the lines are those the text says, as they already were for a model that writes them.
- **A part written anew loses its times, and says so.** When fewer than a quarter of its words are the model's
  (half of the characters, in a script that writes no space between words), nothing tells which line the
  others are in. The review says it over the text and offers *Undo*. The subtitles are refused with the
  reason, never written with a silence in the place of ten minutes of speech. The other files have the text as
  it was written.
- **Imported subtitles and translated lines keep the rule they had**: a paragraph for each. There the
  paragraphs say which line is which, and nothing has to be compared.

The rule is in `core` (`timed::as_left`), and everything that reads a corrected transcript asks it: the files,
the review, a translation's lines, an interview's turns, the search. The model's answer and the correction
stay as they are stored, so files written by earlier versions are put right the next time they are written.

## What was measured

The French text of the guide, 28,334 words in 19 parts, was cut into lines, and their words replaced at random
as a model mishears them. The original stood for the researcher's correction.

| Words the model had wrong | Words laid in their own line | More than 2 s away | Given to the wrong speaker |
| --- | --- | --- | --- |
| 5% | 99.3% | | |
| 30% | 98.0% | | |
| 50% | 96.3% | 0.05% | 0.41% |
| 70% | 93.5% | 0.18% | 0.85% |
| 80% | 90.4% | 0.96% | 1.41% |

At 90%, 13 parts out of 19 were refused. Two texts of one language that have nothing to do with each other
share at most 18 words in 100 (French; Swahili 15, Arabic 10), and 39 characters in 100 in a script without
spaces (Khmer and Burmese; Lao 36, Thai 35, Japanese 22, Chinese 12): hence the quarter and the half.

## Consequences

- A long passage typed over lines that said something else has its times shared out evenly. They are close,
  not exact, and worth a listen before the subtitles are used.
- `lines_changed`, in `provenance.json`, lists a model's parts written anew as well.
- The index of the search is read again once, since a word of a corrected transcript now opens the recording
  where it is said. Nothing is sent for it, and the search by meaning asks for no new embedding.
