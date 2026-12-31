---
title: Release notes
lede: What changed in each version, newest first. The installers, their checksums and the full notes of each version are on GitHub.
description: "What changed in each version of Kalamu, newest first: new models, new formats, corrections, with links to the full notes and downloads on GitHub."
---

Installing a new version over an earlier one keeps your jobs, settings, presets and keys, and makes
a safety copy of the job database before changing its layout. Download installers and check
`SHA256SUMS` on [GitHub Releases](https://github.com/fmadore/Kalamu/releases), or install on
Windows from the [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H). What each
feature sends and keeps is documented in the [privacy policy](privacy.html).

## 2.4.0

31 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v2.4.0)

Follows a literature review from the screening to the bibliography: answers with the passages that show
them, a comparison table, and the works a publication cites, ready for Zotero. Finds articles reprinted
across a project, takes in transcripts you already have, and works offline on recordings and texts in
African languages.

### If you used 2.3.0

- **Documents kept on this computer:** when such a document was in another project too, that one could
  send its text to a model online. It is now refused.
- **Transcripts you corrected** lost their times and their speakers in the files. Export them again.
- **Recordings made too low**, transcribed offline, can lack sentences, and **long recordings read by
  Gemini Transcribe 1** can lack minutes. Transcribe them again, with the same model.
- **PDFs corrected or translated from their own text**, those in Arabic above all: the text was often
  misread. Look at those jobs, and start again where it is wrong.
- **The ceiling of a job** (*Stop at (USD)*) could be lost before it started. A job still under way shows
  its own on its page.

### What is new

- **Answers with the passages that show them**, in your own analyses. Each quotation is looked for in the
  text, and an answer that no passage supports is set apart.
- **Reviewed selection:** the documents you kept go on to a saved pipeline, with a record of what was read.
- **Comparison table:** a project's documents and their answers side by side, each one leading back to the
  author's words.
- **Extract bibliographic references:** the works a publication cites, checked beside their page, then
  written for Zotero, EndNote or LaTeX.
- **Reused passages:** the reprints, abridgements and communiqués of a project, side by side.
- **Models:** which one made fewer errors on the pages you corrected, and what a page cost.
- **What is new in a project's folders** is said when you open it, and added if you wish.
- **Transcripts you already have:** SRT and WebVTT files are read with their times, and with their
  recording if you have it.
- **African languages on your computer:** Omnilingual ASR 1B writes a draft of recordings in Swahili, Hausa,
  Wolof, Yoruba and many others. Sunflower 9B translates between English and 67 African languages.
- **Translations looked at beside their original:** paragraphs left out, numbers changed, terms of your
  glossary set aside.
- **LibreOffice files** (`.odt`), and a warning for pages that lie on their side.
- **Sort and decide** by several questions at once, and **names that sound alike** in the dictionary.
- **In a terminal**, `kalamu-cli run` takes a list of files and puts them in a project in one command.

### Fixed

- **A PDF's own text** has its words apart, and Arabic and Hebrew in their order.
- **Minutes without a word** in a transcript are pointed out, so that you can listen to them.
- **The error rates of transcripts** no longer count the times and the speakers' names as errors, and go
  down.
- **A page read again** leaves the files of the job's other documents alone.
- **A synthesis, a brief or an answer** asked for twice is paid for once, and can be stopped.
- **Large jobs and projects** wait less: a project of 3,000 articles is saved to a file in about 1 second
  instead of 35. Speaker labels take half the time.

### When you update

- **A project file saved by 2.4.0** is not opened by 2.3.0. Update both computers before you share one.

## 2.3.0

27 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v2.3.0)

Reads a project's texts as a whole: every place a word stands, the quotations of your draft checked
against their sources, and a timeline of your documents. Translations can follow your own glossary,
results can be exported as TEI, and more languages and scripts can be read on your own computer.

### What is new

- **Words in context:** every place a word stands in a project, with the words around it, and how
  often it occurs over time and in each document.
- **Quotations:** one passage, or every quotation of a Word draft, checked against the project's
  documents and marked **Exact**, **Close**, **Differs** or **Not found**, with its page.
- **Timeline:** a project's documents by date, with collections or tags compared.
- **A glossary for translations:** you choose how your terms are translated. Only the terms found on
  a page are sent with it.
- **TEI XML** for editions, and **the whole Zotero reference** kept with each document, its citation
  key in your tables.
- **Registers:** an entry that runs over two pages is put back on one row, in a second table.
- **Quick decisions, checked:** decide a few files yourself, and see how often the model is wrong at
  the thresholds you set.
- **More languages on your computer:** recordings in Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen;
  print from Central Asia; German handwriting of the 19th century; printed Arabic and Urdu; older
  Hebrew print; and texts in Yoruba, Zulu and other African languages, to translate. Each offline
  model says what it is good for, and its licence.
- **Scans read as they land:** in a terminal, `kalamu-cli watch` reads each new file of a folder
  until you stop it. It can turn pages that lie on their side, and split double pages.
- **Soma-1X Lite on a server of your own** says where its text sits, so its pages can be saved as
  ALTO XML, PAGE XML and searchable PDF.

