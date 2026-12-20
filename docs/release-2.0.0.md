Kalamu 2.0.0 adds **quick decisions** (cloud, own server and offline), bundles **`kalamu-cli`**
with near-complete **command-line parity** across projects, workflows, search, settings and
decisions, adds **Gemini Helium** and **Mistral 5 Flash / Nano**, brings **YouTube video visual
analysis**, upgrades **llama.cpp to 1.2.0**, and adds a **Homebrew cask** for macOS. For what
1.16.0 changed, see the
[1.16.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.16.0).

## What is new since 1.16.0

- **Quick decisions — cloud, own server and offline**
  ([#494](https://github.com/fmadore/Kalamu/issues/494),
  [#505](https://github.com/fmadore/Kalamu/pull/505),
  [#509](https://github.com/fmadore/Kalamu/pull/509),
  [#510](https://github.com/fmadore/Kalamu/pull/510),
  [#513](https://github.com/fmadore/Kalamu/pull/513),
  [#514](https://github.com/fmadore/Kalamu/pull/514);
  decisions:
  [types](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-16-quick-decision-types.md),
  [Gemini](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-17-quick-decision-gemini.md),
  [sort](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-17-quick-decision-sort.md),
  [own server](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-17-quick-decision-own-server.md),
  [offline](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-17-quick-decision-offline.md)).
  Screen large batches of texts, PDFs and page images against yes/no, single-choice or
  ordered-scale questions and receive calibrated probabilities rather than free-text guesses:
  - **Prompts › Question sets** tab (and `kalamu-cli questions`) to create, edit, import and export
    reusable question sets.
  - **Three ways to run:** **Gemini Decision 2** (`gemini-decision-2`) via Google's Decisions API;
    **your own server** (Ollama or `llama-server` speaking `/v1/systemone`, e.g.
    `nemotron-3.5-decision:8b`), detected automatically during server setup; or **offline on this
    computer** with Liquid AI's **`d1-2B` (preview)** running in the bundled `llama-server` on
    `127.0.0.1` with a per-launch key (downloaded on demand from **Settings › Offline models** after
    displaying the LFM Open License v1.0 notice).
  - **Sort and decide:** inspect file-by-file and page-by-page answers in a table, tune two
    confidence thresholds to split documents into *Keep*, *To check* and *Set aside*, apply the
    tags and a recorded sort memo to a project, and export results as CSV, Excel workbook (`.xlsx`)
    or JSON — in both the app and `kalamu-cli decide`.
- **Bundled `kalamu-cli` and command-line parity**
  ([#345](https://github.com/fmadore/Kalamu/issues/345),
  [#493](https://github.com/fmadore/Kalamu/pull/493),
  [#495](https://github.com/fmadore/Kalamu/pull/495),
  [#496](https://github.com/fmadore/Kalamu/pull/496),
  [#499](https://github.com/fmadore/Kalamu/pull/499),
  [#500](https://github.com/fmadore/Kalamu/pull/500),
  [#501](https://github.com/fmadore/Kalamu/pull/501);
  decisions:
  [bundling](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-the-command-line-in-the-app.md),
  [wave 1](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-16-command-line-parity-first-wave.md),
  [wave 2](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-16-command-line-parity-second-wave.md),
  [wave 3](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-16-command-line-parity-third-wave.md)).
  `kalamu-cli` is now shipped directly inside the Windows installers, the macOS disk image and the
  Linux `.deb` package, with **Settings › General › Command line** on Windows and macOS to put it
  on or take it off your `PATH` (and clean removal on Windows uninstall):
  - Full command-line coverage for **projects** (documents, collections, tags, memos, provenance,
    `.kalamu` archives, relinking, descriptions), **search & search by meaning** (with one-run
    `--allow-send`), **themes** (matrix, cross-interview synthesis, next-interview brief, REFI-QDA
    `.qdpx`), **dictionary & pseudonymised copies**, **Zotero references** (CSL JSON, BibTeX, RIS),
    **IIIF library volumes**, **pipelines, prompts, workflows and runs**, **quick decisions &
    question sets**, **Settings, keys, spending, storage, safety copies, diagnostics**, **offline
    models**, and **servers & Ollama** (discover, add, try, pull, remove).
  - Expanded six-page English and French command-line guide on the Kalamu website.
- **New models & catalogue updates:**
  - **Gemini Helium**
    ([#520](https://github.com/fmadore/Kalamu/pull/520),
    [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-18-gemini-helium.md)):
    replaces `gemini-4-hydrogen` at the same price ($1.50 / $7.50 per million tokens, 50% economy
    batch discount) with lower default reasoning overhead (`minimal` thinking) and tighter output
    token usage; existing jobs and pipelines using Hydrogen continue to work and offer a one-click
    switch to Helium.
  - **Mistral 5 Flash and Mistral 5 Nano**
    ([#516](https://github.com/fmadore/Kalamu/issues/516),
    [#518](https://github.com/fmadore/Kalamu/pull/518),
    [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-18-mistral-5-and-chat-extraction.md)):
    replace `mistral-small-2603` across analysis-family tasks and also support prompted
    `text_extraction` by rendering PDF pages to PNG for chat-vision reading.
  - **EmbeddingGemma 2 suggested for Ollama**
    ([#507](https://github.com/fmadore/Kalamu/issues/507),
    [#512](https://github.com/fmadore/Kalamu/pull/512)):
    suggests `embeddinggemma-2:270m` instead of `embeddinggemma:latest` for local Ollama search by
    meaning.
- **Read a YouTube video for its visuals too**
  ([#476](https://github.com/fmadore/Kalamu/issues/476),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-15-youtube-read-the-picture.md)).
  New job's **Read a YouTube video** mode adds ready-made visual notes, description and summary
  presets (keeping visual notes out of SRT/VTT subtitle exports), and `kalamu-cli run` now accepts
  YouTube links directly.
- **Ollama over an SSH tunnel**
  ([#503](https://github.com/fmadore/Kalamu/pull/503),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)).
  Servers listening on `127.0.0.1` via an SSH tunnel can be marked *leads to another computer*
  (`--another-computer` in `kalamu-cli`) so Kalamu treats them as remote for kept-here projects,
  consent prompts and disk/memory warnings.
- **Homebrew cask for macOS**
  ([#506](https://github.com/fmadore/Kalamu/pull/506)).
  Install and update Kalamu on Apple Silicon Macs via `brew install --cask fmadore/tap/kalamu`,
  kept in sync automatically by the release workflow.
- **llama.cpp 1.2.0**
  ([#511](https://github.com/fmadore/Kalamu/pull/511),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-17-llama-cpp-1-2-0.md)).
  Upgrades bundled offline OCR, language and embedding engines from `b12110` to `1.2.0` (`build
  13368`, commit `7b923e6`), bundles `llama-server` for offline quick decisions, explicitly
  preserves full OCR image token budgets (`3,025` for LightOnOCR-3, `4,096` for GLM-OCR), reports
  llama.cpp's real build version in provenance, and links Vulkan shader compilation statically.

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and
French, and the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective
17 December 2026) documents what each sends and keeps.

## Fixed

- **Ollama embedding dimension detection for projected models**
  ([#519](https://github.com/fmadore/Kalamu/pull/519)):
  read `<arch>.embedding_length_out` and `details.embedding_length` before `<arch>.embedding_length`
  so models such as `embeddinggemma-2:270m` on Ollama 0.40+ pass their trial and embed with the
  real 768-dimension output vector instead of failing against the internal hidden size (512).
- **Pre-release hardening**
  ([#517](https://github.com/fmadore/Kalamu/pull/517),
  [#515](https://github.com/fmadore/Kalamu/pull/515),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-18-release-checkpoint.md)):
  - Acquire the data-folder lock (`kalamu.lock`) before opening SQLite in the desktop app so the
    app and `kalamu-cli` never contend on the same database.
  - Revoke destination consent before publishing a changed server address or tunnel flag, and
    rotate replacement server API keys atomically (`ToSave::publish`) so keys never leak across
    destinations.
  - Preserve `REG_SZ` / `REG_EXPAND_SZ` registry types and literal `%` entries in the Windows user
    `PATH` during install, Settings toggles and uninstall, with a dedicated NSIS hook test harness.
  - Resolve relative `--data-dir` paths before recording frozen workflow inputs and keep listening
    for dependent steps after resuming a paused workflow in `kalamu-cli`.
  - Validate quick-decision probability distributions in `core`, preserve server level counts,
    discard stale preview/sort responses while pages arrive, record exact CLI threshold precision,
    and order successive sort records created in the same millisecond.
- **Server form polish**
  ([#508](https://github.com/fmadore/Kalamu/pull/508)):
  preserve selected model ticks when editing a server, add select-all, and report duplicate server
  names directly at the field.
- **Offline helpers & Linux keep-awake**
  ([#488](https://github.com/fmadore/Kalamu/issues/488),
  [#489](https://github.com/fmadore/Kalamu/issues/489),
  [#490](https://github.com/fmadore/Kalamu/issues/490),
  [#491](https://github.com/fmadore/Kalamu/issues/491)):
  map VAD pause-end lines to the speech stretch before them, end the Linux keep-awake inhibitor by
  closing its stdin, release idle models off the async runtime and before deleting model files, and
  reap killed helper processes under the shell's process lock.

## Behind the scenes

- **Shared application layer (`kalamu-shell`)** across `app` and `kalamu-cli` so projects, settings,
  keychain, servers, search, themes, dictionary, references, REFI-QDA, IIIF, question sets and
  quick decisions share one Rust implementation rather than duplicating logic between shells.
- **Release architecture checkpoint**
  ([#517](https://github.com/fmadore/Kalamu/pull/517),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-18-release-checkpoint.md))
  and **expanded test coverage** across CLI parity waves, NSIS PATH hooks, real Ollama 0.40
  fixtures, and backward-compatibility tests verifying that `v1.0.0`–`v1.16.0` all read the new
  catalogue cleanly.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Homebrew (macOS Apple Silicon)**: `brew install --cask fmadore/tap/kalamu`.
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_2.0.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs (bundles `kalamu-cli`).
- `Kalamu_2.0.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops; bundles `kalamu-cli`).
- `Kalamu_2.0.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later;
  signed and notarised; bundles `kalamu-cli`). Open it and drag Kalamu to Applications.
- `Kalamu_2.0.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives; bundles `kalamu-cli`). Install it with `sudo apt install ./Kalamu_2.0.0_amd64.deb`,
  which also installs what it needs.
- `Kalamu_2.0.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_2.0.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_2.0.0_x64-symbols.zip` and `Kalamu_2.0.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp 1.2.0 (including `llama-server`), offline Whisper, offline
Cohere Transcribe 2 (`transcribe-helper`) and offline Tesseract, and the Windows and Linux
downloads bundle Whisper's Vulkan helper; their models, diarisation weights and language data are
downloaded from Settings when wanted. Installing 2.0.0 over 1.16.0 keeps your jobs, settings,
presets and keys with **no database schema change** (a safety copy is still made before opening).

## Known limitations

Those of [1.16.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.16.0.md#known-limitations)
still hold, with these updates:

- **Quick decisions**: currently cover text, PDFs and images (audio and video sources are not yet
  supported). Offline `d1-2B` is marked as a preview; the Mac App Store sandbox has not yet been
  tested with the bundled local `llama-server`.
- **`kalamu-cli`**: bundled in the Windows installers, the macOS disk image and the Linux `.deb`
  package (put on `PATH` from **Settings › General › Command line** on Windows and macOS, and at
  `/usr/bin/kalamu-cli` in the `.deb`); not bundled in the Microsoft Store package or the Linux
  AppImage.
- **Testing on 2.0.0**: `v2.0.0-rc1` was tested on Windows 11 ARM64 (installer, NSIS PATH hooks,
  1.16.0 upgrade, live Gemini/Mistral and remote Ollama runs, and all packaged offline engines) and
  `v2.0.0-rc2` was tested end-to-end on macOS 27.2 on Apple Silicon (signed and notarised `.dmg`,
  `kalamu-cli`, 1.16.0 upgrade, local Ollama, and all packaged offline engines including `d1-2B`
  on Metal); no clean-machine Linux GPU test was held on 2.0.0. All Windows (`x64`, `arm64`), macOS
  (signed and notarised `.dmg`) and Linux builds, CI Rust tests, WebKit UI tests and `App driven`
  flows passed on `v2.0.0-rc2`.

## Included software

Builds on [the 1.16.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.16.0.md#included-software)
with:

- **llama.cpp 1.2.0** (`build 13368`, commit `7b923e6`, MIT), upgrading from `b12110` and now also
  bundling `llama-server` (plain HTTP on `127.0.0.1`, no web UI, no subprocesses), together with
  its shipped notices for vendored components (`cpp-httplib`, `nlohmann/json` and `rotate-bits`,
  MIT; `xxHash`, BSD-2-Clause; `Wuffs`, MIT) and, in Vulkan builds, statically linked shader
  compilers (`Shaderc` and `SPIRV-Tools`, Apache-2.0; `glslang`, BSD/MIT/NVIDIA/Khronos permissive
  terms; `SPIRV-Headers`, Khronos MIT-style licence).
- **Liquid AI `d1-2B` (preview)** is *not* bundled in the installer; it is downloaded on demand
  from **Settings › Offline models** under the **LFM Open License v1.0** (shown before download).
