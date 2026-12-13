# 2026-12-13 · OpenAI-style local servers tested live

## Context

Three OpenAI-style local servers remained untested against live software
([#456](https://github.com/fmadore/Kalamu/issues/456) `llama-server`,
[#455](https://github.com/fmadore/Kalamu/issues/455) LM Studio,
[#454](https://github.com/fmadore/Kalamu/issues/454) Unsloth Studio). All three were installed
and tested live on 13 December 2026 on Windows 11 ARM64 (Snapdragon X Elite, 16 GB, on CPU because
of the Adreno X1-85 Vulkan driver issue on Gemma 4):

- **`llama-server` (`b13171`)**: single-model (`-np auto` and `-np 2`), router mode
  (`--models-preset`), `--api-key`, text/vision/JSON-schema trials, real page extraction and
  analysis, and overflow with `--context-shift` off and on.
- **LM Studio (`0.4.30+2`)**: unloaded and loaded models, JIT loading, `/v1/models` and
  `/api/v1/models`, text/vision/JSON-schema trials, real jobs, and overflow at `4096` tokens.
- **Unsloth Studio (`0.1.934-beta`)**: `--model` + `--mmproj`, auth enabled (`401`), `/v1/models`,
  bare `/models`, `/v1/props`, `/props`, trials, real jobs, unloaded model `404` error, and
  overflow at `8192` tokens.

## Empirical findings

1. **`GET /models` without `/chat/completions` (Unsloth Studio):** Unsloth Studio answers HTTP 200
   on both `GET /models` and `GET /v1/models`, while serving `POST /v1/chat/completions` only
   (`POST /chat/completions` returns 404). Probing `{address}/models` before `{address}/v1/models`
   stored the bare root address and broke all chat requests on Unsloth Studio.
2. **No silent context cuts on any of the three servers:** All three return HTTP 400 when input +
   image exceeds context (`exceed_context_size_error` on `llama-server` and LM Studio,
   `context_length_exceeded` on Unsloth Studio). `own::failure::overflows()` already matches all
   three. LM Studio's native `/api/v1/chat` endpoint is not needed.
3. **Router mode autoload hazard (`llama-server`):** Calling `GET /props?model=<id>` on an
   unloaded model autoloads it. Running context and loaded state are already available from
   `GET /v1/models` (`meta.n_ctx`, `status.value`, `status.args`) and single-model `GET /props`
   (`default_generation_settings.n_ctx`, `modalities`, `model_ftype`).
4. **Unsloth Studio context and modalities:** `/v1/models` puts the *running* context in
   `context_length` (`8192`) and the *training* maximum in `max_context_length` /
   `native_context_length` (`131072`), while omitting `architecture.input_modalities` (which bare
   `GET /props` provides for the loaded model).
5. **LM Studio richer model list:** `GET /api/v1/models` uses `key == id` and adds `type` (`llm`,
   `embedding`, etc.), `capabilities.vision`, `max_context_length`, `loaded_instances` (including
   running `config.context_length`), `quantization.name`, `params_string`, and `size_bytes`.

## Decision

- **Keep all three under `Dialect::OpenAi` with zero brand detection.** Every improvement reads
  response structure (`meta`, `status`, `max_context_length`, `loaded`, `models[]` on
  `/api/v1/models`, single-model `/props`), never server brand or `owned_by`.
- **Probe `/v1/models` before `/models`** when the typed address does not already end in `/v1`,
  falling back to `/models` so root-only servers continue to work.
- **Run best-effort enrichment (`GET /api/v1/models` and `GET /props`)** during discovery after
  `/models` succeeds, ignoring missing endpoints or router `role: "router"` responses, and never
  calling `/props?model=<id>` on unloaded models.
- **Add `loaded: Option<bool>` to `FoundModel` and `FoundServerModel`**, shown as *loaded* /
  *not loaded* (*chargé* / *non chargé*) when known, while keeping unloaded models tickable.
- **Keep OpenAI-style embedding models under `Apart::Embeddings`** (`Not offered for work`):
  search by meaning remains Ollama-only until an OpenAI-style `Embedder` is added.
- **Enrich OpenAI-style `ModelIdentity`** best-effort from `/api/v1/models` and `/meta/ftype` /
  `/quant` when present, for `provenance.json`.
- **CI strategy:** Add sanitized recorded HTTP fixtures for all three servers to the always-on
  `wiremock` suite in `crates/providers`, plus an optional monthly / manual GitHub Actions
  workflow ([`llama-server-live.yml`](../../.github/workflows/llama-server-live.yml)) running
  `crates/providers/tests/llama_server_live.rs` against upstream `llama-server` (single-model and
  router mode) to catch protocol drift without slowing down normal PRs; do not add fragile
  GUI/Electron installs (LM Studio, Unsloth Studio) to CI.

## Consequences

- `llama-server` (single-model and router), LM Studio, and Unsloth Studio work out of the box via
  *Add a server* without picking a server kind.
- Tests: unit tests in `discover.rs`, `identity.rs`, `draft_tests.rs`, `src/lib/servers.test.ts`,
  recorded `wiremock` integration tests in `crates/providers/tests/own.rs`, and the optional live
  `llama-server` drift check in `crates/providers/tests/llama_server_live.rs`.