### Fixed

- **Tables read by Mistral OCR** are in the text. Every earlier version lost them, and left
  `[tbl-0.html](tbl-0.html)` where each one stood. A new job with the same settings reads those
  pages again, which is paid for.
- **A table on a page** shows as a table in the review, in Word and in TEI. In a text file, a tab
  separates its cells.
- **The first launch** opens on *Welcome to Kalamu*, which shows where your material would go and what
  it would cost.
- **Letters from another alphabet**, such as a Cyrillic letter in a Yoruba word, are pointed out in
  the review. They look right, and no search finds them.
- **A pseudonymised copy** is no longer sent under the document's own title, which could hold the
  person's name.
- **Your own files** are never replaced by a job's results, nor by an export unless you ask.
- **What you pay:** very long requests, photographs and Word files are estimated as they are billed.
  The spending ceiling holds in the cheaper mode. Finished answers are kept when the connection drops.
- **Quotations in a synthesis** are always the speaker's own words.
- **A page translated or corrected into nothing** fails and says so, instead of an empty file, and a
  translation that comes back as it was, word for word, is pointed out.
- **Undo** in the review no longer takes back what you corrected since.
- **A long interview's lists** keep the names you correct in them.
- **REFI-QDA files** place each quotation on its own words, and a project's holds all its documents.
- **A library's pages** stay as you fetched them when the library changes its volume.
- **A document made of two files that one job had read** opens again, and a search opens the right one of
  the two.
- **Offline transcripts** keep the same reply given by several people, one line for each, and a page that
  an offline model did not finish fails and says so.
- **Comparisons of recordings** score the same minutes, however each model cut them.
- **Two readings** chosen one right after the other in the review both stay.
- **An answer from the search by meaning** stays with its own passages when you ask the same question in
  another collection.
- **A safety copy** whose opening was cut short, by a power cut for instance, is put in place at the next
  launch.
- **Projects of thousands of documents** are quicker to fill and to export, and searching them by meaning,
  images included, needs far less memory.
- **A quick decision on thousands of files** opens and sorts quickly.
- **An accent written apart from its letter** no longer hides a word from a search, a count or a
  comparison.
- **Arabic and Hebrew** read in the right order in searchable PDF, ALTO XML and Word files.
- **Scans and photos:** a TIFF that its scanner marked as lying on its side is read upright. On a photo
  you turned, cropped or split, regions and lines are where they should be.
- **A server that starts only when it is asked** is waited for, and opening Settings no longer
  wakes it.
- **French wording corrected**, thanks to [@vashisht-k](https://github.com/fmadore/Kalamu/pull/595).

### When you update

- **`kalamu-cli export`** needs `--replace` to write again into a folder that already holds its files.
- **Soma-1X Lite on your server:** choose **Try again** beside it if you added it before.
- **A line you moved by hand** on a photo you had turned, cropped or split may now stand for other
  words: check it.
- **Names you corrected in the lists of a long interview**, read in parts, have to be corrected again.
- **A REFI-QDA file** you exported from texts saved on Windows: export it again, and check the quotations
  you had already imported.
- **An offline transcript** already made keeps a reply given by several people as one line. To have it done
  again, delete its job, choose **Clear unused results** in **Settings › Storage**, and transcribe the
  recording again.
- **A comparison of long recordings:** open it again before you quote its scores.
- **Scripts with `kalamu-cli units`:** write `id:` before an identifier made only of figures.

## 2.2.0

22 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v2.2.0)

Adds **Mistral 5 Nano** (`NemoChonk-Nano-95B-A7B-Preview`) offline and for Ollama on **bundled
`llama.cpp b13598`**, adds **Claude Opus 5.6, Claude Sonnet 5.6 and Voxtral 3.1**, keeps **offline
EmbeddingGemma 2 text embeddings warm** in `llama-server`, **pre-renders offline pages ahead of the
turn**, finishes the **December architecture checkpoint**, and fixes over a dozen bugs from the
2.1.0 review.

### What is new

- **Mistral 5 Nano offline (96 GB tier) & Ollama, on `llama.cpp b13598`:** upgrades bundled
  `llama.cpp` to `b13598` across all eight platform/accelerator archives; adds multimodal offline
  `local-llm/mistral-5-nano` (`MXFP4` + `mmproj-Q8_0`, ~55.2 GB, 96 GB+ unified/GPU memory, stating
  the non-free Mistral 5 Ecosystem Open-Weight License before download in Settings and
  `kalamu-cli`); suggests text-only `mistral-5-nano:95b-a7b` (Ollama 0.40.25+) for one-click Ollama
  download and preserves Ollama's `max` reasoning level (`low`, `high`, `max`).
- **Claude Opus 5.6, Claude Sonnet 5.6 & Voxtral 3.1:** adds the four models to the catalogue (with
  earlier models kept for saved work), retries Claude `schema_enforcement_failed`, and cuts
  streaming delta copies.
- **Warm `llama-server` for offline text embeddings & page pre-rendering:** EmbeddingGemma 2 stays
  loaded in `llama-server` between search-by-meaning queries, and offline OCR/language models
  prepare the next page ahead of the turn while the previous page is answered.
