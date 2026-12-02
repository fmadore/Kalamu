# 2026-12-02 · Mistral after the audit

## Context

An audit of the Mistral provider against Mistral's documentation of 2 December 2026 (the
OpenAPI reference, `docs.mistral.ai/openapi.yaml`, and the guides under `docs.mistral.ai`)
found nine places where Kalamu sent less than Voxtral 3 and Mistral's other services take, or
read less than they answer. Voxtral 3 (`voxtral-mini-transcribe-3-0`,
`voxtral-small-transcribe-3-0`) changed what a transcription request may carry since the
Voxtral 2 rules Kalamu was written against. Each finding and what was done follows; what was
not done says why.

## Decision

1. **The detected language is asked for.** The file transcription guide: "`language` is `null`,
   even when you pin the language. To get the detected language in the response when you
   don't pin it, set `return_language` to `true`." Kalamu read `language` and always found
   `null`. `return_language=true` is now sent whenever no language is pinned, in requests sent
   at once and in batches, and the provenance records it. The field is in the guide but not
   yet in the OpenAPI reference (`AudioTranscriptionRequest` lists no `return_language`);
   Mistral's form endpoint is not strict about fields, and a batch body follows the same
   endpoint. Tested against recorded responses only (`tests/providers.rs`).
2. **A language with timestamps and speakers.** Voxtral 2's page said "`timestamp_granularities`
   is currently not compatible with `language`"; the Voxtral 3 pages (file transcription,
   diarisation, languages, the migration guide) say no such thing and show `language`
   beside `timestamp_granularities=segment` as independent fields. Kalamu now sends both, and
   the catalogue's `language_hints` for both Voxtral 3 models is `one` (was
   `one_without_timestamps`, which no bundled model uses any more; the variant stays for
   older lists). New job stops saying Voxtral drops the language with times. Segments are now
   always asked for: before, a pinned language without times got none. Voxtral takes only
   two-letter ISO 639-1 codes ("Any other value returns a `422` error"), so a language without
   one (Mooré) is left to detection, as for OpenAI: `two_letter_codes: true`.
3. **Recordings in economy mode.** The batch page lists `/v1/audio/transcriptions` and shows a
   request body naming the recording by `file_url` or `file_id`. A data URL cannot be a
   `file_url` (an address of at most 2,083 characters), so each recording is uploaded first
   with `purpose=audio`, as the transcription guide uploads one for `file_id`, and the
   requests' file names it with the same fields a request sent at once carries
   (`mistral/transcribe.rs` writes both from one list). Answers are read as transcriptions.
   The recordings are files the job does not name, so, once a job has settled, Kalamu reads
   its input file to name them and deletes them with the job's own files; recordings uploaded
   for a job that is never made are deleted at once. The engine needed no change: it already
   gathers a recording's pieces like pages.
   **No discount.** Mistral's batch page says "50% discount on batch API", but the pricing
   page states the discount only for per-token prices and names no batch price for audio
   minutes. Voxtral's entries say `batch_discount: 0`: the catalogue's way of saying the model
   batches at its usual price. Cheaper mode is offered for a Voxtral job, its estimate equal
   to the faster one, and *Speed and price* says the provider states no discount for it. If
   Mistral bills audio batches at half, the record of spending overstates until the entry is
   changed.
4. **Overlapping speech kept.** Voxtral 3: "Order segments by `start`, and keep both segments
   when their times overlap"; "Merge consecutive segments of the same speaker into turns only
   when they don't overlap with another speaker." `join_turns` (in `http.rs`, shared with
   OpenAI's diarizing model and Gemini) now orders segments by start (a stable sort, so
   segments without times keep their order) and never joins a segment that overlaps another
   speaker's; for OpenAI and Gemini, whose segments do not overlap, nothing changes.
