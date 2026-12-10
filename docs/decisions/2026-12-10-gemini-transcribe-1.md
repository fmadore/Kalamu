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
- A recording of an hour is read in five pieces rather than three: more seams, at a lower
  price. (Corrected on 10 December: this said four rather than two.)
- Google's 8 hours a request hold without speakers only, and for audio uploaded rather than sent
  inline as Kalamu sends Gemini's recordings; Kalamu's pieces never pass 20 minutes whatever the
  model allows. Longer pieces for a transcript without speakers (about an hour fits inline at
  0.25 MB a minute) would need a limit of their own in the catalogue and the engine's cap lifted
  for such a model; not done.
