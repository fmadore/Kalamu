# Roadmap

What is built, what is next, and what is still open. The [specification](specification.md) says
what the app must do; [decisions](decisions/) record why it is built as it is. Each stage ends
with an architecture review (see [AGENTS.md](../AGENTS.md)).

## Status (20 December 2026)

The [interface review and implementation plan](design/ui-evolution.md) tracks the desktop
usability work, its baseline, acceptance checks and verification by platform.

**Version 2.0.0** ([notes](release-2.0.0.md)) was published on 18 December 2026. It ships quick
decisions (cloud, own server and offline), bundles `kalamu-cli` with near-complete command-line
parity, adds Gemini Helium and Mistral 5 Flash / Nano, reads YouTube videos visually, supports
Ollama over an SSH tunnel, upgrades llama.cpp to 1.2.0 and publishes a Homebrew cask for macOS.

| Where | Version | Since |
| --- | --- | --- |
| GitHub releases (Windows x64/ARM64 installers, signed & notarised macOS `.dmg`, Linux x86-64 `.deb` & AppImage) | [2.0.0](https://github.com/fmadore/Kalamu/releases/tag/v2.0.0) | 18 December 2026 |
| Homebrew (`fmadore/tap/kalamu`, Apple Silicon) | 2.0.0 (with `kalamu-cli`) | 18 December 2026 |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 1.12.0 live; 2.0.0 to follow | 8 December 2026 |
| Mac App Store | 1.10.1 (build 41) in App Review | 24 November 2026 |

**What has been tried.** All core paths are tested against recorded provider fixtures and driven
in CI on Windows x64/ARM64, macOS and Linux. Live API runs cover Gemini (including Gemini Helium
and Gemini Decision 2), OpenAI, Claude and Mistral (including Mistral 5 Flash / Nano and economy
batches; see [live runs](decisions/2026-11-03-live-runs.md)) and local Ollama, `llama-server`, LM
Studio and Unsloth Studio on Windows 11 ARM64 and Apple Silicon (M5 Max, macOS 27.2). Full
hand-run passes are recorded in [windows-test-pass.md](windows-test-pass.md#results) (`1.8.0` to
`2.0.0-rc1`) and [mac-test-day/2026-12-06/results.md](mac-test-day/2026-12-06/results.md) (`1.13.0`
on an M1 Mac mini, followed by a full `2.0.0-rc2` signed `.dmg` pass on Apple M5 Max covering
every packaged offline engine including `d1-2B` on Metal, `kalamu-cli` and local Ollama).

## Done

Detailed release notes live in `docs/release-*.md` and design rationale in [decisions/](decisions/).

| Release | Date | Highlights |
| --- | --- | --- |
| [2.0.0](release-2.0.0.md) | 18 Dec 2026 | Quick decisions ([#494](https://github.com/fmadore/Kalamu/issues/494): Gemini Decision 2, own servers via `/v1/systemone`, offline `d1-2B` preview, question sets, Sort and decide with tags/memo/exports), bundled `kalamu-cli` with three waves of command-line parity ([#345](https://github.com/fmadore/Kalamu/issues/345)) and six-page EN/FR guide, Gemini Helium ([#520](https://github.com/fmadore/Kalamu/pull/520)), Mistral 5 Flash & Nano with prompted extraction ([#516](https://github.com/fmadore/Kalamu/issues/516)), EmbeddingGemma 2 Ollama suggestion & projected-vector fix ([#507](https://github.com/fmadore/Kalamu/issues/507), [#519](https://github.com/fmadore/Kalamu/pull/519)), YouTube visual analysis ([#476](https://github.com/fmadore/Kalamu/issues/476)), SSH-tunnelled Ollama ([#502](https://github.com/fmadore/Kalamu/issues/502)), Homebrew cask ([#506](https://github.com/fmadore/Kalamu/pull/506)), llama.cpp 1.2.0 ([#511](https://github.com/fmadore/Kalamu/pull/511)), pre-release hardening ([#517](https://github.com/fmadore/Kalamu/pull/517)). |
| [1.16.0](release-1.16.0.md) | 15 Dec 2026 | Offline Cohere Transcribe 2 ([#397](https://github.com/fmadore/Kalamu/issues/397)), offline speaker diarisation ([#310](https://github.com/fmadore/Kalamu/issues/310)), OCR correction keeping ALTO/PAGE XML & searchable PDF positions ([#262](https://github.com/fmadore/Kalamu/issues/262)), OpenAI-style own-server audio transcription, graphics-processor selection, rearranged Settings with Storage tab, `kalamu-cli` pipelines/prompts/batch/exports. |
| [1.15.0](release-1.15.0.md) | 14 Dec 2026 | Anthropological interview analysis workflow (5 presets, speaker roles, `Theme — definition` guides, counter-reading, analytic memos, Themes matrix, whole-project `.qdpx`, verified syntheses & briefs, pseudonymised-copy analysis), French default prompts (#435), graceful Pause & Stop now, Markdown emphasis in review & Word, live-tested `llama-server`/LM Studio/Unsloth Studio, page labels (#52), prepared-page checks (#53), RIS import (#217), project-file preparations & *Find the files…* (#213), Gemini 4 Carbon & cache opt-out, pre-1.15 checkpoint (#465), 5 local Whisper fixes (#466). |
| [1.14.0](release-1.14.0.md) | 11 Dec 2026 | Benchmarking from finished work with frozen references ([#361](https://github.com/fmadore/Kalamu/issues/361)), Ollama one-click setup, downloads, streaming, digests, memory/pace reporting and embeddings, *Copy text*, batch photo preparation, Gemini Transcribe 1, GPT-6.3 Astra, Linux x86-64 builds with Vulkan. |
| [1.13.0](release-1.13.0.md) | 9 Dec 2026 | Second Mac test day; persistent photo turn/crop/fold, neighbouring-page register context, Zotero BibTeX/CSL JSON import, assisted pseudonymisation, ask-a-project answers from search passages, safety copy in a second place, monthly spending ceiling, two-step New job prompt picker. |
| [1.12.0](release-1.12.0.md) | 1 Dec 2026 | Projects kept on this computer, spending ledger & job ceilings, per-provider pacing & lost-connection resume, Storage & movable data folder, text size & forced colours, IIIF library manifest fetch, diagnostics zip, Zenodo DOI. |
| [1.11.0](release-1.11.0.md) | 27 Nov 2026 | First release under the release gate; researcher's own server (Ollama & OpenAI-style), job database backups & integrity checks, checked model-list refresh, CI app-driven flows, interface error boundary, RTL review direction, concurrent folder extraction. |
| [1.10.0](release-1.10.0.md) / [1.10.1](release-1.10.1.md) | 22–23 Nov 2026 | Research-question screening, `.kalamu` project files & integrity checks, 3-page sample first, long-interview windows & guide themes, duplicate/blurred photo checks, plain-first UX (`.xlsx` exports, French default fields, welcome, guide links, right-click review menus). |
| [1.7.0](release-1.7.0.md) – [1.9.0](release-1.9.0.md) | 12–20 Nov 2026 | Translation task & translated subtitles, image description, ordered image documents, records (one row per entry), source-linked text regions & drawn regions read again, PAGE XML, random review sampling, search by meaning & document map, model-assisted passage correction, first interview analysis slice, Claude/Gemini/Mistral batch cleanup. |
| [1.4.0](release-1.4.0.md) – [1.6.0](release-1.6.0.md) | 5–11 Nov 2026 | Offline Tesseract 5 (ALTO & searchable PDF), offline OCR vision models (LightOnOCR-3, GLM-OCR) and offline language models (Gemma 4 E2B/E4B) via llama.cpp with Vulkan/Metal/OpenCL, Whisper Vulkan helper & Silero VAD, notarised macOS `.dmg`, Mac App Store sandbox build, wider review UI & Jobs table. |
| [1.0.0](release-1.0.0.md) – [1.3.0](release-1.3.0.md) | 2–4 Nov 2026 | First Microsoft Store release; multi-provider OCR/HTR, audio transcription (Whisper, YouTube, cloud), structured analyses, tables of contents, text correction, comparison & error rates, economy batches, workflows, project workspaces, project dictionary & proposed merges, full-text search, source descriptions & export profiles, *What to check*, French interface, macOS support. |

## Next

In priority order: keeping shipped workflows reliable comes before new features.

### 1. Immediate (post-2.0.0 and next features)

- **Shipped on `main` since `2.0.0`:**
  - **Offline OCR with Soma-1X Lite (2B)** ([#521](https://github.com/fmadore/Kalamu/issues/521), [#524](https://github.com/fmadore/Kalamu/pull/524)):
    Amini's `Soma-1X-lite` (`Q8_0` + `mmproj F16`, Apache 2.0) on bundled `llama.cpp v1.2.0` for
    African languages, historical handwriting and `<block>` layout extraction;
  - **Multimodal local search by meaning with EmbeddingGemma 2**
    ([#475](https://github.com/fmadore/Kalamu/issues/475), [#321](https://github.com/fmadore/Kalamu/issues/321),
    [#525](https://github.com/fmadore/Kalamu/pull/525), [#528](https://github.com/fmadore/Kalamu/pull/528)):
    optional 555 MB `mmproj-embeddinggemma-2-Q8_0.gguf` projector run via bundled `llama-server`
    (key passed through `LLAMA_API_KEY`), additive `media_vectors` table, opt-in UI & CLI
    (`--media`) search over images, PDF pages, audio and video;
  - **Removed-server comparison start** ([#497](https://github.com/fmadore/Kalamu/issues/497), [#526](https://github.com/fmadore/Kalamu/pull/526));
  - **Unreadable PDF text-layer input check** ([#480](https://github.com/fmadore/Kalamu/issues/480), [#527](https://github.com/fmadore/Kalamu/pull/527));
  - **Video audio-track extraction fallback** ([#536](https://github.com/fmadore/Kalamu/pull/536)):
    bundled FFmpeg fallback for audio extraction plus `.mov`, `.webm`, `.mkv`, `.avi`, `.mpeg`
    and `.mpg` support;
  - **Cloud audio transcription hardening** ([#466](https://github.com/fmadore/Kalamu/issues/466),
    [#538](https://github.com/fmadore/Kalamu/pull/538)):
    repetition-loop rejection, missing-speaker / empty-transcript / bad-timestamp quality
    warnings in Review and `kalamu-cli`, all regional BCP-47 language variants and Files API
    upload (+ immediate delete) for > 15-minute Gemini Transcribe 1 pieces;
  - **`kalamu-cli` completion** ([#345](https://github.com/fmadore/Kalamu/issues/345),
    [#539](https://github.com/fmadore/Kalamu/pull/539),
    [#540](https://github.com/fmadore/Kalamu/pull/540)):
    concurrent desktop app + CLI over a local authenticated loopback channel (`kalamu-ipc.json`),
    remaining parity gaps (`run --pipeline-file`, `run --units`, `run --as-one-document` with
    page labels, remaining New job set-up options), and Microsoft Store MSIX packaging via
    `uap5:AppExecutionAlias` (`kalamu-cli.exe`);
  - **Unified Rust model-choice & workflow-starter rules**
    ([#498](https://github.com/fmadore/Kalamu/issues/498),
    [#544](https://github.com/fmadore/Kalamu/pull/544)):
    single source of truth in `kalamu_catalog::choice` and `kalamu_engine::starts` shared by New
    job, dialogs, and `kalamu-cli`;
  - **Quick decisions on recordings, video files and YouTube links**
    ([#494](https://github.com/fmadore/Kalamu/issues/494), Step 6):
    Gemini Decision 2 audio windows (up to 20 min), whole inline video files (up to 50 MB) and
    YouTube links (*Read a YouTube video* › *Closed questions*), plus offline `d1-Omni-2B` for
    local audio decisions (4-minute pieces);
  - **NVIDIA Nemotron 3.5 Decision 8B for offline quick decisions and Ollama**
    ([#549](https://github.com/fmadore/Kalamu/issues/549)):
    adds `nemotron-3.5-decision-8b` (`Q4_K_M`, 5.8 GB, text-only, permissive OpenMDW-1.1 licence,
    16 GB+ tier) on Kalamu's bundled `llama-server v1.2.0` (`ggml-org/llama.cpp#33620`) and
    suggests `nemotron-3.5-decision:8b` for one-click Ollama download;
  - **Curated RAM-tiered offline language models, warm `llama-server`, and hardware usability
    guidance** ([#543](https://github.com/fmadore/Kalamu/issues/543)):
    migrates `local-llm` and `local-ocr` onto Kalamu's warm loopback `llama-server` (with Vulkan
    server support on Windows/Linux, OpenCL fallback for GLM-OCR on Adreno, and loopback
    entitlement for Mac App Store), adds LightOnOCR-3 4B (16 GB+ OCR), Gemma 4 12B, Gemma 4
    26B-A4B, Gemma 4 31B dense and Qwen 4 35B-A3B, and detects local RAM and graphics-processor
    memory to show green/yellow/red usability guidance per model.
- **Near-term fixes and unification**:
  - Per-task own-server inputs ([#513](https://github.com/fmadore/Kalamu/issues/513)) and
    calibrated decision thresholds ([#494](https://github.com/fmadore/Kalamu/issues/494)).
- **Store rollouts**: submit `2.0.0` to the Microsoft Store and follow up on Mac App Store review.
- **Model list watch** ([#342](https://github.com/fmadore/Kalamu/issues/342)): review automated
  reports of provider model additions, retirements (including `gemini-3.8-flash` on 1 January 2027)
  and price changes as they land.

### 2. Validation still owed (macOS, Linux, live runs and CI)

- **The next candidate, after the architecture checkpoint**
  ([#552](https://github.com/fmadore/Kalamu/pull/552),
  [decision](decisions/2026-12-20-checkpoint-before-the-next-release.md)): the checkpoint changed
  how work runs under every screen (some 700 files) and was checked on Linux alone, with stand-ins.
  Nothing in it was tried on Windows, on a Mac, with a real model or with a real provider, so the
  final version waits for a candidate on which all of this passed, on **Windows and on a Mac**:
  1. **A job that ends badly.** Start a job, quit Kalamu while it runs; at the next launch it is
     _interrupted_, not _running_, and resumes without reading a page twice.
  2. **The command line beside the open app.** With the app open, `kalamu-cli` changes a setting,
     saves and removes a key, adds and removes a server, installs and removes an offline model:
     the window follows each without a restart. End the app from Task Manager or Activity Monitor,
     then run the command line again: it works alone. An older `kalamu-cli` against the new app,
     and the reverse, say so plainly and do not hang.
  3. **Screens during a long job.** While a job of some hundred pages runs, open the job list, a
     project, its themes and the review: none waits on the job, and the job does not slow.
  4. **The review of a long document.** Page through some hundred pages and back: pictures appear
     as before, in WebView2 and in WebKit, and memory stays level.
  5. **Progress.** A job of many short pieces shows its progress without gaps, and the list is
     right when it ends; an offline model's download shows its progress in Settings.
  6. **Every offline engine once**: Whisper (on the graphics processor where there is one),
     Cohere Transcribe 2, speakers, Tesseract, an OCR model, an analysis, a table of contents, the
     search by meaning, a quick decision with `d1-2B`. Then two that keep a model loaded, in turn,
     on a computer with 8 or 16 GB: the first is ended for the second, and neither fails for memory.
  7. **Model files.** After the update, the first launch hashes the installed models once and
     later ones do not; a file changed by hand is refused.
  8. **Consent.** A new provider asks before the first job, in the app and from the command line.
     Withdraw consent in Settings while a job for it is paused: resuming is refused from both.
     `--allow-send` agrees for one run and writes nothing. A job paused for a lost connection
     resumes by itself when consent stands, and does not when it was withdrawn.
  9. **A project kept on this computer** still refuses every provider off it, from both shells.
  10. **Model choice.** New job, the interview, a screening and a workflow offer the same models
      as 2.0.0 for each task and file; a model that cannot run says why (no key, not installed,
      _This model cannot run on this computer._), and **Start** is held for the same reasons.
  11. **A server of the researcher's own with a PDF**: pages are read as well as in 2.0.0 (they
      are now drawn at the size sent), and results cached by 2.0.0 are still found.
  12. **Each cloud provider once**, a job and an economy batch (`LIVE_SET`, by the maintainer):
      uploads, streaming and batches went through shared code that changed.
  13. **Earlier data.** A data folder from 1.14, 1.15, 1.16 and 2.0 opens; a project file saved
      by 2.0.0 opens; a job begun in 2.0.0 resumes.
  14. **What CI could not run where the work was done**: `npm run test:webkit`,
      `npm run test:app`, and the packaged starts on each system, green on the candidate's commit.

  What the checkpoint left undone is [#551](https://github.com/fmadore/Kalamu/issues/551).
- **Mac test day** ([#389](https://github.com/fmadore/Kalamu/issues/389),
  [checklist](mac-test-day.md)): finish what the 6 December day did not reach (TestFlight,
  Part E, updated screenshots) and verify 1.14.0/1.15.0 changes on macOS — Ollama, offline OOM
  retry, YouTube non-Windows fallback, project-file round-trip with Windows, `panic.log` symbols
  ([#148](https://github.com/fmadore/Kalamu/issues/148)), and post-crash child-process cleanup
  ([#144](https://github.com/fmadore/Kalamu/issues/144)).
- **Linux x86-64 clean-machine pass** ([#87](https://github.com/fmadore/Kalamu/issues/87),
  [decision](decisions/2026-12-11-linux-first-build.md)): test the `.deb` and AppImage with their
  bundled Vulkan helpers on real Linux hardware before enabling `LINUX_PACKAGES`.
- **Live runs still owed**:
  - `LIVE_SET=roadmap` (`cargo run --example live`, [development.md](development.md#live-checks)):
    offline Whisper and Tesseract with networking off, GLM 5.4 batch, GPT-6.1 Terra / GPT-6.2 Sol
    / Gemini 4 Neon quality checks, mixed-provider tables of contents, OpenAI/Claude/Gemini batch
    file deletion, Voxtral 3 live batch, and cloud search-by-meaning embeddings.
  - Real-world interoperability: real Zotero `.bib`/`.json`/`.ris` exports ([#217](https://github.com/fmadore/Kalamu/issues/217)),
    `interviews.qdpx` and whole-project `.qdpx` opened in two of NVivo, MAXQDA and ATLAS.ti
    ([#285](https://github.com/fmadore/Kalamu/issues/285)), PAGE XML imported into Transkribus /
    eScriptorium / Aletheia, and graphics-card timings for offline OCR/LLM/Whisper on NVIDIA/AMD
    hardware ([#144](https://github.com/fmadore/Kalamu/issues/144)).
- **Packaged app driven in CI** ([#277](https://github.com/fmadore/Kalamu/issues/277)): teach the
  CI stand-in to speak Ollama and OpenAI-style so CI can drive the packaged installer/MSIX, and
  broaden coverage of Part C and keyboard flows.

### 3. Command line and distribution

- **`kalamu-cli`** ([#345](https://github.com/fmadore/Kalamu/issues/345)): complete — carried in
  the Windows NSIS installer, the Microsoft Store MSIX package (console `uap5:AppExecutionAlias`),
  the macOS `.dmg` / Homebrew cask and the Linux `.deb`, working both standalone and alongside the
  open desktop app over a local authenticated loopback channel (`kalamu-ipc.json`). The Mac App
  Store build excludes it by design because Apple's App Sandbox forbids a standalone CLI accessing
  arbitrary files outside its container; the Linux AppImage excludes it because its mount path is
  temporary. Remaining shared-logic unification (New job's model-choice rules) is tracked in
  [#498](https://github.com/fmadore/Kalamu/issues/498).
- **Windows signing, winget and Homebrew** ([#290](https://github.com/fmadore/Kalamu/issues/290),
  [decision](decisions/2026-11-28-windows-signing.md)): apply to SignPath Foundation for signed
  GitHub installers and publish the Homebrew cask tap.

### 4. Next increments of shipped research workflows

Issues hold detailed scope and acceptance criteria; this table tracks what remains beyond what is
already shipped.

| Area | What remains | Tracking |
| --- | --- | --- |
| Post-interview analysis | Unguided exploratory pass, cross-interview guide coverage, local structural/prosodic markers, corpus keyness, live runs on 1–2 hour recordings | [#38](https://github.com/fmadore/Kalamu/issues/38) |
| Reviewed-result snapshots | Frozen structured results (analyses, tables of contents), reviewed-only snapshots, snapshot retention policy | [#47](https://github.com/fmadore/Kalamu/issues/47) |
| Project dictionary | Live large-field merge evaluation, shortened-forename matching, conflict-previewed import, versioned dictionary as workflow input, homonym disambiguation via text anchors | [#48](https://github.com/fmadore/Kalamu/issues/48) |
| Multi-step workflows | Multi-input steps (text + accepted dictionary), project-level & export steps, engine-computed whole-run estimates, reusing prior review corrections across reruns | [#49](https://github.com/fmadore/Kalamu/issues/49) |
| Document units (items) | Sub-page boundaries (columns/passages), printed page numbers, reusing whole-issue extractions, items as project documents, bounded combining for huge issues, image-document items | [#50](https://github.com/fmadore/Kalamu/issues/50) |
| Ordered image documents | Reordering/editing pages on existing jobs, multi-image analyses, adding image documents to projects before a job, pairing existing transcriptions with scans | [#52](https://github.com/fmadore/Kalamu/issues/52) |
| Persistent image preparation | PDF page preparation, moving a fold from the review, manual deskew, automatic crop/deskew | [#53](https://github.com/fmadore/Kalamu/issues/53) |
| Context-aware processing | Joining continued records rows on export, next-page/image/corrected-row context, normalised & inferred dates/places beside literal values, economy mode | [#54](https://github.com/fmadore/Kalamu/issues/54) |
| Source-linked review | Moved-block estimated lines in review, reading IDs in XML, linking analysis/TOC/record items to regions, document-scoped drawn regions, imported ALTO/PAGE alignment | [#84](https://github.com/fmadore/Kalamu/issues/84) |
| Quality review queue | Optional versioned field validation rules, invalid evidence-anchor flags (with `#47`) | [#85](https://github.com/fmadore/Kalamu/issues/85) |
| Translation | Project glossary from dictionary, offline translation models, economy batches for timed transcripts, preserving times after segment edits | [#167](https://github.com/fmadore/Kalamu/issues/167) |
| Project file | Merging a colleague's corrections, workflow runs in `.kalamu`, OS file association, Windows ↔ macOS round-trip | [#213](https://github.com/fmadore/Kalamu/issues/213) |
| Assisted pseudonymisation | Optional replacement table in project file, additional export formats, model-proposed replacements, contextual identifiers & audio muting | [#214](https://github.com/fmadore/Kalamu/issues/214) |
| References from Zotero | Storing full reference & citation key for analysis joins, selective overwrite, disambiguating multiple matches, filling shared project metadata | [#217](https://github.com/fmadore/Kalamu/issues/217) |
| Corrected OCR with ALTO | *Built in `#262`*: frozen page regions on snapshots (and `.kalamu` files), line-for-line layout-preserving correction preset, optional *Send each page’s image alongside its text* (`with_page`), ALTO / PAGE XML / searchable PDF on corrected extractions, and *Read and correct, keeping positions* workflow ([decision](decisions/2026-11-24-correction-keeps-alto.md)) | [#262](https://github.com/fmadore/Kalamu/issues/262) |
| Own servers | Audio transcription endpoint (`/v1/audio/transcriptions`), OpenRouter live check, OpenAI-style embeddings & reasoning, institutional auth (Azure / Vertex / Bedrock) | [#283](https://github.com/fmadore/Kalamu/issues/283) |
| Qualitative analysis export | Verifying `.qdpx` in NVivo / MAXQDA / ATLAS.ti before listing it; audio sources in `.qdpx` | [#285](https://github.com/fmadore/Kalamu/issues/285) |
| Offline / institutional diarisation | Implemented (`pyannote-segmentation-3.0` + `WeSpeaker ResNet34-LM` in pure Rust via `tract-onnx`, shared by Whisper & Cohere Transcribe 2, plus own-server `verbose_json` speaker labels); field-interview evaluation on macOS and Linux remains ([decision](decisions/2026-12-14-offline-speaker-diarisation.md)) | [#310](https://github.com/fmadore/Kalamu/issues/310) |
| Ask a project a question | Persisted/exported answers marked out of date after edits, keyword-search passages, researcher answer edits, passage selection | [#323](https://github.com/fmadore/Kalamu/issues/323) |
| Archive-box workflows | Rule-based document boundaries, whole-box workflow input from reviewed TOC items, paired OCR corrected beside scan ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Builds on `#49`, `#50`, `#52`, `#54`, `#262` |
| Quotations of a draft | Check a Word draft's quotations against a project's corrected text: place, page, verdict and differences word by word; local, no model, reusing `#323`'s check | [#478](https://github.com/fmadore/Kalamu/issues/478) |
| Concordance | Every occurrence of a term in its context, rates per document and over time, spellings of the time; local, beside `#38`'s keyness | [#479](https://github.com/fmadore/Kalamu/issues/479) |

### 5. Smaller open items

- **YouTube**: live run on long/multilingual videos and of the visual notes, description and
  summary (whether notes keep the `[Visual:` mark, small text at low resolution), `countTokens` pre-run estimates, and clipped
  segments once Gemini supports audio clipping on YouTube links again.
- **Native French review**: proofread the translated default prompts added in `#435`.
- **UI polish**: job-page collation table (pieces × set-ups) and progress-bar red contrast in both
  themes (left from `#1`); splitting `DictionaryView.svelte`.

## Toward the Store release

Kalamu has been live in the [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H)
since version 1.0.0 (2 November 2026; package identity `49346FMadore.Kalamu`). Store submission
steps live in [microsoft-store.md](microsoft-store.md), packaging in
[packaging-msix.md](packaging-msix.md), listing copy in [store-listing.md](store-listing.md) and
the published policy in [privacy.md](privacy.md). Guide and privacy URLs have been moved to
`kalamu.frederickmadore.com` ([#228](https://github.com/fmadore/Kalamu/issues/228), closed).
Version 1.12.0 is live; `2.0.0` is ready to submit.

## Toward the Mac App Store

The sandboxed Mac App Store build sits beside the notarised disk image
([feasibility](decisions/2026-11-04-mac-app-store-feasibility.md),
[build](decisions/2026-11-04-mac-app-store-build.md), [steps](mac-app-store.md)). Version 1.10.1
(build 41) was submitted on 24 November 2026, and the App Store Connect guide and privacy URLs now
point to `kalamu.frederickmadore.com` ([#228](https://github.com/fmadore/Kalamu/issues/228),
closed). Next: Apple review, subsequent updates with *What's New*, re-granting folders from
disk-image jobs, a French listing, and optional in-app tips
([#113](https://github.com/fmadore/Kalamu/issues/113)).

## Later

- **German interface** (`src/lib/i18n/de/`, plus `ODER` in project search) and French/German Store
  listings.
- **Offline transcription alternatives**: Cohere Transcribe 2
  ([#397](https://github.com/fmadore/Kalamu/issues/397), with runtime findings from `#466`) and
  Voxtral-Mini-3B-2507 ([#344](https://github.com/fmadore/Kalamu/issues/344)).
- **Multimodal image search by meaning** with Mistral Multimodal Embed
  ([#321](https://github.com/fmadore/Kalamu/issues/321)), plus map filtering and projection
  improvements.
- **Additional servers and gateways**: Proton Lumo through an own server
  ([#436](https://github.com/fmadore/Kalamu/issues/436)), Ollama cloud models with consent, and
  OpenRouter live verification.
- **A second reading of the best passages in the search by meaning**
  ([#481](https://github.com/fmadore/Kalamu/issues/481)), after a feasibility check and an architecture checkpoint, and **a project's
  documents on a timeline** ([#482](https://github.com/fmadore/Kalamu/issues/482), with `#54`'s dates).
- **Local authority-record linking** ([#483](https://github.com/fmadore/Kalamu/issues/483), building on `#48`), **tables of contents of text files**,
  **nested collections & saved searches**, and **macOS translated application menu**.
- **Assisted TEI encoding feasibility** ([#37](https://github.com/fmadore/Kalamu/issues/37); lowest
  priority).
