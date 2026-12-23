# Roadmap

What is built, what is next, and what is still open. The [specification](specification.md) says
what the app must do; [decisions](decisions/) record why it is built as it is. Each stage ends
with an architecture review (see [AGENTS.md](../AGENTS.md)).

## Status (22 December 2026)

The [interface review and implementation plan](design/ui-evolution.md) tracks the desktop
usability work, its baseline, acceptance checks and verification by platform.

**Version 2.2.0** ([notes](release-2.2.0.md)) was published on 22 December 2026. It adds Mistral 5
Nano (`NemoChonk-Nano-95B-A7B-Preview`) offline (96 GB tier) and for Ollama on bundled
`llama.cpp b13598`, adds Claude Opus 5.6, Claude Sonnet 5.6 and Voxtral 3.1, keeps offline
EmbeddingGemma 2 text embeddings warm in `llama-server`, pre-renders offline pages ahead of the
turn, finishes the December architecture checkpoint, refreshes the EN/FR guide screenshots, and
fixes over a dozen bugs from the 2.1.0 review.

| Where | Version | Since |
| --- | --- | --- |
| GitHub releases (Windows x64/ARM64 installers, signed & notarised macOS `.dmg`, Linux x86-64 `.deb` & AppImage) | [2.2.0](https://github.com/fmadore/Kalamu/releases/tag/v2.2.0) | 22 December 2026 |
| Homebrew (`fmadore/tap/kalamu`, Apple Silicon) | 2.2.0 (with `kalamu-cli`) | 22 December 2026 |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 1.12.0 live; 2.2.0 to follow | 8 December 2026 |
| Mac App Store | 2.2.0 uploaded to App Store Connect | 22 December 2026 |

**What has been tried.** All core paths are tested against recorded provider fixtures and driven
in CI on Windows x64/ARM64, macOS and Linux. Live API runs cover Gemini (including Gemini Helium
and Gemini Decision 2 text, image and audio), OpenAI, Claude and Mistral (including Mistral 5 Flash
/ Nano and economy batches; see [live runs](decisions/2026-11-03-live-runs.md)) and local Ollama,
`llama-server`, LM Studio and Unsloth Studio on Windows 11 ARM64 (16 GB) and Apple Silicon (M5 Max
and 128 GB Mac mini, macOS 27.2). Full hand-run passes are recorded in
[windows-test-pass.md](windows-test-pass.md#results) (`1.8.0` to `2.0.0-rc1`) and
[mac-test-day/2026-12-06/results.md](mac-test-day/2026-12-06/results.md) (`1.13.0` on an M1 Mac
mini), followed by `2.1.0` and `2.2.0-rc1` / `2.2.0-rc2` candidate passes across Windows 11 ARM64
and Apple Silicon verifying `llama.cpp b13598`, offline Mistral 5 Nano and Ollama `0.40.25`
`mistral-5-nano:95b-a7b`, warm `llama-server` OCR/LLM/decisions/embeddings, signed & notarised
`.dmg` (`stapler`/`codesign`/`spctl`), the Mac App Store sandboxed build, live GUI IPC (`0600` /
Windows user-only NTFS DACL) and kill recovery, all 18 historical SQLite fixtures (`1.0.0`–`2.0.0`),
and live cloud fast + economy batches across all four providers.

## Done

Detailed release notes live in `docs/release-*.md` and design rationale in [decisions/](decisions/).

| Release | Date | Highlights |
| --- | --- | --- |
| [2.2.0](release-2.2.0.md) | 22 Dec 2026 | Mistral 5 Nano (`NemoChonk-Nano-95B-A7B-Preview`) offline (96 GB tier, non-free licence notice) and Ollama `mistral-5-nano:95b-a7b` on bundled `llama.cpp b13598` ([#568](https://github.com/fmadore/Kalamu/pull/568), `4aeafdf4`), Claude Opus 5.6 / Sonnet 5.6 & Voxtral 3.1 + 2.1.0 review bug fixes and UI polish ([#560](https://github.com/fmadore/Kalamu/pull/560)), warm `llama-server` offline text embeddings ([#561](https://github.com/fmadore/Kalamu/pull/561)), offline page pre-rendering & end of December architecture checkpoint ([#562](https://github.com/fmadore/Kalamu/pull/562)), refreshed 2.1.0 EN/FR guide screenshots ([#563](https://github.com/fmadore/Kalamu/pull/563)), one-command Windows/macOS store screenshots ([#564](https://github.com/fmadore/Kalamu/pull/564), [#566](https://github.com/fmadore/Kalamu/pull/566), [#567](https://github.com/fmadore/Kalamu/pull/567)). |
| [2.1.0](release-2.1.0.md) | 21 Dec 2026 | Multimodal local search by meaning with EmbeddingGemma 2 ([#475](https://github.com/fmadore/Kalamu/issues/475), [#525](https://github.com/fmadore/Kalamu/pull/525), [#528](https://github.com/fmadore/Kalamu/pull/528)), warm `llama-server` for offline OCR & language models with RAM-tiered models (LightOnOCR-3 4B, Gemma 4 12B / 26B-A4B / 31B, Qwen 4 35B-A3B), `llama-server-vulkan` & hardware usability guidance ([#543](https://github.com/fmadore/Kalamu/issues/543), [#547](https://github.com/fmadore/Kalamu/pull/547), [#548](https://github.com/fmadore/Kalamu/pull/548), [#550](https://github.com/fmadore/Kalamu/pull/550)), offline Soma-1X Lite 2B OCR ([#521](https://github.com/fmadore/Kalamu/issues/521), [#524](https://github.com/fmadore/Kalamu/pull/524)), quick decisions on audio/video/YouTube + offline `d1-Omni-2B` & NVIDIA Nemotron 3.5 Decision 8B ([#494](https://github.com/fmadore/Kalamu/issues/494), [#545](https://github.com/fmadore/Kalamu/pull/545), [#549](https://github.com/fmadore/Kalamu/issues/549), [#555](https://github.com/fmadore/Kalamu/pull/555)), concurrent desktop app + `kalamu-cli` loopback IPC (`0600` / Windows DACL), remaining CLI parity & MSIX `AppExecutionAlias` ([#345](https://github.com/fmadore/Kalamu/issues/345), [#539](https://github.com/fmadore/Kalamu/pull/539), [#540](https://github.com/fmadore/Kalamu/pull/540), [#541](https://github.com/fmadore/Kalamu/pull/541), [#557](https://github.com/fmadore/Kalamu/pull/557)), display currency option ([#556](https://github.com/fmadore/Kalamu/pull/556)), cloud audio hardening & wider video formats ([#466](https://github.com/fmadore/Kalamu/issues/466), [#536](https://github.com/fmadore/Kalamu/pull/536), [#538](https://github.com/fmadore/Kalamu/pull/538)), unified Rust model-choice & workflow-starter rules ([#498](https://github.com/fmadore/Kalamu/issues/498), [#544](https://github.com/fmadore/Kalamu/pull/544)), first-job/keyboard polish & Mac App Store link compliance ([#553](https://github.com/fmadore/Kalamu/pull/553), [#554](https://github.com/fmadore/Kalamu/pull/554)), December architecture checkpoint ([#552](https://github.com/fmadore/Kalamu/pull/552), [#558](https://github.com/fmadore/Kalamu/pull/558)). |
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

### 1. Immediate (post-2.2.0 and next features)

- **Near-term fixes and unification**:
  - Calibrated decision thresholds ([#494](https://github.com/fmadore/Kalamu/issues/494)).
  - What is left of the December architecture checkpoint
    ([#551](https://github.com/fmadore/Kalamu/issues/551)): the screens and start-up timed on a
    real Windows PC and a real Mac with `npm run time:app`
    ([development.md](development.md#the-app-timed)), and two unused programs left out at the next
    llama.cpp pin ([decision](decisions/2026-12-22-the-rest-of-the-december-checkpoint.md)).
- **Store rollouts**: submit `2.2.0` to the Microsoft Store and follow up on `2.2.0` Mac App Store
  review.
- **Model list watch** ([#342](https://github.com/fmadore/Kalamu/issues/342)): review automated
  reports of provider model additions, retirements and price changes as they land. The next one
  dated: `gemini-3.8-flash` goes from its introductory price to $1.50 / $7.50 ($0.15 cached) on
  1 January 2027.

### 2. Validation still owed (macOS, Linux, live runs and CI)

- **December architecture checkpoint visual follow-ups**
  ([#552](https://github.com/fmadore/Kalamu/pull/552),
  [decision](decisions/2026-12-20-checkpoint-before-the-next-release.md)):
  all 14 verification items passed on `v2.1.0-rc1` / `v2.1.0-rc2` across Windows 11 ARM64 (16 GB)
  and macOS 27.2 Apple Silicon (128 GB), including live cloud fast and economy batches across all
  four providers, 16 GB two-warm-model workflow handoff, live GUI IPC (`0600` / Windows DACL) and
  kill recovery, 60-page interrupt/resume, 100-page concurrent-read responsiveness, consent
  withdrawal and all 18 historical SQLite fixtures (`1.0.0`–`2.0.0`). Only two interactive
  eyes-on-screen UI spot-checks remain optional for a future session:
  - **Review of a 100-page document (#4):** paging through a ~100-page scan and back in WebView2
    and WebKit to visually confirm rendered images and steady WebView memory.
  - **Settings consent toggle during a paused job (#8):** clicking consent withdrawal inside the
    live Settings screen while a job is paused (engine/CLI and Vitest/Playwright paths are already
    verified).
- **Mac test day** ([#389](https://github.com/fmadore/Kalamu/issues/389),
  [checklist](mac-test-day.md)): finish what the 6 December day did not reach (TestFlight,
  Part E, updated screenshots) and verify 1.14.0/1.15.0 changes on macOS — Ollama, offline OOM
  retry, YouTube non-Windows fallback, project-file round-trip with Windows, `panic.log` symbols
  ([#148](https://github.com/fmadore/Kalamu/issues/148)), and post-crash child-process cleanup
  ([#144](https://github.com/fmadore/Kalamu/issues/144)).
- **The stores' screenshots by command**
  ([decision](decisions/2026-12-22-store-screenshots-by-command.md)): `npm run screenshots:store`
  is written for Windows and the Mac, and owes on each its first run on a demo data folder, which
  is still to be made there.
- **Linux x86-64 clean-machine pass** ([#87](https://github.com/fmadore/Kalamu/issues/87),
  [decision](decisions/2026-12-11-linux-first-build.md)): test the `.deb` and AppImage with their
  bundled Vulkan helpers on real Linux hardware. Releases have carried both since
  11 December 2026, when `LINUX_PACKAGES` was set.
- **Live runs still owed**:
  - `LIVE_SET=roadmap` (`cargo run --example live`, [development.md](development.md#live-checks)):
    offline Whisper and Tesseract with networking off, GLM 5.4 batch, GPT-6.1 Terra / GPT-6.2 Sol
    / Gemini 4 Neon quality checks, mixed-provider tables of contents, OpenAI/Claude/Gemini batch
    file deletion, Voxtral 3.1 live batch, and cloud search-by-meaning embeddings.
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
  temporary.
- **Windows signing, winget and Homebrew** ([#290](https://github.com/fmadore/Kalamu/issues/290),
  [decision](decisions/2026-11-28-windows-signing.md)): apply to SignPath Foundation for signed
  GitHub installers, and submit to winget. The Homebrew tap is out.

### 4. Next increments of shipped research workflows

Issues hold detailed scope and acceptance criteria; this table tracks what remains beyond what is
already shipped. An issue marked *closed* covered the first version, which is out: what its row
lists has no open issue yet, and gets one when the work is taken up.

| Area | What remains | Tracking |
| --- | --- | --- |
| Post-interview analysis | Unguided exploratory pass, cross-interview guide coverage, local structural/prosodic markers, corpus keyness, live runs on 1–2 hour recordings | [#38](https://github.com/fmadore/Kalamu/issues/38) (closed) |
| Reviewed-result snapshots | Frozen structured results (analyses, tables of contents), reviewed-only snapshots, snapshot retention policy | [#47](https://github.com/fmadore/Kalamu/issues/47) (closed) |
| Project dictionary | Live large-field merge evaluation, shortened-forename matching, conflict-previewed import, versioned dictionary as workflow input, homonym disambiguation via text anchors | [#48](https://github.com/fmadore/Kalamu/issues/48) (closed) |
| Multi-step workflows | Multi-input steps (text + accepted dictionary), project-level & export steps, engine-computed whole-run estimates, reusing prior review corrections across reruns | [#49](https://github.com/fmadore/Kalamu/issues/49) (closed) |
| Document units (items) | Sub-page boundaries (columns/passages), printed page numbers, reusing whole-issue extractions, items as project documents, bounded combining for huge issues, image-document items | [#50](https://github.com/fmadore/Kalamu/issues/50) |
| Ordered image documents | Reordering/editing pages on existing jobs, multi-image analyses, adding image documents to projects before a job, pairing existing transcriptions with scans | [#52](https://github.com/fmadore/Kalamu/issues/52) (closed) |
| Persistent image preparation | PDF page preparation, moving a fold from the review, manual deskew, automatic crop/deskew | [#53](https://github.com/fmadore/Kalamu/issues/53) (closed) |
| Context-aware processing | Continued records rows joined on export: built for the next release ([decision](decisions/2026-12-23-finishing-shipped-features.md)); next-page/image/corrected-row context, normalised & inferred dates/places beside literal values, economy mode | [#54](https://github.com/fmadore/Kalamu/issues/54) |
| Source-linked review | Moved-block estimated lines in review, reading IDs in XML, linking analysis/TOC/record items to regions, document-scoped drawn regions, imported ALTO/PAGE alignment | [#84](https://github.com/fmadore/Kalamu/issues/84) |
| Quality review queue | Optional versioned field validation rules, invalid evidence-anchor flags (with `#47`) | [#85](https://github.com/fmadore/Kalamu/issues/85) |
| Translation | Glossary, typed or from the dictionary: built for the next release (same decision); offline translation models, economy batches for timed transcripts, preserving times after segment edits, a check that a glossary was followed | [#167](https://github.com/fmadore/Kalamu/issues/167) |
| Project file | Merging a colleague's corrections, workflow runs in `.kalamu`, OS file association, Windows ↔ macOS round-trip | [#213](https://github.com/fmadore/Kalamu/issues/213) (closed) |
| Assisted pseudonymisation | Optional replacement table in project file, additional export formats, model-proposed replacements, contextual identifiers & audio muting | [#214](https://github.com/fmadore/Kalamu/issues/214) (closed) |
| References from Zotero | Whole reference & citation key kept and exported: built for the next release (same decision), to be tried on real exports; selective overwrite, disambiguating multiple matches, filling shared project metadata | [#217](https://github.com/fmadore/Kalamu/issues/217) |
| Own servers | OpenRouter live check, OpenAI-style embeddings & reasoning, institutional auth (Azure / Vertex / Bedrock) | [#283](https://github.com/fmadore/Kalamu/issues/283) (closed) |
| Qualitative analysis export | Verifying `.qdpx` in NVivo / MAXQDA / ATLAS.ti before listing it; audio sources in `.qdpx` | [#285](https://github.com/fmadore/Kalamu/issues/285) |
| Offline / institutional diarisation | Implemented (`pyannote-segmentation-3.0` + `WeSpeaker ResNet34-LM` in pure Rust via `tract-onnx`, shared by Whisper & Cohere Transcribe 2, plus own-server `verbose_json` speaker labels); field-interview evaluation on macOS and Linux remains ([decision](decisions/2026-12-14-offline-speaker-diarisation.md)) | [#310](https://github.com/fmadore/Kalamu/issues/310) (closed) |
| Ask a project a question | Persisted/exported answers marked out of date after edits, keyword-search passages, researcher answer edits, passage selection | [#323](https://github.com/fmadore/Kalamu/issues/323) (closed) |
| Archive-box workflows | Rule-based document boundaries, whole-box workflow input from reviewed TOC items, paired OCR corrected beside scan ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Builds on `#49`, `#50`, `#52`, `#54`, `#262` |
| Quick decision thresholds | Checked on a sample decided by hand: built for the next release ([decision](decisions/2026-12-23-finishing-shipped-features.md)); tried on real boxes, the agreement of two people deciding the same sample | [#494](https://github.com/fmadore/Kalamu/issues/494) |
| Quotations of a draft | Built for the next release ([decision](decisions/2026-12-23-reading-a-corpus.md)); tried on real chapters, `.odt` drafts, quotations translated by the author | [#478](https://github.com/fmadore/Kalamu/issues/478) |
| Concordance | Built for the next release (same decision); other tables of spellings of the time, corpus keyness with `#38` | [#479](https://github.com/fmadore/Kalamu/issues/479) |
| Timeline | Built for the next release (same decision); dates of records' rows (`#54`) and Hijri dates converted | [#482](https://github.com/fmadore/Kalamu/issues/482) |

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
Version 1.12.0 is live; `2.2.0` is next to submit.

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
- **The map of a project**: filtering, and a better projection.
- **Additional servers and gateways**: Proton Lumo through an own server
  ([#436](https://github.com/fmadore/Kalamu/issues/436)), Ollama cloud models with consent, and
  OpenRouter live verification.
- **A second reading of the best passages in the search by meaning**
  ([#481](https://github.com/fmadore/Kalamu/issues/481)), after a feasibility check and an architecture checkpoint.
- **Local authority-record linking** ([#483](https://github.com/fmadore/Kalamu/issues/483), building on `#48`), **tables of contents of text files**,
  **nested collections & saved searches**, and **macOS translated application menu**.
- **Assisted TEI encoding** ([#37](https://github.com/fmadore/Kalamu/issues/37); lowest priority):
  the TEI export made by rule is built for the next release
  ([decision](decisions/2026-12-23-finishing-shipped-features.md)); names,
  dates and places marked by a model need a feasibility test first.
