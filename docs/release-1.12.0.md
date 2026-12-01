Kalamu 1.12.0 answers what a researcher's institution asks about: a project whose documents
never leave the computer, a ceiling on what a job may spend and a record of what was spent each
month, what Kalamu keeps on the disk and a data folder that can be moved, a job that waits out a
provider's limits or a lost connection instead of failing, a text size of your own, and a
diagnostics file to attach to a report. It also reads a digitised volume straight from a
library's IIIF address. For what 1.11.0 changed, see the
[1.11.0 release](https://github.com/fmadore/Kalamu/releases/tag/v1.11.0).

## What is new since 1.11.0

- **Keep a project on this computer**
  ([#282](https://github.com/fmadore/Kalamu/issues/282),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-a-project-kept-on-this-computer.md)).
  **Keep on this computer**, on a project's page, locks it to the engines inside Kalamu and to
  a server of your own at a local address: for interviews promised confidentiality, or anything
  an ethics board asks you to keep. New job and workflows started from the project, the
  review's requests, a sample's next steps, the dictionary's proposals and the search by meaning
  offer only those engines, and Kalamu refuses any other
  wherever work is made, even for a copy of one of the project's files under another name or a
  text taken from its results. The lock is written in `provenance.json` and in a saved project
  file, and **Lift the lock** asks first.
- **Spending: a ceiling per job and a record of each month**
  ([#281](https://github.com/fmadore/Kalamu/issues/281),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-spending.md)).
  **Stop at (USD)**, at Start in New job, pauses a job once its cost reaches it, and the job's
  page shows the ceiling and what is spent so far. A job whose cost runs well past its estimate
  pauses and says why. **Settings › Spending** gives what your work cost by month, provider and
  project, from a record of every paid call that stays when a job or project is deleted, with
  the engines on this computer counted apart as not priced, and exports it as a spreadsheet for
  a grant's accounts. Spending before this version is counted
  from the jobs Kalamu still held.
- **A provider's limits and a lost connection, for the whole job**
  ([#284](https://github.com/fmadore/Kalamu/issues/284),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-a-providers-limits-and-a-lost-connection.md)).
  When a provider asks Kalamu to slow down, every job and call to it slows down together, and a
  refusal for the rate spends none of a page's tries. A lost connection pauses the job, which
  resumes on its own once the provider answers again. **Requests a minute, at most**, under each
  provider's **More choices** in **Settings › API keys**, suits an account whose tier allows
  few. The computer is kept awake while a job runs.
- **Storage** ([#288](https://github.com/fmadore/Kalamu/issues/288),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-storage.md)).
  **Settings › General › Storage** shows where Kalamu keeps your work, what each part takes and
  what clearing it would cost. **Move the data folder** copies everything to another disk,
  checks each file and uses it from the next launch, leaving the old folder in use if anything
  fails. A full disk pauses a job instead of failing it. Deleted text is overwritten in the
  databases rather than left in free space.
- **Text size** ([#287](https://github.com/fmadore/Kalamu/issues/287),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-text-size.md)).
  Ctrl (⌘ on a Mac) with + and − sizes the whole interface from 80 to 150%, and **Settings ›
  General › Text size** gives the text being read in a review a size of its own; both are
  remembered. Windows' contrast themes keep every mark and state visible.
- **A volume from a digital library (IIIF)** ([#286](https://github.com/fmadore/Kalamu/issues/286),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
  **Add from a digital library (IIIF)**, in New job and in a project, reads a library's or an
  archive's IIIF manifest (Gallica, the Bodleian, the Internet Archive and many others), shows
  its rights before anything is fetched, lists its pages with their labels, and fetches all of
  them or a range as one document in the volume's order. **Stop** ends a fetch within the pages
  already asked, and fetching again carries on where it stopped; the manifest and each page are
  named in provenance.
- **A diagnostics file** ([#289](https://github.com/fmadore/Kalamu/issues/289),
  [decision](https://github.com/fmadore/Kalamu/blob/main/docs/decisions/2026-11-28-diagnostics-file.md)).
  **Save a diagnostics file…**, in **Settings › About**, gathers the last week's logs, versions
  and settings into one zip to attach to a report, cut down so that it holds no document text,
  key, user name or server address, and lists what it holds before it is saved. The bug form
  now asks for the system, Windows or macOS, and where Kalamu was installed from.
- **Smaller changes.** **Remove**, beside a key in **Settings › API keys**, asks before it
  deletes the key from Windows Credential Manager or the macOS Keychain. A screen opened from the
  sidebar, or gone back to, starts at its top rather than where the last one was scrolled to.

The [guide](https://kalamu.frederickmadore.com/guide/) explains each in English and French, and
the [privacy policy](https://kalamu.frederickmadore.com/privacy) (effective 28 November 2026)
says what each sends and keeps.

## Behind the scenes

- **Citing Kalamu** ([#291](https://github.com/fmadore/Kalamu/issues/291)). `CITATION.cff`
  gives the version, its date and the author's ORCID, so GitHub's *Cite this repository* gives
  a reference; a guide for contributors and a code of conduct join the repository.
- **The Microsoft Store first** ([#290](https://github.com/fmadore/Kalamu/issues/290)). The
  README, the website and the guide offer the Store copy first, signed and updated by itself,
  and `winget install 9MXT5555BZ1H -s msstore` installs it from a terminal. The installers on
  this page are still unsigned.
- **The website** moved to [kalamu.frederickmadore.com](https://kalamu.frederickmadore.com)
  ([#228](https://github.com/fmadore/Kalamu/issues/228)); the old addresses lead there.
- Rust 1.100.1 and updated dependencies.

## Download

- **Microsoft Store**: the Store copy installs without a warning and updates itself:
  [Kalamu in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H).
- **Mac App Store**: once Apple has reviewed it.
- `Kalamu_1.12.0_x64-setup.exe`: Windows 11 on Intel and AMD PCs.
- `Kalamu_1.12.0_arm64-setup.exe`: Windows 11 on ARM64 (Snapdragon laptops).
- `Kalamu_1.12.0_aarch64.dmg`: macOS 14 or later on a Mac with Apple Silicon (M1 and later).
  Open it and drag Kalamu to Applications.
- `kalamu-samples.zip`: a short recording, scanned pages, a newspaper issue and a text to try
  the app with.
- `Kalamu_1.12.0.msixbundle` and the two `.msix` packages are the Store submission and its
  per-architecture packages, for testing; install Kalamu from the Store or the installers.
- `Kalamu_1.12.0_x64-symbols.zip` and `Kalamu_1.12.0_arm64-symbols.zip` name the frames of a
  crash report on Windows; nobody needs to download them to use Kalamu.

Every download bundles FFmpeg, llama.cpp, offline Whisper and offline Tesseract, and the Windows
downloads Whisper's Vulkan helper; their models and language data are downloaded from Settings
when wanted. Installing 1.12.0 over an earlier version keeps your jobs, settings, presets and
keys, and makes a safety copy before the update. **The job database's layout changes**: its
first launch adds kept projects and the record of spending, and counts what earlier jobs cost,
which takes a moment on a large database. Once 1.12.0 has opened it, an earlier version refuses
it.

## Known limitations

Those of [1.11.0](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.11.0.md#known-limitations)
still hold. What this version adds:

- **A kept project's documents chosen from elsewhere** (a workflow started outside the
  project) are still offered every engine, and refused at Start.
- **A kept project** allows only engines on this computer: a named server of your university's
  cannot yet be allowed for it, and the lock is for a whole project, not a collection or a
  document.
- **A ceiling** is per job: there is none per month or per provider.
- **Storage** does not yet check the free space before a preparation, a project file or an
  export, and a moved data folder's old copy is removed by hand.
- **A digital library (IIIF)**: whole pages are fetched, and a library's regions and ranges
  are not read. Gallica refused Kalamu's requests during the test pass (it refuses a plain
  terminal request from the same computer too); why is not yet settled.
- **Windows' own text size** may not reach Kalamu, if WebView2 does not pass it on; Kalamu's
  own sizes do.
- **A proxy** that refuses or asks for a password is told apart from a refused key, but no
  proxy can be typed into Kalamu.

## Included software

Unchanged since 1.10.0: see
[the 1.10.0 notes](https://github.com/fmadore/Kalamu/blob/main/docs/release-1.10.0.md#included-software).
