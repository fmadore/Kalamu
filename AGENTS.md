# Kalamu: instructions for coding agents

Read by Claude Code (through `CLAUDE.md`) and Codex. [docs/specification.md](docs/specification.md)
says what the app must do, [docs/roadmap.md](docs/roadmap.md) what is built; this file says how
to build it. The [README](README.md) is the short public introduction.

## Windows and macOS, always both, and Linux

Linux x86-64 (Ubuntu 24.04 and later) is the third system: it has its own file in each layer
below (`platform/linux.rs`, `forSystem`'s `linux`, `tauri.linux.conf.json`), CI builds and tests
it, and releases carry its packages while the repository variable `LINUX_PACKAGES` is set
([decision](docs/decisions/2026-12-11-linux-first-build.md)). What follows names Windows and macOS
because they came first; a change keeps Linux working too.

Kalamu is developed for Windows (x64 and ARM64) and macOS (Apple Silicon) alike, and every
change ships to both. The maintainer works on Windows, so the Mac is the side to remember:

- **Nothing assumes Windows.** Paths go through `Path` and `PathBuf`, never a `\` or `/`
  written into a path; file names Kalamu makes avoid what either system refuses (`<>:"/\|?*`,
  control characters, a trailing dot or space).
- **What differs lives in one place per layer** (see *Architecture*): `src-tauri/src/platform/`,
  one file per system with the same items; `src/lib/platform.ts`, which components ask
  instead of testing the system (Ctrl or ⌘, how a shortcut is written, what the system calls
  its keychain); `tauri.<system>.conf.json`.
- **Two webviews.** The interface runs in WebView2 on Windows and WebKit on macOS: the review's
  player gets each one's formats from the app, and `npm run test:webkit` checks the interface
  in WebKit (CI runs it on Linux, and its main screens on a Mac).
- **Words for both.** Interface text, documentation and the privacy policy name each system's
  own places: Credential Manager and the Keychain, File Explorer and Finder, the notification
  area and the menu bar, each system's data folder.
- **Done means both.** CI builds and tests Windows x64, Windows ARM64 and macOS, and a change is
  finished only when all three pass. Code a Windows PC cannot compile (`platform/macos.rs`) is
  checked by CI before merging, and a pull request says what has not yet been tried on a real
  Mac.

## Before writing code

- Read docs/specification.md in full. Keep it, the roadmap and the README in sync when a
  decision changes them.
- A change a researcher can see (a new feature, a new step, a renamed control) also updates
  the [guide](docs/guide/), in English (`docs/guide/`) and French (`docs/guide/fr/`), in the
  same pull request. Say where the feature is reached and what it sends and costs, and quote
  the interface's labels exactly as the catalogs in `src/lib/i18n/en/` and `fr/` write them
  (one file per part of the app, the same names in each language). When a screenshot in the
  guide no longer matches the app, say so in the pull request, so the next screenshot session
  retakes it.
