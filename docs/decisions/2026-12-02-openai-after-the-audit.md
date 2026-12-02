# 2026-12-02 · OpenAI after the audit

## Context

An audit of the OpenAI provider (`crates/providers/src/openai.rs`) against OpenAI's documentation
of 2 December 2026 (speech-to-text guide, images-vision guide, file-inputs guide, and the API
reference for transcriptions, files and batches) found one bug and six places where Kalamu sent
less than the API offers, or more than it should keep.

## Decision

1. **The language GPT Transcribe heard is read.** The response lists the languages as objects,
   `"languages": [{ "code": "fr" }]`, and `[]` when none could be told; Kalamu looked for a
   string or a `language` field and never found one. It now reads `languages[0].code`.

2. **Pictures are read at the detail the catalogue says.** A page sent as a picture went at
   `detail: "high"`, which shrinks it to 2,500 patches of 32 pixels (about 2.5 megapixels).
   The images-vision guide advises `original` for OCR, which keeps the picture's size, but
   documents it, among the catalogued models, only for GPT-6 Astra (its *Model sizing* table
   names `gpt-6-astra` and the GPT-5.6 models; GPT-6.2 Sol and Astra, GPT-6.1 Sol and Terra and
   GPT-6 Luna are not listed). A catalogue field, `image_detail`, passed in `Tuning`, says so:
   `original` for GPT-6 Astra, nothing (so `high`) for the others, until OpenAI documents them.
   At `original` the API refuses a picture of more than 30,000 patches rather than shrinking it
   (a broadsheet drawn at 300 dpi, a 50-megapixel photograph), so the provider reads the
   picture's size from its header and sends such a picture, or one whose size it cannot read, at
   `high`. The detail sent is recorded with the piece's settings (`input.*.content.*.detail`).
   PDF pages are not concerned: they go as `input_file`, whose own `detail` (`auto`, which is
   `high` on these models) has no `original`.

   **Estimates follow.** A new catalogue field, `image_page_tokens`, is what a page sent as a
   picture of its own is billed at: 3,000 tokens at `high` (2,500 patches × 1.2), 12,000 at
   `original` for GPT-6 Astra (a page scanned at 300 dpi is about 10,300, a 12-megapixel
   photograph about 14,400). The estimate counts it for the pages of image files and for a
   region read again; a PDF's pages keep the allowance (1,100), as before.

3. **GPT Transcribe is sent the names to spell as `keywords`, but no prompt.** The API takes
   `prompt`, `keywords[]` and `languages[]` for `gpt-transcribe`. `keywords` are literal terms
   expected in the recording, which is what New job's **Names and words to spell** already
   holds (`SetupOptions::vocabulary`, typed or added from the project's dictionary, kept by the
   engine only for a model whose catalogue entry has `vocabulary`). GPT Transcribe now has
   `vocabulary: true`, and each term goes as one `keywords[]`, `<` and `>` taken out as the API
   refuses them. No new plumbing: Mistral's `context_bias` can read the same terms.

   `accepts_prompt` stays false. The API's `prompt` is "unstructured context about the
   recording" that "should match the audio language"; a Kalamu transcription prompt is a page of
   English instructions about speaker labels and timestamps, which GPT Transcribe cannot follow
   and which would pull a French or Hausa recording toward English. The catalogue's description
   no longer says the model "takes no prompt" but that it takes no instructions and receives the
   names as keywords. A short context of the researcher's own, in the recording's language,
   would be a field of its own if asked for.

4. **Language codes come from the catalogue.** The provider sent only two-letter codes. GPT
   Transcribe also takes "selected ISO 639-3 codes" and `zh-cn`, `zh-tw`, `zh-hk`, and refuses
   the whole request for a code it does not take. OpenAI does not list the selected codes, so
   the catalogue's new `language_codes` holds those it names (`eng`, `spa`, `yue`, `cmn`, and
   the three Chinese locales), and `Tuning::takes_language` decides from `two_letter_codes` and
   that list. Kalamu's own list of languages has none of them today, so nothing sent changes;
   Mooré, Dioula and Fon are still detected rather than named.

5. **A transcription is costed whichever usage OpenAI reports.** The response's `usage` is
   either `type: "tokens"` or `type: "duration"` with `seconds`. GPT Transcribe is priced by the
   minute; had it answered with tokens, `audio_seconds` was 0 and the cost unknown. When no
   seconds are reported, the part's own length (its segment's start and end) is taken.

6. **PDF pages still go as `input_file`.** OpenAI extracts a PDF page's text layer and sends it
   with the page's picture, so a poor OCR layer in a library's scan could bias a reading. Sending
   the page drawn as a picture instead was weighed and not done now:
   - **Pages per call.** A text extraction sends several pages of a PDF in one request so an
     article that runs over is read whole ([decision](2026-11-01-pages-per-call.md)); the
     engine groups pages only as a PDF. Pictures would end that for OpenAI.
   - **Size.** `media` draws a page at 300 dpi as PNG: a newspaper page of the Daily Nebraskan
     comes to 12 MB, and a broadsheet can pass the 32 MB OpenAI accepts once encoded.
   - **The same holds for Claude and Gemini**, which also read a PDF's text beside its picture.
     The fix, if measured as worth it, belongs to every provider: a page whose text layer is
     known to be poor sent as a picture, decided in `media` or the engine from the catalogue, not
     in one provider.

   Analyses of born-digital text are unchanged.

7. **Batch files expire on their own.** Kalamu deletes a batch's files once its answers are
   saved; should that never happen (the app uninstalled, the key removed), each now expires:
   the uploaded requests seven days after upload (`expires_after`, anchored at `created_at`),
   shorter than OpenAI's default of 30 days for batch files since they hold the pages; the
   answers and errors 30 days after they are written (`output_expires_after`), the most OpenAI
   allows, since a batch paid for may be collected weeks after it ended and an answer that
   expired first is lost though billed. A batch runs within 24 hours of its creation, which
   follows the upload at once, and nothing reads the requests after it ends.

## Consequences

- `Tuning` gains `image_detail`, `two_letter_codes` and `language_codes`; `ModelInfo` gains
  `image_detail`, `image_page_tokens` and `language_codes`, all ignored by older builds. The
  catalogue's `revision` is raised with the other providers' entries of the same audit.
- The estimate's `Workload` gains `image_pages`, filled by the engine for image files and
  regions.
- `scripts/model-watch/api.json` lists `keywords`, `detail`, `expires_after` and
  `output_expires_after` among what Kalamu sends OpenAI.
- The privacy policy says the names to spell reach OpenAI with GPT Transcribe, and when its
  batch files expire. New job's hint for the names and the guide (tasks, costs) say the same.