- **Interface polish & refreshed guide screenshots:** more room for jobs, consistent state labels,
  documents opening directly on results, compact offline rows, updated EN/FR guide screenshots, and
  one-command Windows/macOS store screenshot capture (`npm run screenshots:store`).

### Fixed

- **2.1.0 review fixes:** offline chat 10-minute silence timeout (not total), merge preservation of
  memos/descriptions, unsaved-change prompts, script-agnostic pseudonymisation, refused final batch
  pausing, free jobs passing the monthly ceiling, long record values, log trimming on result clear,
  wrapped BibTeX authors, Back skipping deleted items, responsive Select all on large projects, and
  `llama-server b13598` `localhost:` loopback port parsing.

## 2.1.0

21 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v2.1.0)

Adds **multimodal local search by meaning** with EmbeddingGemma 2, **warm `llama-server` execution
with RAM-tiered offline models and hardware usability guidance**, **Soma-1X Lite (2B)** and
**LightOnOCR-3 4B** offline OCR, **quick decisions on audio, video, YouTube links and offline
`d1-Omni-2B` / Nemotron 3.5 Decision 8B**, **concurrent desktop app + `kalamu-cli`** over a local
loopback channel (plus Microsoft Store MSIX packaging), a **display currency option**, and the
**December architecture checkpoint**.

### What is new

- **Warm `llama-server`, RAM-tiered offline models & hardware guidance:** offline OCR and language
  models now stay loaded across pages and pieces on Kalamu's warm loopback `llama-server`
  (including `llama-server-vulkan` on Windows/Linux and Mac App Store loopback entitlement); adds
  **LightOnOCR-3 4B**, **Gemma 4 12B**, **Gemma 4 26B-A4B**, **Gemma 4 31B** and **Qwen 4 35B-A3B**
  with automatic local RAM/GPU usability guidance (green/yellow/red).
- **Offline OCR with Soma-1X Lite (2B):** Amini's Apache-2.0 vision model for African languages,
  historical handwriting and `<block>` layout extraction.
- **Multimodal local search by meaning (EmbeddingGemma 2):** optional 555 MB multimodal projector
  enabling opt-in UI and CLI (`--media`) semantic search across images, PDF pages, audio and video.
- **Quick decisions on audio, video, YouTube & new offline decision models:** Gemini Decision 2
  audio windows, inline video and YouTube links; offline **`d1-Omni-2B`** for local audio
  decisions; and **NVIDIA Nemotron 3.5 Decision 8B** offline and suggested for Ollama.
- **Concurrent app + `kalamu-cli`, full parity & Microsoft Store MSIX:** authenticated loopback
  channel (`kalamu-ipc.json`, `0600` on macOS/Linux and user-only Windows NTFS DACL) lets
  `kalamu-cli` work live beside the open app; closes remaining CLI parity gaps (`--pipeline-file`,
  `--units`, `--as-one-document`); packages `kalamu-cli.exe` in the Microsoft Store MSIX bundle.
- **Display currency:** choose USD, EUR, GBP, CAD, CHF or AUD in Settings and `kalamu-cli`.
- **Audio hardening & video formats:** repetition-loop rejection, quality warnings, regional BCP-47
  codes, Gemini Transcribe 1 Files API uploads for > 15 min pieces, and bundled FFmpeg fallback for
  `.mov`, `.webm`, `.mkv`, `.avi`, `.mpeg` and `.mpg`.

### Fixed

- **Table of Contents combining step:** offline language models (such as `gemma-4-e2b`) and own
  servers now use the chosen model for combining instead of forcing `gemma-4-e4b`.
- **Architecture checkpoint & consent notices:** read-only SQLite reader connection for smooth UI
  reads during long jobs, `verified.json` model verification cache, explicit UI/CLI notice when
  withdrawn consent holds auto-resume, unified Rust model-choice/workflow-starter rules, unreadable
  PDF text-layer warning, removed-server comparison start, and Mac App Store link compliance.

## 2.0.0

18 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v2.0.0)

Adds **quick decisions** (cloud, own server and offline), bundles **`kalamu-cli`** with
near-complete **command-line parity**, adds **Gemini Helium** and **Mistral 5 Flash / Nano**,
brings **YouTube video visual analysis**, adds **Ollama over an SSH tunnel** and a **Homebrew
cask** for macOS, and upgrades **llama.cpp to 1.2.0**.

### What is new

- **Quick decisions (cloud, own server and offline):** screen large batches of texts, PDFs and
  images with yes/no, single-choice or ordered-scale questions returning calibrated probabilities;
  manage reusable sets in **Prompts › Question sets** (and `kalamu-cli questions`); run on
  **Gemini Decision 2**, on **your own server** (Ollama or `llama-server` via `/v1/systemone`), or
  **offline** with Liquid AI's **`d1-2B` (preview)**; sort documents at two thresholds into *Keep*,
  *To check* and *Set aside*, apply tags and a sort memo, and export CSV, Excel workbook or JSON.
