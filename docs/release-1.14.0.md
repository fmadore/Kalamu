Kalamu 1.14.0 is the first release for Linux, lets you compare any finished job against another
model, makes Ollama on your computer work without a terminal, adds **Copy text** to the review screen, and switches Google's
speech-to-text to Gemini Transcribe 1. For what 1.13.0 changed, see the
[1.13.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.13.0).

## What is new since 1.13.0

- **Kalamu for Linux**
  ([#87](https://github.com/fmadore/Kalamu/issues/87),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-11-linux-first-build.md)).
  A `.deb` package for Ubuntu 24.04 or later, Debian and their derivatives, and an AppImage for
  other distributions with a C library as recent (glibc 2.39 or later, such as Fedora 41). It has
  the same features as on Windows and macOS, offline ones included: Whisper and the offline OCR
  and language models use a graphics card through Vulkan when Kalamu finds a usable one, as on
  Windows, and the processor otherwise. API keys are kept in your desktop's
  keyring through the Secret Service (GNOME Keyring, KWallet), and Kalamu says so if none is open.
  The [guide](https://kalamu.frederickmadore.com/guide/) explains installing it.
- **Compare with another model, from finished work**
  ([#361](https://github.com/fmadore/Kalamu/issues/361),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-09-compare-from-finished-work.md)).
  **Compare with another model…**, on any finished job's page, in a job's menu or on a project's
  selection, runs a new model (or the same model with a different prompt or thinking level) beside
  the earlier set-ups. The earlier results come from Kalamu's cache at no cost, and the earlier
  job's corrected and reviewed pages are frozen as the comparison's reference so error rates stay
  reproducible even if the earlier job is edited or deleted.
- **Ollama on this computer without a terminal**
  ([#374](https://github.com/fmadore/Kalamu/issues/374),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
  **Settings › Other servers** checks Ollama's usual address on this computer (`http://localhost:11434`)
  and offers **Add it** in one click, plus **Download a model** with suggestions matched to your
  computer's memory (Gemma 4, Qwen 4, EmbeddingGemma).
- **Ollama at work: streaming, models, memory and embeddings**
  ([#367](https://github.com/fmadore/Kalamu/issues/367) to
  [#375](https://github.com/fmadore/Kalamu/issues/375),
  [#410](https://github.com/fmadore/Kalamu/issues/410) to
  [#413](https://github.com/fmadore/Kalamu/issues/413)):
  - Ollama answers stream live so stopping a job closes the request on the server, silence ends a
    stalled page, and answers that loop indefinitely are stopped and marked failed.
  - Discovery reads each model's capabilities, context and thinking levels; reasoning levels are
    offered for models that support them, pictures are scaled to **Largest side of a picture**,
    and echoed image markers at the edges of an answer are stripped.
  - Each result records the exact model digest, quantisation, parameter size and Ollama version in
    `provenance.json` (`read_on`), and a model replaced under its name is read again rather than
    reusing stale answers.
  - A job with several models on a local server runs model by model to avoid reloading weights on
    every page, keeps the model loaded for 15 minutes on this computer, shows when a model is only
    partly in graphics memory, and estimates pace from recent answers (`timing` in `provenance.json`).
  - Ollama embedding models can be tried and used for a project's **Search by meaning**.
- **Copy text in the review**. Copy the current page's corrected text or the whole document's
  plain text directly from the review screen, matching the `.txt` export.
- **Gemini Transcribe 1**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-10-gemini-transcribe-1.md)).
  Replaces Gemini 3.5 Transcribe for Google's audio transcription: roughly a third cheaper, read
  in 12-minute pieces with speakers (or 60-minute pieces with **Label speakers** off), sending
  **Names and words to spell** as custom vocabulary (up to 1,000 terms) and recording detected
  languages.
- **One preparation for several photographs**
  ([#53](https://github.com/fmadore/Kalamu/issues/53)). **Turn or crop…** can apply the same turn,
  crop or spread split across all photographs in a job or a page range of a multi-page image file
  (a multi-page TIFF or pages fetched from a digital library), and lets you mark a spread page to
  keep whole.
- **GPT-6.3 Astra**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-11-gpt-6-3-astra.md)).
  Replaces GPT-6.2 Astra as OpenAI's frontier model at the same price ($8 per million input tokens,
  $40 per million output tokens), with the same context window (922,000 tokens), reasoning levels
  (`low` to `max`) and 50% cheaper-mode discount. Saved pipelines and workflows pointing at
  GPT-6.2 Astra offer a one-click upgrade.
- **Screening and New job improvements**
  ([#51](https://github.com/fmadore/Kalamu/issues/51),
  [#215](https://github.com/fmadore/Kalamu/issues/215)). New job asks for the research question
  under the screening prompt, re-offers documents whose text was read again since a question was
  last asked, numbers the pages a sample reads in New job's diagram, and counts a recording's
  pieces using the chosen models' actual limits.
- **Glossary**: six new entries for the newer features.

The [guide](https://kalamu.frederickmadore.com/guide/) explains each in English and French, and
the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective 11 December 2026)
says what each sends and keeps.

## Fixed

- **Spending ceilings and in-flight reservations** (#383): concurrent pages reserve their
  estimated cost before sending, zero ceilings never allow a paid call, free local models are
  never blocked by a monthly ceiling, and comparisons and rest-of-sample jobs carry their upfront
  estimates.
- **Audio comparisons**: comparing a finished audio job against a model with a different piece
  length preserves the earlier set-up's cached segment cuts instead of re-reading them.
- **Cut-off and digest-keyed cache hits**: clearing unused results from an earlier deleted job no
  longer causes a cache miss on longer or digest-keyed answers, and changing **Largest side of a
  picture** invalidates the cache key.
- **Chained comparisons and model-by-model tables of contents**: newly reviewed missing pages in
  an earlier comparison are merged when comparing again; cloud-to-local table-of-contents merges
  defer cleanly and export completed set-ups on stop; windowed cited analyses copy cleanly.
- **Kept-on-this-computer projects**: renaming or deleting a kept project updates the safety-copy
  second place immediately, kept-project refusals take precedence over provider consent, and
  screening a newly kept project falls back to a local model.
- **Ollama streaming, discovery and trials**: loop detection also watches thinking streams and
  buffered replies; non-2xx replies honour timeouts; multimodal models read their primary
  architecture's context and embedding length; embedding trials stay within the model's context;
  leaving Settings cancels an in-progress Ollama download cleanly.
- **Second place, job page, prompts and reviews** (#381, #382, #384, #386, #387, #388, #394):
  deleting a copy in the second place sends it again; the job page shows the latest corrected
  result; **Delete** and **Reset to default** in Prompts ask first; right-click menus wait for
  button release and recover on window blur; dictionary proposal reasons match lowercase row
  references without double-quoting; French singular/plural agreement in comparison scores;
  improved error-rate display past 100% (#418).
- **Layout, local cost wording and ceiling counts**: New job's right rail no longer crushes a
  local model's name or pace note beside *nothing to pay, on this computer*; prepared photograph
  names stay readable beside **Turn or crop…** (#394); dialogs fit at 640 × 560 and 150% text
  size without clipping **Export**; the screening dialog shows *nothing to pay, on this computer*
  instead of `$0.000` for local models; and the job page refreshes its file count as soon as a job
  pauses at a spending ceiling.

## Behind the scenes

- Mac App Store CI splits unsigned app building from signing and upload so Apple signing secrets
  are never exposed to the build job; Windows MSIX packaging verifies all bundled binaries and
  licences; ESLint uses dedicated `tsconfig.json` files for scripts and end-to-end tests.
- Blocking Tauri commands for comparisons, samples and kept-project toggles now run off the main
  thread; SQLite adds a composite index and `json_extract` query for model answer timings, plus a
  migration fixture for `1.13.0`.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_1.14.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_1.14.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_1.14.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later).
  Open it and drag Kalamu to Applications.
- `Kalamu_1.14.0_amd64.deb`: Linux on x86-64 (Ubuntu 24.04 or later, Debian and their
  derivatives). Install it with `sudo apt install ./Kalamu_1.14.0_amd64.deb`, which also installs
  what it needs.
- `Kalamu_1.14.0_amd64.AppImage`: Linux on x86-64, other distributions with glibc 2.39 or later.
  Make it executable (`chmod +x`) and open it.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_1.14.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_1.14.0_x64-symbols.zip` and `Kalamu_1.14.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp, offline Whisper and offline Tesseract, and the Windows
and Linux downloads Whisper's Vulkan helper; their models and language data are downloaded from Settings
when wanted. Installing 1.14.0 over an earlier version keeps your jobs, settings, presets and
keys, and makes a safety copy before the update. **The job database's layout changes**: its
first launch adds frozen comparison references, per-result model identities (`read_on`) and an
index for model timings. Once 1.14.0 has opened it, an earlier version refuses it.

## Known limitations

Those of [1.13.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.13.0.md#known-limitations)
still hold. What this version adds:

- **Linux**: the packages are unsigned, so check them against `SHA256SUMS`, and they do not
  update themselves: install a later `.deb` over this one, or replace the AppImage. The offline
  models on a graphics card (Vulkan) were built and checked to fall back to the processor, but
  not yet tried on a real card. Kalamu was tried on Ubuntu 24.04 (GNOME) and its AppImage on
  Fedora 45; KDE and a GNOME Wayland session on real graphics hardware have not been tried yet. The tray icon needs an AppIndicator
  extension on GNOME, which Ubuntu installs and Fedora does not.

- **Other servers (OpenAI-style)**: Ollama on Windows has been tried by hand; OpenAI-style servers
  (vLLM, LM Studio, OpenRouter) are still tested against recorded responses only, and their
  embedding endpoints are not used yet.
- **Gemini Transcribe 1**: live API runs passed on a 35-minute French recording (three 12-minute
  pieces, four speakers) and a two-speaker interview; at 12-minute cuts, speaker numbering restarts
  per piece and a short phrase at the boundary can repeat once.
- **macOS**: no Mac test day was held on 1.14.0; the signed and notarised disk image is built and
  launch-tested in CI, and the interface suite runs in WebKit on macOS.
- **Ollama downloads**: downloading a suggested model from Kalamu works only for Ollama on this
  computer, never for a server on the network.

## Included software

Unchanged since 1.10.0: see
[the 1.10.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.10.0.md#included-software).
The Linux packages bundle the same FFmpeg and llama.cpp, built for Linux. The AppImage also
carries the system libraries it needs on other distributions (WebKitGTK, GTK, GStreamer's core,
base and good plugins, and the libraries they load), copied unchanged from Ubuntu 24.04. Each is
listed with its licence and where Ubuntu publishes its source in
`usr/lib/Kalamu/licenses/APPIMAGE-LIBRARIES.txt` inside the AppImage.
