# 2026-12-11 · Gemini 4 prompt-cache writes opted out

## Context

On 11 December 2026, Google announced that starting **12 January 2027**, automatic prompt
caching on all **Gemini 4** models (`gemini-4-hydrogen`, `gemini-4-neon`, `gemini-4-carbon`,
`gemini-4-argon`) will bill cache writes at **1.25×** the base input rate (with a 5-minute TTL
and a 95% read discount). Earlier models (Gemini 3.x) are unchanged.

Automatic caching remains on by default, and Google explicitly warns that single-turn or
unique-prompt workloads that rarely repeat context will pay 1.25× on cacheable input tokens
unless cache writes are turned off with `"cacheControl": { "mode": "OFF" }` in the
`generateContent` request body. Google states that this setting can be sent ahead of time and
will take effect on 12 January 2027.

Unlike Claude (where a `cache_control` breakpoint sits on the system prompt alone) and OpenAI
(where `prompt_cache_options: { mode: "explicit" }` caches only up to the developer-message
breakpoint, adopted in 1.3.0), Gemini's `generateContent` API has no per-block breakpoint for
automatic caching. Every Kalamu call is single-turn and carries a unique page, document,
recording or video alongside a short system prompt (typically 200–1,250 tokens), so automatic
cache writes would bill each unique input at 1.25× with little or no cache reuse — even less so
in economy (batch) mode, where jobs run asynchronously over up to 24 hours.

## Decisions

- **A catalogue flag, `disable_cache_writes`**, optional boolean on `ModelInfo` and carried into
  `Tuning`, set to `true` on the four Gemini 4 models (`gemini-4-hydrogen`, `gemini-4-carbon`,
  `gemini-4-neon`, `gemini-4-argon`). Revision 13 of `crates/catalog/catalog.json`. Older
  releases ignore the unknown field.
- **No model-name matching in `Gemini`.** When `request.tuning.disable_cache_writes` is set,
  `Gemini::body` includes `"cacheControl": { "mode": "OFF" }` (covering both
  `streamGenerateContent` and `batchGenerateContent`, which reuses `Gemini::body`), and
  `Gemini::settings` records `cacheControl.mode = "OFF"` for provenance. Earlier Gemini models
  (3.x) and speech-to-text models (`accepts_prompt: false`) are untouched.
- **Model-watch updated.** `scripts/model-watch/api.json` adds `cacheControl` to Gemini's
  `sends` list and `prompt caching` to its `words` list so future changelog notes on Gemini
  caching are flagged automatically.

## Consequences

- From the next release on, Gemini 4 calls stay at the 1.0× base input rate when paid cache
  writes start on 12 January 2027, keeping Kalamu's cost estimates and spending ledger accurate
  without adding a 25% surcharge on unique inputs.
- **Live confirmation pending.** `cacheControl: { "mode": "OFF" }` has not yet been run against
  the live Gemini API (`streamGenerateContent` and `batchGenerateContent`); the next manual run
  of the live check before 12 January 2027 should verify that Google accepts the field on both
  endpoints without error.
- See also [2026-10-27 · Economy mode (batches) and prompt caching](2026-10-27-economy-mode-and-prompt-caching.md).
