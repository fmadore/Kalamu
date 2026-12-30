# Kalamu

[![Release](https://img.shields.io/github/v/release/fmadore/Kalamu?label=Release&color=2d4a5e)](https://github.com/fmadore/Kalamu/releases)
[![Platforms](https://img.shields.io/badge/Platforms-Windows%2011%20%7C%20macOS%2014%2B%20%7C%20Linux-3a3d42)](#install)
[![Licence: MIT](https://img.shields.io/badge/Licence-MIT-3a3d42)](LICENSE)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24730622.svg)](https://doi.org/10.5281/zenodo.24730622)
[![Website](https://img.shields.io/badge/Website-kalamu.frederickmadore.com-2d4a5e)](https://kalamu.frederickmadore.com/)

A desktop app for Windows, macOS and Linux for reading scanned and handwritten documents, transcribing
interviews and analysing texts with your choice of AI provider, a server of your own or offline,
without Python, Colab or the command line. Every result opens side by side with its original
source: differences between models are highlighted, and your corrections never overwrite the AI
output.

*Kalamu* is Swahili for pen, from the Arabic *qalam*.

**Windows 11 (x64 and ARM64) · macOS 14 and later (Apple Silicon) · Linux x86-64 (Ubuntu 24.04 and later) · English and French interface (German planned) · MIT licence**

<a href="https://apps.microsoft.com/detail/9MXT5555BZ1H?referrer=appbadge&mode=direct"><img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft" height="48"></a>&nbsp;&nbsp;<a href="https://github.com/fmadore/Kalamu/releases"><img src="https://img.shields.io/badge/Download_for_Windows%2C_macOS_%26_Linux-GitHub_Releases-24292f?style=for-the-badge&logo=github&logoColor=white" alt="Download for Windows, macOS and Linux on GitHub Releases" height="48"></a>&nbsp;&nbsp;<a href="https://buymeacoffee.com/fmadore"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="48"></a>

Free, with every feature included. Browse the [website](https://kalamu.frederickmadore.com/) and
[user guide](https://kalamu.frederickmadore.com/guide/) (also
[en français](https://kalamu.frederickmadore.com/guide/fr/)); if Kalamu is useful to your work,
you can [support its development](#support-development).

**Status:** the latest version for Windows, macOS and Linux is on the
[releases page](https://github.com/fmadore/Kalamu/releases) ([release notes](docs/releases.md)). The
[Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) follows a little later, and the
Mac App Store build is in Apple's review ([which version is where](docs/roadmap.md#where-things-stand)).
Text extraction, transcription, analysis and translation have been tested live against the Gemini,
OpenAI, Claude and Mistral APIs. Offline Whisper and the cheaper batch mode have had fewer live
runs, so try a small job first. See the [roadmap](docs/roadmap.md) and [Install](#install).

## What it does

### Read, transcribe, correct, translate and analyse

- **Extract text** from printed or handwritten PDFs, images and digital-library volumes fetched
  straight from a IIIF manifest address (Gallica, the Bodleian, the Internet Archive and others)
  using Gemini, OpenAI, Claude or Mistral. Offline, Tesseract handles clean print for free with
  word-level coordinates on the page (speed depends on your CPU), while local OCR vision models
  (LightOnOCR-3, GLM-OCR) handle degraded print, multi-column newspapers and tables. Vision models
  run slowly on a CPU and much faster on a GPU (Apple Silicon, or Vulkan on Windows and Linux),
  and like any
  language model they can hallucinate text that is not on the page. Keep original line breaks or
  join lines into running text, and process pages individually or in small batches while still
  reviewing page by page. You can also read a folder of photographed pages as a single document
  (in natural filename order, page 2 before page 10, or your own order), and turn, crop or split a
  photographed spread, with each preparation remembered for later jobs. You can also control
  reasoning effort and let answers use a model's full output limit.
- **Transcribe audio and video** with speaker labels and timestamps, in the cloud or offline with
  **Whisper** (GPU-accelerated via Metal on macOS and Vulkan on Windows and Linux), **Cohere
  Transcribe 2** (CPU, fourteen languages), **GigaAM** (CPU, Central Asia, the Caucasus and
  Russian) or **Omnilingual ASR** (CPU, the languages of West Africa and most others, as a draft to
  correct), paired with optional offline speaker diarisation
  (`pyannote` + `WeSpeaker`) and automatic silence/music skipping. Rename speakers with their real
  names. Read public YouTube videos from their link with Gemini, sound and picture, without
  downloading them: a transcript (with notes of what is seen, if wanted), a description scene by
  scene, or a summary.
- **Analyse texts and interviews** with structured fields you define: summaries, named people,
  places and organisations, tone with justifications, or themes from your own controlled list.
  Built-in presets cover common research tasks, including extracting a scholarly publication's
  research question, argument, methods and findings for a literature review, with the passages
  that show each answer if you ask for them, describing
  photographs, posters and maps with keywords, screening a folder of documents against a research
  question (*Which of these speak of my question?*), or analysing an interview transcript into
  themes and verified quotations linked back to the speaker and timestamp (*Analyse this
  interview*). Offline, Google's small language models (Gemma 4 E4B and E2B) can analyse texts and
  photographed pages, build tables of contents, correct text and translate locally, and Sunbird
  AI's Sunflower 9B translates texts from and into 67 African languages; they are weaker than cloud
  models and slower on a CPU, so check their output carefully.
- **Sort thousands of files with a quick decision**: ask each picture, PDF page or text your own
  closed questions (*Is this page handwritten?*, *What kind of document is it?*, *How legible is
  it?*) and Google's Gemini Decision 2 answers each with a probability, for a fraction of what
  reading the pages costs. Sort the table of answers and export every probability to CSV or
  Excel.
- **Turn directories, registers and lists into tables**: an analysis with *One row per entry*
  extracts each page into structured rows using your own columns (such as surname, trade and
  address, or date, name and place), ready to verify beside the scan and export as a single
  spreadsheet. If you ask, each page is read with the page before, so an entry cut by the page
  break is marked and a date like "the 14th of the said month" is completed beside what is
  written.
- **Build tables of contents** for long documents such as newspaper issues, multi-item archival
  files, books or reports. One model reads each page and a second, cheaper model (from any
  provider) merges them into one entry per article or item with page numbers, authors, dates and
  summaries. Any entry can then be split out as its own document to extract, analyse or export
  separately.
- **Extract bibliographic references** from articles, books and theses: Kalamu finds the pages a
  bibliography is on, a model reads each work cited into its authors, date, title and the rest, and
  you check them beside the page, starting with those that look wrong. Export them all as one
  BibTeX, RIS or CSL JSON file for Zotero, EndNote or LaTeX. Nothing is looked up or guessed.
- **Correct existing text**: clean up noisy OCR from a PDF text layer, digital-library export or
  earlier extraction page by page while preserving historical spelling, with every edit shown
  against the original — optionally sending each page's image alongside its text and keeping word
  and block positions for searchable PDF, ALTO XML and PAGE XML exports.
- **Translate texts**: translate text files, PDF text layers or your reviewed extractions,
  transcriptions and corrections page by page into your chosen language, without summarising or
  dropping content and keeping proper names intact. Translations appear beside the source text and
  can be analysed in turn.

### Organise, protect and search projects

- **Work in projects**: group documents into collections (a document can belong to several) and
  keep every extraction, transcription and analysis tied to its source, whichever job produced it.
  Add files before running anything and attach earlier jobs without paying again. Start a job
  from a document's menu or check several rows and use the selection toolbar. Mark the preferred
  result for each document. Record archival metadata (repository,
  fonds, shelfmark, citation), fill it from a Zotero export (BibTeX, RIS or CSL JSON, nothing sent), or
  enter shared fields once for the whole project. Save a whole project as a single `.kalamu` file
  to move or share with a colleague, and export everything as an Excel workbook, CSV or JSON
  (using Kalamu's columns or a saved custom layout) alongside corrected text, review status and
  analysis fields (raw or normalised through your dictionary).
- **Keep sensitive projects on this computer**: lock a project with **Keep on this computer** so
  that only offline engines and local servers on your own computer are offered, and Kalamu refuses
  any cloud or network call across jobs, workflows, reviews, dictionary merges and search.
- **Search across a project**: find every mention of a person or organisation, or words appearing
  near one another, across your corrected text. Search runs locally, ignores accents and Arabic
  diacritics, and jumps straight to the matching passage in its source.
- **Read a corpus as a whole**: list every occurrence of a word in its context with its frequency
  over time, check the quotations of a Word or LibreOffice draft word for word against your sources, set
  the reprints of an article side by side with what each changed, and see where a collection is dense or
  has gaps on a timeline. All on your computer, without a model.
- **Compare documents side by side**: for a literature review or a set of interviews, one table with
  a row per document and its answers in columns. Each answer opens on the passages it rests on, and a
  question left unanswered is told from one never asked. The table and its passages export to Excel,
  with your citation keys. Nothing is sent.
- **Search by meaning and map a project**: find passages that discuss a topic in different words
  using Gemini, OpenAI, Mistral or local EmbeddingGemma 2 (which sends nothing off your computer),
  and view your project's documents as a 2D map where similar texts cluster together. Nothing is
  indexed until you start it, and the estimated cost is shown upfront. When you ask, a model
  writes a short answer from the passages found, each sentence citing passages whose quotations
  Kalamu checks word for word.
- **Reconcile names in a project dictionary**: gather the people, places and terms extracted by
  your analyses under canonical labels. A model can suggest merges for spelling variants, which
  you accept, edit or reject.
- **Replace names with pseudonyms**: give names in the dictionary a replacement and save a
  pseudonymised copy of a transcript or text, with every replacement shown first. This is
  pseudonymisation, not anonymisation: Kalamu replaces only the names you list.
- **Track what still needs review**: open one project-wide list of pages and answers that failed,
  were truncated, differed between two models, relied on text edited since, or have not yet been
  reviewed. Clicking an item opens the exact page, with nothing sent to a model.
- **Manage jobs, spending and storage**: search the Jobs table by name, workflow or filename,
  filter by task or status, sort columns, and rename, assign to a project or delete multiple jobs
  at once. Set per-job and monthly spending ceilings and export your monthly spending ledger as a
  spreadsheet for grant accounts. Inspect disk usage, move Kalamu's data folder to another drive,
  keep daily safety copies in a synced folder or on a USB drive, and save a redacted diagnostics
  zip when reporting a bug.

### Review, compare and export

- **Check every result against its source** side by side, keeping your edits separate from the
  immutable AI output. In a narrow window, switch between the source and your result without
  losing a correction in progress. Zoom the scan around the cursor, click a difference in one pane to align it
  in the other, and inspect word or block regions overlaid on the scan where the model provides
  them (Tesseract, Mistral OCR, LightOnOCR-3). Draw a custom box on any scan to re-read just a
  marginal note or faint line, search across all pages or timestamps (`Ctrl+F` / `⌘F`), and report
  inappropriate output directly from the review screen.
- **Compare models** on the same sources with inline diff highlighting and character/word error
  rates measured against your corrected pages.
- **Never pay twice**: results are cached piece by piece, interrupted jobs resume where they left
  off, and identical requests are never sent twice.
- **Save half on large batches**: submit jobs to a provider's batch service (answered within 24
  hours) at roughly half the standard price, and close Kalamu while you wait.
- **Reuse pipelines and chain workflows**: save a job's models, settings and full prompts as a
  pipeline to rerun in one click or export for a methods section. Give it the documents you kept
  after a screening, and Kalamu records what went on. Chain an analysis directly after a reading job
  in New job, or run multi-step workflows across folders and project selections: each step is a
  separate job, so rerunning a workflow only pays for steps that changed.
- **Export with full provenance**: export to plain text, Markdown, Word, JSON, Excel workbooks,
  CSV, subtitles, searchable PDF, ALTO XML, PAGE XML (preserving word coordinates alongside your
  corrections), TEI XML, REFI-QDA (`.qdpx`, for NVivo, MAXQDA and ATLAS.ti) and, for a bibliography,
  BibTeX, RIS and CSL JSON. Every export includes a `provenance.json` file recording the model,
  prompt and settings used.
- **Built-in glossary**: plain-language explanations of OCR, tokens, error rates, hallucination
  and related terms for colleagues new to AI workflows.

Files travel directly from your computer to the provider you select, authenticated with your own
API key stored in Windows Credential Manager, the macOS Keychain or your Linux desktop's keyring.
In offline mode, nothing
leaves your machine. Since 1.11.0, you can also add a server of your own in Settings (such as
Ollama or a university's OpenAI-style service) by its address; Kalamu tests each model before
offering it. Ollama and local OpenAI-style servers (`llama-server`, LM Studio and Unsloth Studio)
have been tried live on Windows 11 ARM64 ([roadmap](docs/roadmap.md)). AI output can sound fluent
while being wrong, so always check a sample against the original source before relying on it.

## Install

| Platform | Recommended | Direct download (GitHub Releases) |
| --- | --- | --- |
| **Windows 11 (x64, Intel/AMD)** | [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) (signed, auto-updates; or `winget install 9MXT5555BZ1H -s msstore`) | [`Kalamu_<version>_x64-setup.exe`](https://github.com/fmadore/Kalamu/releases) (unsigned; verify with `SHA256SUMS`) |
| **Windows 11 (ARM64, Snapdragon)** | [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) (signed, auto-updates; or `winget install 9MXT5555BZ1H -s msstore`) | [`Kalamu_<version>_arm64-setup.exe`](https://github.com/fmadore/Kalamu/releases) (unsigned; verify with `SHA256SUMS`) |
| **macOS 14+ (Apple Silicon)** | [`Kalamu_<version>_aarch64.dmg`](https://github.com/fmadore/Kalamu/releases) (Developer ID signed and notarised; or `brew install --cask fmadore/tap/kalamu`; Mac App Store in review) | Same `.dmg` on [GitHub Releases](https://github.com/fmadore/Kalamu/releases) |
| **Linux x86-64 (Ubuntu 24.04+)** | [`Kalamu_<version>_amd64.deb`](https://github.com/fmadore/Kalamu/releases) (Ubuntu, Debian and their derivatives; unsigned; verify with `SHA256SUMS`) | [`Kalamu_<version>_amd64.AppImage`](https://github.com/fmadore/Kalamu/releases) (other distributions) |
| **Sample material** | [`kalamu-samples.zip`](https://github.com/fmadore/Kalamu/releases): short recording, scanned pages, newspaper issue and text to try the app | Included on every release |

**Windows 11 (x64 and ARM64):** install Kalamu from the
[Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H). Its copy is signed by
Microsoft and updated automatically. From a terminal, winget installs the same Store copy:

```
winget install 9MXT5555BZ1H -s msstore
```

If you cannot use the Store (some university PCs block it), download
`Kalamu_<version>_x64-setup.exe` (Intel and AMD PCs) or `Kalamu_<version>_arm64-setup.exe`
(Snapdragon laptops) from the [releases page](https://github.com/fmadore/Kalamu/releases). These
installers are not code-signed yet ([why](docs/decisions/2026-11-28-windows-signing.md)), so check
the file first: each release lists every file's SHA-256 in `SHA256SUMS` and carries a build
attestation from GitHub, and its notes say how to check both
([checking a download](docs/checking-downloads.md)). Windows SmartScreen then warns on the first
launch; once the file has checked out, choose **More info**, then **Run anyway**.

**macOS 14 and later (Apple Silicon):** download `Kalamu_<version>_aarch64.dmg` from the
[releases page](https://github.com/fmadore/Kalamu/releases) and drag Kalamu into Applications. The
app is signed with an Apple Developer ID and notarised by Apple, so macOS opens it after the
standard downloaded-app prompt. If you are upgrading from version 1.3.0 or earlier (which were not
Developer ID signed), macOS will ask once for permission to access your saved Keychain items:
choose **Always Allow**. Shortcuts use ⌘ in place of Ctrl; closing the window leaves Kalamu in the
Dock, and ⌘Q prompts before quitting while jobs are running. With [Homebrew](https://brew.sh),
the same disk image installs with `kalamu-cli` on your `PATH`, and `brew upgrade` follows each
release:

```
brew install --cask fmadore/tap/kalamu
```

**Linux x86-64:** on Ubuntu 24.04 or later, Debian 13 or a distribution built on them, download
`Kalamu_<version>_amd64.deb` from the [releases page](https://github.com/fmadore/Kalamu/releases),
check it against `SHA256SUMS` ([checking a download](docs/checking-downloads.md)), and install it:

```
sudo apt install ./Kalamu_<version>_amd64.deb
```

On another distribution with a C library as recent (glibc 2.39 or later, such as Fedora 41),
download `Kalamu_<version>_amd64.AppImage`, make it executable (`chmod +x`) and open it. API keys
are kept in your desktop's keyring through the Secret Service (GNOME Keyring, KWallet): if none is
open, as after a login without a password, Kalamu says so and saves nothing until you create or
unlock one. The offline models use a graphics card through Vulkan when Kalamu finds a usable one
(the `.deb` installs the Vulkan loader; Mesa's drivers cover Intel and AMD, NVIDIA's its own
cards), and the processor otherwise. Closing the window quits Kalamu unless a job
is running; a tray icon appears where the desktop shows one (on GNOME, with the AppIndicator
extension Ubuntu installs).

## Documentation

- [Website](https://kalamu.frederickmadore.com/): what Kalamu does, a tour and the downloads
  ([its source](site/)).
- [Guide](https://kalamu.frederickmadore.com/guide/): how to use Kalamu, from a first job to
  exporting checked results ([its pages](docs/guide/)); in French as the
  [Guide en français](https://kalamu.frederickmadore.com/guide/fr/).
- [Specification](docs/specification.md): what the app must do, and why.
- [Roadmap](docs/roadmap.md): what is built and what is next.
- [Development](docs/development.md): building, checks, the browser preview.
- [Output formats](docs/formats.md), [decisions](docs/decisions/), [design](DESIGN.md) and
  [everything else](docs/README.md).
- [Privacy policy](docs/privacy.md) and [security policy](SECURITY.md).

## Development

```bash
npm install
```

```bash
npm run tauri dev
```

Requirements, checks and the sample-data preview are in [docs/development.md](docs/development.md).
Contributions are welcome, from a translation or a prompt to a report of how Kalamu did on your
own archive: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).

## How to cite

If you use Kalamu in your research, cite the version you used (Settings › About shows it). GitHub's
**Cite this repository** button, on the right of the repository's page, gives the same reference
in APA and BibTeX from [CITATION.cff](CITATION.cff):

> Madore, F. (2026). *Kalamu* (Version 2.3.0) [Computer software].
> https://doi.org/10.5281/zenodo.24730622

```bibtex
@software{madore_kalamu,
  author  = {Madore, Frédérick},
  title   = {Kalamu},
  version = {2.3.0},
  year    = {2026},
  doi     = {10.5281/zenodo.24730622},
  url     = {https://github.com/fmadore/Kalamu}
}
```

Replace the version and year with those of the release you used. A pipeline or workflow exported
from Kalamu also writes a Markdown record of the models, settings and prompts for a methods
section.

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.24730622.svg)](https://doi.org/10.5281/zenodo.24730622)

The DOI above stands for every version and leads to the latest; the Zenodo page lists each
version's own DOI.

## Support development

Kalamu is free, and every feature stays free. If it is useful to you, you can help fund its
development on [Buy Me a Coffee](https://buymeacoffee.com/fmadore). Support is entirely optional
and does not unlock additional features; AI providers bill their own usage separately. The same
link is in the app, at the foot of the sidebar and in Settings › About.

<a href="https://buymeacoffee.com/fmadore"><img src="https://cdn.buymeacoffee.com/buttons/v2/default-yellow.png" alt="Buy me a coffee" height="48"></a>

## Author and licence

By [Frédérick Madore](https://www.frederickmadore.com/), University of Bayreuth. An independent
project. [MIT licence](LICENSE).
