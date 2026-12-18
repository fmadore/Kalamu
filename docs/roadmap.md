# Roadmap

What is built, what is next, and what is still open. The [specification](specification.md) says
what the app must do; [decisions](decisions/) record why it is built as it is. Each stage ends
with an architecture review (see [AGENTS.md](../AGENTS.md)).

## Status (18 December 2026)

**Version 1.16.0** ([notes](release-1.16.0.md)) was tagged on 15 December 2026.
It already included a command line for pipelines, prompts and batch jobs. The next
release packages it with the app and extends its coverage.

| Where | Version | Since |
| --- | --- | --- |
| GitHub releases (Windows x64/ARM64 installers, signed & notarised macOS `.dmg`, Linux x86-64 `.deb` & AppImage) | [1.16.0](https://github.com/fmadore/Kalamu/releases/tag/v1.16.0) | 15 December 2026 |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 1.12.0 live; 1.15.0 to follow | 8 December 2026 |
| Mac App Store | 1.10.1 (build 41) in App Review | 24 November 2026 |

**Since 1.16.0**

- [Architecture checkpoint before the next candidate](decisions/2026-12-18-release-checkpoint.md).
  The release number is still open.

- **Local transcription faults**: a line's end no longer stretched across removed silence
  ([#488](https://github.com/fmadore/Kalamu/issues/488)); idle models released off the async
  workers and before their files are deleted, download checks off them too
  ([#490](https://github.com/fmadore/Kalamu/issues/490)); a helper's process id released before
  it is reaped, helper errors that are not UTF-8 kept, a cut frame header told from a clean end
  ([#491](https://github.com/fmadore/Kalamu/issues/491)); the Linux keep-awake lock ended
  without an orphan ([#489](https://github.com/fmadore/Kalamu/issues/489)).
- **Read a YouTube video** ([#476](https://github.com/fmadore/Kalamu/issues/476),
  [decision](decisions/2026-12-15-youtube-read-the-picture.md)): a transcript, a transcript
  with visual notes (left out of subtitles), a visual description or a summary, in one call
  with the picture; `kalamu-cli run` takes YouTube links; the diagram's send step fixed. A live
  Gemini run on real videos is owed.
- **`kalamu-cli` in the app** ([#345](https://github.com/fmadore/Kalamu/issues/345),
  [decision](decisions/2026-12-15-the-command-line-in-the-app.md)): carried in the Windows
  installers, the macOS disk image and the Linux `.deb`; Settings › General › *Command line*
  puts it on the PATH and takes it off; the guide says how. From now on what the app can do the
  command line can do too ([what is missing](command-line-parity.md)).
- **Command-line gaps, first wave** ([parity list](command-line-parity.md),
  [decision](decisions/2026-12-16-command-line-parity-first-wave.md)): `run` on folders, with
  `--dry-run` and `--text-of`; `retry`, `rename`, `delete`, `text`, `export --source`;
  `projects` (documents, collections, tags, jobs tied, a project file, memos, exports);
  `settings`, `keys`, `spending`, `storage`, `copies`, `diagnostics`, `about`,
  `models --refresh`. What the app's commands did around those calls moved into the engine and
  `headless/`, so both shells run it.
- **Command-line gaps, second wave**
  ([decision](decisions/2026-12-16-command-line-parity-second-wave.md)): pipelines exported and
  imported; prompts edited, duplicated, deleted, exported, imported; `workflows` and `runs`
  (exit code 9 when a step waits for approval); a project's `search`, `meaning` and `themes`;
  `servers`, `ollama`, `offline`; `copies second-place`. Consent to the search by meaning can
  be held for one run without being recorded.
- **Command-line gaps, third wave**
  ([decision](decisions/2026-12-16-command-line-parity-third-wave.md)): `compare` and `sample`;
  a project's descriptions, references, dictionary and pseudonyms; `run` without a saved
  pipeline, on a project's documents or on a library's IIIF volume; pipelines of several models;
  `interview` and `projects screen`; workflows built step by step and run on a project;
  `profiles`, `qda`, `units`. Four rules left the front end for Rust, each proven unchanged by a
  fixture: the comparison request, the workflow editor's steps, the interview's and the
  screening's jobs, and (for the command line only, #498) the set-up a new job starts with.
- **A server reached through an SSH tunnel** ([#502](https://github.com/fmadore/Kalamu/issues/502),
  [decision](decisions/2026-12-16-a-server-reached-through-a-tunnel.md)): *This address leads
  to another computer (for example an SSH tunnel)*, offered for an address of this computer,
  makes the server one on the network for consent, a project kept on this computer and the
  search by meaning, by one rule; downloads stay offered, to the server's disk, with suggestions
  for the server's memory as typed; `servers --another-computer` and `ollama --server`. Not yet
  tried on a real tunnel or a Mac.
- **Quick decision** ([#494](https://github.com/fmadore/Kalamu/issues/494),
  [types](decisions/2026-12-16-quick-decision-types.md),
  [Gemini](decisions/2026-12-17-quick-decision-gemini.md)): a task that asks each file the same
  closed questions (yes or no, a choice, a scale) and keeps the probabilities a decision model
  answers. Built: question sets made, saved and shared in **Prompts › Question sets** and with
  `kalamu-cli questions`; New job's *Quick decision* and `kalamu-cli run` on pictures, PDFs and
  text with Google's Gemini Decision 2, a level of detail, the estimate, consent, the ceiling and
  the kept-project refusal; a sortable table of results; CSV, workbook and JSON exports; *Sort
  and decide*
  ([decision](decisions/2026-12-17-quick-decision-sort.md)): thumbnails ordered by one question,
  two thresholds, a band to check by hand, and *Kept* / *Set aside* applied to the project's
  documents with a memo of what was decided, also as `kalamu-cli decide`; a quick decision on
  a server of the researcher's own
  ([decision](decisions/2026-12-17-quick-decision-own-server.md)): llama.cpp's server and
  Ollama through `/v1/systemone`, the task earned in a trial, texts, pictures and pages;
  llama.cpp moved to 1.2.0 ([decision](decisions/2026-12-17-llama-cpp-1-2-0.md)); and a quick
  decision offline ([decision](decisions/2026-12-17-quick-decision-offline.md)): Liquid AI's
  d1-2B, downloaded on request and run through the bundled llama.cpp server on this computer
  alone, texts, pictures and pages, offered as a preview; all in the app and `kalamu-cli`. Not
  yet tried against Google's live service, a real llama.cpp server or Ollama, with a real
  answer from d1-2B, in a real window or on a Mac; whether the Mac App Store's sandbox lets the
  bundled server listen is open. Next: recordings and videos.

**In 1.15.0**

- **Anthropological interview analysis workflow**
  ([decision](decisions/2026-12-13-anthropological-interview-analysis.md)): five additional
  interview presets (emic terms & code-switching, interactional/reflexive notes, life history &
  social ties, focus groups, indirect-identifier checks), speaker roles, `Theme — definition`
  guides and optional counter-reading pass, researcher-added entries, fieldwork context metadata,
  local analytic memos (Markdown & REFI-QDA), the project **Themes** matrix, whole-project
  `.qdpx` export, verified cross-interview theme synthesis and next-interview briefs, and
  pseudonymised-copy analysis.
- **Reliability and workflow polish**: offline out-of-memory retry ([#380](https://github.com/fmadore/Kalamu/issues/380)),
  YouTube fallback outside Windows ([#377](https://github.com/fmadore/Kalamu/issues/377)),
  graceful **Pause** with **Stop now** and Markdown emphasis in review & Word exports
  ([#388](https://github.com/fmadore/Kalamu/issues/388)), translated failed-piece reasons,
  French default prompts with *Duplicate in French* ([#435](https://github.com/fmadore/Kalamu/issues/435)),
  vowel-tolerant dictionary matching ([#48](https://github.com/fmadore/Kalamu/issues/48)),
  RIS bibliography import ([#217](https://github.com/fmadore/Kalamu/issues/217)),
  persistent pseudonymised exclusions and stale-export guards ([#214](https://github.com/fmadore/Kalamu/issues/214)),
  custom page labels ([#52](https://github.com/fmadore/Kalamu/issues/52)),
  input checks on prepared pages ([#53](https://github.com/fmadore/Kalamu/issues/53)),
  project-file image preparations and *Find the files…* relinking ([#213](https://github.com/fmadore/Kalamu/issues/213)),
  `kalamu-cli` first increment ([#345](https://github.com/fmadore/Kalamu/issues/345)), then
  pipelines (model, prompt, reasoning, languages, formats, folder) and prompts made from it
  ([decision](decisions/2026-12-15-pipelines-and-prompts-from-the-command-line.md)),
  catalogue revisions 14–15 (Gemini 4 Carbon replacing Argon; GPT-6 >272k pricing note),
  live-tested `llama-server`, LM Studio and Unsloth Studio
  ([decision](decisions/2026-12-13-openai-style-servers-tested.md)),
  and the pre-1.15 architecture checkpoint
  ([decision](decisions/2026-12-14-checkpoint-before-1-15.md),
  [#465](https://github.com/fmadore/Kalamu/pull/465)).

**What has been tried.** All core paths are tested against recorded provider fixtures and driven
in CI on Windows x64/ARM64 and macOS. Live API runs cover Gemini, OpenAI, Claude and Mistral
(including economy batches; see [live runs](decisions/2026-11-03-live-runs.md)) and local Ollama,
`llama-server`, LM Studio and Unsloth Studio on Windows 11 ARM64. Full hand-run passes are
recorded in [windows-test-pass.md](windows-test-pass.md#results) (`1.8.0` to `1.15.0-rc`) and
[mac-test-day/2026-12-06/results.md](mac-test-day/2026-12-06/results.md) (`1.13.0` on an M1 Mac
mini).

## Done

Detailed release notes live in `docs/release-*.md` and design rationale in [decisions/](decisions/).

| Release | Date | Highlights |
| --- | --- | --- |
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

### 1. Immediate (1.15.0 release and near-term reliability)

- **Finish `1.15.0` rollout**: approve the `release` environment deployment on GitHub, bump
  `latest_version` in `crates/catalog/catalog.json` once published, and submit `1.15.0` to the
  Microsoft Store and Mac App Store.
- **Offline transcription with Cohere Transcribe 2**
  ([#397](https://github.com/fmadore/Kalamu/issues/397),
  [decision](decisions/2026-12-14-cohere-transcribe-2.md)): implemented
  with `helpers/transcribe-helper` (`transcribe-cpp` 0.6.0, processor-only, Nano and 2B GGUF with
  Silero VAD and word-timed sentences); real-recording validation on macOS and Linux remains for
  the next test pass.
- **Checkpoint before 1.16** ([decision](decisions/2026-12-15-checkpoint-before-1-16.md)): what
  Whisper and Cohere Transcribe 2 share written once (`offline/src/transcription/`), five long
  files of `offline` split, `kalamu-cli export` writing through the engine (the app's file names,
  positions kept on a correction), and a translation or a language a speech engine cannot do
  refused before the job starts.
- **Choosing the graphics processor**
  ([decision](decisions/2026-12-15-which-graphics-processor.md)): among graphics cards, Kalamu
  now takes the one with the most memory, and on a computer with more than one usable graphics
  processor (Windows and Linux) Settings › Offline models lets the researcher choose which one
  Whisper, the OCR models and the language models use, stored by the device's name. Not yet
  tried on a computer with two cards; the tester's computer (a Radeon driving the screens beside
  an NVIDIA card) is the first check.
- **Settings rearranged** ([decision](decisions/2026-12-15-settings-rearranged.md)): a
  *Storage* tab after *General* holds the data folder with *Move…*, *Stored answers* and *Safety
  copies*, so *General* keeps *Processing*, *Models* and *Appearance and language*, the two text
  sizes now under that one heading; the servers' tab is *Ollama and other servers*. *Offline
  models* is shortened: shorter model descriptions, the graphics processor in a block of its own
  at the top, downloaded models first, and a pointer to Ollama. Nothing changes in what Kalamu
  does, sends or keeps; the guide's Settings screenshots are retaken at the next screenshot
  session.
- **Audio transcription follow-ups and Live Translation parity**
  ([#466](https://github.com/fmadore/Kalamu/issues/466),
  [#283](https://github.com/fmadore/Kalamu/issues/283)): the five local transcription faults
  landed in `1.15.0`; the remaining local hardening (short-window language reuse, Silero VAD
  single-thread guard, session integrity `(size, mtime)` cache, single Vulkan `Response::Failed`
  retry with structured helper-death diagnostics, intra-piece live progress, real Cohere CI smoke
  test) and OpenAI-style own-server `/audio/transcriptions` support are implemented. Cloud transcription live validation stays open.
- **Gemini 4 Hydrogen batch `cacheControl: { "mode": "OFF" }`** (before 12 January 2027,
  [decision](decisions/2026-12-11-gemini-4-cache-writes.md)): the live normal endpoint passed on
  `v1.15.0-rc1`; confirm the batch endpoint accepts `cacheControl: { "mode": "OFF" }` live too.
- **Model list watch** ([#342](https://github.com/fmadore/Kalamu/issues/342)): review automated
  reports of provider model additions, retirements and price changes as they land.

### 2. Validation still owed (macOS, Linux, live runs and CI)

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

- **`kalamu-cli`** ([#345](https://github.com/fmadore/Kalamu/issues/345)): carried in the direct
  installers with Settings › General › *Command line* (see above, to try on a real Windows PC
  and Mac). Still open: the gaps left in
  [command-line-parity.md](command-line-parity.md) after three waves (several images of one's own read as one document with
  page labels, a table of contents' items read in a new job, a run straight from an exported
  file, a photograph's checks), New job's form asking Rust for its model choice (#498), the AppImage, the handoff to the app when it
  is open on the same data folder, and the store packages last (an MSIX execution alias; a
  sandboxed program for the Mac App Store).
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
| Unreadable text layers | An input check that warns before *Correct existing text* or *Translate a text* is spent on a garbled text layer, and suggests *Extract text* | [#480](https://github.com/fmadore/Kalamu/issues/480) |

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
Version 1.12.0 is live; `1.14.0` / `1.15.0` follow once the 1.15.0 release is signed off.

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
