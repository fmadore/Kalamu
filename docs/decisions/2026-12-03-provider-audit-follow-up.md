# 2026-12-03 · Provider audit follow-up: overload waits, SSE streaming for Gemini & OpenAI, `prompt_cache_key`, and metadata tracing

## Context

A follow-up audit of `crates/providers` against December 2026 provider documentation (after the
2026-12-02 audit in PR #341) found six remaining gaps:

1. **Overload `Retry-After` dropped.** OpenAI (`503 server_is_overloaded`) and Anthropic (`529
   overloaded_error`) may send a `Retry-After` header. `http::status_error` parsed the header
   but mapped `503 | 529` to `ProviderError::Transient(String)`, discarding the wait instead of
   holding the shared provider gate.
2. **Anthropic SSE in-stream errors skipped `SPENT_CODES` and dropped `request-id`.**
   `anthropic/stream.rs` mapped any in-stream `rate_limit_error` to `ProviderError::RateLimited`
   without checking `error.details.error_code` (such as `enforced_spend_limit_reached`), and
   `Anthropic::streamed` discarded the HTTP 200 `request-id` header before reading chunks.
3. **No structured logging in `crates/providers`.** HTTP status codes, latency, request IDs, and
   orphan batch-file deletion failures (`let _ = batch::delete_file(...)`) were silent in
   exported diagnostics.
4. **Non-streaming on Gemini and OpenAI.** Only Anthropic streamed foreground calls; Gemini and
   OpenAI remained under the 900-second total HTTP timeout, and non-streaming capped Gemini 4
   Carbon at 32,768 output tokens instead of 65,536.
5. **OpenAI lacked `prompt_cache_key`**, and `gemini/batch.rs::fits_inline` base64-encoded every
   file twice when checking the 20 MB inline limit.
6. **Stale metadata.** `gemini-3.1-pro-preview`'s `successor` still pointed to deprecated
   `gemini-4-argon` instead of `gemini-4-neon`, and `mistral/batch.rs` noted no expiry for batch
   results whereas Mistral retains batch results for 24 hours and uploaded files for 30 days.

## Decision

- **`503 | 529` with `Retry-After` become `ProviderError::RateLimited`.** Without `Retry-After`,
  they remain `ProviderError::Transient`. This holds the shared `Gate` across concurrent calls
  without altering `ProviderError::Transient`.
- **Shared SSE transport (`http::receive_streamed` + `SseCollector`).** Anthropic, Gemini
  (`:streamGenerateContent?alt=sse`), and OpenAI (`/v1/responses` with `stream: true`, foreground
  only) share one 10-minute idle / 4-hour total streaming loop that captures the HTTP response's
  `request-id` for any mid-stream error and falls back to reading a whole JSON body when a proxy
  or test server does not stream. `anthropic/stream.rs` now checks `http::account_spent` on
  in-stream `error` events.
- **Metadata-only `tracing` in `crates/providers`.** `http.rs` logs provider, HTTP status,
  elapsed milliseconds, request ID, `x-should-retry`, and `retry_after` at `debug` (never keys,
  URLs with query strings, prompts, or bodies), and `mistral/batch.rs` / `openai/batch.rs` log
  `tracing::warn!` if orphan batch-file deletion fails.
- **Shared `analysis::prompt_cache_key`** sent on both Mistral Chat and OpenAI Responses calls.
- **`gemini/batch.rs::fits_inline`** checks analytical lower/upper byte bounds before encoding,
  avoiding double base64 encoding for batches away from the 20 MB boundary.
- **`catalog.json` revision 5:** raises `gemini-4-carbon`'s `max_output_tokens` to 65,536 and
  points `gemini-3.1-pro-preview`'s `successor` directly to `gemini-4-neon`.
- **`scripts/model-watch/api.json`** tracks `streamGenerateContent` for Gemini and
  `prompt_cache_key` + `stream` for OpenAI.
- **Rate-limit headroom tracing (`http.rs`).** `Heard` now parses remaining request and token
  headroom headers (`anthropic-ratelimit-*`, `x-ratelimit-remaining-*`, `x-ratelimit-remaining`),
  logs them at `debug`, and warns when remaining headroom hits `0`.
- **Mistral Embed call budget (`Embedder::call_chars`).** Added an optional per-call character
  budget on `Embedder` (default `None`), used by `engine/src/meaning/run.rs::pack_batches`.
  `Mistral` now allows up to 16 texts per call within an 8,000-character total budget (keeping
  total tokens below 16,384 even at 2 tokens/char while cutting HTTP round-trips by 3–5× for
  typical chunks).
- **Guide updated** (`docs/guide/costs.md`, `docs/guide/fr/costs.md`) to note Mistral's 24-hour
  batch result retention window.
- **OpenAI 12-hour cache TTL in batches.** Batched `/v1/responses` requests now send
  `prompt_cache_options: { mode: "explicit", ttl: "12h" }` (recorded in `sent_settings`), and
  OpenAI models in `catalog.json` carry `cache_write_hour_per_mtok` at 2.5× input price so
  batch cache writes are billed accurately.
- **Anthropic refused batch pieces retried singly (`PieceState.alone`).** Added `pieces.alone`
  (migration + `PieceState.alone`), set when a `Blocked` batch answer arrives for a model with
  `refusal_fallback`. Such pieces are left `Pending`, routed outside batches on resume
  (`run/opened.rs`), and run singly after batch collection (`run.rs::run_alone_pieces`) so
  Anthropic's server-side fallback can answer them.
- **Voxtral 3 catalog descriptions** updated to reflect Mistral's published 53-language support.

## Consequences

- Overload responses with `Retry-After` now pause the provider's shared gate instead of
  immediately retrying.
- Anthropic in-stream spend-limit errors stop the job immediately with the provider's request ID.
- Long reasoning / high-output calls on Gemini and OpenAI are no longer cut off at 15 minutes,
  and Gemini 4 Carbon can write up to 65,536 tokens.
- Exported diagnostics include provider HTTP latency, status codes, request IDs, and orphan
  batch cleanup warnings without exposing any document text or secrets.
