Kalamu 1.15.0 brings a full anthropological interview analysis workflow, French translations for
the default prompts, graceful **Pause** with **Stop now**, Markdown emphasis in reviews and Word
exports, live-tested OpenAI-style local servers, custom page labels, RIS references, project-file
relinking, and five local Whisper transcription fixes. For what 1.14.0 changed, see the
[1.14.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.14.0).

## What is new since 1.14.0

- **Anthropological interview analysis workflow**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-13-anthropological-interview-analysis.md)).
  Built for qualitative fieldwork across many interviews:
  - **Five additional interview presets** (in English and French): emic terms and code-switching,
    interactional and reflexive notes, life history and social ties, focus groups, and
    indirect-identifier checks.
  - **Speaker roles and fieldwork context**: assign roles (*Interviewer*, *Interlocutor*,
    *Interpreter*, *Other*) on transcripts and frozen snapshots, and record fieldwork context
    metadata alongside archival descriptions.
  - **Structured interview guides and counter-reading**: supply `Theme — definition` lines in
    your interview guide, enable an optional counter-reading pass for disconfirming passages,
    anchor multi-turn/multi-speaker quotations, and add researcher-created entries in review.
  - **Analytic memos, Themes matrix and whole-project REFI-QDA export**: write local analytic
    memos (exported to Markdown and REFI-QDA), inspect every interview's themes across a project
    in the **Themes** matrix (reconciled through the project dictionary), and export the whole
    project as a schema-valid `.qdpx` file with fieldwork variables, cases, memos as notes, and
    tag sets.
  - **Cross-interview synthesis, next-interview briefs and pseudonymised-copy analysis**: generate
    verified cross-interview theme syntheses and next-interview briefs backed by word-for-word
    quotations, and run analyses directly on a document's pseudonymised copy.
