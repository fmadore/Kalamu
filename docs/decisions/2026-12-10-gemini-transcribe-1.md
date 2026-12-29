# 2026-12-10 · Gemini Transcribe 1 in place of Gemini 3.5 Transcribe

## Context

Google released Gemini Transcribe 1 (`gemini-transcribe-1`) on 10 December 2026, as a stable
model. Its model page calls it "a drop-in upgrade from `gemini-3.5-transcribe` using the same
request schema"; the deprecations page names it the replacement for 3.5 Transcribe, which has
no shutdown date yet, and the pricing page now calls 3.5 Transcribe "previous-generation".
What its pages say, read on 10 December:

- **Price**: $1.25 per million tokens read and $7.50 written, which Google estimates at
  $0.0019 a minute of audio read and $0.0013 written, about $0.0032 a minute in all (3.5
  Transcribe: $2 and $12, about $0.005 a minute). No batch service and no token counting.
- **Limits**: up to 8 hours of audio a request, but 15 minutes when speakers are asked for; up
  to 8 speakers; word timings; custom vocabulary of up to 1,000 terms.
- **Languages**: "up to 93", in a table that lists the same codes as 3.5 Transcribe plus three
  regional variants (`en-AU`, `fr-CA`, `es-ES`), which fold into languages Kalamu already lists.

The guide's REST examples use the Interactions API (`generation_config.transcription_config`),
while Kalamu sends `generateContent` with `generationConfig.audioTranscriptionConfig`; the
model page's "same request schema" says the latter still holds, which no live call has yet
confirmed.

## Decisions

- **A catalogue entry, and a `successor` on 3.5 Transcribe**, since Google names it the
  replacement: New job offers Transcribe 1 and no longer 3.5 Transcribe; a pipeline, workflow
  step, comparison or job that names 3.5 keeps it, marked *replaced*, while Google serves it.
  Transcribe 1 becomes Gemini's default for audio transcription. Revision 9 of the list.
- **No code names it.** It takes no prompt (`accepts_prompt: false`), so the provider sends it
  the speech-to-text request it sends 3.5 Transcribe, word speakers (#384) included. Installed
  copies receive it with the downloaded list; those from 1.12.0 on, which tell Google's
  speech-to-text models by that field, send it the same request (older copies were not
  checked).
- **A limit of 15 minutes** (`max_audio_minutes`), Google's limit with speakers, which *Label
  speakers* asks for by default. The engine cuts a recording into pieces of four fifths of the
  model's limit, so the last may run a quarter over (`Engine::piece_length`): pieces of 12
  minutes, where 3.5 Transcribe's limit of 30 met Kalamu's own cap of 20 minutes.
- **The same languages** as 3.5 Transcribe: the three new codes are regional variants of
  languages already listed, and a hint uses the first code Google documents for a language.
- **Price** at Google's per-minute estimate for the estimate, and by the tokens counted once a
  piece is read, as for 3.5 Transcribe. Custom vocabulary stays unused, as before.
- **The live check's audio plan** now runs Transcribe 1, so its next run, started by the
  maintainer, confirms the request and the shape of the answer.

## Consequences

- Until that run, Transcribe 1 is used on Google's word alone: if `generateContent` refuses it
  or it labels no speakers (as 3.5 Transcribe did on 6 December, #384), its entry gets the
  `successor` or description it then deserves, and the store listing keeps Voxtral for its
  transcription scene meanwhile.
- With speakers, a recording of an hour is read in five pieces rather than three: more seams,
  at a lower price. (Corrected on 10 December: this said four rather than two.)
- Google's 8 hours a request hold without speakers only, and for audio uploaded rather than sent
  inline as Kalamu sends Gemini's recordings. Until the amendment below, Kalamu's pieces never
  passed 20 minutes whatever the model allowed.

## Amendment, 10 December: an hour at a time without speakers

*Undone on 29 December: the model leaves minutes out of a long recording
([decision](2026-12-29-minutes-a-model-leaves-out.md)). The second limit stays in the catalogue, at 15
minutes for this model.*

A transcript without speakers was cut as finely as one with them, though Google reads hours of
it in one request. Kalamu now sends it an hour at a time:

- **A second limit in the catalogue**, `max_audio_minutes_without_speakers`, optional, set to 75
  for Transcribe 1 (revision 10 of the list). Older copies ignore a field they do not know, and
  keep pieces of 12 minutes.
- **The engine's cap lifted for it alone** (`Engine::piece_length`): a set-up with *Label
  speakers* off, on a model with that limit, is cut into pieces of four fifths of it, an hour,
  the last running to 75 minutes. Every other set-up keeps four fifths of `max_audio_minutes`
  under the usual 20 minutes, and a job's pieces suit its shortest set-up, so a comparison with
  another model keeps that model's length; a model the catalogue does not know keeps 20.
- **Only in Opus.** At 32 kbit/s, 75 minutes weigh about 18 MB, sent inline well within the
  entry's 50 MB; FLAC, which an FFmpeg without the Opus encoder writes instead, would weigh
  about 75 MB. Where the pieces would not be Opus (no FFmpeg, no encoder, a model taking no Opus
  format), the pieces stay at 12 minutes.
- **Not uploaded, nor sent in the background.** Google suggests its Files API and background
  requests for one to eight hours; an hour inline stays within what the request takes now, and
  a longer reach would need both.

Consequences: an hour's interview without speakers is read in one request, with no seam. No
live call has yet sent Transcribe 1 an hour; the live check's
next run, started by the maintainer, reads its usual short recording.

## Amendment, 11 December: New job counts the pieces it will send

New job's note on a recording of more than two hours, and its diagram, counted the pieces at
20 minutes, the count made when the file was added, before any model was chosen: 8 pieces for
two hours and a half that Transcribe 1 sends in 13 with speakers and in 3 without. The estimate,
asked again whenever the set-ups change, now carries each recording's count at the length the
job will cut (`Estimate.recording_pieces`, from the same `Engine::piece_length` rules, moved to
`recording.rs`), and the note and the diagram read it; the diagram says the length too (*of
about 12 min*). The count made when a file is added stays, for the moment before a model is
chosen.

## Amendment, 11 December (audit): custom vocabulary, detected language and upload headroom

A review against Google's 10 December 2026 `gemini-transcribe-1` specification showed that:

- **`customVocabulary` (up to 1,000 terms)** is supported alongside `diarization`, `wordTimestamp`
  and `languageCodes`. `gemini-transcribe-1` now declares `"vocabulary": true` in `catalog.json`
  (revision 11) and sends *Names and words to spell* as `customVocabulary`.
- **`audioTranscription.languageCode`** is returned in `VERBATIM` mode; `transcribe::parse` now
  normalises it to `detected_language` (`cmn` -> `zh`).
- **Regional codes**: `en-AU`, `fr-CA` and `es-ES` are listed, with Supported codes (`en-US`,
  `es-ES`, `fr-FR`) ordered before Experimental ones (`es-419`), so hinting `"es"` sends `es-ES`.
- **Fallback & timeout**: `transcribe::parse` falls back to `audioTranscription.text` (and handles
  `MAX_TOKENS` responses carrying transcript data only inside `audioTranscription`), and the request
  uses `upload_timeout(payload.len()).max(900 s)` so slow uplinks on 18–24 MB inline audio do not
  eat into the 15-minute ceiling. Google still notes that synchronous `generateContent` above 15
  minutes can hit client RPC timeouts and recommends the Files API plus background Interactions;
  the next live run of a 60-minute recording should confirm whether synchronous inline holds or
  requires that switch.