- **Bundled `kalamu-cli` and command-line parity:** shipped inside the Windows installers, macOS
  disk image and Linux `.deb` package, with **Settings › General › Command line** on Windows and
  macOS to manage `PATH`; full CLI coverage for projects, search and search by meaning, themes and
  REFI-QDA, dictionary and pseudonyms, Zotero references, IIIF library volumes, pipelines, prompts,
  workflows, quick decisions, settings, keys, spending, storage, backups, diagnostics, offline
  models and own servers, documented in a six-page English and French guide.
- **Gemini Helium, Mistral 5 Flash & Nano, and EmbeddingGemma 2:** `gemini-helium` replaces
  `gemini-4-hydrogen` at the same price with `minimal` thinking; `mistral-5-flash` and
  `mistral-5-nano` replace `mistral-small-2603` and support prompted PDF/image text extraction;
  `embeddinggemma-2:270m` is now suggested for Ollama search by meaning.
- **Read a YouTube video for its visuals too:** ready-made visual notes, description and summary
  presets in New job (keeping visual notes out of subtitles), plus YouTube URL support in
  `kalamu-cli run`.
- **Ollama over an SSH tunnel & Homebrew cask:** mark a tunnelled local address as *leads to
  another computer* (`--another-computer`), and install Kalamu on Apple Silicon Macs with
  `brew install --cask fmadore/tap/kalamu`.
- **llama.cpp 1.2.0:** upgrades bundled offline engines to `1.2.0` (`build 13368`), bundles
  `llama-server`, preserves full OCR image token budgets (`3,025` for LightOnOCR-3, `4,096` for
  GLM-OCR), and links Vulkan shaders statically.

### Fixed

- **Ollama embedding dimension detection:** reads `<arch>.embedding_length_out` and
  `details.embedding_length` before `<arch>.embedding_length` so projected models like
  `embeddinggemma-2:270m` pass their trial on Ollama 0.40+.
- **Pre-release hardening:** desktop app acquires `kalamu.lock` before opening SQLite; atomic
  server address/key rotation with consent revocation; Windows `PATH` preserves `REG_SZ` /
  `REG_EXPAND_SZ` types and literal `%` entries; CLI resolves relative `--data-dir` for frozen
  workflow inputs; quick-decision probability validation, stale preview dismissal and
  same-millisecond sort ordering; server form tick preservation; and offline helper reaping, idle
  unload, VAD pause mapping and Linux keep-awake fixes.

## 1.16.0

15 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.16.0)

Adds **Cohere Transcribe 2** as a second offline speech engine, **offline speaker diarisation** for
both Whisper and Cohere Transcribe 2, **OCR correction that keeps ALTO XML, PAGE XML and
searchable PDF positions**, **OpenAI-style own-server audio transcription**, **graphics-processor
selection** in Settings, a **rearranged Settings** with a dedicated **Storage** tab, and
**creating pipelines, prompts and batch jobs from `kalamu-cli`**.

### What is new

- **Cohere Transcribe 2 offline speech engine:** Nano (528 MB, default) and 2B (1.4 GB) running on
  the processor through the bundled `transcribe-helper`, covering fourteen languages with 10 ms
  word-aligned sentence timings and Silero VAD silence gating.
- **Offline speaker diarisation:** both Whisper and Cohere Transcribe 2 now support **Label
  speakers** locally via a pure-Rust ONNX pipeline (`pyannote-segmentation-3.0` +
  `wespeaker-voxceleb-resnet34-LM`, 32.5 MB downloaded from **Settings › Offline models**), so
  sensitive interviews locked to this computer can be transcribed, diarised, analysed and exported
  to REFI-QDA offline.
- **OCR correction keeping ALTO XML, PAGE XML and searchable PDF positions:** correcting a placed
  extraction (Tesseract, Mistral OCR or LightOnOCR-3) carries word and block boxes forward into
  corrected exports, with the **OCR correction keeping the layout** preset, optional **Send each
  page’s image alongside its text** vision verification, and the **Read and correct, keeping
  positions** workflow example.
- **OpenAI-style own-server audio transcription:** self-hosted OpenAI-compatible servers exposing
  `/audio/transcriptions` are trialled automatically and support audio transcription (including
  speaker labels when returned in `verbose_json`).
- **Choose which graphics processor offline models use:** machines with multiple graphics adapters
  can choose which one offline OCR, language models and Whisper use in **Settings › Offline
  models**.
- **Rearranged Settings and Storage tab:** separates **Storage** (data folder, space breakdown,
  safety copies, clearing unused results) from **Offline models**, and renames *Other servers* to
  **Ollama and other servers**.
- **`kalamu-cli` pipelines, prompts, batch mode and exports:** create, inspect and delete saved
  pipelines (`pipelines new`, including `--pace economy` batch mode) and custom prompts
  (`prompts new`), view thinking levels in `models`, and export stored results (`export`).

### Fixed

