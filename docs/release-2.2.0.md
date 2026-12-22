Kalamu 2.2.0 adds **Mistral 5 Nano** (`NemoChonk-Nano-95B-A7B-Preview`) offline and for Ollama on
**bundled `llama.cpp b13598`**, adds **Claude Opus 5.6, Claude Sonnet 5.6 and Voxtral 3.1**, keeps
the **offline EmbeddingGemma 2 text search model warm** in `llama-server`, **pre-renders offline
pages ahead of the turn**, finishes the **December architecture checkpoint**, and fixes over a
dozen bugs found in the 2.1.0 review. For what 2.1.0 changed, see the
[2.1.0 release](https://github.com/fmadore/Kalamu/releases/tag/v2.1.0).

## What is new since 2.1.0

- **Mistral 5 Nano offline (96 GB workstation tier) and for Ollama, on `llama.cpp b13598`**
  ([#568](https://github.com/fmadore/Kalamu/pull/568),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-22-mistral-5-nano.md)):
  - Upgrades bundled `llama.cpp` to **`b13598`** (`llama-b13598-1`, commit `a1798ca`) across all
    eight platform/accelerator archives (Windows x64/ARM64 CPU & Vulkan, Windows ARM64 Adreno
    OpenCL, macOS Apple Silicon Metal, Linux x86-64 CPU & Vulkan).
  - Adds **`local-llm/mistral-5-nano`** (`NemoChonk-Nano-95B-A7B-Preview`, `MXFP4` +
    `mmproj-Q8_0`, ~55.2 GB from pinned `ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF`, 96 GB
    recommended unified/GPU memory) for multimodal offline analyses, tables of contents,
    corrections and translations. States the non-free **Mistral 5 Ecosystem Open-Weight License**
    with its link before download in **Settings › Offline models** and `kalamu-cli offline`.
  - Adds **`mistral-5-nano:95b-a7b`** (text-only on Ollama 0.40.25+, ~53.0 GB GGUF / 53.8 GB Apple
    Silicon MLX, 96 GB+ memory) to Ollama's one-click suggested downloads list, and preserves
    Ollama's `max` reasoning level (`low`, `high`, `max`).
- **Claude Opus 5.6, Claude Sonnet 5.6 and Voxtral 3.1**
  ([#560](https://github.com/fmadore/Kalamu/pull/560)):
  - Adds `claude-opus-5-6`, `claude-sonnet-5-6`, `voxtral-small-transcribe-3-1` and
    `voxtral-mini-transcribe-3-1` to the model catalogue (keeping earlier models for saved work and
    pointing to their successors), retries Claude `schema_enforcement_failed` with its cost counted,
    and avoids copying streamed answers at every delta.
- **Warm `llama-server` for offline text embeddings**
  ([#561](https://github.com/fmadore/Kalamu/pull/561),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-22-text-embeddings-in-the-warm-server.md)):
  - Offline **EmbeddingGemma 2** now serves text preparation and search-by-meaning questions through
    Kalamu's warm loopback `llama-server` on `127.0.0.1`, staying loaded between consecutive queries
    and sharing memory-aware eviction with the other offline engines.
- **Offline page pre-rendering and completion of the December architecture checkpoint**
  ([#561](https://github.com/fmadore/Kalamu/pull/561),
  [#562](https://github.com/fmadore/Kalamu/pull/562),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-22-the-rest-of-the-december-checkpoint.md)):
  - Offline OCR and language models prepare the next page ahead of the turn while the previous
    request is being answered.
  - Consolidates shared `llama-server` lifecycle steps across OCR, language, decision and embedding
    engines, removes unused commands, splits oversized frontend and Rust modules, and expands
    app-driven CI flows.
- **Interface polish, refreshed guide screenshots & store screenshot automation**
  ([#560](https://github.com/fmadore/Kalamu/pull/560),
  [#563](https://github.com/fmadore/Kalamu/pull/563),
  [#564](https://github.com/fmadore/Kalamu/pull/564),
  [#566](https://github.com/fmadore/Kalamu/pull/566),
  [#567](https://github.com/fmadore/Kalamu/pull/567)):
  - More vertical room for jobs in the sidebar, consistent job state naming, documents opening
    directly on results, and more compact offline model rows.
  - Refreshes English and French guide screenshots and prose for the 2.1.0+ screens and adds
    one-command Windows/macOS store screenshot capture (`npm run screenshots:store`).

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and
French, and the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective
22 December 2026) documents what each sends and keeps.

## Fixed & hardened

- **2.1.0 review bug fixes** ([#560](https://github.com/fmadore/Kalamu/pull/560)):
  - Offline chat models now time out after 10 minutes of silence rather than 10 minutes in total.
  - Document merges preserve memos and descriptions; unsaved descriptions, memos and project
    details prompt before navigating away.
  - Pseudonymisation now replaces names in scripts without spaces; wrapped BibTeX authors and
    publication years parse cleanly; long record values are read whole.
  - A refused final economy batch pauses the job instead of losing state; free/offline jobs pass
    the monthly spending ceiling; clearing unused results trims the log; Back skips deleted items;
    and Select all stays responsive on large projects.
  - CLI piped text and unreadable settings handling, same-host redirect enforcement, image decode
    limits, WebVTT/Word escaping, changed-file detection in search by meaning, and faster spending,
    project and dictionary reads.
- **`llama-server b13598` loopback port parsing** (`4aeafdf4`, caught during `v2.2.0-rc1` testing):
  accepts both `listening on http://localhost:<port>` (`b13598`) and
  `listening on http://127.0.0.1:<port>` (`1.2.0`) while still binding strictly to `127.0.0.1` and
  rejecting non-loopback addresses and port `0`.

## Download

- **Microsoft Store**: the Store copy installs without a warning, updates itself, and includes
  `kalamu-cli`:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Homebrew (macOS Apple Silicon)**: `brew install --cask fmadore/tap/kalamu`.
- **Mac App Store**: uploaded to App Store Connect from the `v2.2.0` tag.
- `Kalamu_2.2.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs (bundles `kalamu-cli`).
- `Kalamu_2.2.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops; bundles `kalamu-cli`).
- `Kalamu_2.2.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later;
  signed and notarised; bundles `kalamu-cli`). Open it and drag Kalamu to Applications.
- `Kalamu_2.2.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives; bundles `kalamu-cli`). Install it with `sudo apt install ./Kalamu_2.2.0_amd64.deb`,
  which also installs what it needs.
- `Kalamu_2.2.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_2.2.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_2.2.0_x64-symbols.zip` and `Kalamu_2.2.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp `b13598` (including `llama-server`), offline Whisper,
offline Cohere Transcribe 2 (`transcribe-helper`) and offline Tesseract, and the Windows and Linux
downloads bundle Whisper's Vulkan helper and `llama-server-vulkan`; their models, diarisation
weights and language data are downloaded from Settings when wanted. Installing 2.2.0 over 2.1.0 or
earlier keeps your jobs, settings, presets and keys.

## Known limitations

Those of [2.1.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.1.0.md#known-limitations)
still hold, with these updates:

- **Mistral 5 Nano**: offline `local-llm/mistral-5-nano` (~55.2 GB) requires a 96 GB+ unified- or
  GPU-memory workstation and carries the non-free Mistral 5 Ecosystem Open-Weight License (shown
  before download); via Ollama `0.40.25+`, `mistral-5-nano:95b-a7b` is text-only (no `vision`
  capability in Ollama yet) and requires Ollama `0.40.25` or newer.
- **Testing on 2.2.0**: `v2.2.0-rc1` caught the `llama-server b13598` `localhost:` port-parsing
  regression on Windows 11 ARM64; after fixing it (`4aeafdf4`), `v2.2.0-rc2` was verified end-to-end
  on **Windows 11 ARM64** (16 GB Snapdragon: NSIS upgrade from `2.1.0`, MSIX `AppxManifest.xml`
  with `uap5:AppExecutionAlias` and `b13598` binaries, packaged `gemma-4-e2b` analysis and warm
  `embeddinggemma-2` search on `llama-server.exe b13598`, Tesseract 5 `txt`/`alto`/`page-xml`,
  Whisper Base and Cohere Transcribe 2 Nano with speaker diarisation, GLM-OCR on Adreno OpenCL,
  `.kalamu` project export, display currency, and `mistral-5-nano` red 96 GB guidance + licence
  notice), on **macOS 27.2 Apple Silicon** (128 GB Mac mini M5 Max: signed & notarised `.dmg`
  passing `stapler`, `codesign --deep --strict` and `spctl`, packaged `lightonocr-3-1b`,
  `gemma-4-e2b`, `d1-2b` `/v1/systemone`, warm `embeddinggemma-2`, live Ollama `0.40.25`
  `mistral-5-nano:95b-a7b` discovery/trial/analysis, plus live offline `NemoChonk-Nano-95B-A7B-Preview`
  text and scanned-page multimodal benchmarks at ~63 tok/s), and on the **Mac App Store sandboxed
  build** (`com.apple.security.inherit` on all 5 helpers, `Sandbox.plist` loopback entitlement,
  clean container startup and exit). All `v2.2.0-rc2` CI (8/8), App driven (3/3), and Release
  builds (Windows x64/ARM64, macOS Apple Silicon, Linux x86-64) passed.

## Included software

Builds on [the 2.1.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.1.0.md#included-software)
with:

- **llama.cpp `b13598`** (`build 13598`, commit `a1798ca`, MIT), upgrading from `v1.2.0` (`b13368`)
  with NemoChonk / Mistral 5 Nano support and Metal fixes.
- On-demand download (not bundled in the installer) for **Mistral 5 Nano**
  (`ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF`, under the non-free Mistral 5 Ecosystem
  Open-Weight License, shown before download).
