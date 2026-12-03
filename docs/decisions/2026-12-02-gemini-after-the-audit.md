# 2026-12-02 · Gemini after the audit

## Context

An audit of the Gemini provider against Google's documentation of 2 December 2026 (now served
at `aistudio.google.com/docs/…`) and the API's own description
(`generativelanguage.googleapis.com/$discovery/rest?version=v1beta`, revision 20261202) found
what had moved since the module was written:

- **Logs.** Google logs Generate Content calls (`generateContent`, `streamGenerateContent`,
  `batchGenerateContent`) in the account's Cloud project, requests and answers, for up to 55
  days, by default for projects created from 26 October 2026; older projects keep logging off
  unless it was turned on. A top-level `store` boolean on `GenerateContentRequest` "takes
  precedence over the project-level logging config". Kalamu sent none. Embedding models are not
  logged, and `EmbedContentRequest` has no `store`.
- **Sizes.** A request may now be 100 MB (files, prompt and instructions together), a PDF 50 MB,
  inline or uploaded. Kalamu refused pieces above 18 MB.
- **Safety.** `SafetySetting.category` lists `HARM_CATEGORY_JAILBREAK` (current) and
  `HARM_CATEGORY_CIVIC_INTEGRITY` (deprecated, "use enable_enhanced_civic_answers instead"; the
  safety page no longer names it). `threshold` has `OFF` ("Turn off the safety filter") beside
  `BLOCK_NONE` ("All content will be allowed").
- **Batches.** `DELETE v1beta/batches/{id}` exists ("no longer interested in the operation
  result"; it does not cancel). Kalamu deleted a batch's files, never the batch, which holds an
  inline batch's answers.
- **Gemini 4 Argon** is deprecated: from 15 December 2026 Google answers its requests with
  Gemini 4 Carbon, at Carbon's rates (the same as Argon's since 1 December) and with Carbon's
  thinking.
- **Gemini 3.8 Flash**'s cached input also doubles on 1 January 2027, to $0.15.
- **Video.** On Gemini 3 and 4, low and medium resolution read 70 tokens a frame, high 280 (with
  25 tokens a second of sound at every resolution); the module's comment said 100 and 300 tokens
  a second.

## Decision

- **`store: false` on every `generateContent` request**: one by one, each request of a batch
  (inline and in the uploaded file, both `GenerateContentRequest`s) and Gemini 3.5 Transcribe's;
  recorded among the request's settings as OpenAI's is. Not on embeddings, which take no such
  field.
- **Filters off with `OFF`**, on harassment, hate speech, sexually explicit, dangerous content
  and jailbreak. The intent of the [stage 2 checkpoint](2026-10-24-stage-2-checkpoint.md) stays:
  historical documents about violence, religion or politics must not trip a filter. `OFF` turns a
  filter off, where `BLOCK_NONE` only lets everything through. Civic integrity is not sent, being
  deprecated and no longer documented.
- **A piece of up to 50 MB for a PDF, 72 MB for another file**, read as decimal megabytes; the
  file goes as base64, a third larger, so 72 MB leaves room for the prompt under 100 MB. Every
  Gemini entry's `max_request_mb` is 50, which the engine compares with the PDF of joined pages.
  The 20 MB under which a batch goes inline is unchanged.
- **An ended batch is deleted**, after its files: `files_of` names the batch last, and
  `delete_file` deletes a `batches/…` name as well as a `files/…` one, nothing else. The engine's
  clean-up asks once the answers are stored or the batch was cancelled, failed or expired, and a
  failure never touches the job.
- **Argon `deprecated`**, its `successor` Neon unchanged ([decision](2026-11-24-gemini-4-argon-replaced-by-neon.md)),
  with a price note dated 2026-12-15 that the model watch reads, so it warns now and reports the
  day as due. Not `retired`: Google still answers, with Carbon.
- The catalogue's `revision` and `updated` are left to the coordinator of the day's changes: no
  Gemini price changed (every Gemini price was checked against the pricing page), only notes and
  limits.

## Kept as they are

- **The passage title in embeddings.** Google's form puts the document's title in
  `title: … | text: …`. Kalamu keeps `title: none`: the privacy policy promises that no file
  name, project name or source description is sent for the search by meaning, and a chunk is
  stored under its text and how it is cut (`scope::content`), not its document's title, while
  the space (`EmbeddingSpace`) is provider, model and length only. A title in the vector would
  leave a renamed document's chunks current but stale, and mix vectors with and without titles
  in one index. Doing it right means the title in the chunk's key, a raised `chunks::VERSION`
  (every project's preparation paid again) and a change to the privacy policy: a choice for the
  maintainer, not an audit's fix.
- **Transcription's form.** Google's speech-to-text page now shows only the Interactions API;
  `GenerationConfig.audioTranscriptionConfig` is still in the v1beta description, with
  `diarization`, `wordTimestamp` and `languageCodes` not deprecated (`languageHints`,
  `languageAuto` and `adaptationPhrases` are, and are not sent). It stays.
- **Embeddings in batches.** Google's Batch API takes embeddings for `gemini-embedding-2` at half
  price ($0.10 rather than $0.20 per million tokens of text; paid tier only), through
  `models/{model}:asyncBatchEmbedContent` with an `EmbedContentBatch` (inline
  `inputConfig.requests.requests[]` of `{request: EmbedContentRequest, metadata}`, or a JSON Lines
  `inputConfig.fileName`), answered in `output.inlinedResponses` or `output.responsesFile`.
  The engine's batch path is built on `Provider` and `ProcessRequest` (a job's pieces, their
  results and provenance), while a preparation run goes through `Embedder` in
  `engine/src/meaning/run.rs`, a few calls in a row while the researcher waits; fitting one to
  the other is a redesign, not an audit's fix. See *Consequences*.

## Consequences

- A researcher's Google project no longer keeps Kalamu's Gemini requests, whatever its setting;
  logs kept from earlier versions stay until their period ends. The privacy policy and the
  guide's *Costs and privacy* say so, in English and French.
- Pages and recordings between 18 MB and the new limits go to Gemini instead of being refused;
  Google has not been tried with one so large from Kalamu.
- Neither `store` nor `OFF` has been tried against the live API: both are in the API's
  description, and the providers' tests check what is sent.
- A proposal for halving the search by meaning's cost with Gemini: an `Embedder::batch` pair
  (`submit_embed_batch`, `poll_embed_batch`) beside `embed`, a preparation run recorded in the
  `EmbeddingLog` as waiting with the batch's id (so it outlives the app, as a job's batch does),
  collected at launch or when the project is opened, its vectors written as today's are, and
  its cost at half the price; offered as **Cheaper** in the preparation's confirmation only for
  Gemini on a paid key, and never for a question, which must be answered at once.
