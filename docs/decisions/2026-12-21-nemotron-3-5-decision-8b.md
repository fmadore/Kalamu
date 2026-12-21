# 2026-12-21 · NVIDIA Nemotron 3.5 Decision 8B for offline quick decisions and Ollama one-click download

**Issue:** [#549](https://github.com/fmadore/Kalamu/issues/549)

## Context

Kalamu's first offline quick-decision models (`d1-2b` and `d1-omni-2b` from Liquid AI) are 2B
models published under the non-free **LFM Open License v1.0** ($10M annual commercial revenue cap).
NVIDIA and `ggml-org` published **NVIDIA Nemotron 3.5 Decision 8B**
(`nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16`, `ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF`), an
8.5B text-only decision model speaking `/v1/systemone` natively in `llama-server` and Ollama
(v0.35.0+).

Issue #549 initially assumed the offline `llama-server` path was blocked pending a `llama.cpp`
bump. Checking upstream git history showed that `ggml-org/llama.cpp#33620` (*model : add NVIDIA
Nemotron 3.5 Decision 8B BF16 support*) merged on 11 December 2026 — five days before Kalamu's
already-pinned `llama.cpp v1.2.0` (`llama-v1.2.0-2`, build 13368, commit `7b923e6`). Live testing
on `btsam2` confirmed that Kalamu's existing `llama-server v1.2.0` runs the GGUF out of the box
(`init: decision model type: nvidia-nemotron-decision`), so no `llama.cpp` rebuild is required.

## Decisions

### 1. Ship `nemotron-3.5-decision-8b` (`Q4_K_M`) offline on `llama-server v1.2.0`

Live benchmarks on `btsam2` (Apple M5 Max, 128 GB unified memory, pinned `llama-server v1.2.0`,
`-c 8192 -b 8192 -ub 8192 -np 1 -t 8`):

| Variant / backend | Download | Start | Idle RSS | Peak RSS (6k tok) | 4-Q French archive (warm) | 6,073-tok doc | `mentions_unions` | `mentions_harvest` | `topic` (`Labour and wages`) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `Q4_K_M` (Metal) | 5.77 GB | 0.53 s | 6.60 GiB | 6.93 GiB | 0.414 s | 3.195 s | 0.99888 | 0.00165 | 0.99863 |
| `Q8_0` (Metal) | 9.03 GB | 0.52 s | 9.64 GiB | 9.97 GiB | 0.402 s | 3.075 s | 0.99882 | 0.00142 | 0.99853 |
| `Q4_K_M` (CPU `-ngl 0`) | 5.77 GB | 3.82 s | 11.12 GiB | 11.17 GiB | 6.574 s | — | 0.99881 | 0.00162 | 0.99866 |

- **`Q4_K_M` chosen over `Q8_0`**: probabilities match `Q8_0` within ~0.0002 on yes/no and choice
  questions while saving 3.26 GB of download and 3.0 GiB of RAM.
- **Pinned file**: `ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF` at commit
  `be8a762f2ec4572a4e1498fd080c122e4cdbda04`, file `NVIDIA-Nemotron-3.5-Decision-8B-Q4_K_M.gguf`
  (5,765,711,136 bytes, SHA-256
  `70d8ea741be0d1a896dac4b4dc57c750ac62a994dc919e5c47e6c72e8c0a0768`).
- **Text-only (`inputs: ["text/plain"]`, no `--mmproj`)**: `Decider` now handles single-file
  decision models without an encoder (`pair: None`) and refuses images and audio clearly before
  starting the server. `d1-2b` remains the offline `provider_default` so 8 GB laptops and
  multimodal jobs work out of the box.
- **Memory profile**: `MemoryRequirement::new(7.5, 16, true)` — green on 16 GB+ Apple Silicon and
  12 GB+ Vulkan GPUs, yellow on 8 GB GPUs / 16 GB CPU-only PCs, red (with confirmation) on 8 GB
  machines.

### 2. Verified licence (`OpenMDW-1.1`)

Although `ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF`'s auto-generated card tags `apache-2.0`,
NVIDIA's upstream checkpoint (`nvidia/NVIDIA-Nemotron-3.5-Decision-8B-BF16/LICENSE` and `NOTICE`)
is published under the **OpenMDW License Agreement, version 1.1 (OpenMDW-1.1)** — a permissive
open licence with no commercial revenue cap or output restrictions, requiring retention of the
licence and attribution notices (attributing `nvidia/Nemotron-Labs-Diffusion-8B` and
`mistralai/Ministral-3-8B-Instruct-2512-BF16`).

- Kalamu credits `Nemotron 3.5 Decision 8B (OpenMDW-1.1)` in **Settings › About**.
- The non-free `LFM Open License v1.0` notice in Settings and `kalamu-cli offline` is scoped
  explicitly to Liquid AI's `d1-2b` and `d1-omni-2b` (`decision_has_non_free_licence`); `kalamu-cli
  offline download nemotron-3.5-decision-8b` does not print the LFM restriction.

### 3. One-click Ollama suggestion (`nemotron-3.5-decision:8b`)

- Added `SuggestedTask::QuickDecision` (`quick_decision`) and `nemotron-3.5-decision:8b` to
  `crates/catalog/ollama_suggested.json` (`download_bytes: 8860081141` from the GGUF registry
  manifest; `for_memory_gb: 16`; `thinks: false`), with EN/FR labels and CLI output.
- Verified live on `btsam2` (Ollama 0.40.23, Apple Silicon MLX, 7.16 GB, 0.19 s warm on Kalamu's
  trial, 0.30 s on the 4-question French archive passage) and recorded fixtures in
  `crates/providers/tests/fixtures/own/`.

## Consequences

- Researchers with 16 GB+ machines get a 4× larger, permissively licensed (`OpenMDW-1.1`) offline
  decision model for text corpora directly inside Kalamu with zero extra software, or via one-click
  download in Ollama.
- Multimodal offline quick decisions (pictures, PDF pages, audio) continue to use `d1-2b` /
  `d1-omni-2b` (or cloud `gemini-decision-2`).
- `docs/privacy.md` adds `ggml-org/NVIDIA-Nemotron-3.5-Decision-8B-GGUF` with effective date
  21 December 2026.
