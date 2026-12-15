# 2026-12-15 · A YouTube video read for its picture too

## Context

Until 1.16, *Transcribe YouTube* was audio transcription with a link for a source: the only
task whose sources included `InputKind::YouTube` was `Task::AudioTranscription`, so the only
prompts offered were transcription ones and the result was always a transcript. Gemini does not
listen to a sound track, though: it watches the video, and what is on screen (slides, captions,
text shown, places, who speaks, documents held up) was thrown away. Researchers working on
sermons, televised debates, documentaries, news reports or lectures often want exactly that
([#476](https://github.com/fmadore/kalamu/issues/476)).

The same issue reported that the diagram's *send* step put the laptop higher than the cloud
whenever *This computer* wrapped onto two lines and *Google* did not.

## Decision

- **The result's shape decides the task, the prompt decides what is asked.** `InputKind::YouTube`
  is now a source of `Task::Analysis` as well as `Task::AudioTranscription`. There is no summary
  task in Kalamu (the issue's `Task::Summary`): a summary is an analysis with a summary field,
  like the *Summary and keywords* preset, so the summary and the visual description are analysis
  presets, reviewed as fields and exported as an analysis is. The transcript and the transcript
  with visual notes stay transcripts, reviewed against the player and exported as subtitles.
  Whether a model reads a link stays a catalogue matter: Gemini's entries already listed
  `video/x-youtube` and `analysis`, so the catalogue needed no change and its `revision` did not
  move. The provider accepts the link for analysis (`accepted_inputs`), as it did for
  transcription; the engine matches on no provider's name.
- **Four things to ask, one mode.** New job's mode is renamed *Read a YouTube video* (*Lire une
  vidéo YouTube*), and under the links *What to ask of the video* offers *Transcript*,
  *Transcript with visual notes*, *Visual description* and *Summary*. Each choice is a task and a
  ready-made prompt: *Transcript* is the usual transcription with no prompt of its own; the
  others are three new default presets, `audio_transcription.video_visual_notes`,
  `analysis.video_description` and `analysis.video_summary`, written in English and given French
  reading translations as #435 did. They are `made_for` YouTube, so they are offered first for a
  video and never suggested for a file. The researcher can change the prompt like any other, and
  a saved pipeline that names one of them brings the choice back.
- **Visual notes are marked lines, not a segment kind.** A note is a timed line of its own,
  `[hh:mm:ss] [Visual: …]`, kept in the English mark whatever the transcript's language
  (`kalamu_core::timed::VISUAL_NOTE`). The review, text, Word, CSV and the other formats show it
  as a line among the others, and the researcher can correct or delete it like any line.
  Subtitles (SRT, VTT) leave notes out, the spoken line before running on to the next spoken
  one, so a subtitle file stays what a player expects. A new segment kind would have touched the
  store, the review, every exporter and the comparison scores for a line that reads well as text.
- **One call, with the picture, said in the interface.** Whatever is asked, Google reads the
  video itself from its link, sound and picture, in one call; nothing is downloaded, and the
  video is billed by its length. New job says so under the choice, and that a summary made from
  a transcript in a workflow of two steps costs less but sees only the words. The preview notice
  (`youtubePreview`) and the note on videos of about two hours now speak of every choice. The
  video is still sent at Gemini's low media resolution.
- **Never batched.** A YouTube source is read at once even in economy mode (`AtOnce::Link`):
  batch services are not documented to read a link, and the estimate says why.
- **The diagram's ends share one row.** The *send* step is a grid of three columns and two rows:
  the laptop, the wire and the cloud on the first, the names under their icons on the second, so
  a name that wraps (*This computer*, *Cet ordinateur*) no longer moves its icon. The last
  drawing and caption follow what is asked: a transcript's lines, or fields for a description
  or a summary.
- **The command line.** `kalamu-cli run` takes `https://` links beside files: a saved pipeline
  whose task reads YouTube (a transcript, visual notes, a description or a summary) reads each
  link as New job does, its results written to `--out`, since a video has no folder of its own.

## Where this differs from the issue

- The summary is an analysis preset, not a `Task::Summary`, which does not exist.
- Both new analyses are offered as fields, not free text: a summary with its main parts and
  their timestamps, and a description scene by scene, with the text on screen, people, places
  and organisations named, so they can be compared and exported as tables.
- In YouTube mode with an analysis, the list of analysis prompts still shows the others too. The
  interview analyses, which cite a transcript's passages, are refused by the engine on a video
  with the existing message (`CitedNeedsText`).

## Consequences

- A local video file still goes through *Transcribe audio*, sound only. Nothing here is tied to
  the link: once a model is sent a video file whole, the same presets can be made for that kind
  of source and the same choice offered.
- Whether the model writes each note under the mark, and how well it reads small text on screen
  at low resolution, can only be judged on real videos. A note translated under another mark
  (*[Visuel : …]*) would stay in a subtitle file; the prompt asks for the English mark in every
  language.
- Comparison scores between two transcripts count the notes' words with the speech's.
- `docs/privacy.md` is unchanged: what is sent is still the link and the prompt.
