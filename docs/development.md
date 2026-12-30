# Development

How to build, check and preview Kalamu. The architecture, crate responsibilities and
coding rules are in [AGENTS.md](../AGENTS.md).

## Requirements

- Rust through rustup; the version in `rust-toolchain.toml` installs itself.
- Node.js 22 or 24.
- On Windows, the WebView2 runtime, which ships with Windows 11. On macOS (Apple Silicon), the
  Xcode command-line tools (`xcode-select --install`) and CMake; nothing else needs setting.
- On Linux (x86-64, Ubuntu 24.04 or later; [decision](decisions/2026-12-11-linux-first-build.md)),
  the libraries CI installs: `sudo apt install build-essential cmake clang libclang-dev
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libssl-dev`, plus
  `patchelf` and `squashfs-tools` to make the AppImage (`.github/actions/linux-packages` says
  how a release does it). To play recordings, GStreamer's base and good plugins; AAC is
  converted by Kalamu's FFmpeg. To save keys, an open keyring that speaks the Secret Service
  (GNOME Keyring, KWallet).
- On Windows, for offline transcription and text extraction, which compile whisper.cpp,
  transcribe.cpp and Tesseract with Leptonica (through `kreuzberg-tesseract`; using
  `crates/offline/cmake/windows-arm64.cmake` on ARM64 and `crates/offline/cmake/windows-x64.cmake`
  on x64, both named in `.cargo/config.toml`): LLVM (`clang-cl`), CMake and Ninja (the Visual
  Studio Build Tools include the last two), with `CXXFLAGS=/EHsc`, `CMAKE_GENERATOR=Ninja` and
  `LIBCLANG_PATH=C:\Program Files\LLVM\bin`, plus `CC=clang-cl` and `CXX=clang-cl` on ARM64 (on
  x64 `windows-x64.cmake` picks `clang-cl` for CMake alone so `tract-linalg` builds its x86_64
  assembly kernels with MSVC's `cl.exe` and `ml64.exe`).
- Only to build Whisper's Vulkan helper (`helpers/whisper-vulkan`, Windows and Linux releases):
  LunarG's [Vulkan SDK](https://vulkan.lunarg.com/sdk/home), which sets `VULKAN_SDK` (on Linux,
  unpack its tarball, set `VULKAN_SDK` to its `x86_64` folder and put its `bin` on `PATH`, and
  install the system's loader to link, `libvulkan-dev` on Ubuntu), then
  `npm run build:whisper-vulkan -- <target>`. On Windows it builds in `\wv` at the root of the
  drive (`WHISPER_VULKAN_TARGET_DIR` chooses another): under `target\<triple>\release`, the
  folders ggml makes for its Vulkan shader generator pass Windows' 260-character path limit; on
  Linux in `target`. Everything else builds without it; `--workspace` commands then take
  `--exclude whisper-vulkan`. To run Whisper through it from a development build, copy
  `src-tauri/binaries/whisper-vulkan-<target>` (`.exe` on Windows) beside the app as
  `whisper-vulkan`.
- To build Cohere Transcribe 2's and GigaAM's helper (`helpers/transcribe-helper`, shipped on Windows, macOS
  and Linux): it uses CMake and the C++ compiler only (no GPU SDK) and is included in
  `--workspace --exclude whisper-vulkan`. Run `npm run build:transcribe-helper -- <target>`, and
  copy `src-tauri/binaries/transcribe-helper-<target>` (`.exe` on Windows) beside the app as
  `transcribe-helper` to use either from a development build.
- To run Whisper on a real recording: `WHISPER_SMOKE_MODEL=<ggml-base-q5_1.bin>
  WHISPER_SMOKE_VAD=<ggml-silero-v5.1.2.bin> cargo test -p kalamu-offline whisper::tests::smoke
  -- --ignored --exact --nocapture`, as CI does; `whisper::tests::vulkan_smoke` does the same
  through the helper named by `WHISPER_VULKAN_HELPER`.
- For recordings and videos during development, an FFmpeg on `PATH` or in the folder
  `KALAMU_FFMPEG_DIR` names (releases bundle their own LGPL build and look nowhere else; see
  [ffmpeg.md](ffmpeg.md)); llama.cpp's programs likewise on `PATH` or in `KALAMU_LLAMA_DIR`
  ([llama.md](llama.md)).

## Run

```bash
npm install
```

```bash
npm run tauri dev
```

## The command line

`kalamu-cli` ([decision](decisions/2026-12-12-a-command-line-beside-the-app.md), the
[guide's page](guide/command-line.md)) is a workspace member, so the checks below build and test
it with the rest. The Windows installers, the macOS disk image and the Linux `.deb` carry it
([decision](decisions/2026-12-15-the-command-line-in-the-app.md)); the Store packages and the
AppImage do not. To build and run it:

```bash
cargo build -p kalamu-cli --release      # target/release/kalamu-cli(.exe)
cargo run -p kalamu-cli -- --help
cargo run -p kalamu-cli -- --data-dir /tmp/kalamu-try pipelines
```

- It uses the app's data folder unless `--data-dir` names another, and refuses to start (exit 3)
  while the app or another `kalamu-cli` holds it; the app refuses to open while it runs. Try it
  on a folder of its own while the app is open.
- Keys: `KALAMU_<PROVIDER>_API_KEY` (`KALAMU_GEMINI_API_KEY`…), then the keychain's entries
  Settings saved; `--no-keychain` for the environment only.
- What it shares with the app's launch (the data folder's place, settings, keys, servers,
  providers, the engine's configuration) lives in `crates/shell/` (`kalamu-shell`), a crate the
  app and `crates/cli` both depend on: change it there, and both shells follow. Its tests (`crates/cli/src/tests.rs`)
  run a stand-in provider on a temporary data folder and never call a service.
- llama.cpp's programs and FFmpeg are looked for beside the `kalamu-cli` program, as the app's
  are beside the app; a development build also looks in `KALAMU_LLAMA_DIR` and
  `KALAMU_FFMPEG_DIR` and on `PATH`, a release build nowhere else. Tesseract and Whisper on the
  processor are built in.
- Exit codes are listed in `crates/cli/src/exit.rs` and the guide's page.
- Packaged: `node scripts/build-kalamu-cli.mjs <target>` builds it and puts it where each package
  looks: `src-tauri/binaries/cli/kalamu-cli.exe` on Windows, for the installer's `cli` folder
  (`tauri.cli.windows.conf.json`, with the installer's hooks in `src-tauri/nsis/`); a sidecar on
  a Mac (`tauri.cli.macos.conf.json`, which lists every sidecar again, since a list merged later
  replaces the earlier one); `/usr/bin/kalamu-cli` in the `.deb` (`tauri.ffmpeg.linux.conf.json`).
  On Windows it finds the bundled programs in the folder above its own, on a Mac through the
  link Settings may make, on Linux in `/usr/lib/Kalamu/bin`.
- Settings › General › *Command line* (`src-tauri/src/platform/command_line/`) shows where it is
  and, on Windows and macOS, puts it on the `PATH` and takes it off again. A development build has
  no program where the installer puts it, so the section says so; `?cli=…` in the browser preview
  shows each state (`src/lib/dev/mockCommandLine.ts`).

## Checks

Run before every commit; CI runs the same, on each pull request, on `main` after a merge (without
the Mac when the pull request passed on it with the same files) and on `main` whole every Sunday
([decision](decisions/2026-12-28-a-merge-asks-for-no-mac.md)).

```bash
cargo fmt --all && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

```bash
npm run format:check && npm run check && npm run lint && npm test
```

What differs between Windows and macOS is in `src-tauri/src/platform/` and `src/lib/platform.ts`
(see [AGENTS.md](../AGENTS.md)). The macOS file is not compiled on Windows, so CI's macOS lane is
where it is checked. The interface is also driven in WebKit, the engine of the macOS webview,
and in Chromium, the engine of Windows' WebView2. CI does both on Linux, and opens the main
screens in WebKit on a Mac too ([decision](decisions/2026-12-23-fewer-macs-in-ci.md)); on any
machine, after `npx playwright install webkit chromium`:

```bash
npm run test:webkit
npm run test:chromium
```

Both open every main screen in English and in French, and run a few interactions
(`e2e/interactions.spec.ts`): a correction saved and found again, a dialog's focus trap and
Escape, the window's shortcuts, a project search, New job kept across Settings; and what is done
from the keyboard alone (`e2e/keyboard.spec.ts`): a text page reviewed and corrected through its
readings, an analysis's name located, renamed, removed and put back, a failure dismissed, Back to
where a review was opened from, Ctrl F on each table, the remembered choices after a reload, a
window of 640 × 560, the release line hidden; and records (`e2e/records.spec.ts`): an analysis
turned into one row per entry, a page's rows corrected, added, removed and reviewed; and an
interview analysed (`e2e/interview-analysis.spec.ts`): its dialog's one box and one button, its
cards, a quotation played or shown in the text, removed and put back, a description of the
research kept as a prompt and chosen again, a transcript too long for the model chosen; the
first launch (`e2e/first-launch.spec.ts`): Settings and its welcome with neither a key nor a
model, New job with either, the guide's link in each language; an empty project
(`e2e/empty-project.spec.ts`): its orientation, gone once a document is added; and the default
prompts' fields in English and in French (`e2e/default-fields.spec.ts`). They
start the dev server on port 5173, or reuse one already there; `KALAMU_E2E_PORT=5291` picks
another, for two checkouts tested side by side. On CI they open a built copy instead, which
takes about half the time; `KALAMU_E2E_BUILT=1` does the same here, with no server already on
the port.

`cargo test` also regenerates the TypeScript types in `src/lib/bindings/` from the Rust
definitions; commit them with the Rust change. Exporters are checked against golden files in
`crates/export/golden/`; after an intended change, rerun their tests with `UPDATE_GOLDEN=1`
and review the diff.

## The app driven

The built app itself, driven against a stand-in provider: what `e2e/` does against the dev
server's mock, but through Rust, the job database and the files written
([decision](decisions/2026-11-25-app-driven-in-ci.md)). CI runs it in the *App driven* workflow
on pull requests that touch the shell, the engine, the providers, the store or the core, and on
every release candidate's tag.

It drives a **test build**: a debug build with the `test-overrides` feature, which a release
build refuses to compile. Given `KALAMU_TEST_DATA`, it keeps its data there; given
`KALAMU_TEST_PROVIDERS`, it reaches every cloud provider under that address with a key of its
own; it never asks or writes the keychain, answers its native dialogs from
`dialog-answers.json` in its data folder, and runs beside an installed Kalamu. The stand-in,
`scripts/app-driven/stand-in.mjs`, answers with the providers' tests' recorded answers and
calls no real service.

On Windows (x64 or ARM64), with WebView2:

```bash
npm run build
cargo build -p kalamu --features custom-protocol,test-overrides
npm run test:app
```

`npm run test:app` starts the stand-in and the app for each flow (`e2e-app/flows.spec.ts`), each
in a temporary data folder with copies of the sample files, and drives the window over the
DevTools protocol the test build has WebView2 open (`KALAMU_TEST_DEVTOOLS_PORT`): a job from New job
to its files, a correction found after a restart, a project saved and opened, a paused job
resumed after a restart, a batch collected after a restart. The window shows while it runs;
leave it alone. `KALAMU_APP` names another executable. A failed flow keeps its trace in
`test-results/app` (`npx playwright show-trace <trace.zip>`). On a Mac there is no driver for
WKWebView: `scripts/app-driven/launch-check.sh <Kalamu.app>` starts a test build bundled with
`npx tauri build --debug --bundles app --features test-overrides`, checks that it opens its
database, and quits it.

To try the test build by hand, start the stand-in (`node scripts/app-driven/stand-in.mjs`, on
port 4310) and the app with both variables set. Its pickers open nothing: write what they
should answer into `dialog-answers.json` first (`[["C:\\path\\to\\page.jpg"]]` for one file
chosen), or drop files on the window. In PowerShell:

```powershell
$env:KALAMU_TEST_DATA = "$env:TEMP\kalamu-test"; $env:KALAMU_TEST_PROVIDERS = 'http://127.0.0.1:4310'
.\target\debug\kalamu.exe
```

## The app timed

`npm run time:app` times the test build on the computer it runs on: its start, on an empty data
folder and with a long job in it; Settings, Projects, Prompts and the job's own page opened while
that job runs; the review opened and its pages turned (`e2e-app/screens.time.ts`). It makes its
own document of 100 scanned pages (`KALAMU_TIME_PAGES` for another number), read by the stand-in
provider, prints a table, and passes or fails on no figure.

`KALAMU_TIME_MODELS`, the path of a data folder with offline models in it (yours, for example), adds
a start with them installed and *Settings › Offline models* opened. The files are used in place, not
copied, so that folder must be on the disk of the system's temporary folder; nothing in it changes.

A debug build is slower than what researchers install. For figures close to theirs, build it
optimised; it remains a test build:

```bash
npm run build
CARGO_PROFILE_DEV_OPT_LEVEL=3 cargo build -p kalamu --features custom-protocol,test-overrides
npm run time:app
```

On a Mac, build the bundle with `scripts/app-driven/build-store-app.sh` first, or name another
in `KALAMU_APP`. On Linux without a screen, start it with `xvfb-run -a`.

## The store's screenshots

`npm run screenshots:store` takes the stores' ten screenshots, in English and French, from the
test build: on Windows the one above, for the Microsoft Store; on a Mac the one
`scripts/app-driven/build-store-app.sh` makes in the App Sandbox, for the Mac App Store; [store-listing.md](store-listing.md#screenshots) says how
to run it and what the demo data folder holds
([decision](decisions/2026-12-22-store-screenshots-by-command.md)). `e2e-store/` holds it:

- `scenes.ts`: the ten scenes, how each is reached and what must be on screen. Controls are found
  through the catalogs in `src/lib/i18n/` (`messages.ts`), so a reworded label changes nothing.
- `material.ts`: the demo data folder's names. `library.ts`: its copy, one per language.
- `page.ts`: the part of Playwright's page the scenes use, and `StagePage`, which does it by
  evaluating scripts. A scene that needs more of Playwright adds it there.
- `stage.ts`: the app started and driven on a Mac, over its standard input and output
  (`src-tauri/src/test_overrides/stage.rs`), since WKWebView has no driver.
- `window.ts`: the window sized and captured with its title bar, by `window.ps1` on Windows and
  `window.swift` on a Mac.
- `checks.ts`: the words shown, and what refuses a capture.

CI has no demo data folder. `e2e/store-scenes.spec.ts` reaches the ten scenes on the sample data
in both languages, as each system drives them, and `e2e-app/window.spec.ts` tries the copy and the
window's capture on the built app on both: a change to the interface that breaks a scene fails
there. On a Mac, after `build-store-app.sh`, that test alone is:

```bash
npm run test:app -- window.spec.ts
```

## A server of one's own, by hand

What to try against a real Ollama or OpenAI-style server, and which recorded answers are still
to be made, is in [own-server-checks.md](own-server-checks.md).

## Live checks

The live check (`src-tauri/examples/live/`) runs real jobs against the providers' services, through
the engine as the app runs them. It spends money and needs keys: CI's tests never run it, only
its own tests against local stand-ins. It runs once a week on GitHub, and by hand, there or on a
computer:

```bash
LIVE_SET=weekly LIVE_CEILING=0.05 cargo run -p kalamu --example live -- samples <out> [step name filter]
```

**Sets** (`LIVE_SET`):

- `weekly`: per provider, one page read (`bulletin-page.jpg`), one short recording
  (`interview.wav`, 20 seconds), one analysis (`bulletin.txt`, people, places and organisations),
  the same analysis sent as a batch and collected, and one embedding (the first 1,000 characters
  of `bulletin.txt`), where the provider offers each. Each step takes the cheapest model the
  catalogue offers for it (neither replaced, retired nor deprecated, reading the sample's type),
  by its estimate; a batch, the cheapest whose work the provider sends as one. A model without
  an estimate is never chosen, since the ceiling could not hold it; a step none of whose models
  has one is left out and says why. Without FFmpeg (the runner on GitHub has none), a recording
  is sent whole and priced by the length its WAV header gives.
- `roadmap`: the roadmap's *Live runs still to do* that a run can make, on `samples/`
  ([decision](decisions/2026-11-25-scheduled-live-check.md) for which). Judging the answers is
  yours: each job's outputs are in its own folder in `<out>`. One step is counted for you:
  `roadmap-references` reads the works that `cited-article.pdf` and `cited-scan.jpg` cite with one
  model of each provider, and sets what each read against the list of what they print
  (`src-tauri/examples/live/references.json`). The table says how many references were left out,
  how many rows are none, how many were given twice and how many parts are not as printed; the
  terminal says which. `node scripts/sample-publications.mjs` makes both files from that list.
- `release` (the default): every task end to end before a release, on a folder holding
  `newspaper.jpg`, `letter.pdf`, `interview.wav` and `article.txt` (`article2.txt` and
  `article3.txt` for `analysis-batch`, `image.jpg`, `page-1.jpg`, `page-2.jpg`, `page-10.jpg`); a
  job whose files are missing is left out.

**What it spends.** At the catalogue's prices of 26 November 2026, the weekly set is estimated at
**$0.023 a run, $1.17 a year**, recordings included; `LIVE_PLAN=1` prints each step's model and
estimate and the total, reading no key and sending nothing, so run it again when the catalogue
changes. The weekly run's ceiling is **$0.05**, about twice the estimate, since a short analysis is
overestimated and a reasoning model can write more than its estimate. The roadmap set is estimated
at $0.78 on 28 December, $0.19 of it for the references; give it $1.50.

**The ceiling** (`LIVE_CEILING`, in US dollars at the catalogue's prices). A step starts only if
its estimate (the economy price for a batch) fits in what is left, the steps still running
counted at their estimates; a step without a price does not start. Once what was billed passes
the ceiling, the jobs running are cancelled and nothing more starts; the calls already in flight
finish and are billed, so a run can end above its ceiling by those calls, never by a call started
after it. A step not started or stopped by the ceiling fails the run. Without a ceiling, a run at
a terminal asks before it starts; one with nobody at the terminal (no terminal, or `CI` set)
refuses to start.

**Keys.** `KALAMU_GEMINI_API_KEY`, `KALAMU_OPENAI_API_KEY`, `KALAMU_ANTHROPIC_API_KEY` and
`KALAMU_MISTRAL_API_KEY` when set and not blank; otherwise the key saved in the app's Settings
(Credential Manager, the Keychain), unless `LIVE_KEYCHAIN=off`. A provider without a key is left
out and said so. Keys are read once, at the start; no key is printed, and every message the tool
prints or writes has the keys it holds, and words shaped like keys or identifiers, taken out.

**What it leaves.** A table per step and provider (model, estimate, what the catalogue's prices
put on the usage reported, their ratio, the result) is printed, written to `<out>/summary.md`
and appended to `LIVE_SUMMARY` when set; it is the 3 November decision's way of noting cost
against estimate, ready to paste into a decision entry. A batch not answered within
`LIVE_BATCH_WAIT` minutes (60 in the weekly set, a day otherwise) is cancelled at the provider
and reads *late*, which does not fail the run. Each job's outputs and the job database are in
`<out>`: they hold the samples' text and never leave the computer or the runner.

Also: `LIVE_SKIP=gemini,openai` leaves out providers; `LIVE_PACE=economy` sends every job of the
`release` and `roadmap` sets as batches; `LIVE_TESSDATA=<folder>` adds the offline Tesseract jobs
(the `fra` and `eng` data), `LIVE_WHISPER=<folder>` offline Whisper (the folder of the app's
Whisper models, with FFmpeg found): both need no key and cost nothing. Use a fresh `<out>`: a
piece already answered in it is taken from its cache and reads *skipped*.

### The weekly run on GitHub

`.github/workflows/live.yml` runs the weekly set on Mondays at 06:17 UTC, and by hand from
**Actions → Live check → Run workflow** on `main`, with the set, the ceiling and the batch wait
to type in. `build` compiles the tool with a read-only token and no secret; `check`, the only
job with the keys, runs the compiled program on `samples/` and nothing else; `report` opens the
issue *Weekly live check failed* when a weekly run fails, comments on it while it stays open, and
closes it once a weekly run passes. A run GitHub had no machine for is asked for again, and is a
failure only at its last attempt. The job summary holds the table.

Once, in the repository's settings on GitHub:

1. **Settings → Environments → New environment**, name it `live`, **Configure environment**.
2. Under *Deployment branches and tags*, choose **Selected branches and tags**, **Add deployment
   branch or tag rule**: *Ref type* **Branch**, *Name pattern* `main`. Only runs from `main` then
   get the secrets. No required reviewer (the weekly run would wait for one) and no wait timer.
3. Under *Environment secrets*, **Add environment secret** for each provider to check:
   `KALAMU_GEMINI_API_KEY`, `KALAMU_OPENAI_API_KEY`, `KALAMU_ANTHROPIC_API_KEY`,
   `KALAMU_MISTRAL_API_KEY`. Not repository secrets: those reach every workflow. A provider whose
   secret is missing is left out of the run. The [model watch](#the-model-watch) reads the
   providers' model lists with the same secrets; nothing else names the environment.
4. Use keys made for this check alone, in a project of their own at each provider where it
   offers one, with a monthly spending limit (a dollar or two) set in the provider's console.

**Rotating a key**: make the new key in the provider's console, replace the environment secret
of the same name (**Settings → Environments → live → the secret → Update**), start the workflow
by hand to see it pass, then delete the old key in the console. A key that may have leaked is
deleted first and replaced after.

### Error answers kept as fixtures

With `LIVE_FIXTURES=<folder>` (as the workflow runs it), every request goes through a relay on a
local port that sends it on unchanged and keeps each answer with a status of 400 or more: its
body as `<provider>_<status>.json` (`_2`, `_3`… for more of the same), the shape of
`crates/providers/tests/fixtures/`, and its status, path and waiting headers (`retry-after`,
the rate-limit counts) in `index.json`, keys and identifiers taken out. The workflow uploads the
folder as the run's `live-fixtures` artifact, kept 90 days. To commit one: download the
artifact from the run's page (or `gh run download <run id> -n live-fixtures`), read the file
through, copy it into `crates/providers/tests/fixtures/` under a name that says what it is
(`gemini_429_per_minute.json`), and write the test that serves it with the status and headers
`index.json` gives, as the 429 tests in `crates/providers/tests/providers.rs` do.

## Preview in a browser

`npm run dev` serves the interface with sample data at `http://localhost:5173/?mock`. Query
parameters open a given state:

| Parameter | Effect |
| --- | --- |
| `view=new`, `jobs`, `prompts`, `settings`, `glossary` | Opens that screen (`jobs` is a job's page) |
| `view=all-jobs` | Opens the Jobs page, with 24 older finished jobs |
| `view=review`, `review-audio`, `review-analysis` | Opens the review of a sample extraction, recording or analysis |
| `view=review-youtube`, `review-contents`, `review-correction`, `review-records` | Opens the review of a YouTube video, a table of contents, a correction or records (a directory's rows, page by page) |
| `view=review-analysis-scan` | Opens the review of an analysis of a scan, where regions can be drawn on its pages |
| `view=review-interview` | Opens the review of an interview analysed for its themes and quotations (an invented conversation in French); a quotation plays in its transcript's review |
| `view=review-evidence` | Opens the review of an article read for a literature review (invented, in French): answers over the passages that show them, one taken for the authors' own that is not, and those left out |
| `evidence-changed`, `evidence-gone` | With `review-evidence`: a page was corrected since the analysis read it; or the extraction the text came from is gone, so a passage's page cannot be opened |
| `interview-gone`, `interview-two` | With `review-interview`: the transcript it came from is gone, so quotations are shown in the text; or a second set-up answers beside the first |
| `view=review-references`, `review-references-text`, `jobs-references` | Opens the review of the works an article cites (invented), or a chapter read from its text; or the page of their job, which writes them as one file |
| `publications` | Files added to New job are publications: one's bibliography is found, another prints none, a third has no text to look in |
| `view=jobs-audio` | Opens the page of a transcription, whose Use this text offers Analyse this interview |
| `research` | With `jobs-audio`: two descriptions of research are already kept as prompts, so Analyse this interview offers them above its box |
| `interview-long` | With `jobs-audio`: the transcript is some 100,000 words long, so Analyse this interview says it is too long for a model on the computer chosen under More choices |
| `reading-slow` | A region read again answers after a minute rather than at once, to try Stop |
| `view=prompts-analysis` | Opens Prompts on an analysis, with its field editor |
| `view=projects`, `project`, `document` | Opens the list of projects, a sample project, or one of its documents |
| `docs=8` | With `view=project` or `search`: the sample project has eight documents, four of them newspapers that share passages with its bulletin (Search, Reused passages) |
| `reread` | With the reused passages: a text was read again since one of them was decided on |
| `view=workflows`, `workflow`, `run` | Opens the workflows and their runs, a sample workflow, or its run waiting for a review |
| `view=settings-general`, `settings-storage`, `settings-about` | Opens Settings on its General, Storage or About tab |
| `release` | The model list names a release newer than this copy (the sidebar's line, About) |
| `set-aside` | The settings file could not be read at launch and was moved aside |
| `catalog-refused` | The last model list downloaded failed its checks (Settings, General) |
| `theme=light` or `dark` | Forces the theme |
| `open=<word>` | Opens the readings of the highlighted words with that text in the review |
| `compare` | Opens the review with another set-up's text in the compare pane |
| `names=fr` | The sample project, its documents and its jobs have French names, for the French guide's pictures |

If the preview shows a stale model catalogue after `crates/catalog/catalog.json` changes,
restart the dev server.

The sample data and `src/lib/newJob.test.ts` take each task's rules (which files, models and
formats suit it) from `src/lib/dev/taskRules.json`, which `cargo test` writes from the engine's
`task_rules` for the bundled catalogue, as it writes the TypeScript bindings. Run `cargo test`
after changing the catalogue or the rules, and commit the file.

Which models a form is offered, which of them can run now and what keeps a set-up from starting
are Rust's to say (`task_choices` and `resolve_setups`, in `crates/catalog/src/choice/offered.rs` and
`choice/ready.rs`). The sample data answers the two itself (`src/lib/dev/mockChoices.ts`), on its
own stand-in computer (which keys are saved, which models are downloaded), and is held to
Rust's answers: `cargo test` writes them to `src/lib/dev/choiceAnswers.json` for the bundled
catalogue on three stand-in computers, and `mockChoices.test.ts` asks the same of the sample
data. A rule changed in Rust and not in `mockChoices.ts` fails `npm test`; run `cargo test`,
commit the file, then bring `mockChoices.ts` to it.

## The website

[kalamu.frederickmadore.com](https://kalamu.frederickmadore.com/), the guide included, is made
from `site/` by [Astro](https://astro.build/), into plain HTML files that GitHub Pages serves
([decision](decisions/2026-12-24-the-website-leaves-jekyll.md)). It has its own packages; Node
22.23.4 or later is enough.

```bash
cd site && npm ci && npm run dev
```

This serves it at `http://localhost:4321` and shows each change at once, except the search, whose
index is made by the build.

| To change | Edit |
| --- | --- |
| A chapter of the guide | `docs/guide/` and `docs/guide/fr/`, under the same name |
| The privacy policy, the release notes, the output formats | `docs/privacy.md`, `docs/releases.md`, `docs/formats.md` |
| The home page, the features, the download and about pages, a page for one kind of source | Its words in `site/src/copy/en/` and `fr/`; its layout in `site/src/components/` |
| The title and description of a page, for search engines | `site/src/copy/meta.ts`; for a chapter or a document, the lines at the top of its Markdown |
| The order of the chapters | `site/src/guide/chapters.ts` |
| The address of a page, in each language | `site/src/paths.ts` |

A new chapter is a file in each language and a line in `chapters.ts`; a new page starts as a name
in `paths.ts`, and the checks below say what it still lacks. The addresses that released versions
of Kalamu open never change (`KEPT` in `site/scripts/check.ts`), and a section moved to another
chapter goes into `site/src/guide/moved.json`, so that a link to it still arrives.

The Markdown stays plain, for GitHub shows it too. A chapter starts with its `title`, a `lede`
and a `description` of 80 to 170 characters, with `nav` for a shorter name in the list of
chapters. A picture followed by a line in italics is a figure with its caption.
`## Heading {#anchor}` gives a heading an anchor of its own.

What the app already says, the site reads there rather than repeat: the models with their prices
and languages (`crates/catalog/catalog.json`), the ready-made prompts
(`crates/prompts/src/defaults.rs`), the glossary, the shortcuts and the interface's labels
(`src/lib/`), the version to download (`latest_version`, so never one still to be published). A
change to the app can therefore stop the site's build, which is why `site.yml` runs on every pull
request.

```bash
npm run check && npm run build && npm test
```

in `site/` checks the types, builds the site in `site/dist/`, then reads it: every link and anchor,
each page's title, description and other language, both languages alike, nothing asked of another
host. From the root, `npm run test:site` opens the built pages in Chromium: axe in both themes, a
phone 320 pixels wide, and each part a visitor can use.

Some pictures of the app are taken from the preview with sample data, in both languages:
`npm run screenshots:site`, from the root, takes them all again. They are the ones on the site's
own pages, in both themes (`site/src/assets/app/`), fourteen of the guide's (`docs/guide/images/`)
and the Windows store's *New job*, which the guide shows too. `-- --scene guide` takes one kind,
`-- --scene guide/map` one picture. Taken again, a picture is the same but for a few faint pixels
unless the interface changed; a change that shows in them is followed by this command, in the same
pull request. The guide's other pictures are the stores' and those captured by hand in the app.

`.github/workflows/site.yml` publishes `main`. It needs **Settings → Pages → Source: GitHub
Actions** in the repository, where the domain is set too.

## The model list

`crates/catalog/catalog.json` is read by every installed copy from `main`, so a merge reaches
them all at once ([decision](decisions/2026-11-25-model-list-checked.md)). When changing it:

- **Raise `revision` by one** in every pull request that changes the file, however small the
  change; never lower or reset it. Copies keep the list with the higher revision, so a change
  without it reaches no one. Set `updated` to the day of the change as well: it is the date
  Settings shows, and copies up to 1.10.1 keep the list with the later date, so a change that
  leaves it as it was never reaches them (nor does a second change made the same day). The
  *Model list* workflow refuses a pull request that changes the file without raising the
  revision.
- **A new model is a new entry**, with a `successor` on the one it replaces, never a removal
  ([decision](decisions/2026-11-11-model-successors.md)).
- **The checks** (`crates/catalog/src/checks.rs`) run in `cargo test` on the bundled list and in
  every copy on a downloaded one: no model or provider, a negative price, a successor or alias
  naming no model, a task without a model offered, a key page on a host the bundled list does
  not name, and so on. A list that fails one is not used. A new rule binds every later list.
- **Older versions read it too.** `scripts/catalog-compat.sh` reads the list with the catalogue
  crate of every release from 1.0.0 on; the *Model list* workflow runs it when the file
  changes. A new value of `status`, `tier`, `language_hints` or a task makes every release
  before this check refuse the whole list (later ones hide that model): add one only with the
  release that knows it, and only once that release is the oldest the job tolerates, or not at
  all. Run it locally with `bash scripts/catalog-compat.sh` (it builds in
  `target/catalog-compat`; delete it afterwards).
- **A dated note is a promise to come back.** A `pricing.note` that names a date ("until
  2026-11-30, then $4 / $20") is watched: the [model watch](#the-model-watch) warns 14 days
  before and reports it due from the day until the note is changed.

## The model watch

`.github/workflows/model-watch.yml` checks the model list every day at 05:41 UTC, and by hand
from **Actions → Model watch → Run workflow** on `main`
([decision](decisions/2026-12-01-model-watch.md)). It reports and never edits: the list is
changed by a pull request as above, after the provider's own page confirms the finding. It
checks:

- **The list's dated notes.** A date in a model's `pricing.note` warns 14 days before the
  change (the day after an `until` date) and is *due* from that day while the note is there.
- **The providers' own model lists**, with the `live` environment's keys (free list calls,
  nothing spent): a catalogued model the provider no longer lists (*due*: retired, renamed, or
  not open to the key); a retirement it announces that the catalogue does not mark, and again
  30 days before the day; a model it lists that neither the catalogue nor
  `scripts/model-watch/known.json` names (new).
- **Prices beside OpenRouter's and LiteLLM's public lists**, per million tokens: a difference
  beyond 1 % is *to confirm on the provider's page*, linked in the report. Never copy a
  third-party figure into the catalogue: it is a signal that the price may have moved.
- **The providers' release notes**, read without a key
  ([decision](decisions/2026-12-02-api-release-notes-watched.md)): each entry newer than the
  provider's `read_through` in `scripts/model-watch/api.json` that names an endpoint, a header
  or a field Kalamu sends, a feature it relies on or one of its models, or that speaks of a
  deprecation, a retirement or a breaking change. A page that loads but yields no dated entry
  is reported too: its layout changed and the check is blind until `notes.py` reads it again.

**Reading the issue.** Findings open one issue, *Model list: changes to check*. Its
description is always the latest run's findings; a comment is added only when they change, so
a quiet issue means nothing new. Act on each, most urgent first:

| Finding | What to do |
| --- | --- |
| A note *due* or near | Confirm the new price on the provider's page; change the price and the note (or the note alone if the change was put off), in a pull request that raises `revision`. |
| No longer listed | Check the provider's deprecations page. A retired model gets `retired`, a renamed one an alias; never remove the entry. |
| Retirement announced | Mark it `deprecated` with its `successor` when the provider names one; set `retired` once the day has passed. |
| Price to confirm | Read the provider's page. If the catalogue is wrong, correct it; if the third-party list is (a blended or tiered figure), add the figure to known.json's `prices` with the reason. |
| New in a list | Add it to the catalogue (with a `successor` on the model it replaces), or decline it in known.json with the reason. |
| Model list not read | A refused key (401, 403): replace the secret (*Rotating a key* above). |
| Release note | Read the entry against the provider's module in `crates/providers/`. A change Kalamu needs gets its own pull request (with the guide and `docs/privacy.md` when what is sent changes). Then set the provider's `read_through` in `api.json` to the newest entry's day, which closes every entry up to it. |
| Release notes not read | No dated entry found: the page changed layout or moved; fix its `url` or `form`, or the parser in `notes.py`, with a fixture of the new layout. |

The issue closes itself on the first run that finds nothing. The job summary has the full
report every run, with every price compared; *Not checked* there lists the lists not read and
the catalogue models a third-party list could not be matched to (give their ids in
`scripts/model-watch/mapping.json`, or `"id": null` with a reason where the list does not carry
the model).

**The known list** (`scripts/model-watch/known.json`) holds, per provider, the ids already
looked at and declined (`ids`, each with its reason), patterns for families Kalamu has no task
for (`patterns`, matched against the whole id; they never hide a model the catalogue names),
and `seeded_on`. To decline a model, add its id under its provider's `ids` with the reason.
Each report's *Ready to paste into known.json* block (also `known-additions.json` in the run's
`model-watch-report` artifact) has every unknown id with a placeholder reason, as JSON shaped
like `providers`: keep those to decline, write their reasons, and merge them in.

**Seeding it, once per provider.** Until a provider's `seeded_on` is set, its unknown ids are
one finding (*not yet seeded*) instead of one each, since the first read of a provider's list
is all of it. After the first run on `main`: download the block
(`gh run download <run id> -n model-watch-report`), read it through, add anything worth
offering to the catalogue instead, merge the rest into `ids`, and set each provider's
`seeded_on` to the day. From the next run, only ids new since are reported.

**What Kalamu sends** (`scripts/model-watch/api.json`): per provider, the notes page and how
it is read (`url`, `form`), the day the notes were last read through (`read_through`), the
endpoints, headers and fields Kalamu sends as the provider's notes write them (`sends`; a test
fails when one is no longer in the provider's code, so a field Kalamu stops sending is taken
out here in the same pull request, and a field it starts sending is added), and the names of
the features it relies on (`words`). Catalogued models are matched without being listed.

**Running it locally**, without keys or with your own (never commit what it writes):

```bash
python3 scripts/model-watch/watch.py fetch-prices --out /tmp/mw/prices
python3 scripts/model-watch/watch.py fetch-notes --out /tmp/mw/notes
python3 scripts/model-watch/watch.py report --prices /tmp/mw/prices --notes /tmp/mw/notes --out /tmp/mw/report
# with KALAMU_<PROVIDER>_API_KEY set: fetch-lists --out /tmp/mw/lists, then report --lists /tmp/mw/lists
python3 -m unittest discover -s scripts/model-watch
```

The tests run offline against the answer shapes in `scripts/model-watch/fixtures/`, in CI by
`model-watch-tests.yml` on pull requests that touch the script, the catalogue, the providers'
code or the workflows. When a provider's list changes shape, record its new shape there
(trimmed, with no account's ids) and adjust `analysis.py`; when a notes page changes layout,
add a small invented page in the new layout to `fixtures/notes/` and adjust `notes.py`.

## Releases

Releases are built by `.github/workflows/release.yml`, natively on Windows x64 and ARM64 and on
macOS (Apple Silicon):

1. Move the version in `package.json` (with `npm version <x.y.z> --no-git-tag-version`), the
   workspace `Cargo.toml`, `src-tauri/tauri.conf.json`, `README.md` (*How to cite*, twice) and
   `CITATION.cff` together, and let Cargo update `Cargo.lock`. In `CITATION.cff`, set
   `date-released` to the day planned for the release. `bash scripts/check-version-files.sh`
   fails while the five disagree, as CI's `scripts` job does. Merge.
2. Push a release candidate, `v<x.y.z>-rc1`, on that commit of `main`. It builds the draft
   described below and stays unpublished: no release gate, no approval.

```bash
git tag v1.0.0-rc1 && git push origin v1.0.0-rc1
```

3. Try the candidate's draft by hand: [hand-test.md](hand-test.md) is the short list of what the
   version adds, written again for each; [windows-test-pass.md](windows-test-pass.md) and
   [mac-test-day.md](mac-test-day.md) are the full passes. A fix it calls for is merged and tried
   on a new candidate (`rc2`, and so on).
4. Write the release notes in `docs/release-<x.y.z>.md`: they become the release's body,
   followed by [checking-downloads.md](checking-downloads.md) with the version filled in. Add
   the new version to [docs/releases.md](releases.md), which the website reads, in the same shape
   as the others but with *Not published yet* in place of its day: the page shows it so, and the
   feed leaves it out. They may be merged after the candidate: what changes only documentation
   does not need a new one. If the day has moved, set `date-released` in `CITATION.cff` to the day
   the release goes out in the same way: the gate counts that file as documentation, and `prepare`
   refuses a final tag whose date is after the day it runs or more than 14 days before it.
5. Tag the candidate's commit, or a later commit of `main` that changes only documentation,
   and push the tag:

```bash
git tag v1.0.0 && git push origin v1.0.0
```

6. When every asset is on the draft, the run waits at *Publish the release* for the `release`
   environment's approval: open the run (Actions → Release → the run of the tag), choose
   **Review deployments**, tick `release` and **Approve and deploy**. What the approval asserts
   is in the test pass's checklists ([Windows](windows-test-pass.md#the-sign-off),
   [Mac](mac-test-day.md#the-sign-off)). **Reject** leaves the draft unpublished.
7. Once the release is published, set `latest_version` at the top of
   `crates/catalog/catalog.json` to its version and `updated` to the day, and raise `revision` by
   one. In the same pull request, give the version its day and its link in `docs/releases.md`: the
   website is not built while the two disagree. Copies installed from the releases page (not the
   Store apps) read the version at their next refresh and say that it is out, with a link to its
   page here ([decision](decisions/2026-11-10-shell.md)), and the website's download buttons follow
   it. Only a plain version (`1.6.0`) is read; the app never names one before its release is
   public, since the link is made from the number.
   The run's *Homebrew cask* job has already pointed the Homebrew cask at the new disk image
   ([winget and Homebrew](#kalamu-through-winget-and-homebrew)); check that the tap's *Tests*
   run passed.

Keep the candidate tags once the version is out: the gate reads them, and a rebuild of the
final tag finds them again. Their drafts can be deleted.

### The release gate

`prepare` refuses a final tag (`vX.Y.Z`, no hyphen) before any build time is spent unless a
candidate of the same version, `vX.Y.Z-rcN`, points at the tag's commit, or at an ancestor of it
whose later commits change only files under `docs/` and `site/`, Markdown files at the
repository's root and `CITATION.cff` ([decision](decisions/2026-11-25-release-gate.md),
[CITATION.cff](decisions/2026-11-28-citing-and-contributing.md)). The refusal names each candidate it
weighed, the commits since it and the files they changed. The rule is
`scripts/release-gate.sh`, run in a clone with every tag; `bash scripts/release-gate.test.sh`
tries it against throwaway repositories, as CI's `scripts` job does.

The step after it, *What CI said of this commit*, puts a warning at the head of the run when CI's
last run on `main` for the tag's commit did not succeed, or there is none. It refuses nothing: a
runner GitHub could not give also leaves CI red. Read it before approving.

To publish a final version without a candidate, which the release notes then say at their top:
Actions → Release → **Run workflow**, choose the tag itself under *Use workflow from* (Tags →
`vX.Y.Z`; the `release` environment admits tags only), give the tag again in the first box, and
type in the last one, exactly, `publish vX.Y.Z without a candidate`. The run still waits for the
approval.

### Setting up the `release` environment, once

The publish job names the environment `release`; GitHub creates it on the first run that does,
with no protection, and **until the environment has a required reviewer the job does not wait**.
In the repository on GitHub:

1. **Settings → Environments → New environment**, name it `release`, **Configure environment**.
2. Under *Deployment protection rules*, tick **Required reviewers** and add yourself. Leave
   **Prevent self-review** unticked: the person who pushes the tag is the one who approves.
   Leave *Wait timer* off.
3. Under *Deployment branches and tags*, choose **Selected branches and tags**, then **Add
   deployment branch or tag rule**: *Ref type* **Tag**, *Name pattern* `v*`, **Add rule**. No
   branch rule: a manual run that is to publish starts from the tag.
4. **Save protection rules**. The environment needs no secret.

A run waits up to 30 days for the approval, then fails; the draft stays and the job can be
re-run.

### A dry run of the gate and the approval

The issue's acceptance: a test tag stops at the approval. It uses version `0.0.1`, which the
workflow would publish only as a pre-release, never as the latest, and spends one full build
(the Mac's sent to Apple's notary service like any other).

1. On a branch of its own: `git switch -c dry-run/release-gate main`, then
   `npm version 0.0.1 --no-git-tag-version`, `version = "0.0.1"` under `[workspace.package]` in
   `Cargo.toml`, `"version": "0.0.1"` in `src-tauri/tauri.conf.json`, `cargo update --workspace`
   for `Cargo.lock`, and a `docs/release-0.0.1.md` of one line ("Dry run of the release gate;
   never published"). Commit, `git push origin dry-run/release-gate`.
2. The refusal: `git tag v0.0.1 && git push origin v0.0.1`. *Version check and draft release*
   fails at *Release gate*, "v0.0.1 has no release candidate", within minutes, with nothing built
   and no draft made. Remove the tag: `git push origin :refs/tags/v0.0.1 && git tag -d v0.0.1`.
3. The candidate: `git tag v0.0.1-rc1 && git push origin v0.0.1-rc1`. Its run makes a draft and
   asks for no approval; once *Version check and draft release* has passed, its run can be
   cancelled (the gate reads the tag, not the build).
4. The final tag: `git tag v0.0.1 && git push origin v0.0.1`. *Release gate* says "v0.0.1 is on
   the commit of release candidate v0.0.1-rc1", the builds run, and *Publish the release* shows
   **Waiting** with **Review deployments**. That is the acceptance. Choose **Review
   deployments** → tick `release` → **Reject**.
5. Clean up:

```bash
gh release delete v0.0.1 --cleanup-tag --yes -R fmadore/Kalamu
gh release delete v0.0.1-rc1 --cleanup-tag --yes -R fmadore/Kalamu
git tag -d v0.0.1 v0.0.1-rc1
git push origin --delete dry-run/release-gate
git switch main && git branch -D dry-run/release-gate
```

The build attestations of the test assets and the environment's record of the rejected
deployment stay on GitHub; neither is public on the releases page.

### What the workflow builds

The workflow checks the tag against the version files and builds, into a draft release, both
installers, both Store packages and the `.msixbundle` for Partner Center
([packaging-msix.md](packaging-msix.md)), the macOS disk image `Kalamu_<x.y.z>_aarch64.dmg`
(signed with the Developer ID and notarised, with a check of its signatures, its stapled
ticket, Gatekeeper's verdict, FFmpeg and licences: [the decision](decisions/2026-11-04-macos-notarisation.md)
lists the six `APPLE_*` repository secrets it needs), and `kalamu-samples.zip`
from `samples/`; it
publishes the release once every asset is attached and the approval given, as a pre-release
while the version starts with 0. A hyphenated tag (`v1.0.0-rc1`) builds the same draft and
leaves it unpublished. To rebuild a tag, run the workflow by hand from the Actions tab: a
release already published gets its assets replaced, with no gate and no approval; a tag cut before the workflow took
its present shape (November 2026) lacks `.github/actions/windows-packages` and cannot be rebuilt
this way.

The jobs that compile (`npm ci`, build scripts, Cargo) hold a read-only token and no secret: each
Windows architecture is compiled once and packaged twice, the Mac app is compiled unsigned, and
a separate job signs and notarises it with `tauri bundle`, with the packages installed without
their install scripts and nothing compiled. Only the jobs that create, fill and publish the
release can write to the repository, and they run nothing but `gh` and the shell. The release
also carries `SHA256SUMS`, every asset's SHA-256, and a build attestation for each asset listed
there, kept by GitHub. The publish step adds [checking-downloads.md](checking-downloads.md) to
the release notes, so every release says how to check them; by hand:

```bash
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify Kalamu_1.6.0_x64-setup.exe --repo fmadore/Kalamu
```

A pull request that touches the packaging (the Tauri and MSIX configuration, the bundled
programs' pins, the scripts that fetch, build or package them, `release.yml`) runs
`.github/workflows/packaging.yml`: the Windows installer and Store package made as a tag makes
them, from a debug build and for x64, with nothing signed or uploaded. Run it by hand from the
Actions tab for both architectures before tagging a release whose packaging changed.

### Citing Kalamu

`CITATION.cff` at the repository's root is how Kalamu is cited: GitHub shows it as **Cite this
repository** on the repository's page, with APA and BibTeX forms, and Zenodo reads it for each
release's record. Its `version` and `date-released` move with every release (step 1 above). The
README's *How to cite* quotes it. There is no `.zenodo.json`: Zenodo would then ignore
`CITATION.cff` entirely, and the version would be written in a fifth place
([decision](decisions/2026-11-28-citing-and-contributing.md)).

A DOI for each release is the maintainer's to set up, once:

1. Sign in to [Zenodo](https://zenodo.org/) with the GitHub account that owns the repository
   (Log in → GitHub), and authorise Zenodo's GitHub application.
2. In Zenodo, open the account menu → **GitHub**, choose **Sync now**, and switch
   `fmadore/Kalamu` on. Zenodo then adds a webhook to the repository; nothing in the repository
   changes.
3. The next release that is published (not a draft, not a candidate) is archived by Zenodo,
   which mints two DOIs: one for that version, and the *concept DOI*, which stands for every
   version and always resolves to the latest. Check the record's authors, licence and keywords
   against `CITATION.cff`.
4. Put the concept DOI (`10.5281/zenodo.<number>`) in three places, in one pull request:
   - `CITATION.cff`, as `doi: '10.5281/zenodo.<number>'` under `license`;
   - `crates/prompts/src/citation.rs`, `KALAMU_DOI = Some("10.5281/zenodo.<number>")`: the
     pipeline's and the workflow's Markdown records then add a line citing it under their
     introduction;
   - `src/lib/citation.ts`, `KALAMU_DOI = '10.5281/zenodo.<number>'`: Settings › About then
     shows it with **To cite Kalamu in a publication, give the version above and its DOI:**.

   A test on each side (`cargo test -p kalamu-prompts citation`, `src/lib/citation.test.ts`)
   fails while the three disagree. Until then nothing is shown, never a placeholder.
5. In the README, replace the comment that marks the DOI badge under *How to cite* with
   Zenodo's badge for the concept DOI (Zenodo's record → the DOI badge → Markdown), and add the
   DOI to the citation and the BibTeX entry there. The website reads it from
   `src/lib/citation.ts`.

The concept DOI is the one the app and the README carry, because a version's own DOI exists
only after its release is published, so it can never be built into that version. A researcher
names the version they used; the Zenodo page of the concept DOI lists every version's own DOI.

### Kalamu through winget and Homebrew

**winget.** The Store copy is already in winget's `msstore` source, under the Store's id:
`winget install 9MXT5555BZ1H -s msstore`. A manifest of the installers in winget's community
repository waits until they are signed
([decision](decisions/2026-11-28-windows-signing.md)).

**Homebrew.** A cask installs the notarised disk image, with `kalamu-cli` linked into
Homebrew's `bin`. Homebrew's own collection (`homebrew/cask`) does not accept it yet: a
repository less than 30 days old is normally not eligible, and one submitted by its own author
needs at least 90 forks, 90 watchers or 225 stars
([Homebrew's acceptance policy](https://docs.brew.sh/Package-Acceptance-Policy)). Kalamu's
repository dates from 23 October 2026. Until then the cask lives in the maintainer's own tap,
[`fmadore/homebrew-tap`](https://github.com/fmadore/homebrew-tap) (`Casks/kalamu.rb`; the
`homebrew-` prefix is what makes `brew tap fmadore/tap` find it), and researchers install it
with `brew install --cask fmadore/tap/kalamu`.

The release workflow keeps it current: once a final release is published, its `homebrew` job
sets the cask's `version` and `sha256` (the disk image's line in the release's `SHA256SUMS`)
through GitHub's contents API. It does the same after a rebuild of a published release, whose
disk image has a new SHA-256, and leaves a newer cask alone. The tap's own *Tests* workflow then
runs `brew style`, `brew audit --cask --new` and an install and `--zap` uninstall on a Mac.

The job needs the repository secret `HOMEBREW_TAP_TOKEN`, a fine-grained personal access token
(GitHub → Settings → Developer settings → Fine-grained tokens) with *Repository access* set to
`fmadore/homebrew-tap` alone and *Contents: Read and write*, its expiry noted in the calendar.
Without it the job only warns, and the cask is set by hand: `version` and `sha256`, then push;
`brew livecheck --cask fmadore/tap/kalamu` says when it is behind.

From 2.0.0 onwards the disk image carries `kalamu-cli`, and the cask links it with
`binary "#{appdir}/Kalamu.app/Contents/MacOS/kalamu-cli"` into Homebrew's `bin`
(`/opt/homebrew/bin`, apart from the `/usr/local/bin/kalamu-cli` link Settings makes).

The cask's `zap` lists what Kalamu writes under `~/Library`: the data folder and its pointer
(`Application Support/Kalamu`, `Kalamu location.json`), the logs, and the bundle identifier's
folders (its earlier data and logs, `Caches`, `HTTPStorages`, `WebKit`, `Preferences`,
`Saved Application State`). A data folder moved elsewhere, the keys in the Keychain and the
`/usr/local/bin/kalamu-cli` link Settings makes are not removed. When Kalamu writes somewhere
new, add it there.
The offline decision model (d1-2B, its model and image encoder) goes in the data folder's
`decision-models`, beside `language-models` and `embedding-models`, so the cask's `zap` already
covers it. The `llama-server` Kalamu starts for it writes no file of its own: it listens on
`127.0.0.1` alone, on a port the system gives, its messages go to Kalamu's log, and it reads the
model with `--offline`, so it never downloads or caches anything.

Once the repository meets the policy, submit the same cask to `Homebrew/homebrew-cask`, drop
the `homebrew` job and retire the tap; Homebrew's own collection then follows releases itself.

### Building an installer locally

To build an installer locally, fetch the bundled FFmpeg and llama.cpp first; they come from the
builds in `.github/workflows/ffmpeg.yml` and `.github/workflows/llama.yml`
([llama.md](llama.md)):

```bash
node scripts/fetch-ffmpeg.mjs
```

```bash
node scripts/fetch-llama.mjs
```

```bash
node scripts/third-party-notices.mjs
```

```bash
node scripts/build-kalamu-cli.mjs x86_64-pc-windows-msvc
```

```bash
npm run tauri build -- --bundles nsis --config src-tauri/tauri.ffmpeg.windows-x64.conf.json --config src-tauri/tauri.cli.windows.conf.json
```

On a Mac the same scripts fetch and describe the macOS build (`build-kalamu-cli.mjs
aarch64-apple-darwin`), and Tauri adds `src-tauri/tauri.macos.conf.json` by itself:

```bash
npm run tauri build -- --bundles dmg --config src-tauri/tauri.ffmpeg.conf.json --config src-tauri/tauri.cli.macos.conf.json
```

`third-party-notices.mjs` writes `licenses/THIRD-PARTY-NOTICES.txt` beside FFmpeg's licences:
every Rust crate and npm package built into the app, with its licence texts. The Store package
is built with `npm run bundle:msix:x64` or `bundle:msix:arm64`; see
[packaging-msix.md](packaging-msix.md).