- 33 pre-release review fixes (`v1.16.0-rc2`): Cohere partial transcript recovery and punctuation /
  CTC fallback handling, silent `whisper.cpp` stderr for clean `kalamu-cli --json`, cancellable
  helper loads and non-blocking transcription slots, dropped-block realignment and preserved
  researcher-adjusted boxes, empty-page vision recovery, exact paged snapshot estimates, relative
  CLI source paths and own-server `/` model IDs, `pipelines new` validation, workflow language and
  page-image controls, and Settings tab / Storage refresh polish.

## 1.15.0

14 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.15.0)

Brings an anthropological interview analysis workflow, French translations for the default prompts,
graceful **Pause** with **Stop now**, Markdown emphasis in reviews and Word exports, live-tested
OpenAI-style local servers, custom page labels, RIS references, project-file relinking, the first
increment of `kalamu-cli` from source, and five local Whisper transcription fixes.

### What is new

- **Anthropological interview analysis workflow:** five additional interview presets in English and
  French (emic terms and code-switching, interactional and reflexive notes, life history and social
  ties, focus groups, indirect-identifier checks); speaker roles (*Interviewer*, *Interlocutor*,
  *Interpreter*, *Other*) and fieldwork context metadata; structured `Theme — definition` interview
  guides with an optional counter-reading pass, multi-turn quotations and researcher-created
  entries; local analytic memos, a project-wide **Themes** matrix reconciled through the dictionary,
  and whole-project REFI-QDA (`.qdpx`) export; cross-interview syntheses, next-interview briefs and
  analyses on pseudonymised copies.
- **Default prompts readable in French:** when the interface is in French, **Prompts** displays
  unmodified default prompts in French (with the English prompt sent to models one click away) and
  offers **Dupliquer en français** to create an editable French copy.
- **Pause finishes the piece in flight, and Stop now:** **Pause** lets pages already in progress
  finish and keeps them across every provider; pressing Pause again (**Stop now**), Cancel or
  quitting stops local and own-server work immediately.
- **Markdown emphasis in reviews and Word exports:** italics and bold written by OCR models render
  in the text review and in `.docx` exports, while `.txt` keeps the raw marks and `#` headings stay
  literal.
- **OpenAI-style local servers live-tested:** `llama-server`, LM Studio and Unsloth Studio passed
  live discovery, trial, extraction, analysis and context-overflow testing on Windows 11 ARM64,
  with setup guides in English and French.
- **Photographs, references, dictionary and project files:** custom page labels in New job (such as
  `f. 12v` incremented automatically); spread and resolution checks run on prepared pages; `.ris`
  support in *Fill descriptions from Zotero*; saved `.kalamu` files carry photograph preparations
  and **Find the files…** relinks missing originals by SHA-256 fingerprint; pseudonymised-copy
  safeguards persist exclusions and warn after dictionary changes; vowel-tolerant dictionary
  look-alike matching.
- **Models and billing accuracy:** Gemini 4 Carbon replaces Gemini 4 Argon; Gemini 4 single-turn
  requests opt out of implicit prompt-cache writes (`cacheControl: { "mode": "OFF" }`) so unique
  pages stay at base input pricing; GPT-6 long-request pricing note above 272,000 input tokens.
- **Translated failure reasons, offline memory recovery and accessibility:** failed pieces explain
  why in the interface language; offline engines short of memory retry once automatically; YouTube
  transcripts outside Windows explain the embedded-player limit and offer **Open on YouTube**;
  keyboard skip link past the sidebar and restored focus/scroll when returning from review.
- **`kalamu-cli` (first increment, from source):** command-line companion sharing the desktop app's
  engine, settings, keychain and data folder (not yet bundled in installers; see
  [The command line](guide/command-line.html)).

### Fixed

- Five local Whisper transcription faults: `whisper-vulkan` pipe deadlock on timeouts and **Stop
  now**, duplicate words at non-pause audio cuts (including unspaced scripts), comma-containing
  dictionary prompt echoes, unspaced-script repetition loops and `U+FFFD` stripping, and a
  translation guard on `whisper-large-v3-turbo`.
- Kept-on-this-computer enforcement extended to cross-interview synthesis, next-interview briefs,
  the interview dialog and pseudonymised snapshots; cached theme syntheses retain verbatim
  quotations; concurrent synthesis/brief calls deduplicate; concurrent settings saves serialise.
- Interface fixes across the French prompt banner, audio review **Speakers** panel, local-model
  cost wording, exact keyboard shortcut modifiers, and searchable PDF availability.

## 1.14.0

11 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.14.0)

First release for Linux, model comparisons started from any finished job, one-click Ollama setup on
this computer without a terminal, **Copy text** in the review screen, Gemini Transcribe 1 and
GPT-6.3 Astra.

### What is new

- **Kalamu for Linux:** `.deb` package for Ubuntu 24.04+ and Debian 13+, and AppImage for other
  distributions with glibc 2.39+ (x86-64). Includes Vulkan GPU support for Whisper and offline
  models, and Secret Service keyring storage (GNOME Keyring, KWallet).
- **Compare with another model, from finished work:** run a second model, prompt or thinking level
  beside any finished job's set-ups; earlier results come from cache at no cost and earlier
  reviewed pages are frozen as the comparison reference.
