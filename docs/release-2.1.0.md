Kalamu 2.1.0 brings **multimodal offline search by meaning** with EmbeddingGemma 2, **warm
`llama-server` execution with RAM-tiered offline models and hardware usability guidance**,
**Soma-1X Lite (2B)** and **LightOnOCR-3 4B** for offline OCR, **quick decisions on audio, video,
YouTube links and offline `d1-Omni-2B` / Nemotron 3.5 Decision 8B**, **concurrent desktop app +
`kalamu-cli` over a local authenticated loopback channel** (plus Microsoft Store MSIX packaging),
a **display currency option**, and the **December architecture checkpoint**. For what 2.0.0
changed, see the
[2.0.0 release](https://github.com/fmadore/Kalamu/releases/tag/v2.0.0).

## What is new since 2.0.0

- **Warm `llama-server`, RAM-tiered offline models & hardware usability guidance**
  ([#543](https://github.com/fmadore/Kalamu/issues/543),
  [#547](https://github.com/fmadore/Kalamu/pull/547),
  [#548](https://github.com/fmadore/Kalamu/pull/548),
  [#550](https://github.com/fmadore/Kalamu/pull/550)):
  - Offline OCR (`local-ocr`) and offline language models (`local-llm`) now run on Kalamu's warm
    loopback `llama-server` (staying loaded across pages and pieces, unloading when idle or when
    another model needs the memory on 8–16 GB computers), with `llama-server-vulkan` packaged on
    Windows and Linux, OpenCL fallback for GLM-OCR on Adreno GPUs, and the loopback entitlement for
    the Mac App Store sandbox.
  - Adds **LightOnOCR-3 4B** (16 GB+ OCR), **Gemma 4 12B**, **Gemma 4 26B-A4B**, **Gemma 4 31B
    dense** and **Qwen 4 35B-A3B** alongside the existing lightweight models.
  - Detects local RAM and graphics-processor memory to show green/yellow/red usability guidance per
    model in Settings and New job.
- **Offline OCR with Soma-1X Lite (2B)**
  ([#521](https://github.com/fmadore/Kalamu/issues/521),
  [#524](https://github.com/fmadore/Kalamu/pull/524)):
  adds Amini's `Soma-1X-lite` (`Q8_0` + `mmproj F16`, Apache 2.0) on bundled `llama.cpp 1.2.0` for
  African languages, historical handwriting and `<block>` layout extraction.
- **Multimodal local search by meaning with EmbeddingGemma 2**
  ([#475](https://github.com/fmadore/Kalamu/issues/475),
  [#525](https://github.com/fmadore/Kalamu/pull/525),
  [#528](https://github.com/fmadore/Kalamu/pull/528)):
  optional 555 MB `mmproj-embeddinggemma-2-Q8_0.gguf` projector run through bundled `llama-server`
  (API key passed through `LLAMA_API_KEY`), additive `media_vectors` table, and opt-in UI & CLI
  (`--media`) semantic search across images, PDF pages, audio and video.
- **Quick decisions on recordings, video files, YouTube links & new offline decision models**
  ([#494](https://github.com/fmadore/Kalamu/issues/494),
  [#545](https://github.com/fmadore/Kalamu/pull/545),
  [#549](https://github.com/fmadore/Kalamu/issues/549),
  [#555](https://github.com/fmadore/Kalamu/pull/555)):
  - **Gemini Decision 2** now scores audio windows (up to 20 min), inline video files (up to
    50 MB) and YouTube links (*Read a YouTube video* › *Closed questions*).
  - **Offline `d1-Omni-2B`** adds local audio quick decisions (4-minute pieces, LFM Open License
    v1.0).
  - **NVIDIA Nemotron 3.5 Decision 8B** (`nemotron-3.5-decision-8b`, `Q4_K_M`, 5.8 GB, text-only,
    permissive OpenMDW-1.1 licence, 16 GB+ tier) runs locally on bundled `llama-server 1.2.0` and
    is suggested as `nemotron-3.5-decision:8b` for one-click Ollama download.
- **`kalamu-cli` beside the open app, remaining parity gaps & Microsoft Store packaging**
  ([#345](https://github.com/fmadore/Kalamu/issues/345),
  [#539](https://github.com/fmadore/Kalamu/pull/539),
  [#540](https://github.com/fmadore/Kalamu/pull/540),
  [#541](https://github.com/fmadore/Kalamu/pull/541),
  [#557](https://github.com/fmadore/Kalamu/pull/557)):
  - When Kalamu is open on the same data folder, `kalamu-cli` delegates over an authenticated
    loopback channel described by `kalamu-ipc.json` (mode `0600` on macOS/Linux; protected
    user-only NTFS DACL on Windows) so jobs, settings, keys, servers and offline models stay live
    in the window; when Kalamu is closed (or ended abruptly), `kalamu-cli` clears any stale
    endpoint file and runs standalone.
  - Closes the remaining parity gaps: `run --pipeline-file`, `run --units`, `run
    --as-one-document` with page labels, and all remaining New job set-up options.
  - Packages `kalamu-cli.exe` in the Microsoft Store MSIX bundle via `uap5:AppExecutionAlias`.
- **Display currency option**
  ([#556](https://github.com/fmadore/Kalamu/pull/556)):
  choose **USD**, **EUR**, **GBP**, **CAD**, **CHF** or **AUD** in **Settings › General** (and via
  `kalamu-cli settings set currency`) to display estimated and recorded costs in your preferred
  currency across the interface and model catalogue (with explicit approximate rates and USD
  preserved in the ledger and CLI output).
- **Cloud & own-server audio transcription hardening and wider video support**
  ([#466](https://github.com/fmadore/Kalamu/issues/466),
  [#536](https://github.com/fmadore/Kalamu/pull/536),
  [#538](https://github.com/fmadore/Kalamu/pull/538)):
  repetition-loop rejection, missing-speaker / empty-transcript / bad-timestamp quality warnings in
  Review and `kalamu-cli`, full regional BCP-47 language variants, Gemini Transcribe 1 Files API
  upload (+ immediate delete) for > 15-minute pieces, and bundled FFmpeg fallback for audio
  extraction across `.mov`, `.webm`, `.mkv`, `.avi`, `.mpeg` and `.mpg`.
- **Clearer first jobs, input checks & Mac App Store compliance**
  ([#480](https://github.com/fmadore/Kalamu/issues/480),
  [#527](https://github.com/fmadore/Kalamu/pull/527),
  [#526](https://github.com/fmadore/Kalamu/pull/526),
  [#553](https://github.com/fmadore/Kalamu/pull/553),
  [#554](https://github.com/fmadore/Kalamu/pull/554)):
  warns when a PDF text layer looks unreadable, allows comparisons to start after an earlier own
  server was removed, refines first-job guidance, project actions and keyboard navigation, and
  hides external "Get a key" links in the Mac App Store sandbox build.

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and
French, and the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective
21 December 2026) documents what each sends and keeps.

## Fixed & hardened

- **Offline and own-server combining model for Table of Contents**
  ([#558](https://github.com/fmadore/Kalamu/pull/558)):
  choosing an offline language model (such as `local-llm/gemma-4-e2b`) or an own-server model for a
  table of contents now uses that same model for the combining step instead of forcing
  `gemma-4-e4b` and pausing with `not_downloaded`.
- **Consent-refused auto-resume notice**
  ([#551](https://github.com/fmadore/Kalamu/issues/551),
  [#557](https://github.com/fmadore/Kalamu/pull/557)):
  when a job paused for a lost connection cannot auto-resume because provider consent was
  withdrawn, both the job detail screen and `kalamu-cli jobs` / `status` now surface the hold
  reason explicitly.
- **December architecture checkpoint**
  ([#552](https://github.com/fmadore/Kalamu/pull/552),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-20-checkpoint-before-the-next-release.md)):
  - Dedicated read-only SQLite connection for list and count queries so UI screens stay responsive
    while 100-page jobs write results.
  - Persistent SHA-256 verification cache (`verified.json`) for downloaded offline models (hashed
    when installed or modified rather than on every session, while still refusing tampered files).
  - Unified Rust model-choice, readiness and workflow-starter rules (`kalamu_catalog::choice`,
    `kalamu_engine::starts`, [#498](https://github.com/fmadore/Kalamu/issues/498),
    [#544](https://github.com/fmadore/Kalamu/pull/544)) shared by New job, dialogs and
    `kalamu-cli`.
  - Shared warm `llama-server` slot management across OCR, LLM, decisions and multimodal
    embeddings, shared transcription slot across Whisper and Cohere Transcribe 2, and clean
    interruption/resume recovery after abrupt shutdown.

## Download

- **Microsoft Store**: the Store copy installs without a warning, updates itself, and now includes
  `kalamu-cli`:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Homebrew (macOS Apple Silicon)**: `brew install --cask fmadore/tap/kalamu`.
- **Mac App Store**: submitted to App Store Connect for review.
- `Kalamu_2.1.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs (bundles `kalamu-cli`).
- `Kalamu_2.1.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops; bundles `kalamu-cli`).
- `Kalamu_2.1.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later;
  signed and notarised; bundles `kalamu-cli`). Open it and drag Kalamu to Applications.
- `Kalamu_2.1.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives; bundles `kalamu-cli`). Install it with `sudo apt install ./Kalamu_2.1.0_amd64.deb`,
  which also installs what it needs.
- `Kalamu_2.1.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_2.1.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_2.1.0_x64-symbols.zip` and `Kalamu_2.1.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp 1.2.0 (including `llama-server`), offline Whisper, offline
Cohere Transcribe 2 (`transcribe-helper`) and offline Tesseract, and the Windows and Linux
downloads bundle Whisper's Vulkan helper and `llama-server-vulkan`; their models, diarisation
weights and language data are downloaded from Settings when wanted. Installing 2.1.0 over 2.0.0 or
1.16.0 keeps your jobs, settings, presets and keys (an additive `media_vectors` table is created
for multimodal search by meaning, with a safety copy made first).

## Known limitations

Those of [2.0.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.0.0.md#known-limitations)
still hold, with these updates:

- **Quick decisions**: now also cover audio, inline video and YouTube links (Gemini Decision 2) and
  local audio (`d1-Omni-2B`); `d1-2B` and `d1-Omni-2B` remain marked as previews.
- **`kalamu-cli`**: now also bundled in the Microsoft Store MSIX package via
  `uap5:AppExecutionAlias`; not bundled in the Linux AppImage or Mac App Store sandbox build.
- **Testing on 2.1.0**: `v2.1.0-rc1` and `v2.1.0-rc2` were tested end-to-end on Windows 11 ARM64
  (16 GB Snapdragon: NSIS upgrade from `1.16.0`, all 18 historical SQLite fixtures `1.0.0`–`2.0.0`,
  live GUI IPC + Windows NTFS DACL + hard-kill recovery, 60-page interrupt/resume, 100-page
  concurrent-read responsiveness, 16 GB two-warm-model workflow handoff, consent withdrawal, local
  Ollama, all packaged offline engines, and live cloud fast + economy batch runs across Gemini,
  OpenAI, Anthropic and Mistral) and on macOS 27.2 Apple Silicon (128 GB Mac mini: signed &
  notarised `.dmg`, live GUI IPC with `0600` permissions + `SIGKILL` recovery, all 12 offline
  models on Metal including Soma-1X Lite, LightOnOCR-3 4B, `d1-2B`, `d1-Omni-2B`, Nemotron 3.5
  Decision 8B, multimodal EmbeddingGemma 2, `gemma-4-e2b` Table of Contents, and local Ollama). All
  Windows (`x64`, `arm64`), macOS and Linux builds, CI Rust tests, WebKit UI tests and `App driven`
  flows passed on `v2.1.0-rc2`. No clean-machine Linux GPU pass was held on 2.1.0.

## Included software

Builds on [the 2.0.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-2.0.0.md#included-software)
with on-demand downloads (not bundled in the installer) for **Amini `Soma-1X-lite`** (Apache 2.0),
**LightOnOCR-3 4B**, **Gemma 4 12B / 26B-A4B / 31B**, **Qwen 4 35B-A3B**, **EmbeddingGemma 2
multimodal projector**, **Liquid AI `d1-Omni-2B`** (LFM Open License v1.0, shown before download)
and **NVIDIA `nemotron-3.5-decision-8b`** (OpenMDW-1.1).
