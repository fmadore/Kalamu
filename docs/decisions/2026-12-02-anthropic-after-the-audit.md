# 2026-12-02 · Claude after the audit: fallbacks for Fable, 128 MB, prices by attempt and length, the hour's cache in batches, streamed answers

## Context

The audit of the four providers' modules on 2 December
([release notes watched](2026-12-02-api-release-notes-watched.md)) found seven things in
`providers/anthropic.rs` that had fallen behind Anthropic's documentation (API version
`2026-10-21`, beta `server-side-fallback-2026-07-01`):

1. The refusals page now lists Claude Fable 5.2 and 5.1 with `fallbacks: "default"`. The
   [model abilities decision](2026-11-10-model-abilities.md) had left Fable without, as before.
   Haiku 5.5 still has no server-side fallback.
2. The request limit rose from 32 MB to 128 MB (release notes, 28 October 2026; PDF support
   page). `max_request_mb` decides one thing: whether consecutive pages go together in one call
   (`engine/src/group.rs`), and it compared the PDF's raw size, not what is sent: base64, a third
   larger, with the instructions.
3. Claude Haiku 5.5 bills a request whose prompt passes 100,000 tokens, cache reads and writes
   counted, at five times its prices ($0.50 / $2.50, $0.05 cached, $0.625 to write the cache),
   the answer included. The catalogue had only a note. No model had tiered prices in the
   catalogue: Gemini 3.1 Pro's 200,000 and GPT-6.2's 272,000 tokens are notes too, far above
   what Kalamu sends ([GPT-6.2](2026-11-17-gpt-6-2.md)).
4. After a fallback, the cost was the requested model's prices on the top-level `usage`, which
   counts only the attempt that wrote the message. `usage.iterations` lists every attempt with
   its model; each is billed at its own model's prices, a refusal before any output only in the
   categories Anthropic bills (`bio`, `frontier_llm`, `reasoning_extraction` as of September
   2026), one that wrote output always.
5. In a batch, a refusal comes back `succeeded` with `stop_reason: "refusal"`, and a batch
   refuses `fallbacks`. Anthropic advises sending such requests again outside the batch.
6. The [economy decision](2026-10-27-economy-mode-and-prompt-caching.md) declined the hour's
   cache: one write price in the catalogue. A batch's requests run in any order over hours, so a
   cache written for five minutes is rarely read; Anthropic advises `ttl: "1h"` in batches.
7. Requests asked up to 128,000 tokens without streaming, under the client's 900-second limit
   on the whole request. Anthropic advises streaming beyond about 16,000 tokens of output.

## Decision

- **Fable 5.2 and 5.1 get `refusal_fallback: true`** in the catalogue; nothing else changes:
  the provider reads the ability, not the name. Haiku stays without.
- **`max_request_mb: 128` on the five Claude models**, and the group's check weighs the request
  as sent (`request_bytes`: base64 plus the instructions plus 16 KB). The check applies to every
  provider, which also sends files as base64: a group that passed before by the raw size but not
  as sent is now read page by page, as the provider would have refused it.