- **Ollama on this computer without a terminal:** **Settings › Other servers** detects Ollama at
  `http://localhost:11434`, offers one-click **Add it**, and provides **Download a model** with
  suggestions matched to system memory (Gemma 4, Qwen 4, EmbeddingGemma).
- **Ollama streaming, provenance and embeddings:** live streaming with repetition guards and clean
  cancellation; capability, context and thinking discovery; exact model digest, quantisation and
  version recorded in `provenance.json` (`read_on`); model-by-model passes to avoid reloading
  weights; Ollama embedding models supported for **Search by meaning**.
- **Copy text in the review:** copy the current page's corrected text or the whole document's plain
  text directly from the review screen.
- **Models:** Gemini Transcribe 1 replaces Gemini 3.5 Transcribe (custom vocabulary up to 1,000
  terms, roughly a third cheaper); GPT-6.3 Astra replaces GPT-6.2 Astra at the same price.
- **One preparation for several photographs:** **Turn or crop…** applies the same turn, crop or
  spread split across all photographs in a job or a page range of a multi-page image file.
- **Screening, New job and Glossary:** research question input under the screening prompt,
  re-offering newly re-read documents, sample page numbers in the diagram, and six new Glossary
  entries.

### Fixed

- In-flight cost reservations for spending ceilings; audio comparisons preserving cached segment
  cuts; cache-key invalidation when changing **Largest side of a picture**; chained comparisons and
  kept-project screening fallbacks; Ollama loop detection on thinking streams and layout fixes at
  150% text size.

## 1.13.0

9 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.13.0)

Adds photograph preparation before reading, page-to-page context for registers, Zotero bibliography
import, assisted pseudonymisation, cited answers from search by meaning, safety copies in a second
folder and a monthly spending ceiling.

### What is new

- **Turn or crop a photograph:** quarter-turns, cropping and two-page spread splitting stored
  beside each photograph without altering originals, and recorded in `provenance.json`.
- **A register's page read with the page before:** sends each records page with the previous page's
  last entry so entries continuing across page breaks are marked and inferred values stay separate.
- **Fill descriptions from Zotero:** reads BibTeX and CSL JSON exports locally, matches documents
  by attachment file name or title, previews changes without overwriting existing fields, and
  supports **Undo**.
- **Pseudonyms:** define replacements in the project dictionary, inspect and override individual
  occurrences in **Show the pseudonymised copy**, and export a pseudonymised copy locally.
- **An answer from the passages found:** under Search by meaning, generate a short answer from the
  twelve closest passages with every quotation verified word for word.
- **Safety copies in a second place:** copy the newest daily job-database backup to a synced folder
  (OneDrive, Google Drive, iCloud Drive, Dropbox, Proton Drive) or external drive, and restore on a
  new computer.
- **Monthly spending ceiling** in **Settings › Spending** (**Stop all work in a month at (USD)**),
  a dedicated prompt step in New job, Z.ai GLM 5.4 and DeepSeek V4.1 Flash image support, and
  Kalamu's Zenodo DOI (`10.5281/zenodo.24730622`) in **Settings › About**.

### Fixed

- Oversized WAV/FLAC conversion before upload; retrying empty cited-analysis answers; provider
  rate-limit waiting for embeddings and batches; 15-minute timeouts removed on long Gemini/OpenAI
  answers; own-server keys bound to their address; IIIF redirect checks; macOS popover sizing,
  un-downloaded offline model handling and clearer out-of-memory errors.

## 1.12.0

1 December 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.12.0)

Adds local-only project locks, per-job spending ceilings and monthly spending ledgers, job-wide
rate-limit and offline recovery, storage management and folder moves, adjustable text size, IIIF
digital-library imports and a redacted diagnostics archive.

### What is new

- **Keep a project on this computer:** locks a project to local engines and local-network servers
  across jobs, workflows, review requests, dictionary proposals and search by meaning, recorded in
  `provenance.json` and `.kalamu` project files.
- **Spending ceilings and ledger:** per-job **Stop at (USD)** ceiling, automatic pause when a job
  runs well past its estimate, and **Settings › Spending** reporting monthly spend by provider and
  project with spreadsheet export.
- **Provider limits and lost connections:** shared per-provider pacing across calls, automatic
  pause and resume on dropped connections, optional per-minute request caps and sleep prevention
  during active jobs.
- **Storage:** **Settings › General › Storage** shows disk use by category, moves the data folder
  with integrity verification, pauses jobs on a full disk and overwrites deleted text in SQLite.
- **Text size and contrast:** zoom the interface from 80% to 150% and set review text size
  independently; Windows high-contrast theme support.
- **Digital library volumes (IIIF):** read Presentation 2 and 3 manifests, inspect rights and fetch
  pages or ranges as a single ordered document with resumable downloads.
- **Diagnostics file:** **Settings › About › Save a diagnostics file…** packages recent logs,
  versions and settings with document text, keys, usernames and server addresses stripped.

## 1.11.0

26 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.11.0)

