Kalamu 1.16.0 adds **Cohere Transcribe 2** as a second offline speech engine, **offline speaker
diarisation** for both Whisper and Cohere Transcribe 2, **OCR correction that keeps ALTO XML,
PAGE XML and searchable PDF positions**, **OpenAI-style own-server audio transcription**,
**choosing which graphics processor offline models use**, a **rearranged Settings** with a
dedicated **Storage** tab, and **creating pipelines, prompts and batch jobs from `kalamu-cli`**.
For what 1.15.0 changed, see the
[1.15.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.15.0).

## What is new since 1.15.0

- **Cohere Transcribe 2 offline speech engine**
  ([#397](https://github.com/fmadore/Kalamu/issues/397),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-14-cohere-transcribe-2.md)).
  A second offline speech engine beside Whisper, running on the processor through a bundled helper
  (`transcribe-helper`, built on `transcribe-cpp` 0.6.0) on Windows (x64 and ARM64), macOS (Apple
  Silicon) and Linux (x86-64):
  - **Cohere Transcribe 2 Nano** (528 MB, Q8_0, default) and **Cohere Transcribe 2** (1.4 GB,
    Q4_K_M), covering fourteen languages with 10 ms word-aligned sentence timings and Silero VAD
    silence gating.
  - Downloaded on demand from **Settings › Offline models** with SHA-256 verification.
- **Offline speaker diarisation**
  ([#310](https://github.com/fmadore/Kalamu/issues/310),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-14-offline-speaker-diarisation.md)).
  Both **Whisper** and **Cohere Transcribe 2** now support **Label speakers** completely offline,
  powered by a pure-Rust ONNX pipeline (`tract-onnx`) pairing `pyannote-segmentation-3.0` and
  `wespeaker-voxceleb-resnet34-LM` (32.5 MB total, downloaded on demand from **Settings › Offline
  models**). Sensitive fieldwork interviews locked to this computer can now be transcribed,
  diarised into turns, renamed by speaker, analysed and exported to REFI-QDA without leaving the
  computer.
- **OCR correction keeping ALTO XML, PAGE XML and searchable PDF positions**
  ([#262](https://github.com/fmadore/Kalamu/issues/262),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-24-correction-keeps-alto.md)).
  Correcting an OCR job from Tesseract, Mistral OCR or LightOnOCR-3 now carries its word and block
  positions forward into the corrected ALTO XML, PAGE XML and searchable PDF exports:
  - **OCR correction keeping the layout** preset numbers each line and retries dropped lines so
    word-level boxes stay aligned; block-placed extractions realign paragraphs (including dropped
    noise blocks) and preserve researcher-adjusted boxes.
  - **Send each page’s image alongside its text** option sends rendered page images beside the OCR
    text so a vision model can inspect faded or misread scans (and recover text on pages OCR left
    blank), with image tokens priced in the estimate and recorded in `provenance.json`.
  - Ready-made **Read and correct, keeping positions** workflow example, with language selection
    for Tesseract and vision-model selection for the correction step.
- **OpenAI-style own-server audio transcription**
  ([#468](https://github.com/fmadore/Kalamu/pull/468)).
  Self-hosted OpenAI-compatible servers (such as Speaches, Faster-Whisper-Server or institutional
  Whisper endpoints) exposing `/audio/transcriptions` are trialled with a bundled clip and can be
  used for audio transcription, including speaker labels when returned in `verbose_json`.
- **Choose which graphics processor offline models use**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-which-graphics-processor.md)).
  On machines with more than one graphics processor, **Settings › Offline models** lists the
  detected adapters and lets you pick which one offline OCR, language models and Whisper use (or
  stay on the processor).
- **Rearranged Settings and Storage tab**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-settings-rearranged.md)).
  **Settings** now separates **Storage** (data folder location, space breakdown, safety copies and
  clearing unused results) from a shorter **Offline models** page, renames *Other servers* to
  **Ollama and other servers**, and notes that EmbeddingGemma 2 is used for text embeddings only.
- **`kalamu-cli`: create pipelines, prompts, batch jobs and exports**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-pipelines-and-prompts-from-the-command-line.md)).
  `kalamu-cli` can now create, inspect and delete saved pipelines (`pipelines new`, including
  `--pace economy` batch mode, `--language`, `--format` and `--reasoning`), create and edit custom
  prompts (`prompts new`), show each model's thinking levels in `models`, print batch-mode
  estimates on `run`, and export any finished job through the engine's own naming rules (`export`).
- **Website and guide updates**
  ([#485](https://github.com/fmadore/Kalamu/pull/485)):
  a new release notes page on the Kalamu website and an expanded English and French command-line
  guide.

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and
French, and the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective
15 December 2026) documents what each sends and keeps.

## Fixed

- **Pre-release review fixes (`v1.16.0-rc2`, [#492](https://github.com/fmadore/Kalamu/pull/492))**:
  - **Offline speech & `transcribe-helper`**: recover partial transcripts on Cohere
    truncation/repetition instead of discarding the piece; preserve leading/closing quotes, spaced
    French punctuation and CJK punctuation in timed sentences, falling back to full text on partial
    alignment gaps; silence raw `whisper.cpp` stderr logging so `kalamu-cli --json` stays clean;
    make helper model loads cancellable, avoid holding the transcription slot lock across long
    decodes, propagate helper tokenisation/disconnect failures cleanly, give language detection its
    own timeout, read newest helper stderr errors first, skip graphics probes when disabled, and
    ignore empty windows when tracking detected language.
  - **OCR layout correction & engine**: preserve 1-to-1 block alignment when noise blocks are
    dropped, keep researcher-adjusted boxes on realignment, preserve vision-recovered text on
    previously blank pages, store exact `page_count` on paged snapshots for accurate cost
    estimates, carry `original_path` through chained snapshots, guard stepped `export_to`
    readiness, verify unchanged source files only for setups requesting page images, and check
    workflow layout output from the first setup.
  - **`kalamu-cli`**: resolve relative input paths to absolute on `run` so `resume` and `export`
    work from any working directory; match own-server model IDs containing `/`; enforce language,
    layout-format, economy-pace and internal-preset checks in `pipelines new`; return exit code 2
    when `export` writes no files for an unsupported format; map interrupted jobs to exit code 1;
    pass sample options to `estimate`; and reject combining `--from -` with `--request -`.
  - **Interface & workflows**: add a language picker in the workflow editor for models that do not
    detect language, initialise *Read and correct, keeping positions* from installed Tesseract
    languages, prefer image-capable models for Step 2 with a page-image toggle, carry *Send each
    page’s image alongside its text* across comparison drafts (and clear it when not offered), lay
    out 3-option strips in three columns, tighten the 7-tab Settings strip, and refresh **Storage**
    sizes after *Clear unused results*.
- **Interface polish** ([#469](https://github.com/fmadore/Kalamu/pull/469)): eliminated first-open
  popover flash and tightened New job dropdowns, prompt card corners and Thinking selector width.

## Behind the scenes

- **Pre-1.16 architecture checkpoint**
  ([#487](https://github.com/fmadore/Kalamu/pull/487),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-checkpoint-before-1-16.md)):
  shared offline transcription pipeline (`transcription/`) between Whisper and Cohere Transcribe 2,
  upfront capability refusal before job start, `device/`, `speech_helper/` and `diarize/` split
  into focused modules, and unified `Engine::export_to` used by `kalamu-cli`.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_1.16.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_1.16.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_1.16.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later).
  Open it and drag Kalamu to Applications.
- `Kalamu_1.16.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives). Install it with `sudo apt install ./Kalamu_1.16.0_amd64.deb`, which also installs
  what it needs.
- `Kalamu_1.16.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_1.16.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_1.16.0_x64-symbols.zip` and `Kalamu_1.16.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp, offline Whisper, offline Cohere Transcribe 2
(`transcribe-helper`) and offline Tesseract, and the Windows and Linux downloads bundle Whisper's
Vulkan helper; their models, diarisation weights and language data are downloaded from Settings
when wanted. Installing 1.16.0 over 1.15.0 keeps your jobs, settings, presets and keys with **no
database schema change** (a safety copy is still made before opening).

## Known limitations

Those of [1.15.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.15.0.md#known-limitations)
still hold, with these updates:

- **Cohere Transcribe 2**: runs on the processor only (no GPU offload); covers fourteen languages
  and does not accept vocabulary prompts or translate to English.
- **Offline speaker diarisation**: speaker separation runs per 20-minute recording window and
  merges speakers across windows by embedding similarity; speaker numbers may still swap at
  20-minute cuts, and heavily overlapping speech or very short turns can require manual adjustments
  in review.
- **macOS and Linux**: no Mac test day or clean-machine Linux GPU test was held on 1.16.0; all
  Windows (`x64`, `arm64`), macOS (signed & notarised `.dmg`) and Linux builds, CI Rust tests
  (including Whisper and Cohere smoke tests), WebKit UI tests and `App driven` flows passed on
  `v1.16.0-rc2`.
- **`kalamu-cli`**: built from source only; bundling in installers and Store packages is planned
  for a later release.

## Included software

Builds on [the 1.15.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.15.0.md#included-software)
with:

- **transcribe.cpp / `transcribe-cpp` 0.6.0** (MIT), bundled as `transcribe-helper` for offline
  Cohere Transcribe 2 transcription.
- **tract-onnx 0.23.11** (MIT OR Apache-2.0), pure-Rust ONNX inference runtime for offline speaker
  diarisation (models downloaded on demand: `pyannote-segmentation-3.0`, MIT;
  `wespeaker-voxceleb-resnet34-LM`, CC-BY-4.0).
