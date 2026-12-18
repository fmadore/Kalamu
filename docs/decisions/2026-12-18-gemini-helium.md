# 2026-12-18 · Gemini Helium replaces Gemini 4 Hydrogen

## Context

Google released Gemini Helium (`gemini-helium`), stable, on the Gemini API and Google AI Studio
as the direct upgrade from Gemini 4 Hydrogen (`gemini-4-hydrogen`):

- **Pricing:** identical to Gemini 4 Hydrogen ($1.50 input / $7.50 output including thinking /
  $0.075 cached input per million tokens; 50% batch discount; implicit caching only, so
  `disable_cache_writes: true` continues to apply).
- **Efficiency:** Google documents matching Gemini 4 Hydrogen's intelligence at the default
  thinking level while using over 40% fewer output tokens.
- **Thinking levels:** adds `minimal` alongside `low`, `medium`, `high` (default) and `xhigh`.
  Kalamu's catalogue scale, cost model and Gemini provider already support `minimal`, so text
  extraction defaults to `minimal` thinking automatically.
- **Limits & inputs:** unified 1,048,576-token context window, 65,536-token single-segment output
  limit, 50 MB PDF limit, and the same multimodal inputs (PDF, images, audio, YouTube links, plain
  text).

## Decision

- **Add `gemini-helium`** to `crates/catalog/catalog.json` (revision 23) as `stable` / `balanced`,
  recommended and provider default for `text_extraction` and `analysis`, with
  `reasoning.levels: ["minimal", "low", "medium", "high", "xhigh"]` (default `high`) and
  `disable_cache_writes: true`.
- **Mark `gemini-4-hydrogen` replaced** with `"successor": "gemini-helium"` and clear its
  `recommended_for` / `provider_default_for` lists. `gemini-3.8-flash` (whose successor is
  `gemini-4-hydrogen`) now resolves along the successor chain to `gemini-helium`.
- **Keep `gemini-4-hydrogen` in the catalogue** so existing jobs, comparisons and saved pipelines
  retain its name, pricing and settings while pointing to `gemini-helium`.
- **Live check & `page_thinking`:** verified `gemini-helium` against Google's live Gemini API
  through `kalamu-cli` with `thinkingLevel: "minimal"`, `store: false`, and
  `cacheControl: { "mode": "OFF" }`.
