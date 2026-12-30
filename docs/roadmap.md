# Roadmap

What is next, and what is still open. What each version brought is in the
[release notes](releases.md), what the app must do in the [specification](specification.md), and
why it is built as it is in the [decisions](decisions/). A finished item leaves this page.

## Where things stand

On 30 December 2026:

| Where | Version |
| --- | --- |
| [GitHub releases](https://github.com/fmadore/Kalamu/releases) (Windows x64 and ARM64, macOS on Apple Silicon, Linux x86-64) and Homebrew (`fmadore/tap/kalamu`) | [2.3.0](release-2.3.0.md), since 27 December |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 2.2.0; 2.3.0 submitted |
| Mac App Store | No version yet; 2.2.0 submitted on 23 December |

What was tried by hand on real machines is in the test passes for
[Windows](windows-test-pass.md#results) and the [Mac](mac-test-day.md#results), and what was run
against the providers' real services in [live runs](decisions/2026-11-03-live-runs.md).

## Next

In priority order: keeping shipped workflows reliable comes before new features.

### 1. Immediate

- **Version 2.4.0**: its [notes](release-2.4.0.md) and the stores' texts are ready. The candidate, what
  is [tried by hand](hand-test.md) on it, the final tag and its approval are the maintainer's
  ([steps](development.md#releases)).
- **The stores**: follow Microsoft's certification of 2.3.0 and Apple's review of 2.2.0, sent on
  23 December, then submit 2.4.0 to both ([store-listing.md](store-listing.md)).
- **Model list watch** ([#342](https://github.com/fmadore/Kalamu/issues/342)): act on the
  automated reports as they land. Next dated change: `gemini-3.8-flash` leaves its introductory
  price for $1.50 / $7.50 ($0.15 cached) on 1 January 2027.
- **What the December architecture checkpoints leave**
  ([#551](https://github.com/fmadore/Kalamu/issues/551),
  [30 December](decisions/2026-12-30-architecture-checkpoint.md#left-for-later)): the screens and
  start-up timed on a real Windows PC and a real Mac
  ([`npm run time:app`](development.md#the-app-timed)), and two unused programs left out at the next
  llama.cpp pin.

### 2. Validation still owed

- **Two checks by eye left from the December checkpoint** (optional): paging through a scan of about
  100 pages and back in WebView2 and WebKit, watching the images and the memory; and withdrawing
  consent in Settings while a job is paused.
- **Mac test day** ([#389](https://github.com/fmadore/Kalamu/issues/389),
  [checklist](mac-test-day.md)): finish what the 6 December day did not reach (TestFlight,
  Part E, updated screenshots) and verify 1.14.0/1.15.0 changes on macOS — Ollama, offline OOM
  retry, YouTube non-Windows fallback, and project-file round-trip with Windows.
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
    eScriptorium / Aletheia.
  - Offline OCR, language models and Whisper on an NVIDIA or AMD card: timings, what fits in 6 GB,
    and which card is chosen when there are two
    ([#144](https://github.com/fmadore/Kalamu/issues/144), closed).
- **Packaged app driven in CI** ([#277](https://github.com/fmadore/Kalamu/issues/277)): teach the
  CI stand-in to speak Ollama and OpenAI-style so CI can drive the packaged installer/MSIX, and
  broaden coverage of Part C and keyboard flows.

### 3. Distribution

- **Windows signing and winget** ([#290](https://github.com/fmadore/Kalamu/issues/290),
  [decision](decisions/2026-11-28-windows-signing.md)): apply to SignPath Foundation for signed
  GitHub installers, and submit to winget.

### 4. Next increments of shipped research workflows

What remains beyond what is shipped or built. An issue marked *closed* covered the first version:
what its row lists gets an issue of its own when the work is taken up.

| Area | What remains | Tracking |
| --- | --- | --- |
| Post-interview analysis | Unguided exploratory pass, cross-interview guide coverage, local structural/prosodic markers, corpus keyness, live runs on 1–2 hour recordings | [#38](https://github.com/fmadore/Kalamu/issues/38) (closed) |
| Reviewed-result snapshots | Frozen structured results (analyses, tables of contents), reviewed-only snapshots, snapshot retention policy | [#47](https://github.com/fmadore/Kalamu/issues/47) (closed) |
| Project dictionary | Live large-field merge evaluation by a company's model, shortened-forename matching, conflict-previewed import, versioned dictionary as workflow input, homonym disambiguation via text anchors | [#48](https://github.com/fmadore/Kalamu/issues/48) (closed) |
| Multi-step workflows | Multi-input steps (text + accepted dictionary), project-level & export steps, engine-computed whole-run estimates, reusing prior review corrections across reruns | [#49](https://github.com/fmadore/Kalamu/issues/49) (closed) |
| Reviewed selections given to a pipeline | Items of a table of contents, rows of a register, the dictionary's version, a project's export as a step | [#671](https://github.com/fmadore/Kalamu/issues/671) (closed) |
| Literature review matrix | A synthesis of competing interpretations from passages the researcher chose, what the documents selected leave uncovered | [#675](https://github.com/fmadore/Kalamu/issues/675) (closed) |
| References a publication cites | Works cited in footnotes and archival sources; the same work met in several publications brought together; a look-up in a catalogue, asked each time and shown beside what is printed; the prompt tried live on a scan and in Arabic (`roadmap-references`, one of the [live checks](development.md#live-checks)) | [#664](https://github.com/fmadore/Kalamu/issues/664) (closed) |
| Document units (items) | Sub-page boundaries (columns/passages), printed page numbers, reusing whole-issue extractions, items as project documents, bounded combining for huge issues, image-document items | [#50](https://github.com/fmadore/Kalamu/issues/50) |
| Ordered image documents | Reordering/editing pages on existing jobs, multi-image analyses, adding image documents to projects before a job, pairing existing transcriptions with scans | [#52](https://github.com/fmadore/Kalamu/issues/52) (closed) |
| Persistent image preparation | PDF page preparation, moving a fold from the review, manual deskew, automatic crop/deskew | [#53](https://github.com/fmadore/Kalamu/issues/53) (closed) |
| Context-aware processing | Next-page/image/corrected-row context, normalised & inferred dates/places beside literal values, economy mode | [#54](https://github.com/fmadore/Kalamu/issues/54) |
| Source-linked review | Moved-block estimated lines in review, reading IDs in XML, linking analysis/TOC/record items to regions, document-scoped drawn regions, imported ALTO/PAGE alignment | [#84](https://github.com/fmadore/Kalamu/issues/84) |
| Quality review queue | Optional versioned field validation rules | [#85](https://github.com/fmadore/Kalamu/issues/85) (closed) |
| Translation | Offline translation models, economy batches for timed transcripts, preserving times after segment edits, a quotation in translation set beside its source ([#478](https://github.com/fmadore/Kalamu/issues/478)), the guide on where small offline models fail (variant readings, verse) | [#167](https://github.com/fmadore/Kalamu/issues/167) (closed) |
| Project file | Merging a colleague's corrections, workflow runs in `.kalamu`, OS file association, Windows ↔ macOS round-trip | [#213](https://github.com/fmadore/Kalamu/issues/213) (closed) |
| Assisted pseudonymisation | Optional replacement table in project file, additional export formats, model-proposed replacements, contextual identifiers & audio muting | [#214](https://github.com/fmadore/Kalamu/issues/214) (closed) |
| References from Zotero | Real exports tried; selective overwrite, disambiguating multiple matches, filling shared project metadata | [#217](https://github.com/fmadore/Kalamu/issues/217) |
| Own servers | OpenRouter live check, OpenAI-style embeddings & reasoning, institutional auth (Azure / Vertex / Bedrock) | [#283](https://github.com/fmadore/Kalamu/issues/283) (closed) |
| Qualitative analysis export | Verifying `.qdpx` in NVivo / MAXQDA / ATLAS.ti before listing it; audio sources in `.qdpx` | [#285](https://github.com/fmadore/Kalamu/issues/285) |
| Offline / institutional diarisation | Evaluated on field interviews, on macOS and Linux ([decision](decisions/2026-12-14-offline-speaker-diarisation.md)) | [#310](https://github.com/fmadore/Kalamu/issues/310) (closed) |
| Ask a project a question | Persisted/exported answers marked out of date after edits, keyword-search passages, researcher answer edits, passage selection | [#323](https://github.com/fmadore/Kalamu/issues/323) (closed) |
| Archive-box workflows | Rule-based document boundaries, whole-box workflow input from reviewed TOC items, paired OCR corrected beside scan ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Builds on `#49`, `#50`, `#52`, `#54`, `#262` |
| Quick decision thresholds | Tried on real boxes, the agreement of two people deciding the same sample, thresholds suggested for several questions together | [#494](https://github.com/fmadore/Kalamu/issues/494) |
| Quotations of a draft | Tried on real chapters, quotations translated by the author | [#478](https://github.com/fmadore/Kalamu/issues/478) (closed) |
| Reused passages | Every pair of a collection looked for at once, confirmed pairs grouped on a timeline of what circulated, articles as documents of their own (`#50`) | [#672](https://github.com/fmadore/Kalamu/issues/672) (closed) |
| Concordance | Other tables of spellings of the time, corpus keyness with `#38` | [#479](https://github.com/fmadore/Kalamu/issues/479) (closed) |
| Timeline | Dates of records' rows (`#54`) and Hijri dates converted | [#482](https://github.com/fmadore/Kalamu/issues/482) (closed) |

Proposed by the audit, not decided: reading with the researcher's corrected pages as examples
([#587](https://github.com/fmadore/Kalamu/issues/587)) and, now that LibreOffice files are read, EPUB, saved
web pages and RTF ([#590](https://github.com/fmadore/Kalamu/issues/590)).

### 5. Smaller open items

- **YouTube**: live run on long/multilingual videos and of the visual notes, description and
  summary (whether notes keep the `[Visual:` mark, small text at low resolution), `countTokens` pre-run estimates, and clipped
  segments once Gemini supports audio clipping on YouTube links again.
- **Native French review**: proofread the translated default prompts added in `#435`.
- **UI polish**: job-page collation table (pieces × set-ups, left from `#1`); the usability sessions
  of the [interface plan](design/ui-evolution.md), none held yet.

## Toward the Store release

Live since 1.0.0 (2 November 2026). The steps are in [microsoft-store.md](microsoft-store.md), the
package in [packaging-msix.md](packaging-msix.md), the texts in
[store-listing.md](store-listing.md).

## Toward the Mac App Store

The sandboxed build sits beside the notarised disk image ([steps](mac-app-store.md)). Next: Apple's
review, a French listing, granting again the folders of jobs made with the disk image, and
optional tips in the app ([#113](https://github.com/fmadore/Kalamu/issues/113)).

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
- **Assisted TEI encoding** ([#37](https://github.com/fmadore/Kalamu/issues/37), lowest priority):
  names, dates and places marked by a model, after a feasibility test.