- **Everything a researcher can do, the command line can do too.** A change that adds or
  changes something a researcher can do in the app also makes it doable with `kalamu-cli`, in
  the same pull request: through the engine, the library crates and `kalamu-shell` (`crates/shell/`),
  as the app's command does, never a second implementation (see *Architecture*). The guide's
  [command-line page](docs/guide/command-line.md) says how, in both languages. What cannot be
  done there (a screen by nature, such as the review's player or a region drawn on a page) is
  listed with why in [docs/command-line-parity.md](docs/command-line-parity.md), which also
  lists what existing features the command line still lacks; a pull request that closes one of
  them moves its line, and one that adds an app command adds its line.
- A change to what the app sends, to whom, or what it keeps also updates
  [docs/privacy.md](docs/privacy.md), the published privacy policy, with a new effective date;
  a change to what it advertises updates [docs/store-listing.md](docs/store-listing.md).
- Review the three reference projects the specification lists (`iwac-ai-pipelines`, `zmo-ai-pipelines`,
  `Live-translation`) for the part being built, and port what they already solve rather than
  reinventing it. Note in the decision log where Kalamu deliberately differs.
- Check the latest version of every dependency on its registry before adding it.
- When the `tauri-dev` skill is installed (it lives in `fmadore/agent-skills`), load it for
  framework detail: Tauri's current versions and pitfalls, the ACL, CSP, signing and Store
  packaging. This file wins where the two differ, and every rule here holds without it.

## Dependencies and security

- Dependabot security alerts are enabled on the GitHub repository. When the first manifests
  exist, add `.github/dependabot.yml` covering `cargo`, the front end's package manager and
  `github-actions`, with grouped weekly update pull requests.
- Treat a security alert as a priority over feature work: update, or record why the
  vulnerable path is not reachable.
- Run `cargo audit` (or `cargo deny`, which also checks licences against the licence rules in
  the specification) in CI.

## Architecture

A Cargo workspace (Rust 2024 edition) of small crates with one job each, plus a thin Tauri app.
Dependencies point inwards: the domain knows nothing about Tauri, SQLite, HTTP or FFmpeg.
`crates/core/tests/architecture.rs` holds the table's last column and fails when a crate
depends on one it may not; a new crate goes into both. The same test keeps the crates that do no
I/O (`core`, `diagnostics`, `references`, `search`, `projects`, `dictionary`) from naming a
runtime, a network client, a database or a decoder among their dependencies.

| Crate | Responsibility | May depend on |
| --- | --- | --- |
| `core` | Domain types (job, source file, piece, result, provenance, task, language), the traits below, errors, the pure rules both shells and several crates share (agreement between readings, what needs attention, a sample's steps: values in, values out, no I/O), and the shared readings of stored results (a document's results, corrected text, speakers' names; a job's pieces and corrections read once and looked up by set-up and source, `job_reading.rs`, `JobReading`, `CorrectionIndex`); where a provider sends its files (`Reach`), which work touches a project kept on this computer (`KeptHere`), the researcher's consent to a provider as the engine asks it of the shell (`consent`, `Consents`), a text's names replaced by the dictionary's pseudonyms (`pseudonym`), and a translation's glossary read and the terms a page holds found by the same rules (`glossary`), a photograph's preparation and its place in a page's cache key (`prepared`), the one rule for a server's address and whether a server is on this computer, its address and the researcher's *leads to another computer* box (`address`, `server_on_this_computer`) and how a server is spoken to (`Dialect`), and what a server's listing says of it and its models (`found`, read by `providers`, mapped by `catalog`); a project's coded export as its exporter is handed it (`qda`); the exact model behind a name and where a result was read (`identity`), how a model runs in memory and per-answer timings (`model_load`); a description's date read as written, for comparing and for placing in time (`dated`); which of a document's results is its text (`tied`); a document's reference kept whole from a library (`reference`); a researcher's draft as it is read (`draft`) and a report handed to its exporter (`report`); what is spent (`spending`: a ledger's line, a job's limits, the margin past an estimate). No I/O. An Ollama download's stages (`pull`). A quick decision's questions and answers (`decision`): a question set checked and held to a model's limits, keys made from a question's text, answers stored as probabilities only, the answer chosen and Kalamu's own confidence derived from them, an answer checked against its questions, and a file's pieces combined when read (`source_answer`, which every file and the command line read); llama.cpp's System One request and answer (`decision/system_one.rs`: the questions as `/v1/systemone` takes them, its probabilities read back), for every server that speaks it. What a quick decision's answers say (`decision/read.rs`) and where its files fall at two thresholds, kept, to check or set aside (`decision/sort.rs`), and what a sample decided by hand says of the thresholds (`decision/calibrate.rs`): the values, which the shells, the projects and the interface share; the rules that make them are `engine`'s. | nothing internal |
| `catalog` | Model catalogue: loading, refreshing, capability queries (tasks, inputs, languages, limits, prices), and each model's line: the successor its provider names, retired models, ids once used (aliases); the researcher's own servers and their tried models (`own/`), merged into the catalogue and never refreshed, an embedding model among them listed for the search by meaning (`own/embedding.rs`), a decision model among them offered for quick decisions beside the decision models once its trial showed it (`own.rs`, `DECISION_QUESTIONS`), and what Settings sends and receives while one is added, a server's listing turned into what Settings shows of it (`own/found.rs`). Decision models, for quick decisions alone, in a list of their own (`decision_models`, `decision.rs`) that releases before it ignore, a cloud one (Gemini Decision 2) and one run on this computer (d1-2B, under `local-llm`), each with the most questions a request takes and the resolutions it reads pictures and pages at, with the tokens a page costs at each. The models Kalamu suggests to download with Ollama on this computer, shipped with the app and never downloaded (`own/suggested.rs`, `ollama_suggested.json`), and whether Ollama found there is already added (`own/here.rs`). The set-up a new job starts with: the models a task and its files are offered (`TaskChoices`), the first choice, each provider's default, kept-here filtering (`on_this_computer`, `within_catalog`), remembered offline model (`on_last_offline`), offered formats, and the request a set-up sends (`choice.rs`; what the files ask, the pick, the request and the answer to a form each in `choice/`; shared by every app form, `kalamu-cli`, and the interview/screening/workflow starts, #498); the two questions a form asks while models are chosen, answered from the catalogue and what the shell knows of this computer (`Readiness`): of each model offered whether it can run now and why not (`CannotRun`), of the set-ups chosen whether they can start and what keeps them (`Blocker`), written for the interface's stand-in too (`choice/ready.rs`, `src/lib/dev/choiceAnswers.json`). | `core` |
| `prompts` | Default and user presets, variables, import/export; Kalamu's DOI, as `CITATION.cff` names it, for the records (`citation.rs`); saved pipelines, workflow definitions and export profiles; the workflow editor's rules, for both shells: what a step may read, and a step added, moved, removed or given another prompt with what the others read kept (`workflow_steps.rs`, `Workflow::edit`). Saved question sets for quick decisions, kept, imported and exported in a file of their own (`questions.rs`), and their editor's rules, for both shells: a question or a choice added, changed, moved or removed, and what keeps a set from being saved placed (`question_edit.rs`, `SavedQuestions::edit`). | `core` |
| `media` | Conversion and splitting: PDF pages cut with lopdf and drawn with hayro, images, FFmpeg, reading text inputs; the files a drop of files and folders gives a task (`expand`); a Word draft's paragraphs and notes, read to check its quotations (`draft.rs`); input checks (spreads, resolution, skew, audio levels) returning warnings with suggested fixes. A page's preparation (turn, crop, fold) applied to the decoded picture. Never modifies originals. | `core` |
| `iiif` | A volume from a library's IIIF manifest address: the manifest read (Presentation 2 and 3, collections, labels in several languages, a canvas's images, the Image API's sizes, the description offered) with no I/O, and its pages fetched politely into the data folder (`https` only, never this computer or the local network, a few requests at a time, resumable). Never calls a model. A `test-support` feature lets a shell's tests reach a stand-in on this computer; no real build enables it. | `core` |
| `references` | A bibliography file read (CSL JSON, BibTeX or BibLaTeX, and RIS, as Zotero exports them) from the bytes it is handed, an entry that cannot be read set aside alone; each document of a project matched to its reference (an attachment's file name, then the title, on equal names only); the description parts a reference offers, and the reference whole in CSL JSON (`item.rs`). No I/O; never writes, never calls a model. | `core` |
| `providers` | One module per cloud provider, each implementing the provider trait; and `own`, a server of the researcher's own (Ollama, or any OpenAI-style server), one provider per server added: found, each model tried, a reading in part refused, streaming repetition guard (`repetition.rs`), echoed image markers stripped (`own/markers.rs`), OpenAI-style `/audio/transcriptions` (`own/transcribe.rs`), and its embedding models an `Embedder` of their own (`own/embed.rs`, tried in `own/embed_trial.rs`); what the two Chat Completions speakers (Mistral's chat, `own`) share, written once (`chat_completions.rs`); what every provider's requests share (`http/`: the client, sending and streaming, with `errors.rs` for what a failure means) and diarised segments joined into turns (`turns.rs`); a YouTube video's title, asked of YouTube's oEmbed (`youtube.rs`); a quick decision asked of Google's Decisions API, its answer read as probabilities alone (`gemini/decide.rs`), and of a server of the researcher's own through System One (`own/decide.rs`, llama.cpp's server and Ollama, one schema, tried in `own/decide_trial.rs`), both answers read, and the System One questions written, by `core`'s `decision::system_one`, which the offline decision model shares. Ollama asked at its usual address on this computer (`own/here.rs`) and a model downloaded by it, there only (`own/pull.rs`). | `core` |
| `offline` | Whisper (`whisper/`: short-window language reuse `language.rs`, its prompt `prompt.rs`, its place on a graphics processor `graphics.rs`, a window decoded `transcribe.rs`) and Cohere Transcribe 2 (`cohere/`), and what the two speech engines share, written once (`transcription/`: the one-at-a-time slot that keeps a model loaded `slot.rs`, windows `audio.rs`, Silero VAD `vad.rs`, text clean-up `text.rs`, a window's steps `window.rs`, a piece's checks, speakers and output); neither engine imports from the other. Pure-Rust offline speaker diarisation (`diarize/`, `tract-onnx` + `rustfft`, shared by Whisper and Cohere Transcribe 2), Tesseract, the OCR vision models, the small language models for analyses, tables of contents and corrections (`llm/`), the embedding model for the search by meaning (`embed/`: texts `text.rs`, images and recordings `media.rs`, each in a warm `llama-server`) and the decision model for quick decisions (`decide/`: llama.cpp's `llama-server` started on `127.0.0.1` with a key of each start, kept loaded for a job's pieces and ended when idle, with its model removed or with Kalamu, asked over plain HTTP in `llama_server/http.rs`, reached through `llm/`'s provider), the last four through llama.cpp run as a separate program, behind the same traits as cloud providers. What the four features that keep a `llama-server` warm share, written once (`llama_server/`: the server `server.rs`, the slot that keeps one per feature, ends it when idle or when its file is removed, and has the others ended when their models would not fit in memory together `warm.rs` with the host's residents in `host.rs`, the chat servers' arguments and answer `chat.rs`). Each model file states its memory requirement beside its name and hash (`ModelFile::memory`, read by `hardware.rs`), and is hashed when installed or changed, not each session (`verified.json` beside the files, `models.rs`). | `core`, `media`, `speech-protocol` |
| `store` | SQLite job database and result cache, and the project, dictionary and search-by-meaning tables beside them; the word search's index and the vector index, each a file of its own; a project saved as one file and opened again (`project_file/`); photographs' preparations (`preparations.rs`); the job database kept safe (`protect/`: its copies, its check, the way back from a damaged file, the newest copy sent to a second place and a copy brought in from another folder); the spending ledger and each job's limits (`spending.rs`), read for Settings › Spending; a comparison's frozen reference, linked to #47's snapshots (`frozen_references.rs`); a moved data folder's stored paths pointed at the new one (`relocate.rs`). Its lists and counts are read on a second, read-only connection, so they neither wait behind a running job's writes nor hold them up (`lib.rs`, `counted.rs`), the single-row reads the engine writes after staying on the writer; one job's line and the jobs' own rows are read without the whole list (`job_summary`, `job_heads`). | `core` |
| `projects` | Project workspaces: documents, collections, tags, their links to jobs, preferred results, whether a project is kept on this computer; descriptions filled many at once, planned first and undone (`filled.rs`), knowing nothing of where the values came from. What a project's coded export holds, gathered from its theme matrix (`qda.rs`). Keep and Set aside as tags, read and given in every interface language's words handed in (`decided.rs`), and a quick decision's sort applied to a job's documents and recorded as a memo on the job (`sorted.rs`). Its documents on a timeline, groups compared (`timeline.rs`). Organises only: never calls a model or changes a result. | `core` |
| `dictionary` | A project's dictionary: the names its analyses listed, gathered through the corrected answers, and the researcher's entries, merges and pairs kept apart; the replacements of a pseudonymised copy, applied to a text it is given, the copy never stored; the entries' translations and the glossary they make (`translations.rs`). Never calls a model or changes a result. | `core` |
| `search` | Project search: the corrected text of every result, kept in a derived local index and searched with the project's filters, each match placed in the text shown; and by meaning: that text cut into chunks, what a preparation must embed, chunks ranked against a question's vector, documents' vectors, their neighbours and their map. The texts read as a whole, each document once (`texts.rs`): a word in context with its counts (`concordance.rs`) and quotations found and graded word by word (`quotations.rs`). Never calls a model or changes a result. | `core` |
| `export` | One module per output format, each implementing the exporter trait; a model's Markdown emphasis read as the review reads it (`emphasis.rs`); and the one CSV writer for the tables other crates make (`table_csv`); a quick decision's table (`decisions.rs`), written as CSV and as a workbook; a report as a Word document (`report.rs`); a register's entries joined over their page breaks (`records/joined.rs`); a text as TEI, by rule (`tei.rs`, its header `tei/header.rs`). | `core` |
| `speech-protocol` | What the offline speech engines and their helper programs (`helpers/whisper-vulkan`, `helpers/transcribe-helper`) say to each other over standard input and output: how a window is asked for, what each decoded line carries, the graphics processors a helper lists, and the framing (a length, then JSON or samples). A crate of its own so the helpers use it without `offline`, whose whisper.cpp cannot share a program with transcribe.cpp. No I/O beyond the streams it is handed. | nothing internal |
| `diagnostics` | The diagnostics file a researcher saves to attach to a report: what it holds, every log line cut down (paths, keys, text, addresses, the user name), the zip's layout, the size limits of `panic.log`; and reading the system's version from what each system says. No I/O beyond the writer it is handed. | nothing internal |
| `storage` | The data folder on the disk: what each part takes (read from the folders' listings), and moving it: the destination checked, the copy with its sizes and fingerprints, the switch at the next launch with the databases copied whole through a trait the shell gives (`VACUUM INTO`, in `store`), and the pointer beside the usual folder, written last; a second place for the safety copies checked (`second_place`); the copies made for listening cleared (`clear_listening`). Never matches on the system. | `core` |
| `engine` | Job orchestration: queue, splitting, calls, retries (one policy and one loop for every call that waits on its answer, `retry`, `retry::send`, and one way to keep its answer, `Engine::keep_answer`), caching, resume, progress events, cost; one pace per provider for every call to it (`gate`), a records document's pages read in order, each with the page before's last entry and keyed by it (`page_before`), and a job paused by Kalamu with its reason (`held`); the researcher's consent asked before any work is made or started for a provider off this computer, and given for one run (`consent.rs`); workflow runs, each step a job; the search by meaning's calls (preparation runs and questions), consented to, retried, resumable and costed; an answer written from a search's passages, checked, cached and costed (`meaning/answer.rs`); one path for a project's single calls, that answer and a cross-interview synthesis or brief alike: kept-here check, cache, ceiling, key, one call per cache key however many ask, retries, ledger line (`project_call.rs`); its servers' embedders and its models replaced while the app runs, a server's model pulled again told apart by its version (`meaning/servers.rs`); consent to the search by meaning held for one run and never recorded, beside the recorded one, for the command line's `--allow-send` (`Meaning::consent_for_now`); its providers and catalogue replaced while the app runs; what is spent (`spending.rs`): a ledger line where it pays, a job paused at its ceiling or past its estimate; a comparison made from finished work (`compare_with.rs`), its reference frozen from the earlier job's corrections (`reference.rs`) and its scores measured against it (`scores.rs`); the exact model each set-up's provider serves, asked at each run's start and kept with each result (`identity.rs`). One format of a job's stored results, or of one of its sources, copied into a chosen folder through the names and writes of the job's own files (`Engine::export_to`, `output.rs`), for the command line's export. Jobs deleted with their batches still waiting at a provider stopped there first (`Engine::delete_jobs_and_batches`), and a text source's own text read again (`Engine::source_text`, `plain_text.rs`), for both shells. How a model is running asked once a run after its first answer (`loaded.rs`), and a job on a provider for which changing model is costly run model by model, in passes (`run/passes.rs`). A comparison's request made from what the researcher chose, for both shells (`compare_asked.rs`); model choice (`task_choices`, `resolve_setups`, the catalogue's answers given what the engine's providers and keys can run now, `Engine::why_not`), workflow prompt/example starters (`preset_pipeline`, `example_workflow`), an interview's analysis and a screening made into jobs, and which models can run now (`starts.rs`). A quick decision's answers, file by file and page by page, for both shells (`decisions.rs`, `Engine::decision_table`, by `decisions/read_rule.rs`), and sorted at two thresholds (`decisions/sorted.rs`, `Engine::decision_sort`, by `decisions/sort_rule.rs`), and the thresholds checked on a sample decided by hand (`decisions/calibrated.rs`, by `decisions/calibrate_rule.rs`). The terms of a translation's glossary each page holds, in its request and its cache key (`glossary.rs`). The rules it alone applies, values in and values out: a table of contents' units (`units/rules.rs`), a page corrected line by line (`placed/lines.rs`), a passage corrected from the review (`passage/rules.rs`). | all of the above through their traits, except `diagnostics` and `storage` |
| `shell` | `kalamu-shell` (`crates/shell`): what a shell does without a window, depended on by `app` and `cli` and using no Tauri, so the two hold one set of types. At launch: the data folder's place on each system, its logs and the system's version (`folders/`), settings and the rules a saved setting meets (`settings.rs`), the keychain's entries, a key checked, saved and removed (`keychain.rs`), the servers, the providers built, the engine's configuration; and what both shells do around a call: a project's provenance written again, its file saved and opened, its originals found, its review list and descriptions (`projects.rs`), the list of files exports wrote, a table export written beside it and a pipeline's or a workflow's record (`exports.rs`), room on a disk (`disk.rs`), the model list downloaded and kept (`catalog.rs`), the diagnostics file gathered (`diagnostics.rs`), a project's search index, vectors and embedders opened (`search.rs`), a draft's quotations checked and written as a list and a report (`quotations.rs`), its theme matrix and what a synthesis or a brief sends, built there for both shells and written in the interface's language unless another is asked (`themes.rs`), its names in the order the interface lists them (`collate.rs`), a server found, tried, saved and removed with its consent withdrawn (`servers.rs`), the offline engines' model files (`offline.rs`), a suggested Ollama model's checks (`ollama.rs`), the second place of the safety copies (`second_place.rs`), a dictionary's proposals asked (`dictionary.rs`), a document's pseudonymised copy and its frozen snapshot (`pseudonyms.rs`), a bibliography file matched, filled and undone (`references.rs`), a job's or a project's REFI-QDA file (`qda.rs`), export profiles opened, shared and imported (`profiles.rs`), the interview's and the screening's jobs with Settings' usual formats, a job made from another joined to its projects and a run's step tied to its project (`starts.rs`, `projects.rs`), a library's volume fetched and made one document (`library.rs`), the question sets' library opened in the data folder, shared, and a saved set found by name (`questions.rs`), Keep and Set aside's words in every interface language and a quick decision's sort shown and applied (`decided.rs`), the researcher's consent answered to the engine from the settings as they are now and asked by the command line before it agrees for one run (`consent.rs`). The middle of a launch, the same in both shells: the providers and embedders made, and the engine made and configured (`launch.rs`); each shell keeps its own head (the folder held, the job database opened) and tail (what it recovers). The order a server's change is published in, consent withdrawn first (`servers.rs`, `ToSave::publish`, `ToRemove::publish`). What differs between systems is in `folders/`, one file per system. | `engine`, `projects`, `dictionary`, `search`, `diagnostics`, `storage`, and others only to wire them up |
| `app` | Tauri shell: commands, events, settings, the system keychain, the researcher's servers (`servers.json`, `commands/servers.rs`), a quick decision's table and a job's results written again into a folder (`commands/decisions.rs`), what differs between Windows and macOS (`platform/`), packaging; the test build's overrides (`test_overrides.rs`, debug builds only, never released); the logs and `panic.log` (`logging.rs`) and gathering the diagnostics file (`commands/diagnostics.rs`, `commands/servers_running.rs`); the data folder settled at launch and Settings' *Storage* (`storage.rs`, `commands/storage.rs`); Settings' *Command line*, the one change the app makes outside its folders, the command line put on the `PATH` and taken off (`platform/command_line/`, one file per system, `commands/command_line.rs`, `nsis/` for the uninstaller's part); the local loopback channel that lets `kalamu-cli` hand commands to the running app's live engine (`ipc.rs`, #345), a handed command changing the app's own settings, keys, servers and offline engines through the `Host` it implements there, and the window told of it (`state-changed`); progress gathered on its way to the window, and the window told when some was lost (`forward.rs`). What a shell does without a window is `shell`'s, which the app calls as `cli` does. Ollama found on this computer and a suggested model's download (`commands/ollama_here.rs`, `commands/ollama_pull.rs`), outside the engine as the offline engines' downloads are. | `engine`, `projects`, `dictionary`, `search`, `diagnostics`, `storage`, `shell`, `cli`, and others only to wire them up |
| `cli` | `kalamu-cli`, a second shell beside the app with no window: a saved pipeline run on files or on public YouTube links (`https://`, read as New job reads them, with `--out`), with folders walked as New job walks them, `--dry-run` for the estimate alone and `--text-of` for a finished job's frozen text; jobs listed, followed, resumed, retried, renamed, deleted, their text printed and exported (`jobs.rs`, the export written by the engine); projects organised (`projects/`: projects, documents, collections, tags, jobs tied, a project file, memos, exports, a project's search, search by meaning and themes, and its texts read as a whole, `reading.rs`); pipelines, prompts and workflows exported and imported, prompts edited, workflows saved and their runs started, followed, approved, resumed (`pipelines/`, `prompts/`, `workflows/`); servers of the researcher's own, Ollama on this computer and offline models (`servers/`, `ollama.rs`, `offline.rs`); Settings read and changed, keys saved, tested and removed, spending, the data folder, the database's copies, the diagnostics file (`settings.rs`, `keys.rs`, `spending.rs`, `storage.rs`, `copies.rs`, `diagnostics.rs`, `about.rs`); the comparisons, scores, agreement and differences (`compare/`), samples (`sample.rs`), an interview analysed (`starts.rs`), a quick decision's questions from a saved set or a file and its resolution (`pipelines/questions.rs`), the options typed and their checks (`pipelines/choices.rs`, `checks.rs`) and each file's answers said once it ends and by `text` (`commands/decided.rs`) and kept and set aside at a threshold (`decide.rs`), the thresholds checked on a sample (`calibrate.rs`), a library's IIIF volume read and run (`library.rs`), export profiles, QDA files and a table of contents' items (`projects/profiles.rs`, `projects/qda.rs`, `units.rs`), a quick decision's question sets (`questions/`), and under `projects/` descriptions and references, the dictionary, pseudonyms, a screening, a selection compared; `run` in `commands/` (a saved pipeline or none, files, a project's documents, a library's volume); the catalogue's models listed and the list refreshed (`catalog.rs`), in English lines or JSON lines with stable exit codes (`exit.rs`); keys from `KALAMU_<PROVIDER>_API_KEY` then the keychain (`keys.rs`); the data folder held against the app when standalone, or delegated to the running app's live engine over a local loopback channel (`ipc.rs`, `session.rs`, #345). What both shells do at launch and around a call it takes from `shell`, as the app does, never a copy. Shipped beside the app in the Windows installer, the macOS disk image and the `.deb` (`scripts/build-kalamu-cli.mjs`, `tauri.cli.*.conf.json`). Every feature of the app is to be reachable here too, or listed with why not in `docs/command-line-parity.md`. Only `app` depends on it (for the IPC runner). | `engine`, `storage`, `projects`, `dictionary`, `search`, `diagnostics`, `shell`, and others only to wire them up |

Beside the crates, two helper programs live under `helpers/` (neither is a library, and each
depends on one internal crate alone, `speech-protocol`):

- `helpers/whisper-vulkan`: whisper.cpp built with Vulkan, shipped next to the app on Windows
  and Linux like llama.cpp's programs and started by `offline` (`speech_helper.rs`). It speaks to
  it through the `speech-protocol` crate and includes `offline`'s `whisper/engine.rs` by path, so
  both decode the same way.
  It needs LunarG's Vulkan SDK, so `--workspace` commands exclude it where there is none
  ([decision](docs/decisions/2026-11-08-whisper-graphics-processor.md)).
- `helpers/transcribe-helper`: `transcribe-cpp` (Cohere Transcribe 2, CPU-only), shipped next
  to the app on every system and started by `offline` (`cohere/mod.rs`, `speech_helper.rs`). It
  uses the `speech-protocol` crate, as `whisper-vulkan` does, so both helpers speak one protocol
  without linking two ggml libraries into one process
  ([decision](docs/decisions/2026-12-14-cohere-transcribe-2.md)).

`crates/shell/` (`kalamu-shell`) is a crate the app and `kalamu-cli` both depend on, so the two
shells launch the same way and hold the same types: a change to how the app finds its folder, its
settings, its keys, its servers or its providers is made there, and both follow it. Nothing in it
uses Tauri, and it knows neither shell
([decision](docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).

Key traits, defined in `core`:

- **`Provider`**: declares its capabilities (tasks, accepted inputs, languages, limits) and
  processes one prepared piece; says where its files go (`reach()`: this computer, a company's
  service, a server on the network) and, for a server of the researcher's own, its name and
  address (`server()`). The engine never matches on a provider's name, nor a provider on a
  model's: what shapes a model's request is a catalogue field, passed in `Tuning`.
  A provider may also say which exact model it holds under a name (`identity()`), how a model
  is running on its server (`loaded()`) and that changing model is costly
  (`changing_model_is_costly()`), each nothing by default: the engine asks, and never guesses
  from a name. A provider with a batch service (economy mode) hands it over as a `Batching`
  (`batching()`, nothing by default), which holds every batch method: having the service and
  implementing it are one thing.
- **`Exporter`**: turns stored results into one format. Adding a format touches nothing else.
- **`JobStore`**: persistence used by the engine (jobs, results, snapshots, a comparison's frozen
  reference, workflow runs, the spending ledger and each job's limits), so
  the engine can be tested with an in-memory store.
- **`ProjectStore`**: persistence of projects, kept apart from `JobStore` so organising work
  never reaches the code that runs it.
- **`DictionaryStore`**: the researcher's dictionary decisions (entries, pairs kept apart, the
  replacements of a pseudonymised copy, which never enter a project file), apart from both.
- **`SearchIndex`**: the project search's index, a file of its own derived from the job store
  and made again from it, so losing it loses nothing.
- **`Embedder`**: what a provider of embeddings declares and does, cloud, local or a server of
  the researcher's own, as `Provider` is for a job's pieces: limits per call, readiness, where
  its texts go (`reach()`, which consent and a kept project ask), the version of a model it
  serves now (`version()`, a server's digest; none for a name that stands for one model), and
  some texts turned into vectors of length 1 with the tokens billed.
- **`VectorIndex`**: the search by meaning's vectors, chunk by chunk and kept apart by model
  and length of vector (an `EmbeddingSpace`, whose model carries a server's version as
  `name@digest`), a file of its own derived from the job store;
  losing it loses only what embedding the text again costs.
- **`ProjectArchive`**: a project saved as one file (its rows, the texts it froze, its
  originals when chosen) and opened again as a new project, all or nothing; implemented by the
  job database, whose tables the file holds.
- **`EmbeddingLog`**: in the job database, each project's model, the researcher's consent to
  send its text (withdrawn for every project when a server's address changes or it is
  removed), and each preparation run with its cost, so the cost outlives the vectors.
- **`SourceDocuments`**: read only, the project documents a job's source is, for the files
  written from its results, and the projects kept on this computer (`kept_here`), asked before
  work that would leave it; the shell implements it, so the engine never organises a project.
- **`Consents`**: read only, whether the researcher agreed to send their files to a provider,
  as the shell's settings stand when asked; the shell implements it, so the engine enforces
  consent without keeping it.

Rules that keep this modular:

- **Adding a provider, model, export format or prompt preset is local.** A new provider is a
  new module plus one registration line; a new model is a catalogue entry (and, when its provider
  names it the replacement of an older one, a `successor` on that one, never its removal), with
  `revision` raised in `catalog.json` at every change and no value older releases refuse, which
  the *Model list* workflow checks; a new format is a new exporter. If it needs edits in several crates, the design is wrong: fix the design first.
- **A rule lives in `core` only when it is pure and shared.** A rule that takes values and
  gives values (no file, no database, no network, no clock but the one it is handed) and that
  more than one crate above `core` needs, or both shells, belongs in `core`. A rule one crate
  alone uses stays in that feature's crate, and moves down to `core` the day a second crate
  needs it, never by one crate depending on another beside it.
- **A server of the researcher's own earns each task in a trial.** Its models' catalogue entries
  are written from what three small requests showed (an answer, a bundled picture read, a form
  of two fields filled), never from what the interface or the researcher declares
  ([decision](docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)). Whether work
  leaves the computer is asked through `Provider::reach()`, never `needs_key()`, which says only
  that a key must be there. A server is on this computer when its address is and the researcher
  has not ticked *This address leads to another computer* (an SSH tunnel's end): one function,
  `kalamu_core::address::server_on_this_computer`, answers it for `reach()`, the catalogue and
  the shells, and Kalamu never guesses a tunnel from the port
  ([decision](docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)). The catalogue with the servers merged in (`Catalog::with_servers`,
  handed to the engine by the shell's one `use_catalog`) is never written to the cache nor
  passed through the downloaded list's checks, and a downloaded list that names a server fails
  them.
- **A project kept on this computer is refused work that leaves it, in the engine.** Every path
  that makes or starts work (a job created, started, resumed or retried, a workflow run or step,
  a passage or region asked, the search by meaning, an answer from its passages, a sample's next step) asks `kept.rs` before
  it sends, through `reach()` and the projects the shell gives the engine
  (`SourceDocuments::kept_here`); the shell asks the same before consent. A new way of making
  work asks it too, with a test in `tests/kept.rs`
  ([decision](docs/decisions/2026-11-28-a-project-kept-on-this-computer.md)).
- **Nothing is sent off this computer without the researcher's consent, in the engine.** The
  same paths (a job created, started, resumed or retried, a workflow run or step, a passage or
  region asked, an answer from the search's passages, a synthesis or a brief, a sample's next
  step, a comparison) ask `consent.rs` for every provider whose `reach()` leaves this computer;
  one on this computer is never asked about. What the researcher agreed to stays the shell's to
  keep: the engine reads it through `Consents`, which `kalamu-shell` answers from the settings
  as they are now (`consent::Agreed`, a required part of `launch::engine`), and an engine handed
  none sends nothing out. The command line's `--allow-send` agrees for one run through
  `Engine::consent_for_now`, held until the command ends and never written. A shell asks earlier
  only to word its own question (`Engine::unconsented` for the window, `consent::to_ask` for
  the command line), never as the guard. A new way of making work asks consent in the engine
  too, with a test in `tests/consent.rs`. The search by meaning keeps its own consent, per
  project, in `Meaning`.
- **What differs between operating systems lives in one place per layer.** In the shell,
  `src-tauri/src/platform/` (and, for what the command line shares, `crates/shell/src/folders/`: the data folder's place, the logs, the system's version, the folders a cloud service syncs or the system redirects; for
  Settings' *Command line*, `platform/command_line/`), one file per system with the same items; in the interface,
  `src/lib/platform.ts`; in Tauri's configuration, `tauri.<system>.conf.json`. The crates below
  `app` never match on the system: they receive what they need as values (the player's formats
  through `EngineConfig`), and `cfg` stays only where the C runtime or the system's own API
  differs. Adding a system is one more file per layer. Kalamu ships for Windows (x64, ARM64)
  and macOS (Apple Silicon); CI builds and tests all three.
- **No hard-coded interface text.** The interface ships in English first, but every visible
  string, including error messages and tips, goes through translation files from the first
  screen, so French and German are added without touching code.
- **The front end only talks to `app` through typed commands and events**, with types generated
  from Rust so both sides cannot drift. No business logic in the front end: whether a model can run now, and what keeps a set-up from starting, are read from `task_choices` and `resolve_setups` (`src/lib/taskChoices.svelte.ts`), never worked out from the key list or the offline status. A command has four
  places, held together by tests: its handler, `COMMANDS`, its capability, and the bridge's
  call in `src/lib/tauri.ts` or a bridge module beside it (`tauriCited`, `tauriProjects`, `tauriReading`,
  `tauriServers`, `tauriStorage`, `tauriCommandLine`, `tauriQuestions`, each in the test's `BRIDGE` list) with its argument names
  (`src/lib/commands.test.ts`). A command that reads the database or the disk is `async` and
  does so through `commands::off_thread` (`with_state`, `with_app`): a test in `src-tauri/src/lib.rs` fails on a
  synchronous command handed the app's state outside its short list of exceptions; the shell locks through `crate::lock`, which recovers
  a poisoned lock, and names an error by an `errors::id` constant.
- **The command line reaches what the app does, by the same code.** `kalamu-cli` calls the
  engine, the library crates and `kalamu-shell` that the app's commands call. Work that lives in an
  app command (`src-tauri/src/commands/`) and that the command line needs moves down first: into
  the crate whose job it is, or into `kalamu-shell` when it is the shell's wiring and uses no Tauri,
  so both shells call one implementation. A subcommand that copied it would drift from the app.
  Its output is English lines or `--json` lines, whose event names are listed in
  `crates/cli/src/tests/events.txt` (a test holds the list to the code: a name added or renamed
  changes it), its exit codes in `crates/cli/src/exit.rs`, and
  its tests run a stand-in provider on a temporary data folder (`crates/cli/src/tests.rs`).
- **A job runs one or more set-ups** (provider, model, prompt, settings) over the same sources,
  from the first version of `core` and `store`. A normal job is simply a job with one set-up, so
  comparison mode is not bolted on later. Results are keyed by source piece and set-up.
- **AI output is immutable.** User corrections and review status are stored as a separate layer
  on top of it; exporters read the corrected view, provenance records both.
- **Every piece of work is resumable.** Anything that calls a provider goes through the engine,
  which records it in the store before and after. No side channel that bypasses the cache. A
  workflow step is a job like any other, and only the engine decides when one starts.
- **Async with Tokio**; cancellation and pause are explicit, not by dropping tasks mid-write.
- **Errors**: `thiserror` types in library crates, with messages a researcher can understand at
  the edge; `anyhow` only in `app`. No `unwrap()` or `expect()` outside tests and startup:
  Clippy denies both, so startup code that needs one says why in an `#[allow]`.
- **Secrets** never leave the system keychain except into the request that needs them, and never
  reach logs, the store or `provenance.json`.

## Testing

- Unit tests in each crate; providers tested against recorded responses, never live APIs in CI.
- Golden-file tests for every exporter.
- A test that counts the job database's calls or has one fail wraps it in
  `kalamu_core::test_support::WatchedStore`; a method added to `JobStore` is added there too.
- Resume tests that stop a job mid-run and check that it restarts without repeating or losing
  work.
- `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test --workspace` pass before every
  commit, plus the front end's lint and type checks.
- A release that changes the job database's schema or a stored record adds that release's
  database to the fixtures CI migrates (`crates/store/fixtures/make.sh <tag>`).
- The app driven: `npm run test:app` drives a test build (`--features test-overrides`) against
  a stand-in provider, on Windows; a renamed English label can break `e2e-app/` as it breaks
  `e2e/`.
- The live check (`src-tauri/examples/live`) calls the providers' real services and spends
  the maintainer's money: it runs by hand or from `live.yml` only, never from an agent without
  being asked, and its own tests use stand-ins.

## Pull requests

- **Every pull request targets `main`.** One built on another branch waits until that branch
  is merged, then is rebased onto `main`; or it is retargeted to `main` before it is merged.
  A pull request merged into a branch that already reached `main` never reaches it: #99's
  work was lost that way until #101 replayed it.
- **Clean up after merging.** Once a pull request is merged, remove its worktree
  (`git worktree remove`) and delete its local branch; `git fetch --prune` drops the remote
  one. Every few pull requests, or when `git worktree list` or `git branch` grows past a
  handful, sweep the lot: a branch can go once `git cherry origin/main <branch>` shows no `+`
  line (squash merges included) and its worktree has nothing uncommitted. Anything else is
  asked about, not deleted. Never delete the remote `stats` branch: it is never merged, and
  `.github/workflows/stats.yml` writes the repository's daily statistics to it.

## Releases

- A final version tag publishes only after a `vX.Y.Z-rcN` candidate of its commit, or of an
  ancestor with only documentation changed since, and the `release` environment's approval,
  which the maintainer gives after the test pass and an agent never does
  ([development.md](docs/development.md#releases)). Candidate tags are kept: the gate reads them.
- The version moves in four files together: `package.json`, `src-tauri/tauri.conf.json`,
  `Cargo.toml` and `CITATION.cff`, whose `date-released` is the day the release goes out;
  `scripts/check-version-files.sh` checks them in CI and at the tag.
- `rust-version` in `Cargo.toml` equals the channel in `rust-toolchain.toml`; CI checks it, so
  a toolchain update moves both.

## Architecture checkpoints

Stop feature work and review the whole architecture, not just the current change:

- at the end of each milestone (e.g. first end-to-end job, second provider, offline mode,
  first release);
- before adding the second implementation of any trait, when the abstraction is first tested;
- when a crate wants a new dependency on another internal crate, or a file passes ~500 lines;
- when a change needed edits in more places than expected.

At each checkpoint:

1. Re-read the specification, the roadmap and this file against the code as it is now.
2. Check that dependencies still point inwards and each crate still has one job.
3. Look for duplication across providers, exporters or media steps that belongs in a shared
   helper, and for abstractions that turned out to be unnecessary.
4. Check that resuming, caching, progress and provenance still cover every path.
5. Write down what changed and why as a short entry in `docs/decisions/` (date, context,
   decision, consequences), update this file, the specification, the roadmap and the README if
   needed, and refactor before continuing.

Summarise the checkpoint findings for the user before resuming feature work.
