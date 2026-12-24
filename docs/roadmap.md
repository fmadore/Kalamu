# Roadmap

What is next, and what is still open. What each version brought is in the
[release notes](releases.md), what the app must do in the [specification](specification.md), and
why it is built as it is in the [decisions](decisions/). A finished item leaves this page.

## Where things stand

On 23 December 2026:

| Where | Version |
| --- | --- |
| [GitHub releases](https://github.com/fmadore/Kalamu/releases) (Windows x64 and ARM64, macOS on Apple Silicon, Linux x86-64) and Homebrew (`fmadore/tap/kalamu`) | [2.2.0](release-2.2.0.md), since 23 December |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 1.16.0, since 16 December; 2.2.0 submitted on 23 December |
| Mac App Store | No version yet; 2.2.0 submitted on 23 December |

**Built for the next release, 2.3.0:** thresholds of a quick decision checked on a sample,
the whole Zotero reference kept, a register's entries joined over the page, a glossary for
translation, TEI by rule ([decision](decisions/2026-12-23-finishing-shipped-features.md)); words
in context, a draft's quotations checked and a project's timeline
([decision](decisions/2026-12-23-reading-a-corpus.md)); the languages of Central Asia, in print
and in recordings ([decision](decisions/2026-12-23-central-asian-languages.md)); and the gravest
of the faults an audit found before its tag
([decision](decisions/2026-12-24-faults-an-audit-found.md)).

What was tried by hand on real machines is in the test passes for
[Windows](windows-test-pass.md#results) and the [Mac](mac-test-day.md#results), and what was run
against the providers' real services in [live runs](decisions/2026-11-03-live-runs.md).

## Next

In priority order: keeping shipped workflows reliable comes before new features.

### 1. Immediate

- **2.2.0 in the stores**: submitted to both on 23 December; follow Microsoft's certification and
  Apple's review.
- **Model list watch** ([#342](https://github.com/fmadore/Kalamu/issues/342)): act on the
  automated reports as they land. Next dated change: `gemini-3.8-flash` leaves its introductory
  price for $1.50 / $7.50 ($0.15 cached) on 1 January 2027.
- **The audit's other faults** ([decision](decisions/2026-12-24-faults-an-audit-found.md)): those
  that cost money ([#580](https://github.com/fmadore/Kalamu/issues/580)) or spoil a
  result ([#581](https://github.com/fmadore/Kalamu/issues/581)) first, beginning with the higher
  prices of long requests, which a change to the model list gives everyone without a release; then
  the app's smaller ones ([#582](https://github.com/fmadore/Kalamu/issues/582)) and the command
  line's ([#583](https://github.com/fmadore/Kalamu/issues/583)).
- **The December architecture checkpoint's last items**
  ([#551](https://github.com/fmadore/Kalamu/issues/551)): the screens and start-up timed on a real
  Windows PC and a real Mac ([`npm run time:app`](development.md#the-app-timed)), and two unused
  programs left out at the next llama.cpp pin.

### 2. Validation still owed

- **Two checks by eye left from the December checkpoint** (optional): paging through a scan of about
  100 pages and back in WebView2 and WebKit, watching the images and the memory; and withdrawing
  consent in Settings while a job is paused.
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
| Project dictionary | Live large-field merge evaluation, shortened-forename matching, conflict-previewed import, versioned dictionary as workflow input, homonym disambiguation via text anchors | [#48](https://github.com/fmadore/Kalamu/issues/48) (closed) |
| Multi-step workflows | Multi-input steps (text + accepted dictionary), project-level & export steps, engine-computed whole-run estimates, reusing prior review corrections across reruns | [#49](https://github.com/fmadore/Kalamu/issues/49) (closed) |
| Document units (items) | Sub-page boundaries (columns/passages), printed page numbers, reusing whole-issue extractions, items as project documents, bounded combining for huge issues, image-document items | [#50](https://github.com/fmadore/Kalamu/issues/50) |
| Ordered image documents | Reordering/editing pages on existing jobs, multi-image analyses, adding image documents to projects before a job, pairing existing transcriptions with scans | [#52](https://github.com/fmadore/Kalamu/issues/52) (closed) |
| Persistent image preparation | PDF page preparation, moving a fold from the review, manual deskew, automatic crop/deskew | [#53](https://github.com/fmadore/Kalamu/issues/53) (closed) |
| Context-aware processing | Next-page/image/corrected-row context, normalised & inferred dates/places beside literal values, economy mode | [#54](https://github.com/fmadore/Kalamu/issues/54) |
| Source-linked review | Moved-block estimated lines in review, reading IDs in XML, linking analysis/TOC/record items to regions, document-scoped drawn regions, imported ALTO/PAGE alignment | [#84](https://github.com/fmadore/Kalamu/issues/84) |
| Quality review queue | Optional versioned field validation rules, invalid evidence-anchor flags (with `#47`) | [#85](https://github.com/fmadore/Kalamu/issues/85) |
| Translation | Offline translation models, economy batches for timed transcripts, preserving times after segment edits, a check that a glossary was followed | [#167](https://github.com/fmadore/Kalamu/issues/167) |
| Project file | Merging a colleague's corrections, workflow runs in `.kalamu`, OS file association, Windows ↔ macOS round-trip | [#213](https://github.com/fmadore/Kalamu/issues/213) (closed) |
| Assisted pseudonymisation | Optional replacement table in project file, additional export formats, model-proposed replacements, contextual identifiers & audio muting | [#214](https://github.com/fmadore/Kalamu/issues/214) (closed) |
| References from Zotero | Real exports tried; selective overwrite, disambiguating multiple matches, filling shared project metadata | [#217](https://github.com/fmadore/Kalamu/issues/217) |
| Own servers | OpenRouter live check, OpenAI-style embeddings & reasoning, institutional auth (Azure / Vertex / Bedrock) | [#283](https://github.com/fmadore/Kalamu/issues/283) (closed) |
| Qualitative analysis export | Verifying `.qdpx` in NVivo / MAXQDA / ATLAS.ti before listing it; audio sources in `.qdpx` | [#285](https://github.com/fmadore/Kalamu/issues/285) |
| Offline / institutional diarisation | Evaluated on field interviews, on macOS and Linux ([decision](decisions/2026-12-14-offline-speaker-diarisation.md)) | [#310](https://github.com/fmadore/Kalamu/issues/310) (closed) |
| Ask a project a question | Persisted/exported answers marked out of date after edits, keyword-search passages, researcher answer edits, passage selection | [#323](https://github.com/fmadore/Kalamu/issues/323) (closed) |
| Archive-box workflows | Rule-based document boundaries, whole-box workflow input from reviewed TOC items, paired OCR corrected beside scan ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Builds on `#49`, `#50`, `#52`, `#54`, `#262` |
| Quick decision thresholds | Tried on real boxes, the agreement of two people deciding the same sample | [#494](https://github.com/fmadore/Kalamu/issues/494) |
| Quotations of a draft | Tried on real chapters, `.odt` drafts, quotations translated by the author | [#478](https://github.com/fmadore/Kalamu/issues/478) |
| Concordance | Other tables of spellings of the time, corpus keyness with `#38` | [#479](https://github.com/fmadore/Kalamu/issues/479) |
| Timeline | Dates of records' rows (`#54`) and Hijri dates converted | [#482](https://github.com/fmadore/Kalamu/issues/482) |

Proposed by the audit, not decided: reading with the researcher's corrected pages as examples
([#587](https://github.com/fmadore/Kalamu/issues/587)), which model reads a project best
([#588](https://github.com/fmadore/Kalamu/issues/588)), what is new in a folder
([#589](https://github.com/fmadore/Kalamu/issues/589)), more kinds of file
([#590](https://github.com/fmadore/Kalamu/issues/590)) and prices that carry a date
([#591](https://github.com/fmadore/Kalamu/issues/591)).

### 5. Smaller open items

- **From the audit**: speed ([#584](https://github.com/fmadore/Kalamu/issues/584)), the screens
  ([#585](https://github.com/fmadore/Kalamu/issues/585)) and upkeep
  ([#586](https://github.com/fmadore/Kalamu/issues/586)).
- **YouTube**: live run on long/multilingual videos and of the visual notes, description and
  summary (whether notes keep the `[Visual:` mark, small text at low resolution), `countTokens` pre-run estimates, and clipped
  segments once Gemini supports audio clipping on YouTube links again.
- **Native French review**: proofread the translated default prompts added in `#435`.
- **UI polish**: job-page collation table (pieces × set-ups) and progress-bar red contrast in both
  themes (left from `#1`); splitting `DictionaryView.svelte`; the usability sessions of the
  [interface plan](design/ui-evolution.md), none held yet.

## Toward the Store release

Live since 1.0.0 (2 November 2026). The steps are in [microsoft-store.md](microsoft-store.md), the
package in [packaging-msix.md](packaging-msix.md), the texts in
[store-listing.md](store-listing.md). The update to 2.2.0 was submitted on 23 December.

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
