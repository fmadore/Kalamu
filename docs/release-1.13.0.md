Kalamu 1.13.0 helps with what comes before and after a reading: a photograph turned and cropped
before it is read, a register's entries followed from one page to the next, references taken
from Zotero, names replaced by pseudonyms in a copy to share, a short answer written from the
passages a search found, and a copy of your work kept in a second place. New job now asks for
the model, then for the prompt. For what 1.12.0 changed, see the
[1.12.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.12.0).

## What is new since 1.12.0

- **Turn or crop a photograph**
  ([#53](https://github.com/fmadore/Kalamu/issues/53),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-image-preparation-kept.md)).
  **Turn or crop…**, on an image's row in New job, turns a page a quarter at a time, crops its
  edges and, with **Two pages side by side**, sets where a book photographed open is split.
  The preparation is kept with the photograph: a later job reads it the same way, and only the
  pages whose preparation changed are read again. The photograph itself is never changed, and
  `provenance.json` lists each prepared page.
- **A register's page read with the page before**
  ([#54](https://github.com/fmadore/Kalamu/issues/54),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-neighbouring-pages-context.md)).
  **Read each page with the page before**, under **Entries that run over a page** in New job,
  sends each page of a records analysis with the last entry read on the page before. An entry
  that runs over the page is marked as continuing, and a value the page leaves incomplete ("the
  14th of the said month") is completed beside it as *Inferred*, only with words found in that
  entry. It costs about 360 more tokens a page, shown before Start.
- **Fill descriptions from Zotero**
  ([#217](https://github.com/fmadore/Kalamu/issues/217),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-references-from-a-bibliography-file.md)).
  On a project's page, **Fill descriptions from Zotero** reads a BibTeX or CSL JSON file
  exported from Zotero, matches each reference to a document by its PDF's file name or its
  title, shows what it would fill and keeps what you already wrote. **Undo** takes it out.
  Nothing is sent, and no Zotero account is needed.
- **Pseudonyms** ([#214](https://github.com/fmadore/Kalamu/issues/214),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-assisted-pseudonymisation.md)).
  In a project's dictionary, **Pseudonyms** gives a name its **Replacement**. A document's page
  then offers **Show the pseudonymised copy**, where each replaced name is marked and can be
  left as written at one place, and **Export the pseudonymised copy…**. The copy is made on
  your computer each time and sent nowhere; your text is never changed. A pseudonymised copy is
  not anonymous: read it whole before sharing it.
- **An answer from the passages found**
  ([#323](https://github.com/fmadore/Kalamu/issues/323),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-ask-a-project-a-question.md)).
  Under the results of a search by meaning, **Write an answer from these passages** asks the
  model you choose for a few sentences drawn only from the twelve closest passages, each
  sentence followed by quotations Kalamu found word for word. A sentence it cannot check is set
  apart. The panel says what is sent, to whom and at what cost before anything goes; a model on
  this computer sends nothing.
- **A copy of your work in a second place**
  ([#304](https://github.com/fmadore/Kalamu/issues/304),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-safety-copies-second-place.md)).
  In **Settings › General › Safety copies**, **Also keep a copy in another folder…** sends the
  newest daily copy of the job database to a folder you choose: the one OneDrive, Google Drive,
  iCloud Drive, Dropbox or Proton Drive syncs, or a USB drive. Kalamu says first what the copy
  holds and which service would receive it. **Open a copy from another folder…** brings one
  back on a new computer.
- **A monthly spending ceiling** in **Settings › Spending**. **Stop all work in a month at (USD)**
  pauses every job and search-by-meaning preparation once the month's total reaches that amount,
  and lets you raise or remove the ceiling from the paused job.
- **New job: the model, then the prompt**
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-02-new-job-prompt-as-its-own-step.md)).
  The prompt has a step of its own, each choice shown with a sentence saying what it does.
  **Read or change these instructions in Prompts** opens it there, and **Back to New job**
  returns to the form as you left it, files included.
- **Models.** Z.ai GLM 5.4 replaces GLM 5.3 through Mistral, and DeepSeek V4.1 Flash reads PDFs
  and images
  ([decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-04-glm-5-4-and-deepseek-images.md)).
  Gemini 4 Argon is deprecated: from 15 December 2026 Google answers its requests with Gemini 4
  Carbon.
- **Cite Kalamu.** **Settings › About** gives Kalamu's DOI,
  [10.5281/zenodo.24730622](https://doi.org/10.5281/zenodo.24730622).

The [guide](https://kalamu.frederickmadore.com/guide/) explains each in English and French, and
the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective 8 December 2026)
says what each sends and keeps.

## Fixed

Three reviews of the whole app before this release
([providers](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-03-provider-audit-follow-up.md),
[reliability](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-04-reliability-before-release.md),
[checkpoint](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-12-04-checkpoint-before-1-13.md)):

- **A recording larger than a provider accepts** (a long WAV or FLAC) is converted before it
  is sent, instead of being refused at every attempt.
- **An empty answer to a cited analysis** is asked again with more thinking, instead of being
  kept.
- **A job's ceiling** also holds before a table of contents is combined and before a long
  text's second step; **the month's ceiling** stops a preparation of the search by meaning
  between two batches, keeping what it embedded.
- **A provider's limits** are waited out by a preparation and by a batch's submission, as a
  job's page already did. An overloaded provider that says how long to wait is waited for. An
  Anthropic account at its spending limit stops the job at once, with Anthropic's message.
- **Long answers** from Gemini and OpenAI are no longer cut off after a quarter of an hour.
- **A server of your own**: its key is sent only to the address it was saved for. After
  changing a server's address, type its key again.
- **A moved data folder**: the paths Kalamu had stored now point at the new folder.
- **A library's pages (IIIF)**: every redirect is checked, so an address can never lead to
  this computer or the local network.
- **Descriptions filled many at once** are written together or not at all.
- **Pages sent at the same time**, in Settings, keeps to 1 to 8, which is what Kalamu runs.
- A failure from Anthropic, OpenAI or Mistral carries the provider's request id, and the
  diagnostics file holds each call's status and duration, never its text.

Found on a Mac before this release
([test day](https://github.com/fmadore/Kalamu/blob/main/docs/mac-test-day/2026-12-06/results.md)):

- **Menus on macOS** (a job's "…", a name's menu and its **Rename** box, the passage menu) are
  their content's height, instead of stretching down to the window's edge (#378).
- **An offline model that is not downloaded** is no longer chosen by default. The model menus
  mark it *(not downloaded)*, and **Start** waits with a way to **Settings › Offline models**. A job
  whose model is missing is paused and says which, instead of showing *Interrupted*. New job
  remembers the last offline model and Tesseract's languages (#379).
- **An offline model short of memory** (an 8 GB Mac reading a dense page) says so: close other
  apps, then **Retry failed pages**. Every failed page is now written to Kalamu's log (#380).
- **A copy in a second place**: the message says when no copy could be put there, and why. A
  disk must keep 1 GB free beyond the copy (#381).
- **A moved data folder that cannot be found**: **Quit** is the default answer, and quitting
  Kalamu while it asks no longer opens the folder on this computer. The same holds for the
  question about a damaged job database (#382).
- **French**: "1 segment sur 1", "comparés", and amounts and ceilings both written in $US (#387).

## Behind the scenes

- One retry rule for every paid call, and one reader for the two providers that speak Chat
  Completions.
- `npm audit` runs in CI beside `cargo deny`; the model list is watched each day against the
  providers' own lists and release notes.
- Tauri 2.13 and updated dependencies.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_1.13.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_1.13.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_1.13.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later).
  Open it and drag Kalamu to Applications.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_1.13.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_1.13.0_x64-symbols.zip` and `Kalamu_1.13.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp, offline Whisper and offline Tesseract, and the Windows
downloads Whisper's Vulkan helper; their models and language data are downloaded from Settings
when wanted. Installing 1.13.0 over an earlier version keeps your jobs, settings, presets and
keys, and makes a safety copy before the update. **The job database's layout changes**: its
first launch adds the pseudonyms and the photographs' preparations. Once 1.13.0 has opened it,
an earlier version refuses it.

## Known limitations

Those of [1.12.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.12.0.md#known-limitations)
still hold, except that Spending now has a ceiling per month (still none per provider). What this
version adds:

- **Turn or crop** is for images and documents made of images: a PDF's pages cannot be prepared
  yet, a page is not straightened by a small angle, and a project saved to a file does not
  carry its photographs' preparations.
- **The page before** is for records (*One row per entry*) only, within one file. A continued
  entry stays on two rows in the exports. In **Cheaper** mode such pages are sent at once, at
  the usual price.
- **Zotero**: BibTeX and CSL JSON are read, not RIS. A reference's citation key is shown but
  not kept or exported, and a document that fits several references is described by hand.
- **A pseudonymised copy** cannot yet be sent to a model, is exported as a text file only, one
  document at a time, and a place left as written is chosen again each time the copy is opened.
  The replacements are not in a project saved to a file.
- **An answer from passages** is not kept with the project: copy it. It draws on the search by
  meaning only, so the project must have been prepared for it.
- **The copy in a second place** is not encrypted by Kalamu, is sent once a day at launch, and
  is refused while a project is kept on this computer.
- **A YouTube video's review on macOS** does not play the video beside the transcript: YouTube's
  player refuses to play inside the app there. The review says so and offers **Open on YouTube**,
  each line opening the video at its moment (#377).

## Included software

Unchanged since 1.10.0: see
[the 1.10.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.10.0.md#included-software).
