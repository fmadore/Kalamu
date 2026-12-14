# 2026-12-14 · Cohere Transcribe 2 as a second offline speech engine

## Context

Issue #397 asked for Cohere Transcribe 2 beside Whisper for offline transcription of recordings.
On the multilingual benchmarks carried out in Live Translation (`experiments/cohere-transcribe/`),
Cohere Transcribe 2 Nano (528 MB, Q8_0) reaches lower word error rates than Whisper Large v3
Turbo in English, French and German while running roughly three times faster on a processor;
the full 2B model (1.4 GB, Q4_K_M) improves further on English, French and German and covers
fourteen languages in all.

Unlike Whisper, Cohere Transcribe 2 has three constraints that shape how Kalamu runs it:

- **Two ggml libraries cannot share one process.** `transcribe-cpp` (0.6.0, MIT) compiles its
  own ggml statically, as `whisper-rs-sys` does, and the two share 632 global symbol names.
  Linking both into the app produces silent undefined behaviour.
- **Pure silence triggers hallucinations.** Without speech detection ahead of it, Cohere
  Transcribe 2 Nano writes repeated filler sentences over silent passages.
- **No prompt, no translation, no language detection, fourteen languages.** It accepts a
  language code (or leaves it blank for its own handling of the fourteen languages it knows),
  cannot take a vocabulary prompt or translate to English, and does not report which language
  it heard. It returns 10 ms word timestamps from its cross-attention alignment.

## Decisions

### A second helper program: `helpers/transcribe-helper`

Following Live Translation's `src-tauri/transcribe-helper` and Kalamu's own `helpers/whisper-vulkan`,
`helpers/transcribe-helper` is a workspace binary outside `crates/` that links `transcribe-cpp`
0.6.0 (CPU-only, `default-features = false`, MIT) and speaks the same length-prefixed stdin/stdout
protocol as `whisper-vulkan`.

- **Shared protocol and worker.** The framing and message types (`Decode`, `RawSegment`, `Request`,
  `Response`, `Devices`) move out of `crates/offline/src/whisper/engine.rs` into
  `crates/offline/src/speech_protocol.rs` (zero `whisper-rs` dependency), which both
  `helpers/whisper-vulkan` and `helpers/transcribe-helper` include by `#[path]`. The persistent
  child-process worker moves out of `crates/offline/src/whisper/helper.rs` into
  `crates/offline/src/speech_helper.rs`, shared by Whisper's Vulkan path and Cohere Transcribe 2.
- **CPU-only everywhere.** `transcribe-cpp` builds with CMake and the system C++ compiler alone
  (no Vulkan SDK, no Metal shaders), with the same portable instruction-set flags
  (`TRANSCRIBE_CMAKE_ARGS` in `.cargo/config.toml`) as Whisper, so `crates/offline/src/cpu.rs`
  gates both engines identically. Because it needs no extra SDK, `helpers/transcribe-helper`
  stays in the workspace's default checks (`--workspace --exclude whisper-vulkan`) and ships
  beside the app on every platform: Windows (x64 and ARM64), macOS (Apple Silicon, including the
  Mac App Store build signed with `Helper.plist` sandbox inheritance), and Linux (x86-64 `.deb`
  and AppImage).
- **Why not inside `kalamu-offline`?** The 632 overlapping `ggml` symbols rule out linking
  `transcribe-cpp` into the main executable, and isolating inference in a helper also keeps a
  native crash from bringing down the app.

### Models, licences and speech detection

Two Apache 2.0 GGUF weights from Hugging Face (`handy-computer`), pinned by commit SHA and
SHA-256 checksum (matching Live Translation's `models.rs`), are kept in `data/cohere-models/`:

- **`cohere-transcribe-2-nano`** (`cohere-transcribe-2.0-nano-Q8_0.gguf`, 528 MB) — provider
  default for `audio_transcription`, tier `balanced`.
- **`cohere-transcribe-2`** (`cohere-transcribe-2.0-Q4_K_M.gguf`, 1.4 GB) — tier `most_capable`.

Because pure silence makes Nano hallucinate, `COHERE`'s `ModelSet` pairs both weights with
Silero VAD (`companion: Some(&VAD)`, 885 KB, MIT), downloaded automatically alongside the first
Cohere model even when the researcher never installs Whisper. `CohereTranscribe` reuses
`whisper/audio.rs` (2-minute silence-cut windows), `whisper/speech.rs` (Silero VAD + timestamp
remapping), and `whisper/text.rs` (`strip_replacement`, `without_loops`, `sentences`).

Inside `transcribe-helper`, the 10 ms word timestamps from `transcribe-cpp` are grouped into
sentence-level `RawSegment`s (breaking on sentence-ending punctuation or a line length cap),
falling back to a single segment covering the window when alignment places no words.

### Provider and catalogue

A new local provider `cohere-transcribe` (`Cohere Transcribe (on this computer)` /
`Cohere Transcribe (sur cet ordinateur)`) is added to `crates/catalog/catalog.json` (bumping
`revision` from 15 to 16; `latest_version` stays unchanged).

- **Capabilities**: `audio_transcription` only; `inputs: ["audio/x-pcm-s16le-16k"]`;
  `max_audio_minutes: 20`; `vocabulary: false`, `translates: false`, `speakers: false`,
  `accepts_prompt: false`; 14 languages (`en`, `fr`, `de`, `it`, `es`, `pt`, `el`, `nl`, `pl`,
  `zh`, `ja`, `ko`, `vi`, `ar`).
- **Provenance**: `request_settings` and `sent_settings` record `device: "cpu"`, `vad` /
  `vad_model`, `helper: "transcribe-helper"`, and `runtime: "transcribe-cpp-0.6.0"`.
- **Settings**: Settings › Offline models gets its own *Transcription with Cohere Transcribe 2*
  section beside Whisper, and `OfflineStatus` exposes `cohere_models` and `cohere_engine`.
  `BuiltIn` models in `OfflineModels.svelte` filter explicitly on `mod.provider === 'tesseract'`
  rather than negative filtering.
- **Privacy**: Downloads come from `huggingface.co`, which `docs/privacy.md` already names.

### Flaky memory test fixed alongside

`crates/engine/src/tests/memory.rs` previously installed a thread-local
`tracing::subscriber::set_default` subscriber, which raced with `tracing_core`'s global callsite
interest cache under parallel `cargo test` runs (causing `CI - main (ba3a27b)` to fail on
`windows-11-arm`). It now installs a single process-wide `OnceLock` fan-out subscriber at
`WARN` level and filters captured lines by the test's unique `job.id`.

## Architecture checkpoint

- **Dependencies still point inwards.** `helpers/transcribe-helper` depends on no internal crate
  and includes only `crates/offline/src/speech_protocol.rs` by `#[path]`.
  `crates/core/tests/architecture.rs` and `AGENTS.md` list it beside `whisper-vulkan`.
- **Adding a provider stays local.** `CohereTranscribe` implements `kalamu_core::Provider` in
  `crates/offline/src/cohere/mod.rs` and plugs into `headless::providers` with one registration
  line; the engine never matches on `"cohere-transcribe"`.
- **What has not yet been tried on a real Mac or real Linux machine.** Windows ARM64 compilation
  and unit tests run locally; Windows x64, macOS Apple Silicon (including App Sandbox signing)
  and Linux x86-64 builds are verified by CI before merging. Real long-recording timings on a
  real Mac remain to be noted on the next Mac test pass.
