# 2026-12-22 · Mistral 5 Nano (NemoChonk 95B-A7B) offline and for Ollama

## Context

Mistral AI published **Mistral 5 Nano** (`mistralai/NemoChonk-Nano-95B-A7B-Preview`), a 95.2B
total / 6.7B active parameter multimodal mixture-of-experts reasoning model with a 1M-token
context window, alongside `ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF` (native MXFP4 routed
experts + Q8_0 other weights + Q8_0 vision projector) and Ollama's `mistral-5-nano:95b-a7b`.

Kalamu's previously pinned `llama.cpp v1.2.0` (`b13368`, 16 December 2026) predated NemoChonk
support (`ggml-org/llama.cpp#35028` merged 17 December 2026, followed by `#35052` MTP, `#35206`
recurrent rollback, and Metal fixes `#33989`, `#35121`, `#34426`). Ollama added NemoChonk support
in `v0.40.25` (19 December 2026).

## Live benchmarks on `btsam2` (Apple M5 Max, 128 GB unified memory)

### 1. Offline `llama-server b13598` (commit `a1798ca`, Metal)

Tested with Kalamu's exact `local-llm` arguments (`-c 32768 -b 2048 -ub 2048 -np 1 -t 8 -ngl auto
--fit on --reasoning off --image-max-tokens 1120 --no-warmup --offline --no-webui --no-slots`) on
both French archival structured JSON extraction and `samples/bulletin-page.jpg`:

| Model / files | Download | Start | Idle RSS | Peak RSS (`-c 32768`) | Text analysis | Page analysis (`bulletin-page.jpg`) |
| --- | --- | --- | --- | --- | --- | --- |
| `NemoChonk-Nano-95B-A7B-Preview-MXFP4.gguf` + `mmproj-NemoChonk-Nano-95B-A7B-Preview-Q8_0.gguf` | 55.2 GB | 14.22 s | 51.60 GiB | 51.91 GiB | 3.69 s (63.1 tok/s, 378.6 tok/s prompt) | 6.90 s (62.5 tok/s, 586.2 tok/s prompt) |

- Even with `--reasoning off`, NemoChonk keeps brief low-effort reasoning cleanly isolated in
  `delta.reasoning_content` with zero `<think>` / `[THINK]` leakage into `delta.content`, and
  honours strict `json_schema` decoding on both text documents and scanned pages.
- On `samples/bulletin-page.jpg`, it accurately read the masthead, date (`3 mai 1957`), and every
  named institution and town (`Mission catholique`, `Union culturelle musulmane`, `Bamako`,
  `Kayes`, `Ségou`, `Mopti`).

### 2. Ollama `0.40.25` (Apple Silicon MLX, `mistral-5-nano:95b-a7b`)

- Upgraded `btsam2` from Ollama `0.40.23` to `0.40.25` and pulled `mistral-5-nano:95b-a7b`
  (53.0 GB GGUF registry manifest / 53.8 GB MLX safetensors on Apple Silicon; 54.2 GB in GPU
  memory per `/api/ps`).
- `/api/show` reports `"capabilities": ["completion", "tools", "thinking"]` (**no `vision`** yet
  in Ollama 0.40.25), `"requires": "0.40.25"`, `nemochonk.context_length: 1048576`, and
  `"thinking": { "values": ["low", true, "high", "max"], "default": "high" }`.
- Passed Kalamu's form-extraction trial (`Bamako`, `1957`) and French archival JSON schema at
  `think: "low"` (68.2 tok/s).
- Live inspection caught a gap in `crates/catalog/src/own/thinking.rs`: `NAMED` omitted `"max"`
  even though `REASONING_SCALE` in `model.rs` and `cost.rs` already support it. Adding `"max"`
  lets Kalamu expose all three levels (`low`, `high`, `max`), starting at `low`.

## Decisions

1. **Bump `.github/workflows/llama.yml` to `llama.cpp b13598`** (`commit a1798ca`, SHA-256
   `b4bcbaa285e4c337814d0f836705d652a6bacae4f749ae99dd51b286b2308c89`) so all bundled builds carry
   NemoChonk support and Metal fixes once CI publishes and pins `scripts/llama.json`.
2. **Add `local-llm/mistral-5-nano` (`MXFP4` + `mmproj-Q8_0`)**:
   - Pinned at `ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF` commit
     `f3fb9c7ea5b4f026692ac12c81666e7692a6ed2b`:
     - `NemoChonk-Nano-95B-A7B-Preview-MXFP4.gguf` (53,382,640,032 bytes, SHA-256
       `ddd9c24d20d8d7b0d7c0a0f20a57f547eb09296ad45817645e0c3a2baa1d6347`)
     - `mmproj-NemoChonk-Nano-95B-A7B-Preview-Q8_0.gguf` (1,827,190,752 bytes, SHA-256
       `8684b6ce25ab0206fb4fdcf61d491ad9ae9d685c5f0282b580aee67778061345`)
   - Memory profile: `MemoryRequirement::new(55.0, 96, true)` — green on 96–128 GB Apple Silicon /
     high-VRAM workstations, yellow (tight) on 64 GB machines, red (with confirmation) on ≤32 GB
     machines. Sits in the 96 GB+ tier of `LanguageModelPicker.svelte`.
3. **Non-free licence notice (`Mistral 5 Ecosystem Open-Weight License`)**:
   - Upstream uses a modified MIT licence requiring a commercial licence for Model-as-a-Service
     businesses or organisations (with affiliates) exceeding $1 billion in annual revenue.
   - Following Kalamu's policy for non-free offline models (`d1-2b`), Kalamu never distributes the
     weights and surfaces the licence name, link, and plain-language summary in Settings › Offline
     models (`llm_licence`), `kalamu-cli offline`, and `kalamu-cli offline download mistral-5-nano`,
     plus Settings › About credits.
4. **Add `mistral-5-nano:95b-a7b` to `ollama_suggested.json`**:
   - `tasks: ["analyse"]` (text-only in Ollama 0.40.25), `download_bytes: 53016193764`,
     `for_memory_gb: 96`, `thinks: true`.
   - Recorded live Ollama 0.40.25 fixtures (`ollama_tags_mistral_5_nano.json`,
     `ollama_show_mistral_5_nano.json`) and added `"max"` to `crates/catalog/src/own/thinking.rs`.

## Consequences

- Researchers with 96–128 GB workstations can run Mistral 5 Nano (multimodal offline via
  `llama-server`, or text-only via one-click Ollama download) with pinned provenance and hardware
  usability guidance.
- Merging requires `.github/workflows/llama.yml` to finish building and pinning `llama.cpp b13598`
  into `scripts/llama.json` so release binaries carry NemoChonk support.
- `docs/privacy.md` lists `ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF` (effective date
  22 December 2026).
