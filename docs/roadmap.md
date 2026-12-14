# Roadmap

What is built, what is next, and what is still open. The [specification](specification.md) says
what the app must do; [decisions](decisions/) record why it is built as it is. Each stage ends
with an architecture review (see [AGENTS.md](../AGENTS.md)).

## Status (14 December 2026)

**Version 1.14.0** ([notes](release-1.14.0.md)) is the latest tagged release, out on
11 December after `v1.14.0-rc2` and `v1.14.0-rc4` passed on Windows 11 ARM64
([results](windows-test-pass.md#results)), including live runs of Gemini Transcribe 1,
GPT-6.3 Astra and local Ollama in an installed copy, alongside Linux x86-64 builds with Vulkan
support. **1.15.0** is next on `main`. Where each copy stands:

| Where | Version | Since |
| --- | --- | --- |
| GitHub releases (installers for Windows x64 and ARM64, unsigned; a signed, notarised disk image for macOS; `.deb` and AppImage for Linux x86-64) | [1.14.0](https://github.com/fmadore/Kalamu/releases/tag/v1.14.0) (`1.15.0` next) | 11 December 2026 |
| [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) | 1.12.0 live; 1.14.0 to follow | 8 December 2026 |
| Mac App Store | 1.10.1 (build 41) in App Review, the first version there | 24 November 2026 |

### To try on the 1.15.0 release candidate

The checkpoint before 1.15 ([decision](decisions/2026-12-14-checkpoint-before-1-15.md),
[#465](https://github.com/fmadore/Kalamu/pull/465)) changed no feature, but it moved much code,
written and tested on Linux and in Chromium only. Beside the usual
[test pass](windows-test-pass.md), the candidate's pass looks at these, on Windows and on a Mac:

- [ ] **A theme synthesis read again** (Themes, the same synthesis asked a second time): it comes
      back at no cost with its quotations. Before, a cached one came without them; one cached by
      an earlier version stays without until asked again with something changed.
- [ ] **A synthesis or a next-interview brief asked twice at once** (two quick clicks): one call,
      one line in Settings › Spending.
- [ ] **An answer written from a search's passages** still works, is cached, is costed, and can
      be left waiting: it now shares its path with the two above.
- [ ] **Settings saved quickly one after the other** (several fields changed in a row, New job's
      output step, a consent given meanwhile): every change is kept after a restart. Saves are now
      ordered by a lock, which was not tried in a real window.
- [ ] **A coded (QDA) export of a project**: each document's analysis and source are the ones the
      theme matrix shows, also where a document links several sources of one job.
- [ ] **Storage's warning about a synced folder**: OneDrive is still noticed on Windows. Its
      environment variables are no longer read on macOS or Linux, where they are normally unset;
      the other services are found as before.
- [ ] **Screens that must keep updating** now that their data is replaced whole, never changed in
      place: the jobs list and a job's progress while it runs, Review (pages, differences, the
      report), regions, Themes' matrix, the dictionary and its proposals, both searches, the
      review queue, a pseudonymised copy, the projects in the sidebar after one is made, renamed,
      deleted or its documents merged. A screen that stays as it was is the fault to look for.
- [ ] **A long session**: page thumbnails still show after many pages (600 are kept), and closing
      the app while a job runs still counts the pages under way.
- [ ] **The app stays responsive** while a large project opens, the jobs list loads and the
      dictionary is read: those commands left the window's thread.
- [ ] **A server's "More choices"** in French: the hint for a picture's sides reads "7 680", and
      a wrong value still puts the cursor in its field.
- [ ] **Files and folders dropped on New job**, a YouTube link's title, a server found and added,
      a volume fetched from a IIIF manifest, a pseudonymised copy's titles: each moved from the
      shell to a crate and should behave as before.
- [ ] **A lock recovered after a fault** cannot be tried by hand; nothing to do unless
      `panic.log` shows one.

Before the pull request is merged, not in the candidate: `LLVM_MINGW_SHA256` in `ffmpeg.yml`
compared with the release page of llvm-mingw `20261020`, and the first run of `llama.yml`'s step
that fetches the Khronos sources by commit.

- **1.13.0** ([notes](release-1.13.0.md)) was published on 9 December after the second
  [day on a Mac](mac-test-day/2026-12-06/results.md) (6 December, on a rented M1 Mac mini,
  which closed [#329](https://github.com/fmadore/Kalamu/issues/329) and took the Mac App Store's
  ten screenshots in both languages): turning and cropping photographs, registers read with the
  page before, references from Zotero, pseudonymised copies, an answer written from a search's
  passages, a safety copy in a second place, a monthly spending ceiling, and New job's prompt
  step.
- **1.12.0** ([notes](release-1.12.0.md)) was published on 1 December after its test pass on
  Windows (`rc1` to `rc3`, [results](windows-test-pass.md#results)): a project kept on this
  computer, a spending ceiling and record, a provider's limits and a lost connection handled
  for the whole job, Storage and a data folder that can be moved, text size, a volume from a
  library's IIIF address and a diagnostics file. Zenodo minted its DOI
  ([#328](https://github.com/fmadore/Kalamu/pull/328)).
- **Since 1.13.0**, ready for 1.14.0: comparing finished work against another model with frozen
  references ([#361](https://github.com/fmadore/Kalamu/issues/361)), Ollama found and fed
  without a terminal plus live streaming, model digests, memory/pace reporting and Ollama
  embedding models ([#367](https://github.com/fmadore/Kalamu/issues/367) to
  [#375](https://github.com/fmadore/Kalamu/issues/375),
  [#410](https://github.com/fmadore/Kalamu/issues/410) to
  [#413](https://github.com/fmadore/Kalamu/issues/413)), the review's *Copy text*, batch
  photograph preparation ([#53](https://github.com/fmadore/Kalamu/issues/53)), Gemini
  Transcribe 1 ([decision](decisions/2026-12-10-gemini-transcribe-1.md)), and GPT-6.3 Astra
  ([decision](decisions/2026-12-11-gpt-6-3-astra.md)). Ollama on Windows, Gemini Transcribe 1 and
  GPT-6.3 Astra passed live runs on `v1.14.0-rc2` and `v1.14.0-rc4` (11 December); `llama-server`
  ([#456](https://github.com/fmadore/Kalamu/issues/456)), LM Studio
  ([#455](https://github.com/fmadore/Kalamu/issues/455)) and Unsloth Studio
  ([#454](https://github.com/fmadore/Kalamu/issues/454)) passed live runs on Windows 11 ARM64 on
  13 December (discovery, trials, text extraction, analysis and context-overflow refusals), with
  recorded fixtures and English/French guides added
  ([decision](decisions/2026-12-13-openai-style-servers-tested.md)).
- **Written on 12 December, for the release after 1.14.0**, from the
  [day on a Mac](mac-test-day/2026-12-06/results.md) of 6 December; none of it has been seen on
  a Mac since:
  - An offline engine that runs short of memory, or of graphics memory, reads the page once
    more by itself; if it runs short again, the page fails saying to close other apps, then
    click *Retry failed pages*, and the engine's own line is in the log
    ([#380](https://github.com/fmadore/Kalamu/issues/380)). A processor-only second try on a
    Mac is not built: the Mac's build has no placement on the processor alone.
  - On macOS and Linux, where the app is served from `tauri://localhost` and WebKit sends
    YouTube no referrer, the review does not load YouTube's player: it says at once that the
    player does not play inside Kalamu on this computer and offers *Open on YouTube*
    ([#377](https://github.com/fmadore/Kalamu/issues/377)). Making it play there waits for a
    Mac to try it on ([decision](decisions/2026-12-12-youtube-player-outside-windows.md)).
  - The small notes of [#388](https://github.com/fmadore/Kalamu/issues/388), all but two: a
    shortcut matches only the modifiers it names (⌃⌘F is no longer ⌘F), a skip link past the
    sidebar, the language picker's option drawn, *What to check*'s note box and the focus back
    from a review, an offline model no longer "In use by a job" once its job ended, one
    download at a time said at once, *Connect* refused without the key a server asks for, a
    searchable PDF offered for PDFs only, an answer that says whether the model said no or
    its quotations failed the check, the scroll kept on the way back from a review, and the
    review and New job's cost at 640 points wide.
  - The two notes of #388 left: **Pause** lets the pages in progress finish and keeps them,
    for every provider, and Pause pressed again (*Stop now*), Cancel and quitting stop work on
    this computer or on a server of the researcher's own at once
    ([decision](decisions/2026-12-12-pause-finishes-the-piece-in-flight.md)); the review sets
    the words OCR models write between Markdown emphasis marks in italics or bold, the marks
    kept in the text and the files, as it already did for headings
    ([decision](decisions/2026-12-12-markdown-emphasis-in-the-review.md)). Since
    13 December the Word file sets those words in italics or bold too, by the same rule
    ([decision](decisions/2026-12-13-word-sets-emphasis.md)); the text file keeps the marks,
    and a heading's `#` is still written as it is in both.
  - On 13 December the model list (revision 15) says what OpenAI's pages say of the GPT-6
    models' long requests (above 272,000 input tokens the whole request costs twice as much to
    read and one and a half times to write), a note only: an estimate for so long a request
    is still made at the usual price. Gemini 3.1 Pro's description no longer says Gemini 4
    Neon replaces it, which is Kalamu's suggestion: Google names no replacement and no
    shutdown date.
  - A failed page's reason is shown in the interface language on the job's page, in the
    reviews and in the list of what to check; the files written, `provenance.json` and the log
    keep the English sentence, which pages that failed under an earlier version still show
    ([decision](decisions/2026-12-12-failed-piece-reason-in-interface-language.md)). The job
    database gains a column, so the release that carries it adds its database to the fixtures.
  - The default prompts can be read in the interface language: in French, Prompts shows an
    unmodified default's instructions, request and instructions for combining pages
    translated, read only and marked as a translation, the English one click away and the
    only text sent; *Duplicate in French* makes a prompt of the researcher's own from it
    ([#435](https://github.com/fmadore/Kalamu/issues/435)). The French has not been read by a
    native speaker.
  - Gemini 4 Carbon in place of Argon, which Google routes to Carbon from 15 December and
    names its replacement (catalogue revision 14,
    [decision](decisions/2026-12-12-gemini-4-argon-replaced-by-carbon.md)); and the model
    watch's known list seeded for the four providers, so only new model ids are reported
    ([#342](https://github.com/fmadore/Kalamu/issues/342)).
  - `kalamu-cli`, a command line beside the app, first increment
    ([#345](https://github.com/fmadore/Kalamu/issues/345)): a saved pipeline run on files,
    jobs listed, resumed and exported, on the same data folder as the app and never at the
    same time as it, with the engine's refusals (a project kept on this computer, consent, the
    spending ceilings). Built and tested in CI; in no installer or store package yet, which
    waits on a second signed program, the Store's execution alias and the Mac's sandbox.
    Next, as the maintainer set it on 13 December and as the issue tracks it: used by the
    maintainer built from source, in place of his own batch scripts, to find what batches
    need; then carried in the direct installers beside the app, with a place in Settings
    (a *Command line* section saying where the program is, and putting it on the PATH on
    Windows or linking it on a Mac); then the two usable at once, the command line handing
    its command to the app when the app is open on the folder, so there is still one engine
    on it; the store packages last.
  - A third wave the same day, tested on Linux and in Chromium only, none of it on a real
    Mac, on Windows or in the packaged app:
    - The dictionary lists as alike names that differ by their vowels (Muhammad, Mohamed)
      ([#48](https://github.com/fmadore/Kalamu/issues/48),
      [decision](decisions/2026-12-12-names-alike-by-their-vowels.md)).
    - *Fill descriptions from Zotero* reads RIS files too, as Zotero and EndNote export them
      ([#217](https://github.com/fmadore/Kalamu/issues/217),
      [decision](decisions/2026-12-12-references-in-ris.md)); the fixtures are written by hand.
    - A pseudonymised copy keeps the names left as written beyond the open copy, and its
      export is refused when the dictionary changed since the copy was shown
      ([#214](https://github.com/fmadore/Kalamu/issues/214),
      [decision](decisions/2026-12-12-pseudonymised-copy-safeguards.md)). The job database gains a table
      (migration 38), so the release that carries it adds its database to the fixtures.
    - Every failure of a page carries a reason the interface translates: the ones from
      preparing a file and from the job itself had none and stayed in English.
    - A page of photographs takes a label of its own (f. 12v) in New job, counted on from one
      typed, shown in the review and written in the exports
      ([#52](https://github.com/fmadore/Kalamu/issues/52),
      [decision](decisions/2026-12-12-page-labels.md)). A library's labels are offered, not applied by
      themselves.
    - The input checks are made on the page as prepared: a page split at its fold is no longer
      warned as a spread, and a crop too small is
      ([#53](https://github.com/fmadore/Kalamu/issues/53),
      [decision](decisions/2026-12-12-checks-on-the-page-as-prepared.md)).
    - A project file carries the preparations of its photographs, put back on opening where
      that computer has none for the same page, its own kept otherwise; and *Find the files…*
      on a project's page finds documents' missing files by their fingerprints in a folder the
      researcher chooses (bounded, stoppable), shows what is found, what has the name but not
      the content and what is still missing, and on confirmation points the documents and
      their jobs at the files found
      ([#213](https://github.com/fmadore/Kalamu/issues/213),
      [decision](decisions/2026-12-12-project-file-preparations-and-originals-found.md)); not tried on a real
      large folder nor between Windows and a Mac.
    - Anthropological interview analysis workflow: five additional interview presets (emic terms
      and code-switching, interactional/reflexive notes, life history and social ties, focus groups,
      and indirect-identifier checks), speaker roles on transcripts and snapshots, optional
      counter-reading pass and `Theme — definition` guides, multi-turn/multi-speaker quotations and
      researcher-created entries, fieldwork context metadata, local analytic memos (Markdown &
      REFI-QDA), the project **Themes** matrix reconciled through the dictionary, whole-project
      `.qdpx` export (variables, cases, notes, sets), verified cross-interview theme synthesis and
      next-interview briefs, and pseudonymised copy analysis
      ([decision](decisions/2026-12-13-anthropological-interview-analysis.md)).
- **1.11.0** ([notes](release-1.11.0.md)) was published on 27 November, the first release
  under the release gate: the six bugs of the review of 25 November, the safety nets, the
  model list's search field, and a server of the researcher's own. It was sent to the
  Microsoft Store on 28 November. What it has not met is in its notes' known limitations: an
  OpenAI-style server, the providers' captured limit answers, the safety copies' question
  before the window opens.
- **1.10.1** holds the eight bugs a review of the repository found on 23 November
  ([#237](https://github.com/fmadore/Kalamu/issues/237) to
  [#244](https://github.com/fmadore/Kalamu/issues/244)), a project file checked without opening
  it ([#246](https://github.com/fmadore/Kalamu/issues/246)), Gemini 4 Neon in place of Argon,
  and the review's menus on a right click. It was published **without a validation build and
  without a test pass by hand**.
- **1.10.0** ([notes](release-1.10.0.md)) was published on 22 November after its test pass on
  `v1.10.0-rc1` and `rc2`. It holds what 1.9.0 brought (published on GitHub on 20 November
  before its test pass, and never sent to the Store), and since then documents read against a
  research question, a project saved as one file, a sample first, long interviews in parts,
  photographs taken twice or blurred, and the plain-first round.
- Now that 1.10.1 is submitted, the guide and the privacy policy move to
  `kalamu.frederickmadore.com` ([#228](https://github.com/fmadore/Kalamu/issues/228)).
- Kalamu has been in the Microsoft Store since 1.0.0 (2 November 2026). At the Mac App Store,
  1.6.0, the first version sent, was withdrawn after 13 days without an answer
  ([steps](mac-app-store.md)). 1.8.1 was prepared and never published.

**What has been tried.** Everything is tested against recorded provider responses. Text
extraction, transcription, analyses and translation have also run against the live Gemini,
OpenAI, Claude and Mistral APIs with real keys, at once and in economy mode
(`cargo run --example live`, see [development.md](development.md) and the
[live runs](decisions/2026-11-03-live-runs.md)). The last test passes by hand are in
[windows-test-pass.md](windows-test-pass.md#results) (1.8.0-rc1, 1.10.0-rc1 and rc2,
1.12.0-rc1 to rc3, and 1.14.0-rc2 / rc4 on Windows ARM64) and [mac-test-day/2026-12-06/results.md](mac-test-day/2026-12-06/results.md)
(1.13.0 on an M1 Mac mini). A 1.14.0 Mac pass and the remaining live runs of Part F are still
owed. Before 12 January 2027, also run a live test on `gemini-4-hydrogen` in normal and batch
modes to confirm Google accepts `cacheControl: { "mode": "OFF" }` on both endpoints
([decision](decisions/2026-12-11-gemini-4-cache-writes.md)).

A [review on 25 November](decisions/2026-11-25-review-safety-nets.md) of the repository, the
roadmap and the issues confirmed what the review of 20 November found, that Kalamu is ahead of
what has been tried, and added what neither the roadmap nor the issues held: six bugs
([#269](https://github.com/fmadore/Kalamu/issues/269) to
[#274](https://github.com/fmadore/Kalamu/issues/274)), the safety nets that would have caught
them and the two releases published untried
([#275](https://github.com/fmadore/Kalamu/issues/275) to
[#280](https://github.com/fmadore/Kalamu/issues/280)), and eleven directions
([#281](https://github.com/fmadore/Kalamu/issues/281) to
[#291](https://github.com/fmadore/Kalamu/issues/291)). They open *Next* below. The first of
the directions, a server of the researcher's own
([#283](https://github.com/fmadore/Kalamu/issues/283)), was written on 26 November on a branch
of its own and merged into `main` the same day for 1.11.0; it has not met a real server (see
*Done*).

**macOS** (Apple Silicon) is built and tested in CI and has a disk image from 1.1.2 on, signed
with an Apple Developer ID and notarised from 1.4.0
([decision](decisions/2026-11-04-macos-notarisation.md)). Before 1.6.0 it was tried on one Mac
with Apple Silicon (macOS 26), the sandboxed Mac App Store build included, where the App Store
screenshots were taken; what is left of a first run on a Mac is third in *Next* below. From 1.6.0
it asks for **macOS 14 or later** (13 before): the interface uses what WebKit has from Safari 17
on ([review](decisions/2026-11-09-review.md)).

A [review of the whole app on 9 November](decisions/2026-11-09-review.md) (the Rust crates, the
shell and CI, the interface's code, and every screen on its sample data) found the bugs and
improvements that open *Next*; what it did not fix at once was tracked in
[#143](https://github.com/fmadore/Kalamu/issues/143) to
[#149](https://github.com/fmadore/Kalamu/issues/149), of which #148 and #144 are still open:
both are written, and close with the test pass of 1.9.0.

A [review on 20 November](decisions/2026-11-20-review-for-researchers-new-to-computing.md),
made from the seat of a researcher in the humanities or social sciences who is new to
computing, found that Kalamu is ahead of what has been tried by hand, not short of features,
and set the order of *Next*: 1.9.0's test pass and live runs, then a round of plain-first
fixes ([#208](https://github.com/fmadore/Kalamu/issues/208) to
[#212](https://github.com/fmadore/Kalamu/issues/212)), then the research workflows in the
order given there.

## Done

- **Why a model is slow, how long a page takes, and a model kept loaded**
  ([#375](https://github.com/fmadore/Kalamu/issues/375),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#why-a-model-is-slow-how-long-a-page-takes-and-a-model-kept-loaded-10-december-2026)),
  written on 10 December: a provider may say how a model runs; Ollama's `/api/ps` is asked
  after a trial and once in each run of a job, and Settings › Other servers and the job's page
  say in one sentence whether the model is wholly in the graphics memory, partly (with what
  helps: a smaller model, a lower *Reads up to*) or on the processor, said as what it is on a
  computer without a graphics card. Each answer keeps the durations Ollama gives, inside the
  result's stored output (no migration), summed in `provenance.json`, and New job says *about N
  s a page on this server* for a model that has read pages there, the loading apart. A job's
  requests to a server on this computer carry `keep_alive` of fifteen minutes, so the model
  stays loaded through its pauses; a server on the network keeps its own setting, and Kalamu
  never unloads a model. The engine read two set-ups on one server alternately, page by page
  for photographs: now a provider says that changing models is costly and such a job is read
  model by model, resumable as before, its results the same; a workflow's steps left as they
  were. The diagnostics file says each saved server's Ollama version and the models it holds in
  memory, without its name or address. Tested on Linux against answers written from Ollama's
  documentation, in the engine with stand-ins, Vitest and Playwright against the sample data;
  the shell's part not compiled here; not yet against a real Ollama, nor on Windows or a Mac.
- **Ollama without a terminal**
  ([#374](https://github.com/fmadore/Kalamu/issues/374),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#ollama-without-a-terminal-10-december-2026)),
  written on 10 December: Settings › *Other servers* asks Ollama's usual address on this
  computer (`http://localhost:11434/api/version`) once when it opens, briefly and without a
  proxy, never searching the network; when it answers and no saved server is at that address
  (`127.0.0.1` and `localhost` the same, `core::address::same_server`), *Ollama is running on
  this computer.* and *Add it* fill the form and connect through the usual path, and when it
  does not, only a link to the guide shows. For Ollama on this computer only, refused in the
  providers crate and in the shell for any other address, the form then offers a short list
  shipped with the app (`crates/catalog/ollama_suggested.json`, never the downloaded
  catalogue): Gemma 4 by the computer's memory (`gemma4:e2b` for 8 GB, `gemma4:12b` for 16 GB,
  `gemma4:26b` for 32 GB), `qwen4:35b-a3b` for a powerful computer of 64 GB or more, `qwen3:4b`
  for analyses and `embeddinggemma` (for 8 GB, on the processor alone), by what each is for, its
  download size and the memory of a computer it is suggested for (a recommendation; no run by
  hand has yet read a page with Gemma 4 or Qwen 4), less those the server has, as the
  maintainer chose on 10 December. *Download* asks Ollama (`POST /api/pull`, streamed) after checking the room on the
  disk where Ollama keeps its models by default; its progress read line by line and sent as
  events, *Stop* closing the connection (Ollama keeps what came down and goes on from there
  when asked again), an error line said in Ollama's words, and the model tried at once through
  the usual trial. The download is Ollama's, from ollama.com, and the interface, the guide and
  the privacy policy say so. The computer's memory is not read: nothing in Kalamu reads it yet.
  The streams are written from Ollama's documentation and the shell's commands were not
  compiled where they were written; both are for the next run by hand, on Windows and a Mac.
- **A server's embedding models for the search by meaning**
  ([#373](https://github.com/fmadore/Kalamu/issues/373),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#a-servers-embedding-models-for-the-search-by-meaning-10-december-2026)),
  written on 10 December: an Ollama model with the `embedding` capability is no longer set
  apart but offered for the search by meaning, the documents' neighbours and their map, and
  for nothing else; the length of its vectors read from `/api/show`, earned in a trial of one
  short text (a vector of that length, finite and not all zeros), never declared; several
  passages a call to `/api/embed`, a passage too long refused rather than cut; offered at once
  when the server is added, a project whose model is unticked or whose server is removed
  keeping its vectors and asked to choose another; a model pulled again under its name told
  apart by its digest, carried in the space's model (`name@digest`) so that no stored format
  changed, and the text prepared again; consent naming the server and its host on the network,
  withdrawn for every project when the address changes, none on this computer, where it has
  nothing to pay and is allowed for a project kept there. An OpenAI-style server's
  `/v1/embeddings` left out. Architecture checkpoint written in the decision. Tested on Linux
  against answers written from Ollama's documentation, in the engine with a stand-in embedder,
  and in Vitest; the shell's part not compiled here; not yet against a real Ollama, nor on
  Windows or a Mac.
- **The exact model behind a name, and a model changed on its server said**
  ([#372](https://github.com/fmadore/Kalamu/issues/372),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#the-exact-model-behind-a-name-10-december-2026)),
  written on 10 December: at the start of each run a provider may say what exact model it
  serves under a name (on Ollama the digest, quantisation and size, the temperature its
  settings state and Ollama's version; on an OpenAI-style server what its list of models says),
  kept with each result with the server as it stood, a new column of the job database, and
  listed page by page in `provenance.json` (`read_on`): the provenance per piece owed since 26
  November. A changed digest is another model for the cache: its pages are read again and kept
  beside the first answers, in the same walk as a cut-off answer read again longer; an answer
  read before, which names no digest, is still served. Before a job starts, resumes or retries,
  and above a job whose pages failed, a model whose digest is no longer its trial's is said with
  the offer to try it again; never refused. A trial's reasons are said on screen, and a model
  *Try again* leaves out is said under its server. The temperature is sent only when a set-up
  gives one, none does yet, and each answer records the server's default applied; no seed,
  with the reason recorded; whether a low temperature helps pages is left to the next run by
  hand. Tested on Linux against stand-ins and recorded answers, in the engine, Vitest and
  Playwright against the sample data; the shell's lines were not compiled here, and nothing has
  run against a real server, in the packaged app, on Windows or on a Mac.
- **Reasoning levels for Ollama's models that think**
  ([#371](https://github.com/fmadore/Kalamu/issues/371),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#reasoning-levels-for-the-models-that-think-10-december-2026)),
  written on 10 December: the values of `think` Ollama gives at a model's trial become its
  reasoning levels (`false` as *None*, a named level by its name, `true` alone as *High*), so
  New job offers *Thinking* for it as for any model and an analysis left empty is asked again
  with more thought; every task starts at the lowest level, off where the model can stop, to be
  revisited after runs by hand; a model that cannot stop is offered only what it takes and sent
  it. A model tried before keeps what it was sent until tried again; an OpenAI-style server is
  left out. Tested on Linux against stand-ins; only the shape `[true]` has been seen on a real
  Ollama, and nothing has run in the packaged app, on Windows or on a Mac.
- **A context and pictures that fit the machine's memory**
  ([#370](https://github.com/fmadore/Kalamu/issues/370),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#a-context-and-pictures-that-fit-the-machines-memory-370)),
  written on 9 December: a model's trial asked with a context of 4,096 tokens, whatever its
  *Reads up to*; *Reads up to* suggested from what the server already runs the model with,
  else its trained context capped at 16,384 (was 32,768), the trained maximum said under the
  field; *Longest answer* suggested at 4,096; saved servers keep their values; a page sent to a
  server's model no larger than its *Largest side of a picture* (2,048 pixels by default, set
  per model under *More choices*, recorded in provenance), PNG kept. From thin evidence (two
  machines, one model family), to be revisited after the next run by hand. Tested on Linux, in
  the engine with a stand-in Ollama, in Vitest and in Playwright against the sample data; not
  yet against a real Ollama, nor on Windows or a Mac.
- **What each Ollama model can do, read at discovery**
  ([#368](https://github.com/fmadore/Kalamu/issues/368),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#what-each-model-can-do-read-at-discovery-368)),
  written on 9 December: `/api/show` asked four models at a time and never for a model at
  ollama.com; each model shown with its size, parameters and quantisation; a model that writes
  no answer (embeddings, speech) listed apart with what it is, never ticked; `think: false`
  sent only to a model whose server says it thinks and takes `false`, nothing to any other, and
  provenance recording what was sent; a model the server says reads pictures shown the picture
  even when it answered nothing to the question, and offered for reading pages only. Tested on
  Linux against the shapes recorded from Ollama 0.40.21, in Vitest and in Playwright against
  the sample data; not yet against a real Ollama, nor on Windows or a Mac.
- **Ollama's answers streamed**
  ([#369](https://github.com/fmadore/Kalamu/issues/369),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#after-the-first-run-9-december-2026)),
  written on 9 December: `/api/chat` asked with `stream: true` and read line by line, so
  silence of ten minutes rather than a request of 15 ends a page, as for the streamed cloud
  providers; a pause or a cancel closes the connection, which stops Ollama's work on the
  researcher's machine, and the page is read again on resume; an error written in the middle of
  an answer read as the failure it names; a server on this computer never asked through a
  proxy. The OpenAI-style way is left unstreamed. Tested on Linux against streams written from
  Ollama's documentation and the answers recorded unstreamed, against stand-in servers and in
  the engine; not yet against a real Ollama, nor on Windows or a Mac.
- **An answer that repeats itself, stopped**
  ([#411](https://github.com/fmadore/Kalamu/issues/411),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#an-answer-that-repeats-itself-stopped-411)),
  written on 9 December: while Ollama's answer streams in, the same stretch ending it a hundred
  times in a row over 4,000 bytes stops the request, and the page fails saying that the model
  wrote the same words over and over, with what to try (another model, the page turned or
  cropped, then *Retry failed pages*); nothing of it is kept. The thresholds leave a page's own
  repeats alone (ditto columns, empty rows, dotted leaders, ruled lines, refrains), each a
  test. Nothing is asked of the server (#372 decides such settings), and the cloud providers
  are not watched yet. Tested on Linux, with the first run's loop written as a fixture; not yet
  against a real Ollama.
- **A picture's marker left out of an answer's edges**
  ([#410](https://github.com/fmadore/Kalamu/issues/410),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#a-pictures-marker-at-the-edges-of-an-answer-410)),
  written on 9 December: a marker such as `<start_of_image>` that a model echoes at the very
  start or end of its answer is left out, from Ollama and OpenAI-style servers alike, known by
  its shape and never by the model's name; one inside the text is kept as the page's own. The
  cloud providers are left alone. Tested on Linux against stand-ins; not yet against a real
  server.
- **Nothing to pay on this computer, and a cut-off page read again**
  ([#412](https://github.com/fmadore/Kalamu/issues/412),
  [#413](https://github.com/fmadore/Kalamu/issues/413),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#nothing-to-pay-on-this-computer-and-a-cut-off-page-read-again-9-december-2026)),
  written on 9 December from the run by hand: a model of a server on this computer given no
  price costs nothing, and New job says *nothing to pay, on this computer* for it as for
  Kalamu's own engines, the job's summary reads 0, and Settings › Spending counts its calls
  under *On this computer*, apart from the servers on the network given no price, which stay
  *not priced*; a price typed wins. Neither *Reads up to* nor *Longest answer* enters the cache
  key, but a page whose cached answer was cut off at a smaller longest answer than the model
  would be asked for now is read again, for every provider, the new answer kept beside the
  first. Tested in the engine, Vitest and Playwright against the sample data, on Linux; the
  shell was not compiled here, and nothing has run in the packaged app, on Windows or on a Mac.
- **Copy text in the review**
  ([decision](decisions/2026-12-09-copy-text-is-the-text-file.md)), written on 9 December: a
  button beside the search in the text review's header copies the piece shown as plain text,
  and a small menu beside it the whole document, both exactly as the `.txt` export writes them
  (corrections and speakers' names applied), under the set-up being read. Nothing is sent.
- **A server of the researcher's own, first increment**
  ([#283](https://github.com/fmadore/Kalamu/issues/283),
  [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md)), written on 26 November:
  in Settings › *Other servers*, a server added by a name and an address (a key only if it asks
  for one), found to be Ollama, spoken at its own `/api/chat` with the model's context,
  `truncate: false` and `shift: false` so a text too long is refused rather than cut, or an
  OpenAI-style server, whose answer is refused when it read fewer tokens than the text sent
  could hold; each model chosen tried with three small requests (an answer, a bundled picture
  holding a number, a form of two fields) and offered for reading pages only if it read the
  picture, for analyses, corrections and translations only if it filled the form; one page a
  call; an address of this computer sends nothing out and asks no consent, any other asks once,
  naming the server and its host, and again when the address changes, also before a job made
  earlier is resumed or retried, or a workflow step approved (the shell refuses, the interface
  asks first as New job does); a server cannot be removed, moved or lose a model while a job
  that uses it runs (`server.in_use`), and a job left on a removed server says so; the key in the system's
  keychain, the servers in `servers.json`; provenance's `engine: own` and `server`. Not in it:
  transcription, economy mode, the search by meaning, reasoning levels, Ollama's models at
  ollama.com. Tested against answers written from Ollama's and the other servers' documentation
  and source (26 November, Ollama 0.40.18), on Linux; no real server has been called. The shell
  was written where it cannot be compiled and passed CI on Windows x64, Windows ARM64 and
  macOS ([#298](https://github.com/fmadore/Kalamu/pull/298)); nothing has run in the packaged
  app or on a Mac.
  The consent on resuming and the server held while a job runs were added the same day: what
  starting a job would send, and which models running work uses, are tested against the job
  database in memory, the refusal of a change in `catalog`, the question in Vitest and, against
  the sample data, in Playwright (a server moved under a paused job, the job resumed, the
  question naming the new host, declined; a running job's server neither removed nor moved);
  the shell's checks were compiled outside the repository against the real crates and a
  stand-in for Tauri, and run nowhere yet.
  Still to do, the Ollama part now item 6 of *Next*:
  - **by hand, with Ollama** ([#367](https://github.com/fmadore/Kalamu/issues/367)): run on
    the maintainer's Windows PC on 9 December (Ollama 0.40.21), which settled the three points
    the answers were written without and replaced the fixtures with real answers; what it found
    and what was fixed is in the
    [decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#tried-by-hand-9-december-2026).
    Left: the same on a Mac, and across a network with the consent that names the host;
  - **an OpenAI-style server**, a university's or OpenRouter, which no run has reached;
  - **the stand-in speaking both ways**, so the app driven in CI
    ([#277](https://github.com/fmadore/Kalamu/issues/277)) reaches its packaged forms by adding
    the stand-in as a server;
  - **provenance per piece**: the server's name and address are recorded as they stand when the
    files are written, not as each piece was read, which needs a stored field per result and a
    migration ([#372](https://github.com/fmadore/Kalamu/issues/372), written on 10 December,
    see above);
  - **later, each with its own entry**: transcription through such a server, embeddings for the
    search by meaning ([#373](https://github.com/fmadore/Kalamu/issues/373)), reasoning levels
    ([#371](https://github.com/fmadore/Kalamu/issues/371)), Ollama's ollama.com models with
    consent, and the
    services that need a sign-in of their own (Azure OpenAI, Vertex AI, Bedrock).
- **Three items of 17 November**, after 1.8.1
  ([decision](decisions/2026-11-17-search-agreement-subtitles.md)), each tested, none yet
  tried in the packaged app or on a Mac:
  - **Project search, third delivery**: one word or phrase or another (OR or OU in capitals);
    words of two letters standing on their own; each page folded once for all its words, a
    common word on every page of 4,000 found in about 0.2 s where it took about 1 s. The
    index is prepared again once, by itself, at the first search after updating.
  - **Agreement between set-ups across a whole job**: exact agreement and Cohen's kappa for
    choices, mean overlap for lists, on the page of an analysis job with two set-ups or more,
    with a Glossary entry.
  - **Subtitles of a translated transcript** (#167): lines frozen with the transcript,
    translated as numbered lines and checked by number, times and speakers copied by number;
    a correction keeps them while it keeps one paragraph per line.
- **A name pointed at in an analysis is brought into view** in the text beside it (#194),
  after 1.8.1.
- **Records, first increment** ([#171](https://github.com/fmadore/Kalamu/issues/171),
  [decision](decisions/2026-11-15-records-regions-batch-files.md)), after 1.7.0: an analysis
  whose fields are one repeating group, chosen in the field editor with *One row per entry*,
  reads a directory, a register or a list page by page into one row per entry; the review lists
  a page's rows beside the scan, a cell corrected and a row added or removed in the correction
  layer; `.csv` and `.json` hold one row per entry with its file, page and position, a page not
  read standing as a row that says so; two ready-made examples, a directory and a register.
- **Source-linked review, first step** ([#84](https://github.com/fmadore/Kalamu/issues/84)),
  after 1.7.0: *Show text regions* in the text review draws Tesseract's blocks, lines and words
  and Mistral OCR's and LightOnOCR-3's blocks over the scan, estimated lines and words dashed;
  a region chosen with the pointer or the keyboard shows its text and marks its place in the
  page's text only where that place is certain; a page whose model placed nothing says so.
- **Economy mode, a batch's files deleted**, after 1.7.0: once a batch's answers are stored, or
  it is given up on, the files it left in the researcher's OpenAI and Mistral storage are
  deleted, by the ids the batch names; finished at the next launch after a crash, and for a job
  deleted meanwhile.
- **Translation and image description, follow-ups**
  ([decision](decisions/2026-11-11-translation-followups.md)): a job whose model cannot read its
  files (images or a whole PDF for a model that reads text only) is refused when it is made, a
  saved pipeline or workflow included, for the reason each page would have failed with, and New
  job offers only models that read PDFs whole for an analysis of a PDF; a workflow with a
  translation step and no language is not saved; a ready-made workflow reads, translates and
  summarises documents in another language, the language left to choose; New job chooses
  *Image description and keywords* when every file is an image, unless a prompt was chosen;
  the review of a PDF's translation or correction shows the text the model read at a click,
  the page a click away.
- **Ordered image documents, first increment** ([#52](https://github.com/fmadore/Kalamu/issues/52),
  [decision](decisions/2026-11-11-ordered-image-documents.md)): several images in New job are
  read either as separate documents, as before, or as the pages of one document, named (the
  folder's name unless changed) and put in the natural order of their names, page 2 before page
  10, with numbers that skip or repeat pointed out; pages move with buttons or by dragging. An
  extraction or a table of contents reads the document page by page as it reads a PDF, each page
  cached under its own file, so a page moved, or read alone before, is not read again; a page
  whose file was moved or replaced fails alone, named. The review links each page to its
  original file; the results are one document named after it, and `provenance.json` records the
  pages in order with their paths and hashes. Left for later: labels for pages in New job,
  reordering a job already made, analyses of such a document, its items, and pairing existing
  transcriptions with the scans.
- **Image description and keywords** ([#168](https://github.com/fmadore/Kalamu/issues/168)): a
  ready-made analysis for photographs, posters, maps and other images, giving a description of
  what is visibly there (its first sentence a summary on its own), the kind of image, keywords,
  the text written on the image, and the people, places and organisations that text names, so
  the project dictionary gathers them. Nothing is inferred from appearance. With images among
  the sources, New job now offers only models that read images: the text-only ones (GLM 5.3,
  DeepSeek V4.1 Flash) were offered before and failed on each image.
- **Translate a text, first increment** ([#167](https://github.com/fmadore/Kalamu/issues/167),
  [decision](decisions/2026-11-11-translation.md)): a task of its own after *Correct existing
  text*, reading a text file, a PDF's text layer or a result's text frozen through *Use this
  text in a new job*, page by page into the one language chosen, with the *Translation for
  research* prompt; the review shows each page of the source beside its translation, with no
  differences view; the formats of a correction, written as `.translated.<code>`; a workflow
  step after any step that yields a text, and its own text analysed in turn. Offline language
  models now take corrections, tables of contents and translations, which they refused before.
- **Only the newest models offered, older ones kept**
  ([decision](decisions/2026-11-11-model-successors.md)): Claude Fable 5.2 and Gemini 4 Carbon
  added, Mistral Large 4 out of preview and Mistral's default; Fable 5.1 and Mistral Medium 3.5
  give way to their successors in New job but keep working in the pipelines and comparisons
  that name them, marked, with their replacement a click away.
- **Gemini 4 Hydrogen** ([decision](decisions/2026-11-12-gemini-4-hydrogen.md)): Google's fast
  Gemini 4 model added beside 3.8 Flash, which stays the default until their prices meet on
  1 January 2027; Carbon and Argon now ask for the 32K tokens Google lets one request write.
  Every model has a tier (most capable, balanced, lightweight), and New job lists models by
  provider or by tier across providers, marking the chosen one's tier beside its description.
- **Hydrogen in place of 3.8 Flash** ([decision](decisions/2026-11-16-older-gemini-lines.md)):
  Gemini 4 Hydrogen is now the default and replaces 3.8 Flash, and Gemini 4 Argon replaces
  3.1 Pro; both older models stay in the pipelines that name them. The model menu follows its
  button when the page scrolls, and shows a model's whole description under the pointer.
- **PAGE XML, a sample drawn at random, Claude's batches deleted**
  ([decision](decisions/2026-11-17-page-xml-review-sample-claude-batches.md)), each tested,
  none yet tried in the packaged app: a text extraction written as PAGE XML, one file per page
  beside the ALTO file; in *What to check*, pages nothing flags drawn at random from a seed
  kept with the project, items kept aside with a note, and the list exported as a review
  manifest ([#85](https://github.com/fmadore/Kalamu/issues/85)); a Claude batch deleted at
  Anthropic once its answers are stored; and the image description run over JPEG, PNG, TIFF
  and PDF against recorded answers, the last point of
  [#168](https://github.com/fmadore/Kalamu/issues/168).
- **Search by meaning, the map, and two additions to the review, of 18 November**
  ([decision](decisions/2026-11-18-search-by-meaning-map-passage-correction-added-items.md)), each tested,
  none yet tried in the packaged app, on a Mac or with a cloud model:
  - **Search by meaning** ([#86](https://github.com/fmadore/Kalamu/issues/86)): a project's
    text prepared with a model the researcher chooses (Gemini, OpenAI, Mistral, or
    EmbeddingGemma 2 on this computer), only when they start it and after consent for a
    cloud model, with an estimate, a pause, a resume and the cost kept; documents listed by
    their best passage whatever their length.
  - **A map of a project's documents**, one point each, grouped by collection or tag, with
    the nearest documents in a list beside it.
  - **A passage corrected by a model** from a selection in the review, as a proposal
    accepted, edited, discarded or undone.
  - **Add to a list answer** in an analysis's review: the name, keyword or theme a model
    missed, marked as the researcher's.
  - **A guide** to using Kalamu, published with the documentation
    ([kalamu.frederickmadore.com/guide](https://kalamu.frederickmadore.com/guide/)).
- **Five items of 18 November** ([decision](decisions/2026-11-18-gemini-file-batches-set-aside-far-apart-names-resume.md)), each tested,
  none yet tried in the packaged app, on a Mac or in a live run:
  - **Gemini batches through a file**: an economy batch above the 20 MB Google takes in one
    request goes as a JSON Lines file, and that file and the answers' are deleted at Google
    afterwards; smaller batches go as before.
  - **What to check** ([#85](https://github.com/fmadore/Kalamu/issues/85)): the results set
    aside kept with the project and named in the review manifest; a seed typed by hand.
  - **Project dictionary** ([#48](https://github.com/fmadore/Kalamu/issues/48)): in a field
    too long for one request, rows far apart in the alphabet that share a word, initials or a
    sound are sent again together, at no more than twice the cost.
  - **The interface**: a paused or interrupted job in the sidebar's foot with **Resume**; the
    edge of a button that cancels or deletes at 3:1 in both themes; colons, semicolons and
    the dash of an empty value out of the markup.
  - **The test passes written again** for Claude to run on the computer itself
    ([Windows](windows-test-pass.md), [a rented Mac](mac-test-day.md)), and `rfd` 0.18.0.
- **GPT-6.2 Sol and Astra** ([decision](decisions/2026-11-17-gpt-6-2.md)): OpenAI's two models
  of 17 November added; GPT-6.2 Sol is OpenAI's default and replaces 6.1 Sol at the same price,
  and GPT-6.2 Astra replaces GPT-6 Astra for a fifth less. Both older models stay in the
  pipelines that name them.
- **Gemini 4 Neon** ([decision](decisions/2026-11-19-gemini-4-neon.md)): Google's model of
  18 November, between Hydrogen and Carbon, added beside them at $3 / $15; Hydrogen stays the
  default. Escape while a model answers from the review now stops the wait and leaves the
  dialog open, for a passage as for a region.
- **Neon in place of Argon** ([decision](decisions/2026-11-24-gemini-4-argon-replaced-by-neon.md)):
  Gemini 4 Neon replaces Argon, by the maintainer's choice, and with it 3.1 Pro; Argon, which
  costs more than Neon from 1 December, stays in the pipelines that name it, marked replaced.
- **Foundations.** Rust workspace and Tauri shell, job database with caching and resuming,
  progress and taskbar progress, model catalogue refreshed from the repository, prompt library,
  keys in Credential Manager, English interface with translation files, CI with `cargo audit`
  and `cargo deny`, Dependabot.
- **Text extraction.** Gemini, OpenAI, Claude and Mistral; PDF pages cut with `lopdf`, image
  preparation, input checks with splitting of double pages, language choice, line breaks kept
  as on the page or joined into running text, exports to `.txt`, `.md`, `.docx`, `.json` and
  `.csv`, searchable PDFs and ALTO XML from Mistral OCR and Tesseract.
- **Offline text extraction with Tesseract**
  ([#46](https://github.com/fmadore/Kalamu/issues/46),
  [decision](decisions/2026-11-04-tesseract.md)), in 1.4.0: Tesseract 5 built into the
  app, language data from `tessdata_best` downloaded per language from Settings (the Latin
  script model for Hausa, Mooré, Wolof and the other Latin-script languages without a model of
  their own), PDF pages drawn at 300 dpi with hayro, the languages asked for in New job since
  Tesseract does not detect them, and its speed, which depends on the processor, said in
  Settings and in its description. Each word comes back with its place on the page, so it
  gives a searchable PDF, each line over its own box, and **ALTO XML**, also from Mistral OCR
  with estimated lines and words. A corrected page keeps its words' places, as
  iwac-ai-pipelines' ALTO correction does. Built and tested on Windows ARM64; Windows x64 and
  macOS in CI; a full job with networking off is among the live runs still to do.
- **Offline text extraction with small OCR vision models**
  ([#105](https://github.com/fmadore/Kalamu/issues/105),
  [decision](decisions/2026-11-06-ocr-vision-models.md)), for 1.5.0
  ([notes](release-1.5.0.md)): LightOnOCR-3 1B (blocks placed on the page, so ALTO and a
  searchable PDF) and GLM-OCR (text only), downloaded from Settings with their image encoders,
  run by llama.cpp's own program shipped next to the app (b12110, built by
  `.github/workflows/llama.yml`, published as `llama-b12110-1` and pinned), on the processor on
  Windows and with Metal on a Mac; the seconds a page took on this computer shown in Settings
  and New job. Both read the sample page on the three CI runners, LightOnOCR with its blocks
  placed, in two to three minutes on those small Windows machines. Still to do: a benchmark on
  real archive pages (newspapers, typescripts, French and Arabic print) with error rates,
  a full job on a real Mac and on Windows x64; PaddleOCR-VL left out until then (see the
  decision). The graphics processor on Windows
  ([#122](https://github.com/fmadore/Kalamu/issues/122),
  [decision](decisions/2026-11-06-ocr-graphics-processor.md)): a second build of the program
  with Vulkan for Windows x64 and ARM64, run when it finds a graphics processor with memory
  enough, a discrete card first, unless Settings keeps the models on the processor; a page that
  fails there is read again on the processor, which the session then keeps to; provenance
  names the device, and the seconds a page took are kept per device. On a Snapdragon X Elite
  Vulkan read wrongly on the Adreno, which is never chosen; through OpenCL, GLM-OCR's image
  encoder reads there correctly, about 37 s a page against 58 s
  ([decision](decisions/2026-11-06-ocr-opencl-adreno.md)), while LightOnOCR-3 stays on the
  processor. On Intel's integrated Arc graphics (Core Ultra 7 155H) Vulkan reads both models
  correctly in less than half the processor's time (51.5 s against 116.8 s for LightOnOCR-3,
  43.4 s against 98.8 s for GLM-OCR). #122 is closed with this. Still to do, among the live
  runs below: timings on an NVIDIA or AMD card, a second Snapdragon driver and more pages, and
  NPUs (Hexagon, OpenVINO), to be measured before anything is built.
- **Offline analyses with small language models**
  ([decision](decisions/2026-11-07-offline-language-models.md)), after 1.5.0: Gemma 4 E4B and
  E2B, Google's own 4-bit files downloaded from Settings with their encoders, for analyses,
  tables of contents and corrections with nothing sent. A text goes to llama.cpp's text program
  (`llama-completion`, now built and shipped beside the multimodal program), a page image to the
  multimodal one; the answer is held to the fields' schema as it is written. The two offline
  engines on llama.cpp share its programs and take turns (`LlamaHost`), and the analysis schema
  moved to `core` for both. On Windows they use the graphics processor the OCR models found,
  with as many layers as its memory holds; Metal on a Mac. Still to do: the llama.cpp workflow's
  run that builds and pins the text program, a full job on a real document on each system,
  their speed on a processor and a graphics processor, a comparison of their answers with the
  cloud models' on the ready-made analyses, and OpenCL on Snapdragon's Adreno, measured first.
- **Audio transcription.** Recordings and videos split at pauses and converted by FFmpeg, checks
  for quiet, long or silent files with an "even out the volume" fix, speakers and timestamps,
  `.srt`, `.vtt` and `.csv`. Offline transcription with Whisper, models downloaded from
  Settings: names and words to spell (from a project's dictionary too), English translation
  except with Turbo, each window's language detected on its loudest stretch, lines of subtitle
  length timed by word, loops cut back, and Metal on a Mac (built in CI, not yet run on a real
  Mac). On Windows, Whisper on the graphics processor through a Vulkan helper; speech detection
  that really skips silence (before, the setting did nothing); pausing within one pass of the
  model; Live Translation's token prompt, echo and silence filters; and a smoke test on every CI
  lane ([decision](decisions/2026-11-08-whisper-graphics-processor.md)). Speeds on real graphics
  processors are still to be measured. Jobs keep running from the notification area when the window is closed. Public
  YouTube videos transcribed from their link with Gemini, without downloading them, and reviewed
  beside the video, played on the dark stage in YouTube's privacy-enhanced player, each video
  named after its title
  ([decision](decisions/2026-10-27-youtube-links.md)). Mistral's Voxtral 3 takes the names
  and words to spell, a language with speakers and times, says the language it detected, keeps
  overlapping speech in order, and runs in cheaper mode at its usual price, each recording
  uploaded and deleted with the batch
  ([decision](decisions/2026-12-02-mistral-after-the-audit.md)); not yet run against Mistral's
  service.
- **French interface.** Every screen, message, tip and the glossary in French, written in the
  terms of archival practice and the digital humanities; the default prompts' names and
  descriptions too, the prompts themselves staying in English. Chosen in Settings, by default
  the system's language when Kalamu has it; dates, numbers and costs written the French way
  ([decision](decisions/2026-11-03-french-interface.md)).
- **macOS.** Apple Silicon, built and tested in CI beside Windows x64 and ARM64: what differs
  between the systems in one place per layer (`src-tauri/src/platform/`, `src/lib/platform.ts`,
  `tauri.macos.conf.json`), the review's player given WebKit's formats, ⌘ shortcuts, Mac window,
  Dock and menu-bar conventions, FFmpeg built for macOS, a `.dmg` in each release, and the
  interface tested in WebKit on a Mac in CI
  ([decision](decisions/2026-11-02-macos.md)).
- **Analyses.** With Gemini, OpenAI, Claude and Mistral, including the Z.ai GLM and DeepSeek
  models Mistral hosts. Fields defined by the researcher
  (text, lists of names or terms, one or several choices, reasons), sent as each provider's
  structured output and checked on return; five ready-made analyses (summary and keywords,
  scholarly publication, people, places and organisations, tone, image description and
  keywords); a field editor in Prompts;
  CSV with a column per field.
- **Default prompts, one per kind of material**: printed or typed documents, newspapers and
  handwriting for text extraction, each for any language and either reading direction;
  recordings transcribed or translated into English; two correction prompts, for printed text
and for a transcription of handwriting (the passage dialog offers the second for a page read
as handwriting). Defaults that
  repeated another for a language or a variant were retired, and anything that names one runs
  with its replacement ([decision](decisions/2026-11-02-fewer-default-prompts.md)).
- **Detailed tables of contents** of newspaper and magazine issues, archival files and books:
  each page read by one model, the pages combined by another, of any provider; presets ported
  from iwac-ai-pipelines' issue index and widened; a review of the entries beside the scan,
  with the strip of pages and the entries following the page; an answer language, as analyses
  have; a diagram in New job ([decision](decisions/2026-10-29-contents-and-correction.md),
  [first test](decisions/2026-10-29-contents-review-and-answer-language.md)).
- **Correcting existing text**: a PDF's text layer or a text file corrected page by page or in
  passages, with iwac-ai-pipelines' OCR-correction prompt among the presets, and every change
  highlighted against the original in the review.
- **Review.** The source on a dark lightbox beside the text, in panes that can be resized,
  with another set-up's whole text beside them on demand; differences between set-ups and
  corrections highlighted in the text, their readings shown on pointing, any of which can be
  taken as a correction; corrections kept apart from the AI output; marking as reviewed, with a strip of
  pages showing what is left; a player for
  recordings with speakers that can be named; an analysis review that collates answers by
  field and finds names in the document.
- **A smoother review and wider views** (1.4.0): the scan zooms about the pointer (Ctrl + wheel
  or a pinch, 25% to 600%), moves by dragging and zooms on a place with a double click; choosing
  a difference in either text brings it level in the other; the readings box can be dragged or
  moved with the keyboard; curly and straight quotes and apostrophes count as the same reading,
  in the differences and the error rates. Every view takes the window's width, with larger type
  (body 16 px, the text being checked 19 px) and an 18rem sidebar listing the projects, onto
  which a finished job can be dragged. *New prompt* writes a prompt from nothing, and Settings
  is in tabs (API keys, Offline, General, About).
- **The Jobs page** (1.4.0): every job in a table, searched by name, workflow or file name,
  filtered by task or status and sorted, with actions on several rows at once; the sidebar's
  *Finished* group shows the eight most recent.
- **Comparison mode**, each set-up scored against the reviewed pages.
- **Error rates after review, for any job**: character and word error rates against every
  page corrected or marked as reviewed, summed over all the characters and words, for the job
  and each document on its page and for the document in the review, in plain words
  ([decision](decisions/2026-10-29-error-rates-after-review.md)).
- **Results that cannot be wrong unnoticed**: an answer cut off at the model's output limit is
  kept but marked, counted on the job's page, warned about in the review and listed in
  provenance; a file changed on disk since it was added is refused; the first answer stored
  for a fingerprint is never replaced
  ([decision](decisions/2026-10-29-result-integrity.md)).
- **Work neither lost nor paid twice**: quitting waits for the pieces already sent, saying how
  many, with "Quit now"; a pause or cancel ends a wait between retries; at launch a job with a
  waiting batch is only collected; an engine error lets the calls already started finish; the
  job's page shows what it cost over all its runs
  ([decision](decisions/2026-10-29-cost-and-quitting.md)).
- **Results that reach the researcher**: a document's files are written even when a page keeps
  failing, the page marked `[Not read: reason]` and listed in provenance; sources of the same
  name sent to one folder are numbered instead of writing over each other
  ([decision](decisions/2026-10-29-files-despite-failures.md)).
- **One frame for the reviews**: the text, analysis and table of contents reviews share their
  masthead, source pane, handles, strip, keys (Ctrl Enter to mark reviewed or save a
  correction, Page Up and Page Down to turn pages), correction editor and key to the sigla; a
  text file's correction shows the passage beside it
  ([decision](decisions/2026-10-29-review-frame.md)).
- **Search in the review** (Ctrl F): the document's text as shown, corrections included,
  searched across its pages or a recording's pieces, capitals and accents ignored; the matches
  listed by page or by time, each gone to with its words marked and a recording playing from
  its line; a table of contents' entries filtered; an analysis's fields kept where their answers
  or reasons hold the words, which are also marked in a text document
  ([decision](decisions/2026-10-29-search-in-the-review.md),
  [analyses](decisions/2026-10-30-version-1.md)).
- **The rest of the checkpoint's refactor**: New job, the job page and the sidebar in smaller
  components; the engine's job loop split into planning (`plan.rs`), one piece's call
  (`piece.rs`) and the loop (`run.rs`), sharing the piece-saving and cost code with batches,
  which are split into sending and collecting; the rules on which files, models and formats
  suit each task given to New job by the engine (`task_rules`), which checks them again when a
  job is created ([decision](decisions/2026-10-30-version-1.md)).
- **Version 1.0.0 for the Microsoft Store**: Report a problem in every review and in Settings
  (policy 11.16), the MSIX package with FFmpeg inside and the Store bundle built by the release
  workflow, third-party notices for every crate and package, sample files for the certification
  team, and the listing for 1.0.0 ([packaging-msix.md](packaging-msix.md),
  [decision](decisions/2026-10-30-version-1.md)).
- **A glossary** for colleagues new to these tools: a page beside Settings explaining seventeen
  words the app uses (OCR and HTR, LLM, Whisper, Tesseract, API key, prompt, set-up, pipeline, workflow, tokens,
  reasoning effort, economy mode, ground truth, error rates, hallucination, provenance,
  machine-readable) and what each export format suits, with a filter, links between the
  words, and a help mark beside the headings that use them; written in the translation files
  like all interface text ([decision](decisions/2026-10-30-glossary.md)).
- **Icons centred in their buttons**: the icon component's style no longer reaches buttons
  named `icon`, which drew their icon at the left whenever its style loaded last.
- **Analysing corrected text, first increment**
  ([#47](https://github.com/fmadore/Kalamu/issues/47)): *Analyse this text* freezes an
  extraction's, transcription's or correction's corrected text and analyses it without
  reading the originals again; a later correction marks the analysis out of date without
  changing what it read; provenance records the result read and how much was reviewed;
  the functions that anchor a quotation in the frozen text, piece by piece, and check it are
  written and tested, and no result uses them yet
  ([decision](decisions/2026-10-31-reviewed-text-snapshots.md)). A snapshot also keeps its
  text's turns (each speaker's words, or each paragraph, with its place in the text and its
  times on the recording's clock), read with the text; nothing shows them yet.
- **Project workspaces, first increment**
  ([#57](https://github.com/fmadore/Kalamu/issues/57)): projects with flat collections, a
  document held once in several, every result of a document across jobs with its review state
  and cost, a preferred result per task, files and folders added before they are read, earlier
  jobs added after their matches are confirmed, New job started from a selection and tied to
  it, documents with the same content merged, deletions that never reach a job, missing files
  marked, archiving; a crate of its own, `projects`
  ([decision](decisions/2026-10-31-project-workspaces.md)).
- **Project dictionary, first increment**
  ([#48](https://github.com/fmadore/Kalamu/issues/48)): the names and terms every analysis
  listed, field by field, gathered through the corrected answers across the project or a
  collection; entries made by the researcher, with stable ids, a preferred label and the forms
  as written, merged, taken apart, relabelled, reviewed and kept apart, all surviving a
  restart; look-alike spellings pointed out, never merged; documents and agreement between
  results counted, not mentions; entries whose evidence is gone marked; export as JSON and CSV;
  a crate of its own, `dictionary`
  ([decision](decisions/2026-11-01-project-dictionary.md)).
- **Project dictionary, merges proposed by a model**
  ([#48](https://github.com/fmadore/Kalamu/issues/48)): a field's rows sent, with their
  spellings, the documents naming them and the pairs kept apart, as an analysis job of its own
  under a prompt that can be read and edited in Prompts, with an estimate first and economy
  mode where the model has one; the whole field in one request up to about 100,000 tokens, larger
  fields in alphabetical groups of that size sharing a tenth of their rows, the coverage said; the answers
  checked against the rows sent, references to no row counted and dropped, pairs kept apart
  never offered; each proposal accepted through the ordinary merge (some rows left out, the
  label changed), kept apart, or turned down and taken back, across restarts
  ([decision](decisions/2026-11-02-proposed-merges.md)).
- **Project search, first delivery**
  ([#86](https://github.com/fmadore/Kalamu/issues/86)): every passage of a project's documents
  that holds some words, in the corrected text, capitals, accents and Arabic vowel marks set
  aside; analyses and tables of contents only on request, their field named; the preferred
  readings or every one, by collection, tag, task and review state; each match opening the
  review where it stands; what was searched said with every search; a local index (SQLite FTS5,
  trigrams) derived from the results and made again when lost; a crate of its own, `search`
  ([decision](decisions/2026-11-03-project-search.md)).
- **Project search, second delivery**: all the words of a query anywhere in a page or answer,
  or near each other within a chosen number of words, quoted words kept together and words too
  short named; the project's text prepared in the background when Search opens, its progress
  shown; an analysis's match opening at its field and a table of contents' at its entry
  ([decision](decisions/2026-11-03-search-words-and-preparation.md)).
- **Source descriptions**, first increment of
  [#55](https://github.com/fmadore/Kalamu/issues/55) and what was left of
  [#57](https://github.com/fmadore/Kalamu/issues/57): each document's description of its source
  (repository, fonds, series, box, shelfmark, creator, date, web address, citation, rights), the
  parts a project's documents share, both exported as JSON and CSV with where each value came
  from; renaming a tag across a project
  ([decision](decisions/2026-11-03-source-descriptions.md)).
- **Export profiles**, second increment of
  [#55](https://github.com/fmadore/Kalamu/issues/55): the descriptions export's columns chosen,
  ordered and renamed, from the document, its description, where each part came from or a
  fixed text; lists, empty cells and line breaks written as the profile says; checked as it is
  edited, saved for every project, duplicated, shared without its fixed texts unless asked, and
  imported; starting from every column or from Dublin Core terms
  ([decision](decisions/2026-11-03-export-profiles.md)).
- **What to check, first increment**
  ([#85](https://github.com/fmadore/Kalamu/issues/85)): one list per project, collection or
  selection of the pages and answers that need the researcher, from stored results only:
  failures and pages not read apart from answers, answers cut off, set-ups that disagree (words,
  or list, choice and entry fields), answers read from a text corrected since or from an item given other pages, and pages not
  reviewed; preferred results where chosen, otherwise every result, each listed to be set
  aside, documents counted once; each item opens its review at its page with the next and
  previous items at hand; coverage counted whatever the filters
  ([decision](decisions/2026-11-03-what-to-check.md)).
- **Tags on a project's documents**: the researcher's own labels beside the collections, added
  and removed on a selection or a document, narrowing the table and found by its search; one
  spelling per project whatever the capitals, kept through a merge.
- **A project's Activity, filtered and costed**: its jobs narrowed by task, state, model,
  workflow and when they were started, and the jobs shown costed together, with those not yet
  priced (offline, or not yet answered) counted apart so a sum is never read as whole when it
  is not. A job does not record a pipeline it was filled from (New job's settings stay
  editable after one is applied), so the workflow a job is a step of stands in for it.
- **Workflows, first increment** ([#49](https://github.com/fmadore/Kalamu/issues/49)):
  pipelines run one after another on the same files, each step reading the files or an
  earlier step's corrected text, frozen when it starts; a review stop, or pages not read, holds
  the steps that read it until the researcher continues; each step is an ordinary job, and
  provenance names the run, the workflow's version and the go-ahead; definitions versioned,
  exported and imported, runs frozen; running again pays only for the steps that changed; a
  run started from a project's selection ties its jobs to the documents
  ([decision](decisions/2026-11-01-workflow-runs.md)). For colleagues new to them: *Then* at
  the end of New job analyses the text once it is checked, with no workflow to build; a banner
  on the job's page and in its review offers *Continue*, and the sidebar lists those jobs under
  *For you to check*; three ready-made examples; an animated drawing of the steps; a glossary
  entry. Any finished text goes into a new round from *Use this text in a new job* (analyse it,
  correct it, or run a workflow on it), on the job's page or on a project document's results,
  which send only that document's text.
- **Each model's own output limit and a thinking level per set-up**: answers may use the whole
  output each model is documented to give (none is set where Mistral documents none); New job
  offers each model's reasoning levels under *Thinking*, the lowest suggested for OCR, HTR and
  transcription, `low` for analyses; the level is settled when the job is created and recorded
  in provenance ([decision](decisions/2026-11-01-output-limits-and-reasoning.md)).
- **Several pages per call** for text extraction: one page at a time (the default), several,
  or the whole document, sized to what the model can write in one answer; the answer split
  back into pages at the marks the model is asked for, and a page left out or cut short read
  again alone, so the review and error rates stay page by page; not yet in economy mode
  ([decision](decisions/2026-11-01-pages-per-call.md)).
- **The last of the 29 October checkpoint**: analysis answers billed but refused for breaking
  their fields, in a single call or a batch, now count in what a job cost, on its page and in
  the job list, and `provenance.json` lists them apart (`refused`); provenance also records
  whether Whisper skipped silences with its voice-activity model, which speaker labels were
  renamed (not the names), a table of contents' second step's usage and cost, and only the
  fixes that were made to a source
  ([decision](decisions/2026-10-31-refused-answers-and-provenance.md)).
- **Economy mode and prompt caching**: a job sent as batches to Gemini, OpenAI, Claude or
  Mistral at half price, answered within a day and collected after the app was closed; cached
  input billed at its own price; both costs shown before starting
  ([decision](decisions/2026-10-27-economy-mode-and-prompt-caching.md)).
- **Pipelines**: a job's settings saved under a name and applied in one click; exported as an
  importable JSON file and a Markdown record for a methods section, and imported.
- **Provenance of each request**: `provenance.json` records the settings each request carried
  (reasoning effort, output limit, media resolution), for the step that reads and the step
  that combines, kept with each result when it was sent; offline results are marked `offline`
  ([decision](decisions/2026-10-29-provenance-request-settings.md)).
- **Design**: the Graphite and highlighter interface ([DESIGN.md](../DESIGN.md)), responsive
  from 640 to 2560 pixels, light and dark, with a sidebar that lists the jobs and folds to a
  rail (its finished jobs the 8 most recent, then a link to the Jobs page, a table of every job
  with a search on names and files, filters by task and status, sorting, and the job menu's
  actions on one row or several), and an app icon
  drawn from the same mark. Under the tasks in New job, a diagram of how each task splits
  and joins the work, drawn with the user's own files; for text extraction it shows whether
  the chosen model can also give ALTO XML and a searchable PDF.
- **Items read on their own, first increment**
  ([#50](https://github.com/fmadore/Kalamu/issues/50)): a table of contents' checked entries
  made into items once, then corrected, joined, split, added and removed by the researcher,
  with pages shared between items named; selected items sent to a new extraction or analysis,
  each as a PDF of its pages frozen in the data folder, results written under the item's name
  beside the source and the item named in provenance; an item given other pages marks the
  job out of date; export of their PDFs with a list as CSV and JSON
  ([decision](decisions/2026-11-02-document-units.md)).
- **Kalamu**: the app renamed from Scriptorium, with the "two witnesses" icon and warm graphite
  neutrals; installs of 0.1 and 0.2 have their jobs, settings and keys moved over on the first
  start; the strip of pages shows thumbnails of scans and images
  ([decision](decisions/2026-10-28-kalamu.md)).

## Next

In this order. Work that keeps what has shipped sound comes before new features.

### Priorities since 25 November

From the [review of 25 November](decisions/2026-11-25-review-safety-nets.md). The first two
are written, the app driven in CI in part, and go out in 1.11.0. No new feature is started before the first two are done, and what the rest of
*Next* lists (the test passes, the live runs, what is left of the reviews and of the research
workflows) keeps its own order after them.

1. **1.11.0, the bugs the review found**, each with a test. All six are written
   ([decision](decisions/2026-11-25-fixes-of-the-review.md)), tested on Linux and in
   Chromium, and none yet tried in the packaged app or on a Mac; #270 stays open until a
   captured answer from each provider replaces the wordings it was written from:
   - *Pages sent at the same time* holds within one file only, so a folder of photographs is
     read one call at a time ([#269](https://github.com/fmadore/Kalamu/issues/269));
   - a per-minute limit worded as a quota may stop the whole job, to confirm in a live run
     before it is changed ([#270](https://github.com/fmadore/Kalamu/issues/270));
   - closing the window loses an unsaved correction, prompt or workflow ([#271](https://github.com/fmadore/Kalamu/issues/271));
   - Arabic and other right-to-left text takes no direction in the review, its editor and
     the transcript ([#272](https://github.com/fmadore/Kalamu/issues/272));
   - the vector index is deleted on any failure to open it, which discards paid embeddings
     ([#273](https://github.com/fmadore/Kalamu/issues/273));
   - the originals a project file brought in outlive the project, and an older file is
     copied whole into the system's temporary folder ([#274](https://github.com/fmadore/Kalamu/issues/274)).
2. **Safety nets**, so that the next release cannot go out as 1.9.0 and 1.10.1 did, and a
   researcher's corrections cannot be lost to one bad file. The first four are in `main`
   since 25 November, tested on Windows and in Chromium and WebKit, and none yet tried in the
   packaged app or on a Mac; the last two are written, the first in part:
   - **The job database protected** ([#275](https://github.com/fmadore/Kalamu/issues/275),
     [decision](decisions/2026-11-25-job-database-protected.md)), written: a copy before each
     update and one each day, the last three kept, in `backups` in the data folder; the whole
     file checked after launch; a file that cannot be read set aside, never deleted, and the
     newest copy offered in its place, at launch and from *Settings › General › Safety
     copies*; databases of 1.0.0 to 1.12.0 migrated in CI, each release that changes the
     schema or a stored record adding one (`crates/store/fixtures/make.sh <tag>`); one
     unreadable job costing one job; a frozen text cut short written again from the store.
     To try in the packaged app: the question asked before the window opens, and the restart
     that opens a copy.
   - **A copy in a second place** ([#304](https://github.com/fmadore/Kalamu/issues/304),
     [decision](decisions/2026-12-02-safety-copies-second-place.md)), written on 2 December:
     the newest daily copy also kept in a folder the researcher chooses, often one a cloud
     service syncs, off until asked for and asked about first; one copy kept there, written
     whole before it is named; none sent while a project is kept on this computer; a copy
     opened from another folder, checked first, and never offered by itself after damage.
     Tested on Windows and in Chromium; no real service has synced a copy. To try: OneDrive
     in the installer and the Store package, iCloud Drive in the Mac App Store build after a
     restart, a USB drive unplugged, a copy kept online only brought in, a conflict copy.
     Left: the copy encrypted, a choice of what goes (a project file, the originals), more
     than one copy there, a button to send one now, and a word at the moment a project is
     first kept on this computer that a copy is already in the second place.
   - **A release gate** ([#276](https://github.com/fmadore/Kalamu/issues/276),
     [decision](decisions/2026-11-25-release-gate.md)), written: a final tag is refused
     without a `vX.Y.Z-rcN` candidate of its commit, or of an ancestor with only
     documentation changed since, and publishing waits for the `release` environment's
     approval. Still to do, by the maintainer: the environment's required reviewer in the
     repository's settings, without which nothing waits, and the dry run
     ([development.md](development.md#releases)). Candidate tags are kept from now on.
   - **The refreshed model list checked** ([#279](https://github.com/fmadore/Kalamu/issues/279),
     [decision](decisions/2026-11-25-model-list-checked.md)), written: every list, bundled or
     downloaded, checked for sense and size before it is used; a `revision` compared in place
     of the date; a list that fails dropped and said once in Settings; an unknown status, tier
     or task hiding a model, not the list; and the *Model list* workflow reading each change
     with every release from 1.0.0 on, which has not yet run on GitHub. Copies up to 1.10.1
     still compare dates and check nothing.
   - **The interface's net** ([#280](https://github.com/fmadore/Kalamu/issues/280),
     [decision](decisions/2026-11-25-interface-net.md)), written: a screen that fails says so
     and leaves the sidebar alive; an error nobody caught is said once and written to the
     log, cut down to its name, its message without what it quotes and its place in the code;
     the start-up failure can be tried again; and a test holds the bridge's command and
     argument names, and the development mock, to the shell's. Generated wrappers stay an
     option if the bridge is rewritten.
   - **The app driven in CI** against recorded answers
     ([#277](https://github.com/fmadore/Kalamu/issues/277),
     [decision](decisions/2026-11-25-app-driven-in-ci.md)), written in part: a test build (a
     debug build with `test-overrides`, which a release build refuses to compile with: its own
     data folder, the providers at a stand-in's address, keys in memory and never the
     keychain) is driven on Windows x64 and ARM64 through five flows (a job to its exported
     files, a correction found after a restart, a project saved and opened, a paused job
     resumed, a batch collected after a restart) and started and ended on macOS, on pull
     requests that touch the shell or the engine and on every release candidate. All three
     jobs have passed in CI since [#295](https://github.com/fmadore/Kalamu/pull/295). Still to do: the packaged
     forms driven (the installer or the MSIX installed on a runner), which waits on the
     stand-in speaking as Ollama and as an OpenAI-style server, so the packaged app reaches it
     as a server of the researcher's own ([#283](https://github.com/fmadore/Kalamu/issues/283),
     written; `Addresses` stays for the test build); and more flows, for most of Part C and the
     keyboard half of Part D, since the pass by hand has lost one step of 72 so far. What is
     left does not hold 1.11.0, whose pass by hand is owed either way.
   - **A scheduled live check** of each provider under a cost ceiling
     ([#278](https://github.com/fmadore/Kalamu/issues/278),
     [decision](decisions/2026-11-25-scheduled-live-check.md)), written: once a week on
     `main`, per provider a page, a short recording, an analysis, a batch and an embedding on
     the cheapest model the catalogue offers, estimated at $0.023 a run under a ceiling of
     $0.05; one issue on failure; the providers' error answers kept as fixtures, which
     [#270](https://github.com/fmadore/Kalamu/issues/270) waits for. No call to a real
     service has been made with it. Still to do, by the maintainer: the `live` environment and
     its four secrets ([development.md](development.md#live-checks)), then the first run.
   - **The model list watched** ([decision](decisions/2026-12-01-model-watch.md)), written
     after Gemini 4 Carbon's and Argon's prices doubled on 1 December unseen: every day, the
     list's dated price notes against the calendar, each provider's own model list (the
     `live` keys, free list calls) for models gone, new or retiring, and the prices beside
     OpenRouter's and LiteLLM's public lists, to confirm on the provider's page; one issue,
     commented on only when the findings change; the list never edited by it. Tested offline
     against recorded answer shapes; no provider's list has been read with it yet. Still to
     do, by the maintainer: the first run on `main`, then `known.json` seeded from its report
     ([development.md](development.md#the-model-watch)). On 2 December it also reads the
     providers' release notes, without a key, for entries that touch the calls Kalamu makes
     ([decision](decisions/2026-12-02-api-release-notes-watched.md)), read through 1 December
     after an audit of the four providers' modules against their current documentation.
3. **The test passes owed**, as *First* below describes, on the release that carries 1 and
   2: the pass on Windows, the day on a Mac, the live runs.
4. **What a researcher's institution asks about**, small and each met early. Written on
   28 November by agents in worktrees gathered on one branch, for the release after 1.11.0;
   tested on Linux and in Chromium, the shell first compiled by CI, and none yet tried in the
   packaged app or on a Mac:
   - **A project kept on this computer** ([#282](https://github.com/fmadore/Kalamu/issues/282),
     [decision](decisions/2026-11-28-a-project-kept-on-this-computer.md)), written: its
     documents are read only by the engines on the computer and a server of the researcher's
     own at a local address; any other is refused wherever work is made (New job, a workflow,
     the dictionary's proposals, a passage or region read again, the search by meaning,
     screening, a sample, resume and retry), the project's files recognised by their content
     too; the lock recorded in `provenance.json` and in a saved project file; lifting it
     asks first. The review's passage and region dialogs and a sample's next steps offer only
     engines on this computer for a kept project's documents, saying when none can do the
     work, and a saved workflow started from a kept project whose steps leave it cannot be
     started there. Since 1 December, a kept project's files chosen from anywhere (New job
     given them from their folder, a workflow started elsewhere) are recognised and offered
     only engines on this computer too. Left: a lock per collection or document; one named
     server allowed. Before pseudonymisation
     ([#214](https://github.com/fmadore/Kalamu/issues/214)), which it complements.
   - **A provider's limits and a lost connection, for the whole job**
     ([#284](https://github.com/fmadore/Kalamu/issues/284),
     [decision](decisions/2026-11-28-a-providers-limits-and-a-lost-connection.md)), written:
     one pace per provider across every job and call; a refusal for the rate or a connection
     not made spends no attempt; a lost connection pauses the job, which resumes on its own
     once the provider answers; requests a minute per provider in Settings; the computer kept
     awake while a job runs; a proxy's refusal told apart from a refused key. Left: a proxy
     typed by hand (decided not yet), batches paced, and a call waiting for one in flight
     with the same fingerprint. To try by hand: the network pulled out mid-job, the lid
     closed, a corporate proxy.
   - **Text size and contrast themes** ([#287](https://github.com/fmadore/Kalamu/issues/287),
     [decision](decisions/2026-11-28-text-size.md)), written: Ctrl or ⌘ with + and − for the
     whole interface (80 to 150%), a size of its own for the text being read, both kept; the
     layouts held from a 640-pixel window at the largest size; marks and states kept in
     forced colours; axe on every screen in both themes and in forced colours; the review's
     search several times faster on a three-hour piece, which is still drawn whole. To try:
     the zoom in WebView2 and WKWebView, a real contrast theme, Windows' own text size.
   - **A diagnostics file** ([#289](https://github.com/fmadore/Kalamu/issues/289),
     [decision](decisions/2026-11-28-diagnostics-file.md)), written: *Save a diagnostics
     file…* in Settings › About writes one zip of the last week's logs, `panic.log`, the
     versions, the engines and the settings, cut down so that it holds no document text, key,
     user name or server address, and listed before it is saved; the bug form asks for the
     system and where the copy came from; a Mac's `panic.log` names its frames and Windows'
     are named from the symbols kept with each release; `panic.log` is bounded. To try: a
     forced panic in a packaged build on each system (G14, G15 of the test pass, D4 to D6 of
     the day on a Mac), and the Mac app's size with its symbol table.
   - **Citing and contributing** ([#291](https://github.com/fmadore/Kalamu/issues/291),
     [decision](decisions/2026-11-28-citing-and-contributing.md)), written: `CITATION.cff`
     joins the files that hold the version, checked in CI and at the tag; `CONTRIBUTING.md`,
     a code of conduct and a pull request template. Left, by the maintainer: Zenodo linked,
     then the DOI in its three places.
   - **The installers signed, winget and Homebrew**
     ([#290](https://github.com/fmadore/Kalamu/issues/290),
     [decision](decisions/2026-11-28-windows-signing.md)), decided: SignPath Foundation to
     apply to (Azure's service takes no individual outside the United States and Canada);
     meanwhile the Store comes first in the README, the website and the guide, with winget's
     `msstore` source, and a Homebrew cask is written for a tap. Left, by the maintainer: the
     application, the tap's repository.
   - **Spending** ([#281](https://github.com/fmadore/Kalamu/issues/281),
     [decision](decisions/2026-11-28-spending.md)), a first increment written: a ledger of
     every paid call in the job database, kept after its job or project is deleted, earlier
     jobs' costs brought in when the database is updated; *Settings › Spending* by month,
     provider and project, exported as `.xlsx` and `.csv`, what is not priced counted apart;
     an optional ceiling per job at Start with a default in Settings, which pauses the job
     and outlives a restart; and a pause when a job's cost passes its estimate by half again
     and at least $0.10. A batch already sent is paid when it comes back, even past the
     ceiling. A job's page shows its ceiling under what it has spent until the ceiling is
     reached. A ceiling per month in Settings, written on 1 December: once the month's
     ledger reaches it, every job pauses before its next paid call (`JobHold::Month`). Calls
     in flight counted at their estimates before another is sent, written on 9 December, so
     calls sent together no longer pass a ceiling together
     ([#383](https://github.com/fmadore/Kalamu/issues/383)). Left: a
     ceiling per provider, and the search by meaning and the review's requests stopped by the
     month's. To try: a real priced job paused and resumed, the update of a
     large real database. The job database's layout changes (migration 28, after 27 for a
     kept project): the next release adds its database to the fixtures.
   - **Storage** ([#288](https://github.com/fmadore/Kalamu/issues/288),
     [decision](decisions/2026-11-28-storage.md)), written: *Settings › General › Storage*
     shows the data folder and what each part takes, with what clearing it costs; the data
     folder moved to another disk, copied, checked, and used from the next launch, the old
     one left in place and in use if anything fails (not in the Mac App Store build, which
     says so, and not into a synced folder); a full disk, told by the error's kind, pauses a
     job instead of failing it, and too little room is said before a job sends anything;
     deleted text overwritten in the databases as it goes (`secure_delete`, measured).
     A project file saved or opened is checked first since 1 December (`disk.short`, both
     sizes said). Left: free space checked before a preparation and an export; a button
     to remove the old folder; what a library's pages take (#286) counted. To try: a move
     to a second disk and to a USB disk then unplugged, in the installer and the Store
     package and on a Mac; a full disk during a job.
5. **Benchmarking across the app**
   ([#361](https://github.com/fmadore/Kalamu/issues/361)), the first new feature after 1 to
   4, before the new directions and the research workflows below. The maintainer's own need:
   a project already processed run again, months later, with newer models, and every task's
   new results compared with the earlier ones, to know whether a new batch is worth it: a
   hand read better, more of the people and places found, summaries closer to what was kept,
   fewer articles missed in a table of contents, and at what cost for the whole project.
   Today a comparison lives inside one job, a sample's page alone offers *Compare with
   another model*, corrections belong to the job they were made in, and only text is scored
   against the researcher (analyses get agreement between models only). The idea: a
   benchmark kept with the project, a fixed set of documents with the researcher's corrected
   results frozen as its reference (#47's snapshots), to which any model can be added later,
   the earlier set-up coming from the cache at no cost. In order: *Compare with another
   model* from a finished job or a project's selection, text tasks scored at once against the
   earlier corrections; the benchmark kept, reopened and extended; analyses scored (choices,
   lists such as entities with the dictionary's merges, quotations, and a blind comparison by
   the researcher for summaries and other free text); tables of contents, records and
   screening; translations and workflow runs, and the benchmark exported. To design in a
   decision first, with an architecture checkpoint: it is the first time one job's researcher
   layer is read by another.
   - **Compare with another model, from finished work** (the first increment,
     [decision](decisions/2026-12-09-compare-from-finished-work.md)): written in the engine,
     the store and the shell on 9 December. `Engine::compare_job` makes a comparison from any
     job that read something, on all of its documents or some, with another model or the same
     model asked otherwise, the earlier set-ups copied from the cache (a retired model's
     included, never called again) and only the new one checked and priced
     (`compare_estimate`); `compare_sample` is the same path. The earlier corrections and
     reviewed pages are frozen as the reference (#47's snapshots, linked in a new
     `frozen_references` table that travels in a project file and outlives the earlier job),
     text tasks are scored against it at once, the scores say what they are measured against,
     and `provenance.json` names it. Commands `compare_job`, `compare_estimate` and
     `reviewed_sources`. The interface in the same pull request: *Compare with another model*
     on a finished job's page and a project's selection (offered when one job read the
     documents' texts, otherwise dimmed and saying why, `selection_comparison`), one dialog with
     a sample's page; the model, then the prompt and thinking under *Other settings*; the
     documents corrected or reviewed by default, or every one; the new model's price, the
     earlier results at no cost, a retired model and pages to read again said before *Start*;
     the scores' reference said on the job's page, each document's scores and the review's foot.
     The schema changes: the next release adds its database to the fixtures. Left of #361:
     the benchmark kept with the project, the reference as a witness in the review (2);
     analyses scored (3); tables of contents, records and screening (4); translations,
     workflow runs and the benchmark exported (5).
6. **Ollama, dependable and then a first-class way to work**, after benchmarking and
   before the directions below. The first increment of a server of the researcher's own
   ([#283](https://github.com/fmadore/Kalamu/issues/283), see *Done*) has never met a real
   server, and a review of it against Ollama's API on 6 December found what the first runs
   are likely to meet and what Ollama offers that Kalamu leaves unused. Kept from the first
   increment as it is: Ollama at its own `/api/chat`, a text too long refused rather than
   cut, each task earned in a trial, the form asked as a schema, what leaves the computer
   decided by the address, models at ollama.com refused. In order:
   - **tried on a real server first**
     ([#367](https://github.com/fmadore/Kalamu/issues/367)): run on the maintainer's
     Windows PC on 9 December, the three points settled and the fixtures replaced by real
     answers; on the processor alone a page took 80 s and one at 300 dpi looped for 14
     minutes, with `gemma3:4b` at 3.1 GB for a 32 768-token context. Two of the points it
     left were settled the same day (see *Done*): a model on this computer given no price has
     nothing to pay ([#412](https://github.com/fmadore/Kalamu/issues/412)), and a page cut
     off is read again when *Longest answer* is raised
     ([#413](https://github.com/fmadore/Kalamu/issues/413)). Left: a Mac and a server across
     a network;
   - **dependable**: discovery reads what each model can do, `think` is sent only to a
     model that thinks, models that cannot answer (embeddings, speech) are not offered for
     work, and a model that only reads pages can pass its trial
     ([#368](https://github.com/fmadore/Kalamu/issues/368), written on 9 December, see
     *Done*); answers streamed, so a stop
     stops the server's work and silence rather than 15 minutes ends a request, and no
     proxy for a server on this computer
     ([#369](https://github.com/fmadore/Kalamu/issues/369), written on 9 December, see
     *Done*); an answer that repeats itself stopped rather than run to the longest answer
     ([#411](https://github.com/fmadore/Kalamu/issues/411), written on 9 December); a
     picture's marker echoed at an answer's edges left out
     ([#410](https://github.com/fmadore/Kalamu/issues/410), written on 9 December); a context
     and pictures that
     fit the machine's memory: a small context for the trial, a safer *Reads up to*
     suggested, a largest side for the pictures sent
     ([#370](https://github.com/fmadore/Kalamu/issues/370), written on 9 December, see
     *Done*);
   - **first-class**: reasoning levels for the models that think, with the engine's second
     try at more thought ([#371](https://github.com/fmadore/Kalamu/issues/371), written on
     10 December, see *Done*); the exact
     model in provenance (digest, quantisation, Ollama's version) with provenance per
     piece, a model changed on the server said, temperature and seed decided
     ([#372](https://github.com/fmadore/Kalamu/issues/372), written on 10 December, see
     *Done*), which benchmarking's
     comparisons of models rest on; embedding models through `/api/embed` for the search by
     meaning and the map ([#373](https://github.com/fmadore/Kalamu/issues/373), written on
     10 December, see *Done*; its answers written from Ollama's documentation, to be recorded
     at the next run by hand);
   - **without a terminal**: Ollama found on this computer and added in one click, then a
     suggested model downloaded from Kalamu, on this computer only
     ([#374](https://github.com/fmadore/Kalamu/issues/374), written on 10 December, see
     *Done*; its downloads written from Ollama's documentation, to be recorded at the next run
     by hand); why a model is slow
     (`/api/ps`), how long a page takes, a model kept loaded through a job and set-ups not
     alternating between two models
     ([#375](https://github.com/fmadore/Kalamu/issues/375), written on 10 December, see
     *Done*; `/api/ps` written from Ollama's documentation, to be recorded at the next run by
     hand; a workflow's steps on one server still run side by side).

   Left out on purpose: removing a model from Kalamu (`/api/delete`), a context that
   changes from page to page (the model is loaded again each time), recordings through
   Ollama (see [#310](https://github.com/fmadore/Kalamu/issues/310)), and Ollama's models at
   ollama.com, which stay refused until they are a company's service asked with its own
   consent.
7. **New directions, each designed in a decision first**, taken up among the research
   workflows below in this order. The first, a server of the researcher's own
   ([#283](https://github.com/fmadore/Kalamu/issues/283)), is written and continues as
   item 6; then:
   - **A digitised volume read from a library's IIIF manifest**
     ([#286](https://github.com/fmadore/Kalamu/issues/286),
     [decision](decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)), a first
     increment written on 28 November: *Add from a digital library (IIIF)* in New job and in a
     project reads a manifest (Presentation 2 and 3, a collection of volumes), shows its
     rights before anything is fetched, lists the pages with their labels and thumbnails,
     and fetches all or a range into the data folder as one ordered document, a few
     requests at a time, resumable, the manifest and each canvas in provenance; the
     manifest's description is offered to the source description. Only `https` addresses on
     public hosts are asked. No request has reached a real library: Gallica's, the
     Bodleian's and the Internet Archive's ways are written from their documentation, and a
     volume read by hand from two libraries is owed. Left: regions with the library's
     coordinates (with #84), a library's ranges, a single page keeping its origin;
   - an export for qualitative analysis software, REFI-QDA ([#285](https://github.com/fmadore/Kalamu/issues/285)), which follows
     interview analysis ([#38](https://github.com/fmadore/Kalamu/issues/38)), a first
     increment written on 1 December ([decision](decisions/2026-12-01-refi-qda-export.md)):
     an analysis job that quotes the text saved as a `.qdpx` from its page, each quotation a
     coded passage under one code named for the analysis, marked as the model's (checked or
     not) or the researcher's; checked against the standard's schema. Owed, by hand: the
     file (`crates/export/golden/interviews.qdpx`) opened in two of NVivo, MAXQDA and
     ATLAS.ti, before the store listing names it. Left: a project's analyses in one file,
     speakers as cases, tags as sets, the recording as a source.

**First, 1.10.0 tried and tagged** (tagged on 22 November 2026 and live in the Store; what
this paragraph leaves is the day on a Mac and the live runs not yet made, and 1.10.1, which
carries the fixes of 23 November, see *Status*). 1.9.0 was published on GitHub without its test pass, and
the plain-first round and the research workflows of 20 November joined `main` after it, so the
pass runs on `v1.10.0-rc1`, which holds both, and 1.10.0 is the next Store update. No new
feature goes into 1.10.0. Its
[test pass on Windows](windows-test-pass.md) on the packaged `v1.10.0-rc1`, Parts C and F with
real keys above all (an hour's interview analysed, the search by meaning's preparation and
its bill, a region read again, a passage corrected, a batch's files deleted at each provider
and Gemini's batch through a file), and its [day on a rented Mac](mac-test-day.md), where
nothing written since 1.6.0 has run. #148 and #144 close with them.

**Then, plain first: what stops a researcher new to computing** (in 1.10.0, from the
[review of 20 November](decisions/2026-11-20-review-for-researchers-new-to-computing.md)).
Small, and each one meets a colleague on their first day:

- **The first launch and a start without a key**
  ([#208](https://github.com/fmadore/Kalamu/issues/208)): Settings opened at launch only when
  there is neither a key nor a model on the computer (today a researcher who works offline is
  sent to *API keys* at every launch), a welcome there that offers both ways in, and the
  sidebar's line counting every offline engine, where it names Whisper alone.
- **Tables that open in Excel by double-click**
  ([#209](https://github.com/fmadore/Kalamu/issues/209)): an `.xlsx` beside the `.csv`, which
  Excel set to French or German shows in one column; and `corrected` per row in a records
  export. Both were "to decide" after the test pass of 17 November: decided.
- **The default prompts' fields in the interface language**
  ([#210](https://github.com/fmadore/Kalamu/issues/210)): *Summary*, *Themes*, *Research
  question* and the choices of the default analyses, contents and records, shown in French
  when the interface is; nothing stored changes.
- **The guide reached from the app, and in French**
  ([#211](https://github.com/fmadore/Kalamu/issues/211)): nothing in the app opens it today.
- **A first project that does not look like a cockpit**
  ([#212](https://github.com/fmadore/Kalamu/issues/212)): in an empty project, what to do
  first and what fills itself.

All five were written on 20 November, by agents in worktrees gathered on one branch, and none
is in 1.9.0; all are in 1.10.0 ([xlsx and `corrected` per row](decisions/2026-11-20-xlsx-tables-corrected-per-row.md),
[default fields](decisions/2026-11-20-default-fields-interface-language.md)). Still to do: the
`.xlsx` opened by double-click in an Excel set to French and on a Mac (step E2 of the test
pass); the French guide's first build on GitHub Pages, whose layout now serves two languages
and was not built locally; the welcome, the empty project and the French fields seen in the
packaged app, in WebKit on a Mac, and by one or two colleagues who have never used Kalamu.
Left of #210: a choice searched in the review by its French word, and exports' headings,
which stay as stored. Left of #212: *To check*'s boxes at zero in an empty project.

**The model, then the prompt, as two steps of New job**
([decision](decisions/2026-12-02-new-job-prompt-as-its-own-step.md)), written on 2 December
after a colleague's first sessions: he had missed the prompt several times, one of four lists
of the same size in one card, and could not find his way back to the form after changing it.
New job now asks for the model first, since some take no prompt, then for the prompt in a
step of its own: the task's prompts as visible choices with what each does (a list past ten),
a link that opens Prompts on the chosen one, and *Back to New job* there, the form as it was
left, files included. A comparison chooses once for every model, or for each. What a form
left at its defaults sends is unchanged, held by a test. Tested in Chromium and WebKit, not
in the packaged app, and not yet seen by the colleague. Left: a prompt written or duplicated
in Prompts chosen by itself on coming back; Back in the other screens reached from a form.
The guide's and the stores' screenshots of New job are to retake.

Items 1 and 2 are done in code: what they leave is to be tried by hand, gathered here, and
none of it waits on the others.

The second [test pass on Windows](windows-test-pass.md) and the second
[day on a rented Mac](mac-test-day.md) gather every line below as numbered steps, for Claude
to run on the computer itself.

- **In the packaged app on Windows**: tried on 17 November with `v1.8.0-rc1`
  ([results](windows-test-pass.md#results)). What it found is fixed (estimated lines in Mistral
  OCR's blocks, a records analysis's estimate, New job's records diagram and `.csv`, Escape in
  the language pickers, the in-use badge, the set-aside note, "om." for an empty reading).
  Still to try: a transcription from an accented data folder; Narrator; the notification and
  its icon while the window is hidden; the offline engines on a PC with a graphics processor;
  a register; Part F's live runs. Decided on 20 November: `corrected` per row in a records
  export, and an `.xlsx` for the tables, which French Excel opens in columns
  ([#209](https://github.com/fmadore/Kalamu/issues/209)).
- **On a Mac** (with item 3): all of the above in WebKit, Tab with the system's keyboard
  navigation on and off, VoiceOver, the symbols of `panic.log`, the programs Kalamu starts
  after a crash or a Force Quit, and the folders out of reach shown at launch in the Mac App
  Store build.
- **Written on 15 November**
  ([decision](decisions/2026-11-15-records-regions-batch-files.md)), to try on both systems:
  the launch now that Kalamu's setup makes the window, and its message when the webview cannot
  be made (on Windows, with `WEBVIEW2_BROWSER_EXECUTABLE_FOLDER` set to a folder that does not
  exist); an answer stopped by a provider's filter saying so. Escape in the language pickers,
  Home and End in a name's menu and an empty reading's spaces are done too.
- **What 15 November added**: the text regions on real Tesseract and Mistral OCR pages, with a
  trackpad and a screen reader; a records job on a real directory and register.
- **Interview analysis, first slice**
  ([decision](decisions/2026-11-19-interview-analysis-design.md)), to try on both systems
  and with live providers, which no run has done: an hour's interview analysed by each
  provider's default model and by a model on the computer, how many quotations each gives
  that are not in the transcript, and whether the themes are of use; a transcript in a
  language written from right to left; a quotation played from a recording cut into pieces;
  the one box and one button tried by someone who has never used the app; and a transcript
  over an hour with a model on the computer, which the dialog now says is too long before
  Start (the catalogue's `max_input_tokens`, measured on the numbered text; the engine refuses
  such a job when it is created).
- **What the evening of 18 November added**
  ([decision](decisions/2026-11-18-drawn-regions-region-read-again.md)), to try on both
  systems: a region drawn, moved and resized with a mouse, a trackpad, a touch screen and the
  keyboard alone, with Narrator and VoiceOver and in forced colours; a region read again by
  each provider and by Tesseract, its cost against the estimate; the regions on a page of
  thousands of words while one is moved; and all of it by someone who has never used the
  app, which is who it must stay plain for.

1. **What the [review of 9 November](decisions/2026-11-09-review.md) found.** Fixed at once,
   each with a test: structured answers cut off at the output limit sent once instead of four
   times; batches that can no longer be read given up on; `Retry-After` bounded; answers stopped
   early marked as cut off; a recording's plan recorded whole; a format that cannot be written
   reported; an unsaved correction, prompt or workflow asked about before it is left; New job's
   form kept across Settings; the review in a short window; an estimate, evidence or search
   overtaken by an older answer; a description lost to a tag; folders dropped on a project;
   dialogs that hold the shortcuts; the job page's errors in a row of their own. macOS 14 is the
   minimum. Still to check: these on Windows and in WebKit, since the shell and `offline` do not
   build where the review ran, and the cut-off message for an analysis stopped by a filter
   rather than the limit. A [second round on 10 November](decisions/2026-11-10-second-round.md)
   took up part of what was left: FFmpeg stopped by a pause and by a watchdog, 1-bit, palette and
   CMYK TIFF pages, a source's failure kept across a restart; exports that read only their
   source's rows (a 2,000-page job's files written in 3.6 s where it took 55), costs read from
   an index, a result cache the engine can prune; the readings, an analysis's names and a zoomed
   scan reached from the keyboard, controls' edges at 3:1, failures that stay and are read out;
   Back, remembered filters, panes and rotation, Ctrl F on the tables, a shortcut overview, a
   drop target that shows, undo for two removals; the screens opened in Chromium in CI, the app
   linked on every system, a weekly audit. Left, in this order:
   - **The shell** ([#148](https://github.com/fmadore/Kalamu/issues/148)). Done on
     [10 November](decisions/2026-11-10-shell.md), first compiled by CI: a start-up that cannot
     open its folders, its job database (a newer version's is now refused by the store) or its
     libraries says why in a native message, in English or French, naming the logs folder, and
     ends; unreadable settings moved aside and said once; the keychain read off the window's
     thread, a failed read no longer kept as a missing key; an exported record's Markdown never
     replacing a file of the researcher's; FFmpeg and llama.cpp chosen by an environment
     variable in development builds only; a month of logs; *Clear unused results* in Settings
     ([#143](https://github.com/fmadore/Kalamu/issues/143)); and the installer's and disk
     image's copies told of a newer release from the model list. The
     [fourth round](decisions/2026-11-10-fourth-round.md) moved the tray, the taskbar and the
     notification to the shell, which follows the engine's own events. The
     [fifth round](decisions/2026-11-11-fifth-round.md) weighed Tauri's signed updater and left
     it (a new request at each launch, a signing secret, and nothing the Store copies may use).
     A launch that fails before setup (a webview that cannot be made) has its message since
     15 November. Left: the symbols of `panic.log` on a Mac, and all of it tried on a real Windows PC and Mac, with the
     window hidden for a whole job.
   - **The offline engines** ([#144](https://github.com/fmadore/Kalamu/issues/144)). Done
     ([decision](decisions/2026-11-10-offline-robustness.md)), built and tested on Linux: llama.cpp's
     runs on `media`'s stoppable runner, ended after ten minutes of silence, its version bounded;
     a graphics processor given up only when the processor answers what failed on it, at once
     when it hangs; model downloads that continue where they stopped and check the drive's free
     space first; the Whisper helper's device listing no longer stalled by its own diagnostics;
     a failed engine's last diagnostic lines in the log; page images and texts in a folder of
     the app's own, emptied at start-up. Still to check on a PC with a graphics processor and on
     a Mac, where CI is the first to build the shell's one-line part. The
     [fourth round](decisions/2026-11-10-fourth-round.md) added: the programs the app starts
     ended with it (a Job Object on Windows, however the app ends; on a Mac when it quits by its
     own ways), a stopped download's progress in Settings, and FFmpeg's build list with the
     decoders of 24- and 32-bit AIFF, built on 13 November, checked on each architecture and
     pinned as `ffmpeg-9.0.2-2` for 1.7.0, with `.aiff` and `.aif` in the file picker. Left: on
     a Mac, the programs after a crash or a Force Quit.
   - **The release pipeline** ([#145](https://github.com/fmadore/Kalamu/issues/145), closed).
     Done ([decision](decisions/2026-11-10-fourth-round.md)): signing secrets only in the job
     that notarises, which compiles nothing; one Windows build per architecture for both
     packages; a packaging dry run on pull requests that touch the packaging; checksums and an
     attestation with every release; every action pinned by commit; interaction tests in
     Chromium and WebKit, and the screens opened in French. The dry run passed on `main`, and
     v1.6.0 was the first tag it built: its first run failed on the ARM64 lane's path to
     Whisper's Vulkan helper, fixed in #163, and the second published every asset with
     `SHA256SUMS`.
   - **Large jobs, the rest** ([#143](https://github.com/fmadore/Kalamu/issues/143), closed). Done
     ([decision](decisions/2026-11-10-fourth-round.md)): the long tables drawn 200 rows at a
     time, a running job's page reading counts instead of every piece, thumbnails drawn small
     by the app and one pdf.js worker; economy batches of at most 48 MiB, their body written
     once (213 MiB above the input before, 46 after), an upload given time for its size. The
     [third round](decisions/2026-11-11-large-jobs-third.md) had the store count a job's
     progress from an index of its own, added *Files with failures* to a job's page so failed
     files are reached however far down they sit, and removed the unused `job_pieces`. The
     [export names round](decisions/2026-11-11-export-names.md) worked out a job's file names
     once per run, in one pass (7.7 s down to 7 ms at 5,000 sources), stopped asking after the
     folder for every file, and raised the benchmark to the issue's 5,000 sources. What remains
     of writing a source's files is Windows making and renaming eight small files: the
     benchmark run alone on a quiet machine found the disk decides it, at 12 to 17 ms a source
     (recorded in the decision). A
     correction no longer writes its source's files on the spot: they are marked out of date
     with it and written a few seconds after the last save, before they are listed or
     exported, at quit and at the next launch (a save in a 300-page PDF went from 84 ms to
     under 0.1 ms); still to try on Windows and a Mac, where CI is the first to build the
     shell's part. Two smaller costs are left without an issue of their own: listing a job's
     files checks each one on the disk (2 s for 40,000), and the job list parses each job's
     record.
   - **A model's abilities in the catalogue**
     ([#147](https://github.com/fmadore/Kalamu/issues/147), closed). Done
     ([decision](decisions/2026-11-10-model-abilities.md)): Claude's fallback, OpenAI's speakers
     and Gemini's speech request follow the catalogue, Mistral guesses no level from a name, and
     a prompt says its pages are dense; cache keys unchanged, every test passing on CI.
   - **Keyboard and interface, the rest**
     ([#146](https://github.com/fmadore/Kalamu/issues/146),
     [#149](https://github.com/fmadore/Kalamu/issues/149), both closed). Done
     ([decision](decisions/2026-11-10-fourth-round.md)): a recording's transcript shown once,
     the passage heard marked in it and kept in view; the marks of a project's Results column
     reached from the keyboard; several jobs linked or deleted, and a name renamed across
     set-ups, each in one command and one transaction. A
     [fifth round](decisions/2026-11-11-fifth-round.md) checked every bullet of both issues
     against the code and found them done; their acceptance is now proved with the keyboard in
     Chromium and WebKit (a text page reviewed through its readings, an analysis's names renamed
     and removed, a failure that stays, Back to where a review was opened from, Ctrl F, the
     remembered choices, a window of 640 × 560), and the focus no longer falls to nothing when
     a failure is dismissed or the release line hidden. Left, with the first run on a Mac
     (item 3): all of it tried in WebKit on a Mac, where Tab skips buttons unless the system's
     keyboard navigation is on, and with VoiceOver and Narrator.
   - CSV cells that begin with `=`, `+`, `-` or `@` (a telephone number, a list item) were read
     as formulas by a spreadsheet. Done ([decision](decisions/2026-11-10-fourth-round.md)): they
     are written with an apostrophe before them, numbers excepted, in every table but an export
     profile's, which another tool imports. Still to look at in a real spreadsheet.
2. **What the [8 November checkpoint](decisions/2026-11-08-checkpoint.md) left.** The
   checkpoint after 1.5.0 folded the duplication the 4 November one listed (one UTC date in
   core, every CSV through the `export` crate, one batch file reader, the engine's and the
   offline engines' locks and idle sweepers, one write-then-rename in the app), moved the
   descriptions export off the window's thread, split `catalog` and Whisper's audio windows,
   and shared the interface's pickers, path names, players' clock and start-up questions; a
   drop listener left registered after a screen closed was fixed. A
   [round on 14 November](decisions/2026-11-14-checkpoint-leftovers.md) took up the nine things
   it listed: the file pickers' extensions sent from Rust, in one table the engine reads too
   (correcting and translating a text now offer `.csv`, and a dropped `.xlsx`, which was never
   read, is refused when dropped); FFmpeg's, llama.cpp's and the Whisper helper's shared
   helpers; one helper for the tests that write files for the interface; `timed_lines` in core;
   `tauri.ts`, `mock.ts`, `vision.rs`, `llm.rs` and `llama.rs` split; and one sort order for the
   reader, in the interface language. A
   [second round on 15 November](decisions/2026-11-15-checkpoint-rest.md) took up the rest: New
   job, the review, a project and a job's set-ups split into smaller files; twelve more screens'
   commands through `Action`, one `ContextMenu` and one `FindBox` for the two language pickers;
   Tesseract's engines pooled, their language data deleted at once, and the resolution a PDF
   page was drawn at recorded and used by ALTO; and Whisper's voice detection from an accented
   data folder on Windows. Left: from 4 November, the folders out of reach shown at launch (the
   Mac App Store build's, with item 3); a transcription from an accented folder tried in the
   packaged app. What the round saw and left (an empty reading's spaces, Escape in the
   language pickers, Home and End in a name's menu) was done on 15 November.
3. **A first run on a real Mac, the rest.** Before 1.6.0 the sandboxed Mac App Store build was
   opened on one Mac with Apple Silicon (macOS 26): the application menu, ⌘, and ⌘Q, and the
   menu-bar icon were tried and fixed there (#160), and the jobs of the App Store screenshots run
   ([decision](decisions/2026-11-02-macos.md)). Not yet written down as tried: the disk image
   through Gatekeeper, the Keychain's prompts, the Dock, YouTube's player in WKWebView, a Whisper
   job, the interface in WebKit at the sizes CI does not try, Tab and VoiceOver (item 1), and
   what 1.7.0 adds.
4. **Economy mode's loose ends**, a shipped feature: reading OpenAI's batch answers in a live run
   (on 3 November it had answered none after 35 minutes); a live run of the deleting of a
   batch's files, done on 15 November, which must show whether Mistral names its inline
   requests' file (951 KB for two pages) among the job's; a live run of the deleting of a Claude
   batch, done on 17 November; a live run of a Gemini batch through a JSON Lines file, done on
   18 November from Google's documentation alone, which must show whether Google lets its
   answers' file be deleted and whether the batch names its input file; the Gemini batch
   itself deleted at Google, as Claude's is; then several
   pages per call in economy mode, and Voxtral transcription in batches once its format is
   documented ([live runs](decisions/2026-11-03-live-runs.md)).
5. **Source-linked review, what is left of
   [#84](https://github.com/fmadore/Kalamu/issues/84)**, the first two steps being done (the
   second on 18 November: stable region identities with their granularity and origin, regions
   drawn or adjusted by the researcher in a layer of their own, a region read again by a
   model, and the researcher's regions in the analysis, contents and records reviews;
   [decision](decisions/2026-11-18-drawn-regions-region-read-again.md); the researcher's
   boxes and regions in ALTO, PAGE XML and the searchable PDF since the
   [checkpoint that followed](decisions/2026-11-18-checkpoint-requests-exports.md)). Left:
   the review drawing a moved block's estimated lines within its new box, as the exports do;
   the reading's identifier in the XML files; an answer of an analysis, an entry of a table of contents or a row of records tied to the
   regions it was read from (with item 6 and #47); a drawn region kept with the document
   across jobs rather than with one job; and the third step, imported ALTO and PAGE XML and a model's text aligned to OCR positions.
6. **Records, the second increment ([#171](https://github.com/fmadore/Kalamu/issues/171))**,
   the first being done: entries that run over a page (with #54), where each row sits (with
   item 5), rows across a project, a cut-off page read again in halves, error rates by row, and the
   text formats, which show only each page's first column.
   Before it, a records job on real directories and registers, and one in economy mode.
7. **What is left of the research workflows**, below.

### What is left of the research workflows

The [review of 20 November](decisions/2026-11-20-review-for-researchers-new-to-computing.md)
put four of them first, for what they give a historian, a sociologist or an anthropologist:

1. **Interview analysis, the second slice**
   ([#38](https://github.com/fmadore/Kalamu/issues/38)): windows of turns and a
   consolidation, since an interview runs from an hour and a quarter to two and a half and a
   model on the computer stops near an hour; the researcher's own themes or interview guide
   given before the run; a quotation added by the researcher from a passage of the
   transcript.
2. **Research-question screening** ([#51](https://github.com/fmadore/Kalamu/issues/51)):
   which of 400 pages or 150 articles speak of the question, why, and with which passage.
   The field that cites the text and its check, built for #38, are its foundation.
3. **Photographs from the archive**: persistent image preparation
   ([#53](https://github.com/fmadore/Kalamu/issues/53): turn, crop, move a spread's fold), an
   analysis of a document made of photographs
   ([#52](https://github.com/fmadore/Kalamu/issues/52)), and duplicate or blurred
   photographs flagged before a job is sent
   ([#216](https://github.com/fmadore/Kalamu/issues/216)). Of #53, a first increment written
   on 2 December ([decision](decisions/2026-12-02-image-preparation-kept.md)): *Turn or
   crop…* on an image's row in New job turns a page by quarter turns, cuts its edges and
   moves where two pages meet; the preparation is kept for the photograph, which is never
   changed, and frozen in each job; only the pages changed are read again; the exports put
   regions back on the photograph. Tested on Windows and in Chromium and WebKit, on no real
   photograph from a reading room and with no real model. The job database's layout changes
   (migration 30). Since 10 December, the page shown's preparation can be given to every
   other photo in New job's list, or to a range of a document's pages, at once, and *Undo*
   puts each page back. Left: a PDF's pages; a fold moved from the review; straightening by
   hand, then automatic crop and deskew (the preparations in a project file and the input
   checks made on the page as prepared were written on 12 December). Since 10 December, every dialog and menu gives the
   focus back to the button clicked in WebKit, not only *Turn or crop…*.
4. **Entries that run over a page and the neighbouring pages' context**
   ([#171](https://github.com/fmadore/Kalamu/issues/171),
   [#54](https://github.com/fmadore/Kalamu/issues/54)): "the 14th of the said month" read
   with the page before it, what is written told apart from what is inferred. A first
   increment written on 2 December
   ([decision](decisions/2026-12-02-neighbouring-pages-context.md)): *Read each page with
   the page before*, for records, off until asked for. Each page is sent with the last entry
   read on the page before; a continued entry is marked, and a value inferred is kept beside
   what is written with the words it rests on, found in the entry sent or the page's other
   rows. A document's pages are read in order, each keyed by what it was sent with, and
   never batched. Tested against recorded answers of the four providers; no real model has
   read a register this way, so what it gains and what errors it carries from page to page
   are not measured. Left: a continued entry joined into one row in the exports; the page
   after and the page's image as context; the researcher's corrected rows as context;
   headings; normalised values and ranges; economy mode; other tasks; and a sample spread
   through a document, whose pages a full run reads again.

Of these, written on 20 November by agents in worktrees gathered on one branch, and none yet
tried with a real model, on a real Mac or on real photographs:

- **#38, the second slice, whole**: a transcript too long for its model is read in parts of
  whole turns and brought together by one more request that names the parts' quotations by
  number, so every quotation is still the transcript's words; a part not read is named and
  read again alone; the researcher's themes or guide under *More choices*, each theme saying
  where it comes from; a quotation added from a passage selected in the transcript
  ([decision](decisions/2026-11-20-interview-windows-guide-themes.md)). To try: a
  two-hour interview with a cloud model and with one on the computer, the share of the
  model's limit a part takes (seven tenths) and the two turns repeated.
- **#51, a first increment**: one dialog and one box from a selection of a project's
  documents; relevance, a reason and up to three passages found word for word with their
  page; the table filtered by any analysis's answer, kept or set aside as tags, exported as a
  workbook and CSV ([decision](decisions/2026-11-20-research-question-screening.md)).
  What it left (a document too long for the model, the question asked of the next documents,
  the answer shown in the table's rows) the second increment below does.
- **#216**: New job compares its photographs on the computer and says which show the same
  page twice and which are blurred, the sharper one suggested, nothing left out unless the
  researcher chooses
  ([decision](decisions/2026-11-20-duplicate-and-blurred-photographs.md)). Its thresholds
  were set on retakes made from two sample pages: a real batch from a reading room decides
  whether they hold. About a minute for 300 photographs, read again whole when some are
  added.

A second round the same day, gathered the same way and as little tried:

- **#51, a second increment**: a long document is read in parts as a long interview is, told
  of passages and pages, and one a model cannot read even so is left out and named while the
  others are read; with an answer filter on, each row shows its answer, reason and passages,
  with Keep and Set aside; the question is asked again of the documents added since, which
  alone are paid
  ([decision](decisions/2026-11-20-screening-long-documents-rows-question.md)). Since 10
  December, New job asks for the question under the screening prompt, one for every model
  compared, and Start waits for it; and a document read again since it was asked (another
  reading preferred) is offered again with the new ones. To try: whether a real model
  follows the prompt's rule for a document read in parts (relevant if any part is).
- **#215**: New job offers, for an extraction of a document of more than 15 pages, to try
  three pages spread through it, alone or with two models; the sample's page runs the rest
  with either model, the sample's pages taken from the cache, or compares another model on
  the same pages ([decision](decisions/2026-11-20-sample-first.md)). Left: a folder of
  separate images, economy mode with a sample. Since 10 December the diagram numbers the pages
  the sample reads, as the estimate gives them.
- **#213, a first increment**: a project saved as one `.kalamu` file (SQLite, this project's
  rows only, the original files only when chosen, never a key) and opened on any computer
  as a new project beside the others ([decision](decisions/2026-11-20-project-file.md)).
  Pointing a project opened without its originals at the files on the new computer was
  written on 12 December (*Find the files…*). Left: merging a colleague's corrections, workflow runs, a file association. To try before
  anything else: a real file carried from Windows to a Mac and back. *Check a project file…*
  ([#246](https://github.com/fmadore/Kalamu/issues/246)) is written: it reads a file without
  opening it, checks each carried file's fingerprint, and names the frozen texts missing, the
  documents to find again and the originals renamed on this system; a saved file is checked
  so before it takes its name ([decision](decisions/2026-11-24-check-project-file.md)); not
  yet tried on a file carried between Windows and a Mac.

Beside them, new from that review and each to be designed in a decision first:

- **Assisted pseudonymisation** ([#214](https://github.com/fmadore/Kalamu/issues/214),
  [decision](decisions/2026-12-02-assisted-pseudonymisation.md)), a first increment written
  on 2 December: replacements set on the dictionary's entries behind *Pseudonyms*, typed or
  suggested by rule; a document's pseudonymised copy made from its corrected text each time
  it is shown, every replacement listed, marked and left as written one by one, exported as
  plain text; the replacement table kept in the job database only and saved on its own; the
  screens saying what replacement cannot promise. Tested on Windows and in Chromium, not in
  the packaged app, and by no one who has never used Kalamu. The job database's layout
  changes (migration 29): the next release adds its database to the fixtures. Left: the copy
  as a new job's input, sent to a cloud model that never sees the names, with the kept
  project's lock following it; the table in a
  project file on choice; other export formats; replacements proposed by a model; and
  `DictionaryView.svelte`, past 500 lines, to split.
- **References from Zotero** ([#217](https://github.com/fmadore/Kalamu/issues/217),
  [decision](decisions/2026-12-02-references-from-a-bibliography-file.md)), a first increment
  written on 2 December: *Fill descriptions from Zotero*, on a project's page, reads a BibTeX
  or CSL JSON file, matches each reference to a document by its attachment's file name or by
  title, and shows every match and what it fills before anything is written; a part the
  researcher wrote is kept, and the fill is undone while the dialog is open. A file only, no
  account, nothing sent. The fixtures are written by hand from Zotero's export translators:
  no file exported by a real Zotero has been read, and that is owed before the store listing
  names it. Tested on Windows and in Chromium. Left: the reference kept whole with its
  citation key in the exports, so an analysis table joins back to Zotero (a column and a
  migration); replacing a part the researcher wrote, part by part; choosing among
  several references for one document; the project's shared parts filled.

The rest, as it stood:

- **Analysing corrected text, what is left of
  [#47](https://github.com/fmadore/Kalamu/issues/47)**: frozen structured results (an
  analysis's corrected answers, a table of contents' entries), a snapshot of only the reviewed
  pieces, and a retention policy for snapshot files
  ([decision](decisions/2026-10-31-reviewed-text-snapshots.md)).
- **Items, what is left of [#50](https://github.com/fmadore/Kalamu/issues/50)**: finer
  boundaries than the page (a column, a passage of text) for articles that share a page; the
  numbers printed on the pages beside the file's own; an item's text taken from an extraction of
  the whole issue rather than read again; items as a project's documents and as rows of the
  descriptions export (from [#55](https://github.com/fmadore/Kalamu/issues/55)); importing an
  exported list back; a large issue's pages combined in bounded groups rather than in one
  request. Items of a multi-page image, and of a document of images
  ([#52](https://github.com/fmadore/Kalamu/issues/52)), can be made but not yet read on their
  own.
- **Ordered image documents, what is left of
  [#52](https://github.com/fmadore/Kalamu/issues/52)**: reordering, adding or removing pages of a job already made;
  an analysis of such a document (several images in one request); a document of images added to
  a project as such before any job reads it; several pages of images sent in one call; and the
  second increment, existing transcriptions paired with their scans by name and reviewed
  without another reading
  ([decision](decisions/2026-11-11-ordered-image-documents.md)).
- **Project dictionary, what is left of
  [#48](https://github.com/fmadore/Kalamu/issues/48)**: a live run of proposed merges with
  each provider, on a field of a few hundred rows, and on one too long for one request, to
  see what a model makes of the groups of names far apart in the alphabet, done on
  18 November (the cap of ten rows to a key, and people who share a surname); a shortened forename, which the
  groups of names alike leave out; import with conflicts previewed; an
  accepted dictionary versioned and given to later analyses as a fingerprinted input (with
  #49); and telling apart two people who share a spelling, which needs mentions anchored in
  the text (#47).
- **What to check, what is left of [#85](https://github.com/fmadore/Kalamu/issues/85)**:
  optional field rules with their version; invalid evidence anchors, which wait for answers
  that quote their evidence (an answer holds a value and a reason today, nothing placed in
  the text: with [#47](https://github.com/fmadore/Kalamu/issues/47)). The sample, the items
  kept aside and the manifest, done on 17 November, and the results set aside kept with the
  project and the seed typed by hand, done on 18 November, are still to try in the packaged
  app.
- **Workflows, what is left of [#49](https://github.com/fmadore/Kalamu/issues/49)**: steps
  that read several inputs (the text and an accepted dictionary, with #48), project-level
  steps, an export step that gathers results across steps, the whole run's estimate computed
  in the engine, and restarting a run from a step after the definition changed; a new run
  that keeps the corrections made in the last one, whose steps after a review are otherwise
  read again from uncorrected text; several jobs' or documents' texts sent into one new round
  together, from a project's selection. A live run of a two-step workflow, and one in economy
  mode across a restart. Try *Then* and the examples with one or two colleagues before going
  further.
- **Translation, what is left of [#167](https://github.com/fmadore/Kalamu/issues/167)**:
  a project glossary (term and translation) from the dictionary; models trained to translate,
  offline. A live run with each provider, and one of a transcript translated with its times,
  which no real model has yet answered line by line; such passages in a batch, which economy
  mode sends at once for now, at the full price where the estimate counts half; the times of a
  transcript corrected in the review, which a segment-based reading loses.
- **Project search, the rest**: the one-time preparation after updating tried on a large real
  project; German's ODER when the interface has German.
- **Ask a project a question** ([#323](https://github.com/fmadore/Kalamu/issues/323),
  [decision](decisions/2026-12-02-ask-a-project-a-question.md)), a first increment written on
  2 December: under a search by meaning's results, *Write an answer from these passages*
  sends the question and the 12 closest passages to a model that analyses text; each
  sentence cites its passages, each quotation is checked word for word, an unchecked sentence
  is shown apart, and "the passages do not answer" is an answer; consented to, cached, in the
  spending ledger, refused for a kept project. Tested against recorded answers of the four
  providers, in Chromium only; no real model has answered, and the issue's evaluation set is
  owed before the store listing names it. Left: answers kept with the project, listed,
  exported and marked out of date after a correction; passages from the search by words; the
  researcher's correction of an answer; a choice of the passages sent.
- **Archival metadata**: [#55](https://github.com/fmadore/Kalamu/issues/55) is closed;
  normalised and inferred values beside the literal ones moved to
  [#54](https://github.com/fmadore/Kalamu/issues/54), item-level rows to #50.

### Live runs still to do

The runs of 3 November, their costs against the estimates and what they changed are in the
[decision](decisions/2026-11-03-live-runs.md). Still to run: offline Whisper, and a full
Tesseract job with networking off; GLM 5.4, which replaced GLM 5.3, through a whole job and a batch (GLM 5.3
Flash ran one); GPT-6.1
Terra on handwriting and older print before it is considered as OpenAI's default; GPT-6.2 Sol
and Astra on real pages, which no run has yet read; Gemini 4 Neon against Hydrogen on
handwriting, older print and refusals; a table of
contents and a correction mixing providers (Gemini reading, Mistral combining), and a table of
contents in economy mode, after the first run found articles on two pages only of a 12-page
issue with Claude Sonnet 5.5 at `low` (read the other pages' answers, and try a higher effort;
[decision](decisions/2026-10-29-contents-review-and-answer-language.md)); Claude's one-hour
cache only if a batch of a few hundred pages shows a need. The live check's `roadmap` set
(`LIVE_SET=roadmap`, estimated at $0.55, [development.md](development.md#live-checks)) runs
all of these but the cache and prints their costs against the estimates; judging what came
back stays with a person.

### Also open

- **YouTube**: a live run on long and multilingual videos; long videos in pieces once Gemini's
  clipping of YouTube links covers the sound track again; the cost before the run from a
  `countTokens` call; the embedded player in the packaged app, whose `tauri.localhost` origin
  YouTube must accept, and the links that open a video on YouTube
  ([decision](decisions/2026-10-27-youtube-links.md)).
- **Text extraction**: PAGE XML files imported into Transkribus, eScriptorium and Aletheia,
  which no one has yet tried (a PDF page names `file.pdf#page=N` as its image); checks for
  skewed and blurry pages, with persistent image preparation
  ([#53](https://github.com/fmadore/Kalamu/issues/53)).
- **Analyses**: a column added to an `.xlsx`; the agreement table seen with three set-ups
  and more, tried so far with two.
- **Design improvements left from [issue #1](https://github.com/fmadore/Kalamu/issues/1)**,
  closed on 28 October when the name and icon were decided (its closing comment keeps these
  here): a collation table on the job's page (pieces × set-ups, the sigla as column heads),
  which needs a command of its own, since the job's page counts by file and set-up and knows
  no piece's state; a page with a correction checked and captured; the progress bar's red
  segment beside the ink, at 2.75:1 in the light theme and 1.94:1 in the dark one, its
  failures being written beside it. Done on 18 November: the job to resume in the sidebar's
  foot, the error colour checked against the hand blue and the highlighter, and the dashes,
  colons and semicolons out of the markup.

## Toward the Store release

The first Microsoft Store submission, version 1.0.0. What the Store checks and how to submit
are in [microsoft-store.md](microsoft-store.md), the package in
[packaging-msix.md](packaging-msix.md), the listing text in [store-listing.md](store-listing.md)
and the [privacy policy](privacy.md).

Done: the name (reserved on 28 October 2026) and the package identity in the manifest
(`49346FMadore.Kalamu`), Report a problem, MSIX packaging with FFmpeg and
the licences inside, the `.msixbundle` and `kalamu-samples.zip` in the release workflow,
version 1.0.0, third-party notices generated at build time, the sample files (with a 1755
manuscript and a 1915 newspaper in the public domain), and the listing, What's new and
certification notes for 1.0.0, the privacy policy on GitHub Pages, the screenshots and the
submission. Version 1.0.0 passed certification and is
[in the Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H) since 2 November 2026. Later versions follow the update steps
in [microsoft-store.md](microsoft-store.md); 1.10.0 is live, 1.10.1 was submitted on
25 November and 1.11.0 on 28 November (1.9.0 was not submitted). The addresses given in the listing move to
`kalamu.frederickmadore.com` with a submission after it
([#228](https://github.com/fmadore/Kalamu/issues/228)).

## Toward the Mac App Store

The same app, sandboxed, beside the notarised disk image
([feasibility](decisions/2026-11-04-mac-app-store-feasibility.md),
[build](decisions/2026-11-04-mac-app-store-build.md)).

Done: grants kept as security-scoped bookmarks and opened again at launch, the folder asked for
before results are written beside sources or beside an export, the support link hidden in the
store build, FFmpeg and ffprobe signed to inherit the sandbox, the data folder copied into the
container, and a *Mac App Store* workflow that starts the sandboxed app in CI and, on demand,
signs and uploads the package (with `altool --upload-package`). For the first submission,
version 1.4.1: a question before files are first sent to each cloud provider (Guideline
5.1.2(i), on Windows too), the listing, review notes, age rating and App Privacy answers, the
privacy policy's lines on the store build, and the steps in [mac-app-store.md](mac-app-store.md).

Done by the maintainer: the App ID, the distribution certificates, the profile, the API key and
the app in App Store Connect, with their secrets; the screenshots, taken on a Mac from the
screened material ([store-listing.md](store-listing.md#screenshots)); and the first submission,
version 1.6.0, uploaded from its tag on 11 November 2026 and withdrawn from App Review on
24 November after 13 days without an answer, when 1.10.1 (build 41) was submitted in its place.
Next: Apple's answer, then each later release with a *What's New* text. After it: a way to
grant again the folders of jobs made by
the disk image, a French listing, and optional tips through in-app purchase, the only way
Apple allows the store build to ask for support
([#113](https://github.com/fmadore/Kalamu/issues/113)).

## Research workflows (planned)

The following improvements extend Kalamu from individual jobs to reusable research workflows.
They are agreed product directions, not shipped features or release-date commitments. The
current release checks and reliability work above remain first. Issues hold the detailed scope,
dependencies and acceptance criteria; this roadmap holds the sequence, without duplicating them.

The three central goals are:

- **Project workspaces**: organise collections and documents, with the original sources and
  every associated extraction, correction and analysis accessible from each document. A
  document can belong to several collections without duplicating files or results. Activity
  keeps job controls available; the document view brings work from different runs together.
- **A project dictionary**: review all entities and analytical labels across an explicitly
  selected set of jobs/documents, ask an LLM for proposed merges, then accept, reject or adjust
  them. Keep original expressions and source evidence, stable IDs, aliases and reversible
  decisions. Entity identity and thematic-label synonymy have separate rules.
- **Reusable multi-step pipelines**: save a workflow from extraction through user-defined
  analyses and export. Each step chooses its model, prompt and upstream inputs, with optional
  review checkpoints. Existing single-job pipelines remain supported.

Example: extract text → optional text review → extract entities → review dictionary merges →
run another analysis using the text and accepted dictionary → export. Each run records the
exact inputs used at every step and resumes without repeating completed unchanged work.
A pending merge decision is never treated as approval.

### Shared foundation and first workflow

| Order | Improvement | Tracking |
| --- | --- | --- |
| 1 | Project workspaces, collections and stable document identity; group originals and results across jobs (done, with source descriptions; closed) | [#57](https://github.com/fmadore/Kalamu/issues/57) |
| 2 | Frozen reviewed-result snapshots, stable source anchors and linked downstream jobs; shared with post-interview analysis (first increment done) | [#47](https://github.com/fmadore/Kalamu/issues/47), existing [#38](https://github.com/fmadore/Kalamu/issues/38) |
| 3 | Reusable workflow definitions and runs; begin with extraction → analysis → export, then add review checkpoints and project-level steps (first increment done, with review checkpoints) | [#49](https://github.com/fmadore/Kalamu/issues/49) |
| 4 | Project-wide entity/label inventory, model-proposed merges, researcher decisions and local dictionary import/export (done: inventory, researcher decisions, export, model-proposed merges) | [#48](https://github.com/fmadore/Kalamu/issues/48) |
| 5 | Reviewed document units from contents entries, with item-level extraction, analysis and export (first increment done: whole-page items from a PDF) | [#50](https://github.com/fmadore/Kalamu/issues/50) |

The project workspace can ship incrementally before the complete workflow builder. It owns
project/document identity and collection membership (#57); result snapshots and dependencies
are owned by #47. Workflows freeze the documents and result revisions selected at launch,
so later collection edits do not rewrite earlier runs or start extra processing. Dictionary
review can be project-wide or scoped to a visible collection/selection. Existing standalone
jobs/results can be attached without rerunning them. Tags remain useful filters alongside
collections. Later text edits flag dependent findings as out of date while retaining their
original snapshots. Arbitrary scripts, loops and a general graph editor remain outside the
first workflow increment.

### Supporting improvements

| Improvement | First useful increment and dependency | Tracking |
| --- | --- | --- |
| Research-question screening | Relevance preset, explanations, filters and researcher selection; verified evidence spans build on #47 (first increment written) | [#51](https://github.com/fmadore/Kalamu/issues/51) |
| Ordered image documents and paired transcriptions | Import photographs as one document with reviewable order (first increment done: New job's choice and order, extraction and table of contents page by page, review, one result with its pages in provenance); then pair existing text with scans | [#52](https://github.com/fmadore/Kalamu/issues/52) |
| Persistent image preparation | Crop, processing rotation and adjustable spread splitting; transformation recipes preserve originals and source coordinates (first increment written: a photograph turned, cropped and its fold set) | [#53](https://github.com/fmadore/Kalamu/issues/53) |
| Source-linked review | Providers' existing regions drawn over the scan, each opening its text, with a page-only fallback; then stable region identities and researcher-drawn regions. Coordinates shared with #53, text anchors from #47 (regions drawn by the researcher done in 1.9.0) | [#84](https://github.com/fmadore/Kalamu/issues/84) |
| Context-aware processing | Bounded neighboring pages; then date/place proposals with evidence, literal readings and explicit inference status, shown in export profiles beside the literal value (first increment written: a records page read with the page before) | [#54](https://github.com/fmadore/Kalamu/issues/54) |
| Archival metadata and export profiles | Supplied source descriptions and reusable local CSV/JSON mappings (done; closed). Normalised and inferred values moved to #54, item-level rows to #50 | [#55](https://github.com/fmadore/Kalamu/issues/55) |
| Translation | A task of its own over existing text and frozen results, a workflow step after extraction or transcription, the source beside the translation in review, subtitles of a translated transcript (done); then a project glossary | [#167](https://github.com/fmadore/Kalamu/issues/167) |
| Project file | A project saved as one file with its results and the researcher's layer, opened on another computer as a new project; a merge of a colleague's corrections later (first increment done in 1.10.0) | [#213](https://github.com/fmadore/Kalamu/issues/213) |
| Pseudonymisation | Replacements in the project dictionary and a pseudonymised copy of a text, a layer of its own (replacement table kept out of shares by default, audio/voice warning); builds on #48 and #47; later contextual identifiers, Quotation/Deposit levels, audio muting and corpus-level checks (first increment written) | [#214](https://github.com/fmadore/Kalamu/issues/214) |
| A sample first | Three pages tried, two models compared, the rest run from the sample's page (done in 1.9.0) | [#215](https://github.com/fmadore/Kalamu/issues/215) |
| Benchmarking across the app | A processed project run again with newer models: *Compare with another model* from a finished job or a project, a benchmark of documents kept with the project and its frozen reference, every task scored against what the researcher kept (text, entities and other analyses, summaries compared blind, tables of contents, records, screening, translation, workflows), with cost for the whole project; builds on #215, #47, #57 and #85 (next, item 5 of *Next*) | [#361](https://github.com/fmadore/Kalamu/issues/361) |
| Duplicate and blurred photographs | Flagged in the file list before anything is sent; with #53's checks (done in 1.10.0) | [#216](https://github.com/fmadore/Kalamu/issues/216) |
| References from Zotero | A BibTeX or CSL JSON file matched to a project's documents, filling their descriptions (first increment written) | [#217](https://github.com/fmadore/Kalamu/issues/217) |
| Corrected OCR with ALTO | Tesseract, then a correction that sees the page, line for line, laid back onto the extraction's words so ALTO, PAGE XML and the searchable PDF are kept; for an OCR already readable ([decision](decisions/2026-11-24-correction-keeps-alto.md)) | [#262](https://github.com/fmadore/Kalamu/issues/262) |
| An offline-only project | A project's documents offered only to the engines on the computer (or one named institutional server, #283), enforced where consent is; kept out of cloud-synced backups (#304) (first increment done in 1.12.0) | [#282](https://github.com/fmadore/Kalamu/issues/282) |
| Spending | A ledger that outlives the job, a ceiling per job, a stop past the estimate, a record by month (done in 1.12.0) | [#281](https://github.com/fmadore/Kalamu/issues/281) |
| A library's IIIF manifest | Pages fetched in order as an ordered image document (#52), the manifest's description offered to the source description (done in 1.12.0) | [#286](https://github.com/fmadore/Kalamu/issues/286) |
| Qualitative analysis software | A REFI-QDA project: texts, themes as codes, quotations as coded passages at their place; builds on #38 (first increment written) | [#285](https://github.com/fmadore/Kalamu/issues/285) |
| A server of the researcher's own | Ollama at its own address and any OpenAI-style server, each model tried before it is offered (first increment written, not yet tried on a real server); covers OpenRouter; then Ollama tried on a real server (#367), made dependable (#368, #369, #370) and first-class (reasoning levels #371, the exact model in provenance #372, embeddings through `/api/embed` #373, no terminal #374, memory and speed #375), after benchmarking (item 6 of *Next*); transcription/diarisation (#310) | [#283](https://github.com/fmadore/Kalamu/issues/283) |
| Asking a project a question | An answer written from the passages a search by meaning found, each quotation checked against them (first increment written) | [#323](https://github.com/fmadore/Kalamu/issues/323) |
| An archival file's boundaries placed by rules | The archival preset's page step answers four questions about the page's edges (a document starts, continues, ends, a blank or cover), each with its evidence; rules in `core` place the boundaries and list conflicts; the researcher's marks a layer; the default only once #361 measures fewer missed boundaries ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Issue to open; builds on #50, #54, #361 |
| A whole archive box as one workflow | A step input of its own, the items of an earlier table of contents step, behind a required review checkpoint; then items as a project's documents ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Issue to open; builds on #49, #50 |
| An existing OCR corrected beside its scan | A text paired with its scan (#52) corrected by a model that sees the page (#262), labelled as brought in ([decision](decisions/2026-12-05-an-archive-box-from-scans-to-documents.md)) | Issue to open; joins #52, #262 |
| Offline and institutional speaker diarisation | Speaker labels without commercial clouds: weighing local diarisation beside Whisper vs. an institutional transcription and diarisation server (#283) | [#310](https://github.com/fmadore/Kalamu/issues/310) |

Scope is local research preparation, review and export. External collection-system integration
and publishing are excluded from this work. Implementation follows the architecture checkpoints
in AGENTS.md and updates the specification and user-facing documentation when features ship.

## Later

- German interface: `src/lib/i18n/de/` beside `en/` and `fr/`, with the same files.
- OpenRouter for open-weights models: covered by a server of the researcher's own
  ([#283](https://github.com/fmadore/Kalamu/issues/283)), its address added as an OpenAI-style
  server, its compression of long texts turned off. Untried: no request has reached OpenRouter,
  whose list of models, answers with `usage` and refusals are written from its documentation.
- Linking names to imported local authority records (an id from candidate records, or none,
  with a reason), building on the project dictionary in #48.
- Tables of contents of text files (a long Word report, a transcript, read in passages).
  Ordered photographs (first increment done) and item-level extraction/export are tracked in
  #52 and #50 above.
- Post-interview analysis with research profiles and evidence-linked themes/quotations:
  [#38](https://github.com/fmadore/Kalamu/issues/38), using the shared snapshot foundation.
  First and second slices shipped in 1.10.0
  ([first slice](decisions/2026-11-19-interview-analysis-design.md),
  [windows, guide and researcher-added quotes](decisions/2026-11-20-interview-windows-guide-themes.md)),
  still to try in live runs on long interviews. Left: a brief-inverted / unguided exploratory pass,
  cross-interview guide coverage and theme comparison, local structural/prosodic markers and
  corpus keyness.
- Explore assisted TEI encoding with reusable project profiles:
  [#37](https://github.com/fmadore/Kalamu/issues/37); feasibility work, not a committed feature,
  and last in line since 20 November: those Kalamu is for do not use TEI, and correcting
  markup in a plain interface is a trap.
- Importing ALTO XML from elsewhere (a digital library's) to correct it with its coordinates
  kept; Kalamu's own extractions already keep their words' places when corrected, and #262
  gives a model's correction the same.
- French and German Store listings, with the translated interface.
- macOS: the application menu's labels through the translation files.
- Projects: nested collections and saved searches, which
  [#57](https://github.com/fmadore/Kalamu/issues/57) left to follow its first delivery.
- Search by meaning, built on 18 November, still to try: a live preparation with each cloud
  provider (Gemini's answer may not say the tokens billed; Mistral's limit for one call is a
  guess), EmbeddingGemma 2 in the packaged app and on a Mac (Metal's numbers against the
  processor's, since the model's card warns of half precision), and the estimate against a
  real invoice. Then: a projection that keeps close groups apart, the map following the
  search's filters, analyses' answers, images and sound, the dictionary's labels offered
  while adding to a list answer, a pending proposal for a passage shown again when the
  review reopens. Answers and chat stay out of scope
  ([#86](https://github.com/fmadore/Kalamu/issues/86)).
- Linux x86-64: a `.deb` and an AppImage on GitHub releases, built and tested in CI, for a
  documented range of distributions; a third file in each platform layer (`platform/linux.rs`,
  `platform.ts`, `tauri.linux.conf.json`) and WebKitGTK as a third webview. A first `.deb`
  built and opened on Ubuntu 24.04 on 11 December, without the bundled programs
  ([decision](decisions/2026-12-11-linux-first-build.md)); the rest of
  [#87](https://github.com/fmadore/Kalamu/issues/87) to do. The offline models on the graphics
  processor through Vulkan, as on Windows: llama.cpp's Vulkan programs and Whisper's helper built
  for Linux and shipped in both packages, not yet tried on a real graphics card. Low in the order since
  20 November: a third webview, keyring and set of codecs would slow every release for few of
  the researchers Kalamu is for.