Adds support for servers of your own (Ollama and OpenAI-compatible services), automatic daily
safety copies of the job database, searchable model pickers and six fixes from the 25 November
repository review.

### What is new

- **A server of your own:** add Ollama or an OpenAI-style server in **Settings › Other servers**;
  Kalamu runs three small trials per model and offers each model only for tasks it passed.
- **Safety copies of your jobs:** daily and pre-migration copies of `jobs.sqlite` (keeping the last
  three), integrity checks at launch and guided recovery from **Settings › General › Safety
  copies**.
- **Find a model by typing:** searchable model menu matching names, ids and providers regardless of
  case or accents.

### Fixed

- Job-wide concurrency across folders of photographs; waiting out per-minute rate limits up to five
  minutes; unsaved-changes confirmation when closing or quitting; right-to-left rendering for
  Arabic and other RTL scripts; preserving vector indexes on transient open errors; cleaning up
  copied-in originals when deleting a project.

## 1.10.1

24 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.10.1)

Repairs findings from the 23 November repository review, adds project-file verification, right-click
menus in text review and replaces Gemini 4 Argon with Gemini 4 Neon in New job.

### What is new and fixed

- **Check a project file…** validates a `.kalamu` file without opening it, and **Save to a file…**
  checks its own output before replacing an existing file.
- **Right-click menus in review** for scan regions and compared words, plus a draggable region card.
- **Gemini 4 Neon** replaces Gemini 4 Argon in New job.
- Fixed silent omission of missing frozen texts in `.kalamu` saves, accidental overwriting of
  researcher-edited spreadsheets, colliding export file names, economy-mode estimate discounts on
  unbatched tasks, cross-language screening decisions, prompt-version grouping in project tables
  and incomplete `provenance.json` records on database read errors.

## 1.10.0

22 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.10.0)

Adds research-question screening, single-file `.kalamu` project archives, three-page sample runs,
windowed long-interview analysis with custom guides, duplicate/blur photograph detection, Excel
workbook exports, French guide chapters and a first-launch welcome screen.

### What is new

- **Research-question screening:** ask a model which project documents address your research
  question, with verbatim quoted passages, page numbers, **Keep** / **Set aside** tags and
  incremental runs for newly added documents.
- **Single-file project archives (`.kalamu`):** save and reopen a project across Windows and macOS,
  optionally bundling originals, without keys or settings.
- **Try on a few pages first:** sample three pages across long documents (15+ pages) with one or
  two models before running the rest at no repeat cost for the sampled pages.
- **Long interviews and interview guides:** window long transcripts on whole turns, supply guide
  themes upfront and add researcher-selected quotations.
- **Duplicate and blurred photograph checks** on this computer, Excel (`.xlsx`) exports for every
  table, first-launch welcome without forcing an API key, translated default field labels, and the
  nine-chapter guide in French.

## 1.9.0

20 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.9.0)

Adds interview analysis with verbatim quotations, semantic search and a 2D document map,
user-drawn scan regions with targeted re-reading, passage correction, PAGE XML export, random
sampling in *What to check*, inter-model agreement statistics, translated subtitles, GPT-6.2 and
Gemini 4 Neon, and the first English user guide.

### What is new

- **Analyse this interview:** one-step interview analysis with themes, keywords and verbatim
  quotations linked to speaker labels, timestamps and audio playback.
- **Search by meaning and 2D document map:** semantic search across a project using Gemini
  Embedding 2, OpenAI embeddings, Mistral Embed or offline EmbeddingGemma 2 (310 MB).
- **Custom scan regions and targeted re-reading:** draw, move and resize regions on a scan, re-read
  a single region, correct a selected passage with a model, and add missed entries to list answers.
- **PAGE XML export** alongside ALTO XML; seeded random sampling and export in *What to check*;
  `OR` queries and two-letter words in project search; Cohen's kappa and list overlap on multi-model
  analyses; SRT/WebVTT subtitles for translated transcripts; batch file cleanup on Claude and Gemini;
  GPT-6.2 Sol/Astra and Gemini 4 Neon; and a nine-chapter English user guide.

## 1.8.0

17 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.8.0)

Adds structured records extraction (one row per entry for registers and directories), text region
overlays on scans, automatic cleanup of OpenAI and Mistral batch files, and Gemini 4 Hydrogen as
Gemini's default model.

### What is new

- **Records (one row per entry):** read registers, directories and lists page by page into an
  editable table beside the scan, exporting CSV and JSON with file, page, position and review
  flags.
- **Text regions over the scan:** overlay detected blocks, lines and words from Tesseract, Mistral
  OCR and LightOnOCR-3 directly on the scan in review.
- **Economy-mode file cleanup** at OpenAI and Mistral once batch answers are stored; **Gemini 4
  Hydrogen** and **Gemini 4 Argon** replacing older Gemini 3 models; explicit content-filter stop
  reasons; and fixes for WebView2 startup diagnostics, accented data paths for Whisper VAD and
  locale-aware list sorting.

## 1.7.0

13 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.7.0)

Adds page-by-page translation, multi-image documents in reading order, an image-description
analysis preset, models organised by tier, automatic model-line successors and performance
improvements for large jobs.