5. **Names and words to spell as `context_bias`.** Kalamu already had the source: New job's
   *Names and words to spell* (`SetupOptions::vocabulary`, read as
   `SetupOptions::vocabulary_terms()` in `core`), offered for a model whose catalogue entry
   says `vocabulary`, with *Add the names in this project’s dictionary*. Voxtral's entries now
   say `vocabulary: true`, and each term goes as one `context_bias` field. The engine already
   keeps the list only for a model that takes it, so other models' cache keys do not change.
   No new plumbing was needed, and none should be added for OpenAI's keywords: a provider
   reads `request.options.vocabulary_terms()` and the catalogue's `vocabulary` flag offers
   the field. The context bias shares Voxtral's window with the audio and a request over it
   fails whole, so at most 6,000 characters of terms are sent (about 2,000 tokens), in the
   researcher's order. The hint under the field now says, for a model other than Whisper,
   that the names are sent to the provider with each part of the recording.
6. **`prompt_cache_key`.** Mistral's prompt caching guide recommends one stable key for
   requests that share a beginning. Every chat request (at once and in batches) now carries
   `kalamu-` and 32 hexadecimal characters of the SHA-256 of the model, the system prompt and
   the answer's schema: the same for every document of a job, and for the same analysis run
   later; no words of the prompt and nothing of the researcher. It is a routing hint, not a
   setting of the answer, so provenance does not list it.
7. **No `expiry` on uploads.** The upload's `expiry` is an integer whose unit neither the
   reference, the SDKs nor the guides state (the signed URL's `expiry` is in hours, 1 to 168).
   A guess in hours read as seconds would delete a batch's requests before the batch runs; a
   guess in seconds read as hours could be refused, failing every batch. Kalamu sends none,
   and keeps deleting what a job left once it has settled, with retries at later launches.
   Only a crash between a recording's upload and the job's making leaves a file Kalamu cannot
   name. `visibility` is left at its default, `workspace`: `user` is untried with the batch
   service, and a file is in the account's storage only until Kalamu deletes it.
8. **OCR options not adopted.** `extract_header` and `extract_footer` move running heads out
   of the page's Markdown into fields of their own. Kalamu has no place for them: the text a
   researcher reviews, corrects and exports is the page's whole transcription, and a running
   head (a newspaper's title and date, a page number) is often what a historian cites; the
   blocks already carry them, typed `header` and `footer`, in the searchable PDF's and ALTO's
   regions. `confidence_scores_granularity` gives scores by page, block, or word (with an
   offset in the Markdown, not a box). Kalamu keeps a confidence only on a word with a box
   (`TextWord`, from Tesseract, written to ALTO and PAGE), and the review marks nothing by
   confidence; there is nowhere to keep or show Mistral's. `include_blocks` is now Mistral's
   default; Kalamu keeps sending it, so the request and its provenance say what was asked.
9. **The catalogue.** `zai-glm-5-3` gains `cached_input_per_mtok: 0.14` (its model page).
   Voxtral's `max_audio_minutes` goes from 180 to 20. No current page backs 180 (it was
   Voxtral Mini Transcribe 2's "≈3 hours"). The limits page gives one window of 65,536 tokens
   for the audio and `context_bias` together; the model pages say "32K". Mistral's
   per-second audio rate for Voxtral 3 is not stated; its own example bills 750 audio tokens
   for 34 seconds (22 a second), and 25 a second is taken. Under the smaller window, 32,768
   tokens less 2,000 for the names leave 30,768, or 1,230 seconds of audio: 20 minutes. The
   engine cuts pieces at four fifths of the limit (16 minutes), the last running at most a
   quarter over (20 minutes, 30,000 tokens). Under the larger window there is room to spare.
   Pieces are billed by the minute, so shorter pieces cost nothing more.

## Consequences

- Transcripts made with Voxtral now carry the language it detected, a pinned language with
  times and speakers, and overlapping speech in order. The cache keys of Voxtral jobs with a
  pinned language or names to spell change, since the requests changed with them.
- A Voxtral job can run in cheaper mode, at the usual price; recordings are uploaded to the
  researcher's Mistral account storage and deleted once collected (the privacy policy says
  so).
- Names and words to spell typed for Voxtral are sent to Mistral (the privacy policy says so).
- Item 3 and item 1 rest on documentation the reference does not yet carry; the live check
  (`src-tauri/examples/live`) is the place to confirm them, by hand.
- Not changed: Voxtral's catalogue description still says Mistral publishes "the number, not
  the list" of languages; the languages page now lists 53 for both models, which the
  catalogue could adopt in place of `languages: "any"`.
