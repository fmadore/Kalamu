# 2026-12-19 · Curated RAM-tiered offline language models on warm `llama-server` and hardware usability estimates

**Issue:** [#543](https://github.com/fmadore/Kalamu/issues/543)
**Supersedes parts of:** [2026-11-07-offline-language-models.md](2026-11-07-offline-language-models.md) (cold per-piece spawning and excluding 12B+ models)

## Context

Kalamu previously offered only two small offline language models (`Gemma 4 E2B`, 4.3 GB, and
`Gemma 4 E4B`, 6.1 GB) and spawned `llama-completion` or `llama-mtmd-cli` cold for every single
document or page image. Cold-loading 7–38 GB weights per piece is impractical on 16–64+ GB machines
(and Vulkan builds recompile shaders on each launch), while researchers with capable laptops or
workstations had to install Ollama as a separate background service to run larger open models.

Meanwhile, Kalamu already bundles and manages a loopback `llama-server` (`crates/offline/src/llama_server/`)
for offline quick decisions (`d1-2b`, `d1-omni-2b`) and multimodal embeddings (`EmbeddingGemma 2`).

## Decisions

### 1. Migrate `local-llm` onto the warm loopback `llama-server`

- `crates/offline/src/llm/` now runs every offline language model inside a single warm loopback
  `llama-server` process (`127.0.0.1`, ephemeral port, per-start `LLAMA_API_KEY`, `--offline`,
  `--no-webui`, `--no-slots`, `-np 1`, `--jinja`, `--reasoning off`, `-ngl auto --fit on`,
  `--image-max-tokens 1120`).
- Both text documents and scanned page images go through `POST /v1/chat/completions` with strict
  JSON schema decoding (`response_format: { type: "json_schema", strict: true }`) and greedy
  sampling (`temperature: 0`), unifying the previous `llama-completion` / `llama-mtmd-cli` split
  and avoiding Windows' 32K command-line length limit.
- The server stays warm across pieces of a job, unloads after 3 minutes idle (`IDLE_UNLOAD`) or
  immediately when the model is removed in Settings, and falls back from Vulkan to the processor
  through `LlamaHost::settle` if the graphics device fails.
- `.github/workflows/llama.yml` now also builds and packages `llama-server-vulkan` for Windows x64,
  Windows ARM64 and Linux x86-64 so Vulkan GPUs accelerate `local-llm` through the warm server.
- Tested on Apple Silicon (`btsam2`): macOS App Sandbox returns `EPERM` on `bind(127.0.0.1:0)`
  without `com.apple.security.network.server`; adding that entitlement enables loopback
  `llama-server` and local CLI IPC inside the Mac App Store build while binding exclusively to
  `127.0.0.1` with a per-start random bearer key.

### 2. Curated, live-tested Apache 2.0 model ladder (by computer memory)

All five models were live-tested on `btsam2` (Apple M5 Max, 128 GB unified memory, pinned
`llama-server` v1.2.0 at `-c 32768`, `--reasoning off`, `--image-max-tokens 1120`) on both
French archival structured JSON extraction and `samples/bulletin-page.jpg` multimodal analysis
with zero `<think>` leakage and exact JSON schema adherence:

| Model id | Repository (Apache 2.0, ungated) | Download | Peak RSS (`-c 32768`) | Text speed (`btsam2`) | Page speed (`btsam2`) | Recommended RAM |
| --- | --- | --- | --- | --- | --- | --- |
| `gemma-4-e2b` | `google/gemma-4-E2B-it-qat-q4_0-gguf` | 4.3 GB | 4.74 GiB | 175 tok/s | 167 tok/s | 8 GB |
| `gemma-4-e4b` | `google/gemma-4-E4B-it-qat-q4_0-gguf` | 6.1 GB | ~6.7 GiB | — | — | 8 GB (default) |
| `gemma-4-12b` | `google/gemma-4-12B-it-qat-q4_0-gguf` | 7.2 GB | 9.11 GiB | 61 tok/s | 61 tok/s | 16 GB |
| `gemma-4-26b` | `google/gemma-4-26B-A4B-it-qat-q4_0-gguf` | 15.6 GB | 16.54 GiB | 129 tok/s | 133 tok/s | 32 GB |
| `gemma-4-31b` | `google/gemma-4-31B-it-qat-q4_0-gguf` | 18.9 GB | 23.76 GiB | 26 tok/s | 26 tok/s | 32–64 GB |
| `qwen-4-35b-a3b` | `bartowski/Qwen4-35B-A3B-GGUF` (`Q4_K_M`) | 38.2 GB | 23.75 GiB (mmap) | 88 tok/s | 87 tok/s | 64 GB |

Every file is pinned by commit SHA and SHA-256. Larger tiers (`recommended_memory_gb > 8`) stay
tucked into a RAM-grouped `FindBox` picker (`LanguageModelPicker.svelte`) in **Settings › Offline
models** unless already downloaded, keeping the screen calm for laptop users.

### 3. Hardware detection & Green / Yellow / Red usability estimation

- `crates/offline/src/hardware.rs` reads total physical RAM via `sysinfo` (MIT, `apple-app-store`
  feature, no `unsafe` in Kalamu) and combines it with Apple Silicon unified memory (Metal) or the
  active Vulkan GPU's VRAM (`LlamaHost::hardware()`).
- Each offline model receives a deterministic traffic-light estimate (`good` / `tight` / `unlikely`,
  rendered in green, yellow and red with an accessible text label and plain-language reason, never
  by colour alone):
  - **Green (`good` — Comfortable):** fits comfortably within 75% of Apple Silicon unified memory,
    or within 90% of dedicated Vulkan VRAM (and 75% of RAM), or comfortably on CPU for CPU-only
    engines.
  - **Yellow (`tight` — Slow or tight):** fits in system RAM (≤ 90%), but will run partly on the
    CPU (`partial_graphics_offload`), on the CPU alone (`processor_only`), or with little RAM
    headroom (`tight_memory`).
  - **Red (`unlikely` — Too large):** exceeds 90% of physical RAM (`not_enough_memory`); downloading
    asks for explicit confirmation in both Settings and `kalamu-cli offline download` (`--yes`).

### 4. Follow-up: warm `llama-server` for offline OCR + `LightOnOCR-3 4B` and `Gemma 4 31B`

A follow-up extends the same warm loopback `llama-server` architecture to `local-ocr` (`vision/`) on CPU, Apple Silicon Metal, and Windows/Linux Vulkan (retaining `llama-mtmd-cli` for Snapdragon Adreno OpenCL, which has no server build), and adds two Apache 2.0 models verified live on `btsam2` with pinned `llama-server v1.2.0` (`--reasoning off` suppresses Qwen3.5 thinking tokens on both `LightOnOCR-3 4B` and `Soma-1X Lite`, eliminating the custom Jinja template hack for `llama-server`):

| Model id | Repository (Apache 2.0 / MIT) | Download | Peak RSS | `bulletin-page.jpg` | `dodington-1755.jpg` | Blocks |
| --- | --- | --- | --- | --- | --- | --- |
| `lightonocr-3-1b` | `prithivMLmods/LightOnOCR-3-1B-GGUF` | 1.1 GB | 2.93 GiB | 2.98 s (315 tok/s) | 3.43 s (310 tok/s) | 14 / 14 grounded |
| `lightonocr-3-4b` | `prithivMLmods/LightOnOCR-3-4B-GGUF` | 4.8 GB | 5.76 GiB | 7.12 s (98 tok/s) | 9.48 s (97 tok/s) | 14 / 14 grounded |
| `glm-ocr` | `ggml-org/GLM-OCR-GGUF` | 1.4 GB | 2.17 GiB | 1.74 s (451 tok/s) | — | plain text |
| `soma-1x-lite` | `AminiTech/Soma-1X-lite-GGUF` | 2.7 GB | 3.51 GiB | 4.83 s (194 tok/s) | 6.33 s (193 tok/s) | 16 / 11 `<block>` |

## Consequences

- Researchers with 16–64+ GB computers can run dramatically stronger offline multilingual analyses
  and scanned-page readings directly inside Kalamu with zero extra software, pinned provenance, and
  warm per-job performance.
- Researchers on 8–16 GB laptops see at a glance which models fit comfortably (green), will be slow
  or tight (yellow), or are too large (red) before downloading multi-gigabyte files.
- `docs/privacy.md` names the three newly added Hugging Face repositories with an updated effective
  date, and Settings › About credits Qwen 4 (Apache 2.0).