### What is new

- **Translate a text:** translate texts, PDF text layers and corrected results side by side with
  their source, preserving proper names and working inside workflows.
- **Images as pages of one document:** combine photographed pages of a letter or register in
  natural name order (re-orderable by drag or buttons) with per-page caching.
- **Image description and keywords** preset; **models by tier** (*Most capable*, *Balanced*,
  *Lightweight*); retired models replaced by successors with one-click upgrade on saved pipelines;
  Claude Fable 5.2, Gemini 4 Carbon/Hydrogen and Mistral Large 4; 24/32-bit AIFF support; and
  faster progress tracking on multi-thousand-file jobs.

## 1.6.0

10 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.6.0)

Adds offline text analysis with Gemma 4, GPU-accelerated Whisper on Windows via Vulkan, working
voice-activity detection so Whisper skips silence and music, faster pausing and macOS menu-bar
improvements.

### What is new

- **Offline analyses with Gemma 4 (E4B and E2B):** run analyses, tables of contents and corrections
  locally via llama.cpp on GPU (Metal or Vulkan) or CPU.
- **Whisper on Windows GPUs (Vulkan):** bundled `whisper-vulkan.exe` with automatic CPU fallback
  and device provenance.
- **Working voice-activity detection (VAD)** skipping silence and music, sub-30-second pausing,
  hallucination/prompt-echo filtering, macOS application/Help menus and a macOS quit crash fix.

## 1.5.0

7 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.5.0)

Adds offline OCR vision models (LightOnOCR-3 and GLM-OCR) for degraded print, columns and tables,
Whisper custom vocabulary, English translation and Metal GPU support on macOS.

### What is new

- **Offline OCR models:** **LightOnOCR-3 1B** (with block positions for ALTO XML and searchable
  PDF) and **GLM-OCR** (strong on tables and CJK) running locally via llama.cpp on Metal, Vulkan or
  OpenCL, with measured per-page speed shown after the first pages.
- **Whisper improvements:** custom vocabulary lists (fillable from a project's dictionary),
  translation into English, dynamic language tracking across recordings, word-timed subtitle splits
  and Metal GPU acceleration on macOS.
- Custom prompts in workflow steps, right-click renaming in analysis lists, and a searchable
  Tesseract language list in Settings.

## 1.4.1

5 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.4.1)

First version built for the Mac App Store (App Sandbox), adds one-time per-provider consent before
sending files to cloud providers, and fixes ALTO/searchable-PDF placement for hand-typed pages and
EXIF image orientation.

## 1.4.0

4 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.4.0)

Adds offline printed-text OCR with Tesseract, ALTO XML word-level export, the **All jobs** table,
full-width layouts with larger type, smoother scan zooming in review, and signed and notarised
macOS disk images.

## 1.3.0

3 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.3.0)

Adds the French interface, full-text project search (ignoring accents and Arabic vowel marks), the
**What to check** queue, archival source descriptions and customisable export profiles (including
Dublin Core / Omeka S columns).

## 1.2.0

3 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.2.0)

Turns table-of-contents entries into separate extractable and analysable items, simplifies the
default prompt library to one prompt per material type, and renames the data folder to `Kalamu
Data` (Windows) / `Kalamu` (macOS).

## 1.1.2

2 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.1.2)

First release for Macs with Apple Silicon (macOS 13+), adds Gemini 3.5 Transcribe with speaker
labels and timestamps, and filters transcription languages to each model's documented list.

## 1.1.1

2 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.1.1)

Adds per-job context menus in the sidebar, inline glossary popovers, scroll-preserving correction
editing and a 16-page 1915 newspaper issue in `kalamu-samples.zip`.

## 1.1.0

2 November 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.1.0)

Adds **Projects** (collections, tags, preferred results), the **Project dictionary** for name
reconciliation, multi-step **Workflows** with review pauses, *Use this text in a new job*,
multi-page text extraction calls and configurable reasoning levels.

## 1.0.0

30 October 2026 · [Download & full notes on GitHub](https://github.com/fmadore/Kalamu/releases/tag/v1.0.0)

First stable release for the Microsoft Store: adds in-review search, the built-in **Glossary**,
**Report a problem**, a unified review frame across text, analysis and tables of contents,
truncation and modified-file checks, error-rate scoring after review, per-request provenance and
third-party licence notices.

## Earlier pre-releases

- **0.4.0** (29 October 2026 · [GitHub release](https://github.com/fmadore/Kalamu/releases/tag/v0.4.0)):
  added **Detailed table of contents**, **Correct existing text**, New job's task diagram, DeepSeek
  V4.1 Flash via Mistral and direct audio playback in review.
- **0.3.0** (28 October 2026 · [GitHub release](https://github.com/fmadore/Kalamu/releases/tag/v0.3.0)):
  first test build under the name **Kalamu** (formerly Scriptorium) for Windows x64 and ARM64;
  added Economy mode (batch APIs), YouTube transcription via Gemini, pipeline import/export,
  direct image analysis, page thumbnails and JPEG 2000 / JBIG2 preview fixes.
