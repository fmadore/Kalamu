# 2026-12-29 · Minutes a model leaves out

## Context

[#687](https://github.com/fmadore/Kalamu/issues/687): a sermon of 46 minutes in Hausa, Arabic and English was
sent to Gemini Transcribe 1 in one request, without speakers, as Kalamu did with up to an hour
([decision](2026-12-10-gemini-transcribe-1.md)). About three minutes of it were missing from the answer, two
sentences joined over the gap, and nothing said so: the job was complete, with no piece cut off. The same
recording sent twelve minutes at a time, or a clip of seven minutes around the gap, came back whole. The
transcript also had one time for its three quarters of an hour, and subtitles every six seconds that followed
nothing.

Google's pages, read again on 29 December, still give eight hours a request without speakers. They say that
silences are ignored, and nothing of passages left out, nor of a length to keep to.

[#688](https://github.com/fmadore/Kalamu/issues/688): a job whose first piece had stopped a minute and a half
into twelve ended in the terminal with *4 of 4 pieces done, 0 failed*. The app said it, the terminal did not.

So there were three faults behind what looks like one: what the model does with a long recording, which Kalamu
can only avoid; an answer given in one part, which Kalamu kept as one line although each of its words had its
time; and nothing that looks at what a transcript does not say.

## Decision

- **Twelve minutes at a time, with speakers or without.** `max_audio_minutes_without_speakers` goes from 75
  to 15 for Gemini Transcribe 1 (revision 41 of the list), so installed copies have it with the list, without a
  new version. The field stays, for a model that would keep every word of an hour. The price is the same: it
  goes by the minute.
- **What one voice says on end is cut into lines by the times of its words** (`turns/lines.rs`): after a
  sentence once a line has lasted ten seconds, at a pause of more than two seconds, and at 30 seconds at the
  most, at the longest silence of the line's second half. The model's own text is laid on these lines as a
  correction is, so not a character of it changes, whatever the spacing of its words.
- **A transcript with no words for a minute or more says from when to when** (`timed/wordless.rs` in `core`),
  whatever the model, offline ones included: above the transcript in the review, as a reason in *To check*, and
  in the terminal. Only the times of its lines are read. Several models close a line where the next begins,
  so its words are taken to end sooner when its letters cannot have lasted that long. Nothing is said of a
  silence the model wrote (`[music]`), of a transcript without times or whose times are already said to be odd,
  nor of a subtitle file, which no model wrote.
- **A minute.** People who tell their life stop for seconds, half a minute at the most. With less, the note
  would stand above most interviews, and nobody would read it.
- **The terminal counts what was cut off and names it**: *4 of 4 pieces done, 0 failed, 1 cut off* where a job
  ends, in `status` and in a workflow's steps, and one `warning` for each piece, with what stopped it.

## Consequences

- An hour without speakers is five pieces again rather than one, with four seams, at pauses.
- Kalamu cannot tell a silence from speech left out: the note says that it may be either, and the researcher
  listens. How loud the recording is there would tell most of the time, and could be measured when the piece is
  prepared, if the note turns out to stand above many transcripts for nothing.
- Transcripts already made keep their one line and one time: the times of their words were not kept. A new job
  on the recording gives them: a longer one is cut otherwise, and a shorter one's earlier answer is not served
  from the cache any more ([decision](2026-12-30-architecture-checkpoint.md)).
- The lines were tried on answers written as Google writes them, not on the recording of #687: that run is the
  maintainer's.
