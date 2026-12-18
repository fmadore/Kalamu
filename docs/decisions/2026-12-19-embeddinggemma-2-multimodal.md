# Multimodal offline search by meaning with EmbeddingGemma 2

**Date:** 19 December 2026
**Issues:** [#475](https://github.com/fmadore/Kalamu/issues/475), settles [#321](https://github.com/fmadore/Kalamu/issues/321)

## Context

Kalamu's offline search by meaning (`crates/offline/src/embed/`) downloads `embeddinggemma-2-Q8_0.gguf`
(310 MB) from `ggml-org/embeddinggemma-2-GGUF` (revision `6ea3e3a309d12a4779cfda98b8c19800d2d5da71`)
and embeds text passages and queries through `llama-embedding`. Because `llama-embedding` has no
`--mmproj` support, images, recordings and video could only be searched through transcribed or
extracted text.

Issue [#475](https://github.com/fmadore/Kalamu/issues/475) asked whether llama.cpp can embed
images, audio clips and video frames using `ggml-org`'s published projector
(`mmproj-embeddinggemma-2-Q8_0.gguf`, 554,821,056 bytes, SHA-256
`0531309472a6bc6f4b146c3736eee7795ec9db1903c25490d3c937490cef6dd8`, already present in the exact
same pinned revision `6ea3e3a309d12a4779cfda98b8c19800d2d5da71`), and whether those vectors land in
the same 768-dimension space as Kalamu's existing `llama-embedding` text vectors.

## Live trial with bundled `llama-server v1.2.0` (`build 13368`)

Tested on Apple Silicon (M5 Max, macOS 27.2, both Metal `-ngl 99` and CPU-only `-ngl 0`) with
Kalamu's bundled `llama-server 1.2.0 (build 13368, commit 7b923e6)`:

1. **Both vision and audio encoders are bundled in one projector.** Starting `llama-server` with
   `-m embeddinggemma-2-Q8_0.gguf --mmproj mmproj-embeddinggemma-2-Q8_0.gguf --embedding --pooling mean --embd-normalize 2 -c 8192 -b 2048 -ub 2048`
   loads both encoders cleanly (`GET /props` reports `modalities: {"vision": true, "video": false, "audio": true}`).
2. **Protocol for multimodal embeddings in `llama-server v1.2.0`:**
   - `llama-server` generates a per-process anti-injection `media_marker` (`<__media_…__>`) exposed
     by `GET /props`. Requests that hard-code `<__media__>` fail `mtmd_tokenize` with `number of
     media markers in text (0) does not match number of bitmaps (1)`.
   - `POST /embedding` accepts `{"content": {"prompt_string": "title: none | text: <marker>…", "multimodal_data": ["<base64>", …]}}`,
     returning a 768-dimension L2-normalised vector for images (JPEG/PNG), WAV audio clips, and
     multi-frame video sequences (`<marker><marker>…` with multiple base64 frames).
3. **Exact parity with existing `llama-embedding` text vectors:**
   - Cosine similarity between a text query embedded by Kalamu's existing `llama-embedding` CLI and
     the same query embedded by `llama-server --embedding --mmproj`:
     - **Metal (`-ngl 99`): `1.000000`**
     - **CPU (`-ngl 0`): `0.999940`**
   - Existing projects' text vectors in `vectors.sqlite` require **no re-embedding** to share the
     vector space with images, audio and video.
4. **Speed, memory and cross-modal retrieval on Kalamu's samples:**

   | Modality / sample | Metal (`-ngl 99`) | CPU (`-ngl 0`) | Top-1 matching text query (cosine) |
   | --- | --- | --- | --- |
   | `samples/bulletin-page.jpg` (image) | 0.091 s | 0.172 s | French colonial Dakar 1957 bulletin (`0.8203`) |
   | `samples/dodington-1755.jpg` (manuscript + seal) | 0.205 s | — | 1755 handwritten maritime map with seal (`0.7137`) |
   | Synthetic African languages page (image) | 0.086 s | — | Hausa/Yoruba/Lingala/Wolof/Swahili text (`0.8020`) |
   | `samples/interview.wav` (audio) | 0.070 s | 0.235 s | Spoken French archival interview (`0.6735`) |
   | 2-frame video sequence (`bulletin` + `dodington`) | 0.290 s | 0.434 s | Shared 768D vector (`0.8038` against bulletin query) |
   | **Peak RSS** | **1,296 MB** | **1,520 MB** | — |

   Every sample ranked #1 for its own text query across a 4×4 cross-modal similarity matrix (with
   a clear +0.06 to +0.23 margin over non-matching queries).

## Decision

- **Adopt EmbeddingGemma 2 + `mmproj-embeddinggemma-2-Q8_0.gguf` via bundled `llama-server` for
  multimodal search by meaning (#475), and close #321 (Mistral Multimodal Embed) in its favour.**
  Mistral Multimodal Embed still has no GGUF/ONNX path for Kalamu's offline bundle and covers
  images alone, whereas EmbeddingGemma 2 runs inside Kalamu's already-shipped `llama-server v1.2.0`
  on Windows, macOS and Linux, covers images, audio and video frames, and shares the exact 768D
  vector space with Kalamu's existing text search.
- **Extract shared `crates/offline/src/llama_server/`** (`server.rs`, `http.rs`) from `decide/` so
  both `d1-2B` quick decisions and `EmbeddingGemma 2` multimodal embeddings reuse one hardened
  `127.0.0.1` loopback server lifecycle (ephemeral port, per-launch bearer key,
  `LLAMA_SERVER_ROUTER_PORT=0` parent-death stdin guard, idle release, `on_remove` unload).
- **Ship in two increments:**
  1. **Increment 1 (this change):** Core `MediaEmbedItem` / `MediaEmbedRequest` + `Embedder::embed_media`,
     optional `embeddinggemma-2-media` download (`554.8 MB`, checked by SHA-256) in Settings ›
     Offline models and `kalamu-cli offline`, `LocalEmbedder::embed_media` backed by the warm
     multimodal `llama-server`, and updated documentation and privacy policy.
  2. **Increment 2 (follow-up):** `media_vectors` table in `vectors.sqlite` (leaving existing
     billed `chunks` untouched), engine preparation for project images/PDF pages, 5-minute 16 kHz
     mono WAV audio windows and sampled video frames, and the opt-in multimodal search toggle and
     modality badges in Projects › Search and `kalamu-cli projects meaning`.

## Consequences

- Downloading `embeddinggemma-2-media` is entirely optional; text-only search by meaning stays
  unchanged at 310 MB via `llama-embedding`.
- Because `llama-server` stays warm across items in a batch and unloads on idle or model removal,
  embedding a 200-photo archival folder takes ~18 seconds on Apple Silicon Metal (~35 seconds on
  CPU) with zero network traffic and zero cost.
- `docs/privacy.md` notes the optional `mmproj-embeddinggemma-2-Q8_0.gguf` download from
  `ggml-org/embeddinggemma-2-GGUF` (same pinned revision).