- **Default prompts readable in French**
  ([#435](https://github.com/fmadore/Kalamu/issues/435)).
  When the interface is in French, **Prompts** displays unmodified default prompts in French
  (marked as a read-only translation, with the English text sent to models one click away), and
  offers **Dupliquer en français** to create an editable French prompt of your own.
- **Pause finishes the piece in flight, and Stop now**
  ([#388](https://github.com/fmadore/Kalamu/issues/388),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-12-pause-finishes-the-piece-in-flight.md)).
  **Pause** lets pages already in progress finish and keeps them across every provider; pressing
  Pause again (**Stop now**), Cancel or quitting stops local and own-server work immediately.
- **Markdown emphasis in the review and Word exports**
  ([#388](https://github.com/fmadore/Kalamu/issues/388),
  [review](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-12-markdown-emphasis-in-the-review.md),
  [Word](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-13-word-sets-emphasis.md)).
  Italics and bold written by OCR models render as italics and bold in the text review and in
  `.docx` exports, while `.txt` keeps the raw marks and `#` headings stay literal in both.
- **OpenAI-style local servers live-tested**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-13-openai-style-servers-tested.md)).
  `llama-server`, LM Studio and Unsloth Studio passed live discovery, trial, extraction, analysis
  and context-overflow testing on Windows 11 ARM64, with dedicated setup guides in English and
  French.
- **Photographs, references, dictionary and project files**:
  - **Custom page labels** ([#52](https://github.com/fmadore/Kalamu/issues/52)): label
    photographs in New job (e.g. `f. 12v`, automatically incremented to `f. 13r`, `f. 13v`, …),
    shown in review and written to exports.
  - **Input checks on prepared pages** ([#53](https://github.com/fmadore/Kalamu/issues/53)):
    spread and resolution warnings evaluate each photograph after your turn, crop or fold split.
  - **RIS bibliography files** ([#217](https://github.com/fmadore/Kalamu/issues/217)): *Fill
    descriptions from Zotero* now reads `.ris` exports alongside BibTeX and CSL JSON.
  - **Project-file preparations and *Find the files…***
    ([#213](https://github.com/fmadore/Kalamu/issues/213)): saved `.kalamu` files carry
    photograph preparations, and **Find the files…** relinks missing originals in a chosen folder
    by SHA-256 fingerprint (ignoring files with the same name but different content).
  - **Pseudonymised-copy safeguards** ([#214](https://github.com/fmadore/Kalamu/issues/214)):
    names left as written persist across reopens, and exporting a copy made before a dictionary
    change is refused until refreshed.
  - **Vowel-tolerant dictionary matching** ([#48](https://github.com/fmadore/Kalamu/issues/48)):
    names differing only in vowels (*Muhammad* / *Mohamed*) and shortened forenames are flagged
    as look-alikes.
- **Models and billing accuracy**:
  - **Gemini 4 Carbon** replaces Gemini 4 Argon (catalogue revision 14,
    [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-12-gemini-4-argon-replaced-by-carbon.md)).
  - **Gemini 4 prompt-cache opt-out**
    ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-11-gemini-4-cache-writes.md)):
    single-turn requests send `cacheControl: { "mode": "OFF" }` so unique pages are billed at
    the base input rate rather than 1.25×.
  - **GPT-6 long-request pricing note** (catalogue revision 15): notes OpenAI's higher rate
    above 272,000 input tokens.
- **Translated failure reasons, offline memory recovery and accessibility**
  ([#380](https://github.com/fmadore/Kalamu/issues/380),
  [#377](https://github.com/fmadore/Kalamu/issues/377),
  [#388](https://github.com/fmadore/Kalamu/issues/388)):
  every failed piece explains why in the interface language; offline engines short of memory
  retry once automatically before failing with clear guidance; YouTube transcripts outside
  Windows explain the embedded-player restriction immediately and offer **Open on YouTube**; a
  skip link moves past the sidebar on Tab, and focus and scroll position are restored when
  returning from a review.
- **`kalamu-cli` (first increment, from source)**
  ([#345](https://github.com/fmadore/Kalamu/issues/345)):
  a command-line companion sharing the same engine, settings, keychain and data folder as the
  desktop app (not yet bundled in installers).

The [guide](https://kalamu.frederickmadore.com/guide/) explains each feature in English and
French, and the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective
13 December 2026) documents what each sends and keeps.

## Fixed

- **Five local audio transcription faults**
  ([#466](https://github.com/fmadore/Kalamu/issues/466)):
  - **Vulkan helper pipe deadlock**: `whisper-vulkan` stdin writes run on a dedicated thread so
    timeouts and **Stop now** apply from the start of the write and stop a stalled helper cleanly.
  - **Duplicate words at non-pause audio cuts**: overlapping segments straddling a 2-second cut
    trim repeated opening words (or characters in Chinese, Japanese, Thai, Khmer and other
    unspaced scripts) and clamp `start_ms` so timestamps never move backwards; uncorrected piece
    text is trimmed too.
  - **Comma-containing dictionary prompt echoes**: Whisper's echo check splits prompt entries on
    commas with term indices so multi-term echoes like *Ki-Zerbo, Joseph, Madore, Frédérick* are
    dropped while a single name spoken alone is preserved.
  - **Unspaced-script loops, `U+FFFD` and punctuation**: Whisper's repetition filter compares
    characters (spans up to 16) in unspaced scripts, strips `U+FFFD` replacement characters, and
    breaks sentences on `。`, `？`, `！` and `؟`.
  - **Turbo translation guard**: `Whisper::process` refuses `translate: true` for
    `whisper-large-v3-turbo` with `ProviderError::Unsupported` (complementing job-creation
    clearing).
- **Kept-on-this-computer enforcement, caching and concurrency**
  ([#463](https://github.com/fmadore/Kalamu/issues/463),
  [#464](https://github.com/fmadore/Kalamu/issues/464),
  [#465](https://github.com/fmadore/Kalamu/pull/465)):
  kept-project locks now cover cross-interview synthesis, next-interview briefs, the interview
  dialog and pseudonymised snapshots; cached theme syntheses retain their word-for-word
  quotations; simultaneous synthesis or brief requests deduplicate into one API call; concurrent
  settings saves are serialised; Whisper models are leased only while transcribing (#388);
  and **Connect** refuses a server requiring a key when none is entered (#388).
- **Interface and layout fixes** (verified on `v1.15.0-rc2` and `rc3`):
  the French prompt translation banner no longer compresses the instructions textarea onto the
  next field; audio review's **Speakers** panel keeps Name inputs wide beside the Role selector
  across window widths; the interview analysis dialog shows *nothing to pay, on this computer*
  instead of `$0.000` for local models; shortcuts match exact modifiers only; language pickers
  highlight the keyboard-selected option; searchable PDF is offered for PDFs only; and search
  answers distinguish model refusals from failed quotation checks (#388).

## Behind the scenes

- **Pre-1.15 architecture checkpoint**
  ([#465](https://github.com/fmadore/Kalamu/pull/465),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-14-checkpoint-before-1-15.md)):
  unified single-call engine path (`project_call.rs`) shared by search answers, theme syntheses
  and next-interview briefs; remaining database and disk commands moved off the main thread;
  large frontend collections replaced whole via `$state.raw` with bounded page-thumbnail caching
  (600 pages); i18n catalogs split by feature under `src/lib/i18n/en/` and `fr/`; providers HTTP
  module split; shell locking and platform synced-folder detection centralised; CI archive
  downloads verified against pinned SHA-256 checksums; and compatibility fixtures generated from
  migrations.
- Updated PDF, image and spreadsheet crates (`lopdf` 0.48, `hayro` 0.10, `calamine` 0.40) and
  frontend fonts/icons.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_1.15.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_1.15.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_1.15.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later).
  Open it and drag Kalamu to Applications.
- `Kalamu_1.15.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives). Install it with `sudo apt install ./Kalamu_1.15.0_amd64.deb`, which also installs
  what it needs.
- `Kalamu_1.15.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_1.15.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_1.15.0_x64-symbols.zip` and `Kalamu_1.15.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp, offline Whisper and offline Tesseract, and the Windows
and Linux downloads bundle Whisper's Vulkan helper; their models and language data are downloaded
from Settings when wanted. Installing 1.15.0 over an earlier version keeps your jobs, settings,
presets and keys, and makes a safety copy before the update. **The job database's layout
changes**: its first launch adds failed-piece reason codes, speaker roles, fieldwork context
metadata, local analytic memos, persistent pseudonymised exclusions and cached synthesis
quotations. Once 1.15.0 has opened it, an earlier version refuses it.

## Known limitations

Those of [1.14.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.14.0.md#known-limitations)
still hold, with these updates:

- **Other servers (OpenAI-style)**: `llama-server`, LM Studio and Unsloth Studio passed live
  testing on Windows 11 ARM64; OpenRouter and OpenAI-style embedding endpoints remain untested
  against live servers.
- **Gemini 4 prompt-cache opt-out**: `cacheControl: { "mode": "OFF" }` passed live on Gemini 4
  Hydrogen's normal endpoint during `v1.15.0-rc1`; the batch endpoint remains to confirm live
  before 12 January 2027.
- **Whole-project REFI-QDA (`.qdpx`)**: exports pass strict `Project.xsd` 1.0 schema checks, but
  opening them by hand in NVivo, MAXQDA and ATLAS.ti is still owed before Store listings name it.
- **macOS and Linux**: no Mac test day or clean-machine Linux Vulkan GPU test was held on 1.15.0;
  all Windows (`x64`, `arm64`), macOS (signed & notarised `.dmg`) and Linux builds, CI Rust
  tests, WebKit UI tests (433 passed) and `App driven` flows passed on `v1.15.0-rc3`.
- **`kalamu-cli`**: built from source only; bundling in installers and Store packages is planned
  for a later release.

## Included software

Unchanged since 1.14.0: see
[the 1.14.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.14.0.md#included-software)
and [the 1.10.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.10.0.md#included-software).