- **Prices for a long prompt.** `Pricing` gains `long_prompt` (a threshold in prompt tokens,
  cache counted, and the prices past it) and `Pricing::rates` chooses them per request. The
  recorded cost uses the call's own input tokens. The estimate uses the largest or average call
  of each kind of work: a page of small print with the instructions, a document of average
  length in an analysis, a part of average length; pages and corrections never come near
  100,000 tokens, so only long analyses change. Haiku 5.5 was the only model given one until
  24 December: an analysis sends a whole document, so it can reach OpenAI's 272,000 tokens and
  Gemini 3.1 Pro's 200,000, whose prices a note alone gave
  ([#580](https://github.com/fmadore/Kalamu/issues/580)). A test now refuses such a note without
  its prices.
- **Each attempt priced at its own model.** `Usage` gains `attempts` (the model and usage of
  each billed attempt, when the provider ran several) and `cache_write_hour_tokens`.
  `Catalog::actual_cost` prices each attempt at its model's prices, or at the requested model's
  when the catalogue lacks it (Claude Opus 5 and Opus 4.8, fallback targets Kalamu does not
  list: the requested model is the dearer, so the cost errs high). The provider reads
  `usage.iterations`, matches each refused attempt to its `fallback` block's
  `trigger.category`, and keeps only the billed attempts; a refusal without fallback that wrote
  nothing in an unbilled category (`cyber`, `general_harms`, none) now costs nothing. A
  category this build does not know counts as billed. The engine needed no change: it already
  hands the call's usage to `actual_cost`, and the ledger adds the tokens of every attempt.
- **The hour's cache in batches.** A batched request's system block carries
  `cache_control: {type: "ephemeral", ttl: "1h"}`, and the record of its settings says so
  (`system.*.cache_control.ttl`). `Pricing` gains `cache_write_hour_per_mtok` (twice the input
  price on every Claude model: $16, $20, $8, $4 and $0.20; $1 past Haiku's threshold), and the
  hour's writes are read from `usage.cache_creation.ephemeral_1h_input_tokens`. A request sent
  on its own keeps five minutes: a job's pages follow one another within it. The estimate counts
  no cache, as before: it prices the instructions at the full input price on every page, which
  stays above what either cache costs.
- **Streamed answers.** A request sent on its own carries `stream: true` and
  `Accept: text/event-stream`; `anthropic/stream.rs` puts the events back together into the
  message a whole answer would have been (text blocks appended, stop reason and details, final
  usage with its iterations, the model of the last `fallback` block after a refusal mid-answer),
  so the same reading serves both. The client's 900-second limit gives way, for that request
  only, to a four-hour ceiling, and the answer fails, to be tried again, after ten minutes
  without a byte (Claude pings every few seconds while it thinks). An `error` event ends it as
  the matching error; a stream that stops before `message_stop` is a passing failure. A server
  that answers with the whole message (a buffering proxy, the tests' stand-ins) is still read.
  Batches are not streamed. `http.rs` gains `send_streamed` and `next_chunk`, which read a
  failure as every other request does.
- **Refused batch pieces are not yet sent again on their own.** See *Not done* below.

## Not done: a batch's refusals sent again with the fallback

Today a refused batch piece is charged (when billed) and marked failed; *Run again* re-sends it,
in economy mode in another batch, where it is refused again. Sending it on its own with the
fallback needs a piece to remember, across a restart, that it must not go back into a batch:

- a field on `PieceState` (`alone: bool`, a column in `pieces` with a store migration and a
  fixture), set in `engine/src/batch/collect.rs` when a `Blocked` answer comes back for a set-up
  whose model has `refusal_fallback`, with the piece put back to `Pending` rather than `Failed`;
- in `engine/src/run.rs` and `run/opened.rs`, a pending piece with `alone` sent through the
  ordinary call (`send_unit`) even in economy mode, after the batches are collected, so the
  run's existing resume covers it: a restart finds it pending and alone, and sends it singly;
- tests in `engine/src/tests/batch.rs`: a refused piece is sent once more alone with
  `fallbacks`, at the usual price, and not again after a restart once it is done.

It touches `core`, `store` and the engine's run, which could not be compiled in this session
(the offline crate's build fetches Leptonica from a host the session's network refuses), so it
is left as this proposal rather than half done.

## Consequences

- A Fable job whose page is declined is now usually answered, by the model Anthropic chooses for
  the refusal's category, at that model's price; provenance names it.
- Costs after a fallback, of Haiku's long prompts and of batches' cache writes are now what
  Anthropic bills, to the cent, where the catalogue knows the model that ran.
- A result stored by this version may carry `usage.attempts` and
  `usage.cache_write_hour_tokens`; older versions ignore both. The release that ships this adds
  its database to the fixtures CI migrates.
- A long answer is no longer cut off at fifteen minutes. A request that stalls is found after
  ten minutes of silence rather than at the fifteenth minute of a request that was still writing.
- The guide's *Costs and privacy* page says that Claude may answer a declined page with another
  model, each part at its own price, and that Haiku's long requests cost five times more. The
  privacy policy is unchanged: the hour's cache holds only the instructions of a batch's
  requests, which Anthropic already keeps with the batch for 29 days.
- `scripts/model-watch/api.json` names the new fields Kalamu sends and reads (`ttl`, `stream`,
  `stop_details`, `iterations`, `fallback_message`, `ephemeral_1h_input_tokens`, the stream's
  `message_delta` and `content_block_delta`).
