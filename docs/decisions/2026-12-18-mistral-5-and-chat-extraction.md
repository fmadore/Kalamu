# 2026-12-18 · Mistral 5 Nano and Flash, and prompted text extraction through Mistral chat

## Context

Issue [#516](https://github.com/fmadore/Kalamu/issues/516): Mistral AI released the **Mistral 5**
family (**Mistral 5 Nano** and **Mistral 5 Flash**), two multimodal Mixture-of-Experts reasoning
models with a 1M-token context window ($0.105 / $0.30 and $0.21 / $0.60 per million tokens,
cached input $0.0125 and $0.025, Batch API at half price). Both supersede **Mistral Small 4**
(`mistral-small-2603`, $0.15 / $0.60, 256K context) on price and capability.

The [26 October 2026 decision](2026-10-26-terra-and-mistral-chat.md) kept `Task::TextExtraction`
on Mistral OCR (`/v1/ocr`) alone because `Provider::accepted_inputs` was set per provider and
task rather than per model: sending PDF pages to a Mistral chat model via `document_url` runs
Mistral's Document QnA OCR before the model sees the page.

Live API checks run on 18 December 2026 with the maintainer's Mistral key confirmed:

- **`GET /v1/models`** lists `mistral-5-nano` (alias `mistral-5-0-nano`) and `mistral-5-flash`
  (alias `mistral-5-0-flash`), both with `max_context_length: 1048576`, `vision: true`,
  `reasoning: true`, and `completion_chat: true`. Responses return `"model": "mistral-5-nano"`
  and `"model": "mistral-5-flash"`.
- **`reasoning_effort`**: both models accept `low`, `high` and `max`, and reject `none` and
  `medium` with HTTP 400 (`supported values: ['low', 'high', 'max']`). Answers arrive as
  `[{"type": "thinking", ...}, {"type": "text", ...}]` chunks, which `mistral/chat.rs` parses
  via `chat_completions::text`.
- **Structured and plain output**: strict `json_schema` `response_format` with `prompt_cache_key`
  worked on both text and `image_url` (`samples/bulletin-page.jpg`), and plain text extraction
  without `response_format` read the scan directly.
- **PDF pages via `document_url`**: sending `samples/daily-nebraskan-1911.pdf` as `document_url`
  succeeded through Document QnA, reported `usage.prompt_document_pages: 1`, and handed the model
  OCR text containing an OCR typo (`"The Daily Hebraskan"`), confirming the model did not see the
  page image itself.
- **Batch API**: `/v1/batch/jobs` accepted batches on `/v1/chat/completions` for both
  `mistral-5-nano` and `mistral-5-flash` (verified by creating, cancelling and deleting the
  uploaded test files).

## Decision

- **Catalogue entries**: add `mistral-5-flash` (`tier: "balanced"`, `status: "preview"`,
  `max_output_tokens: 256000`) and `mistral-5-nano` (`tier: "light"`, `status: "preview"`,
  no `max_output_tokens` sent as Mistral documents none and accepts arbitrary `max_tokens`),
  both with `tasks: ["text_extraction", "analysis"]`, `inputs: ["text/plain", "application/pdf",
  "image/png", "image/jpeg", "image/webp"]`, `max_input_tokens: 1048576`, `batch_discount: 0.5`,
  and `reasoning.levels: ["low", "high", "max"]` (so `low` is suggested by default).
- **Replace Mistral Small 4**: set `successor: "mistral-5-nano"` on `mistral-small-2603` while
  keeping its entry so saved pipelines, jobs and comparisons keep resolving. `mistral-ocr-4-1`
  stays Mistral's `provider_default_for: ["text_extraction"]`, and `mistral-large-4-0` stays
  `provider_default_for: ["analysis"]`.
- **Per-model routing for `Task::TextExtraction` (superseding 2026-10-26)**: dispatch by
  `Tuning::no_prompt` (derived from the catalogue's `accepts_prompt`, never by model name) in
  `crates/providers/src/mistral.rs` and `crates/providers/src/mistral/batch.rs`. Dedicated OCR
  models (`no_prompt: true`) keep using `/v1/ocr`; multimodal chat models (`no_prompt: false`)
  route to `/v1/chat/completions` via `chat::extraction_body` (researcher's system/user prompts,
  `prompt_cache_key`, `reasoning_effort`, optional `max_tokens`, no analysis `response_format`)
  and parse answers with `chat::parse`. Batch polling reads the batch's `endpoint` (falling back
  to response shape when absent) to choose `chat::parse` vs `Mistral::parse_ocr`.
- **Render PDF pages to images for Mistral chat text extraction**: add a defaulted
  `Provider::accepted_inputs_for(&self, task: Task, tuning: &Tuning)` method in `kalamu-core`
  (used by `engine::piece::accepted_inputs` and `engine::group::pages_cap`). For
  `Task::TextExtraction` when `!tuning.no_prompt`, `Mistral` accepts only image MIME types
  (`image/png`, `image/jpeg`, `image/webp`), so `kalamu-media` renders each PDF page to PNG
  before sending it as `image_url`. This lets Mistral 5's vision encoder read handwriting and
  degraded scans directly without Document QnA OCR preprocessing, and caps grouped PDF pages at 1
  for Mistral chat extraction while preserving whole-PDF Document QnA for `Task::Analysis`.

## Consequences

- Researchers with a Mistral key can now choose **Mistral OCR 4.1** for fast, unprompted OCR with
  layout blocks, or **Mistral 5 Nano** / **Mistral 5 Flash** for prompt-guided transcription of
  handwriting, tables and degraded scans across both live and economy (batch) modes, as well as
  for Analysis, Table of contents, Text correction and Translation.
- Copies of Kalamu older than 2.0.0 that download `catalog.json` from `main` still keep
  `mistral-ocr-4-1` as Mistral's default for text extraction, but would route a manually chosen
  `mistral-5-*` text-extraction job to `/v1/ocr` until updated to 2.0.0.
- `scripts/model-watch/mapping.json` needs no custom entries: OpenRouter (`mistralai/mistral-5-*`)
  and LiteLLM (`mistral/mistral-5-*`) match the default lookup rules, and `analysis.py` already
  recognises `mistral-5-0-nano` and `mistral-5-0-flash` via Mistral's `aliases` field.
