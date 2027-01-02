# Architecture, crate by crate

Which module holds what. The rules are in [AGENTS.md](../AGENTS.md), with each crate's job in one
line and what it may depend on; why things are so is in the [decisions](decisions/). Keep an
entry true in the pull request that changes its crate.

## `core`

- Domain types (job, source file, piece, result, provenance, task, language), the traits below,
  errors, the pure rules both shells and several crates share (agreement between readings, what
  needs attention, a sample's steps: values in, values out, no I/O), and the shared readings of
  stored results (a document's results, corrected text, speakers' names, the words said in a
  transcript without them, `speakers.rs`; a job's pieces and corrections read once and looked up by
  set-up and source, and what its answers were billed, `job_reading.rs`, `JobReading`,
  `CorrectionIndex`, `Priced`).
- Where a provider sends its files (`Reach`), which work touches a project kept on this computer
  (`KeptHere`), the researcher's consent to a provider as the engine asks it of the shell
  (`consent`, `Consents`), a text's names replaced by the dictionary's pseudonyms (`pseudonym`;
  `matching` finds them as a page writes them, `remains` lists the parts of them left in the
  copy), and a translation's glossary read and the terms a page holds found by the same matching
  (`glossary`), a photograph's preparation and its place in a page's cache key (`prepared`), the
  one rule for a server's address and whether a server is on this computer, its address and the
  researcher's *leads to another computer* box (`address`, `server_on_this_computer`), whether an
  address goes no further than this computer's network (`on_this_network`) and how a server is
  spoken to (`Dialect`), and what a server's listing says of it and its models
  (`found`, read by `providers`, mapped by `catalog`).
- An analysis that quotes its text (`analysis/cited.rs`): its quotations looked for and placed
  (`cited/place.rs`), its parts brought together (`cited/consolidate.rs`), the researcher's changes
  to it (`cited/edit.rs`), and each answer with its passages, what it lacks and who vouches for it, as
  every file, table and count reads them (`cited/links.rs`), and as the cells of a row, the same in one
  analysis's export and in the comparison table's (`cited/rows.rs`). What became of a passage in a text
  corrected since (`cited/since.rs`).
- The characters a passage of a frozen text holds, counted from the nearest place kept (`snapshot/spans.rs`),
  and a quotation found there whatever its spaces, quotation marks and accents are written with
  (`snapshot/forgiving.rs`).
- A project's coded export as its exporter is handed it (`qda`).
- A text file's bytes read as words, whichever encoding it is saved in (`text_reading`).
- A transcript's timed lines (`timed`): read from a text that writes its times, joined at a cut, and as a
  correction leaves them (`timed/left.rs`), the researcher's words laid back on a model's lines
  (`timed/laid.rs`), what one voice says on end joined into a turn (`timed/turns.rs`), and where they say
  nothing for a minute or more (`timed/wordless.rs`).
- Lines sent to a model under a number and read back by it (`numbered`), and small rules on words: a text on
  one line, each of a list once (`words`).
- A subtitle file read as such lines (`captions`): cut into its subtitles (`captions/file.rs`), their times, words
  and voices read, the names written among the words found (`captions/names.rs`), what the researcher is told
  (`captions/told.rs`), the parts and the corrected paragraphs that keep a subtitle's times
  (`captions/lines.rs`), and what is kept of the file and of its recording (`captions/imported.rs`).
- PAGE XML (2013 and 2019) and ALTO XML (v2–v4) read offline as placed extractions (`ocr_xml`:
  `ocr_xml/page.rs`, `ocr_xml/alto.rs`, and what is kept of the imported extraction and its optional
  paired scan with page-count and proportion checks in `ocr_xml/imported.rs`).
- Which way a line of text reads, where each of its characters is seen, and the way back, a line in the
  order it is read from the places of its letters (`direction`, `direction/read.rs`).
- An accent a model wrote apart from its letter joined to it, in every answer before it is stored
  (`accents`).
- The words of a page in letters of an alphabet that its languages do not use, the alphabet of a letter and the
  one most of a text is written in (`alphabets`).
- The figures of every script and Roman ones (`figures`).
- What in a translation is worth reading against its original (`translated`): both texts cut into passages
  (`translated/passages.rs`), matched in order (`matched.rs`), their numbers compared however they are written
  (`numbers.rs`), and the glossary's translations looked for as a sentence inflects them (`terms.rs`).
- What stands inside a word without being a letter of it, for the search and for a name to be replaced
  (`letters`).
- The tags of the tables that models write in HTML, which what compares, counts or looks for words passes
  over (`table_tags`), HTML's entities as the characters they name (`entities`), and a stored answer that
  lost its tables (`tables_apart`).
- What a file Kalamu writes may be called, what a system refuses in a name or keeps for itself, and the
  place a path names however it is typed (`file_names`); version numbers compared (`version`).
- The exact model behind a name, where a result was read and what wrote an answer that no
  document's provenance tells of (`identity`), how a model runs in memory and per-answer timings
  (`model_load`).
- The key an answer that came in a project file is kept under, which no request made here gives
  (`brought`).
- A description's date read as written, for comparing and for placing in time (`dated`), a Hijri
  year told beside the same one of ours (`dated/calendars.rs`), and centuries that share one word
  (`dated/centuries.rs`).
- Which of a document's results is its text, and what a document is read in when its text is wanted
  (`tied`).
- Which collections each document of a project is in, grouped once for what asks it of every
  document (`members`).
- Which folders a project looks in for what is new, and what tells a new file from one it holds,
  one left out and one that was there before (`new_files`).
- A project's documents given to a pipeline once decided: whose decision each carries, what became of it,
  how two selections compare, and the fingerprint of what was shown (`handoff`), and what an earlier job of
  the same version has read already (`handoff/since.rs`).
- A document's reference kept whole from a library, with who made the work and when (`reference`).
- The works a publication cites (`bibliography`), a set of records whose columns say which part of a reference
  they hold: a document's references gathered from its pages' rows (`bibliography/gathered.rs`, a value cut by a
  page break in `merged.rs`), changed one at a time beside the model's rows (`edit.rs`), the citation key each
  keeps (`keys.rs`), who made a work and the dash that stands for them (`names.rs`), why one is to be checked
  (`doubts.rs`), what its files are made from and what a format has no place for (`files.rs`), and the pages a
  bibliography seems to be on (`printed_at.rs`, the headings it knows in `printed_at/headings.rs`).
- The pages of a document chosen to be read, written and read as a researcher types them (`page_ranges`).
- A researcher's draft as it is read (`draft`) and a report handed to its exporter (`report`).
- What is spent (`spending`: a ledger's line, a job's limits, the margin past an estimate).
- No I/O.
- An Ollama download's stages (`pull`).
- Pages read in blocks (`page_blocks`): the prompt Soma-1X Lite was trained with and its answer
  read, for the Soma that `offline` runs and a model of the researcher's own server that answers the
  same way.
- A quick decision's questions and answers (`decision`): a question set checked and held to a
  model's limits, keys made from a question's text, answers stored as probabilities only, the
  answer chosen and Kalamu's own confidence derived from them, an answer checked against its
  questions, and a file's pieces combined when read (`source_answer`, which every file and the
  command line read).
- llama.cpp's System One request and answer (`decision/system_one.rs`: the questions as
  `/v1/systemone` takes them, its probabilities read back), for every server that speaks it.
- What a quick decision's answers say (`decision/read.rs`) and where its files fall at the thresholds
  of one question or several, kept, to check or set aside (`decision/sort.rs`), what a sample
  decided by hand says of the thresholds (`decision/calibrate.rs`), and blind sample CSV
  export/comparison with two-person agreement (`decision/sample_sheet.rs`, reusing `agreement.rs`'s
  `binary_agreement`): the values and pure rules the shells, projects and interface share.
- The rules that make them are `engine`'s.

## `catalog`

- What each model is, reads, costs and suits, and the licence each downloaded one is published
  under, read from there by Settings, the command line and the third-party notices (`model.rs`).
- Model catalogue: loading, refreshing, capability queries (tasks, inputs, languages, limits,
  prices), and each model's line: the successor its provider names, retired models, ids once
  used (aliases). What a downloaded list may be (`checks.rs`), and what makes no sense in one,
  part by part (`checks/sense.rs`).
- The researcher's own servers and their tried models (`own/`), merged into the catalogue and
  never refreshed, an embedding model among them listed for the search by meaning
  (`own/embedding.rs`), a decision model among them offered for quick decisions beside the
  decision models once its trial showed it (`own.rs`, `DECISION_QUESTIONS`), and what Settings
  sends and receives while one is added, a server's listing turned into what Settings shows of
  it (`own/found.rs`).
- Decision models, for quick decisions alone, in a list of their own (`decision_models`,
  `decision.rs`) that releases before it ignore, a cloud one (Gemini Decision 2) and one run on
  this computer (d1-2B, under `local-llm`), each with the most questions a request takes and the
  resolutions it reads pictures and pages at, with the tokens a page costs at each.
- The models Kalamu suggests to download with Ollama on this computer, shipped with the app and
  never downloaded (`own/suggested.rs`, `ollama_suggested.json`), and whether Ollama found there
  is already added (`own/here.rs`).
- The set-up a new job starts with: the models a task and its files are offered (`TaskChoices`),
  the first choice, each provider's default, kept-here filtering (`on_this_computer`,
  `within_catalog`), remembered offline model (`on_last_offline`), offered formats, and the
  request a set-up sends (`choice.rs`; what the files ask, the pick, the request and the answer
  to a form each in `choice/`; shared by every app form, `kalamu-cli`, and the
  interview/screening/workflow starts, #498).
- The two questions a form asks while models are chosen, answered from the catalogue and what
  the shell knows of this computer (`Readiness`): of each model offered whether it can run now
  and why not (`CannotRun`), of the set-ups chosen whether they can start and what keeps them
  (`Blocker`), written for the interface's stand-in too (`choice/ready.rs`,
  `src/lib/dev/choiceAnswers.json`).

## `prompts`

- Default and user presets, variables, import/export.
- Saved pipelines, workflow definitions and export profiles, and the record a pipeline and a
  workflow are written as (`record.rs`, its tables in `record/tables.rs`), with Kalamu's DOI as
  `CITATION.cff` names it (`citation.rs`).
- The workflow editor's rules, for both shells: what a step may read, and a step added, moved,
  removed or given another prompt with what the others read kept (`workflow_steps.rs`,
  `Workflow::edit`).
- Saved question sets for quick decisions, kept, imported and exported in a file of their own
  (`questions.rs`), and their editor's rules, for both shells: a question or a choice added,
  changed, moved or removed, and what keeps a set from being saved placed (`question_edit.rs`,
  `SavedQuestions::edit`).
- Named register check sets for pre-export validation (`register_checks.rs`, `RegisterCheckLibrary`),
  stored as JSON files under `register-checks/`, auto-bumping `version` when rules or `source_view`
  change, with import/export support.

## `media`

- Conversion and splitting: PDF pages cut with lopdf and drawn with hayro, images (a TIFF's pages
  in `image_source/tiff_pages.rs`), FFmpeg, reading text inputs; a source opened once and asked for
  its pieces (`open_source.rs`).
- The text a PDF carries: each letter with its place, as hayro would draw it (`pdf/letters.rs`), and the
  lines, words and reading order those places give (`pdf/lines.rs`).
- The files a drop of files and folders gives a task, or a project (`expand`), and each of them
  looked at as it is added: its fingerprint, what it is and its input checks from one reading,
  several files at a time (`added.rs`).
- A subtitle file opened to be imported, and the recording that lies beside it (`captions.rs`).
- PAGE XML and ALTO XML files opened to be imported, scans or PDFs matched beside them by
  `imageFilename` or stem, and scan page dimensions measured (`ocr_xml.rs`).
- A project's folders gone through (`walk.rs`): for its missing originals (`look_for.rs`) and for what is
  new in them (`new_files.rs`).
- A word processor's file, its paragraphs, tables and notes, for the text a model reads and for a draft
  whose quotations are checked: what the readers share (`written.rs`: a story and its notes put in
  order, tables, white space, the zip), and what each file says its own way (`word.rs`, its parts found in
  `word/parts.rs`; `open_document.rs` for LibreOffice; `rtf.rs` for Rich Text Format). `word/earlier.rs`
  reads a Word file as jobs made before 2.3 do.
- EPUB books (`epub.rs`: OPF manifest and spine, EPUB 3 navigation and EPUB 2 NCX table of contents, DRM
  check, chapters with their titles and notes) and saved web pages (`html.rs`, `html/parse.rs`,
  `html/article.rs`, `html/entities.rs`: charset sniffing, main-article extraction leaving out site chrome,
  shared HTML/XHTML reader for EPUB chapters).
- Input checks (spreads, resolution, skew, audio levels) returning warnings with suggested
  fixes. Whether the text a PDF carries can be read at all is `text_quality.rs`: its characters, and
  how its words are made (`text_quality/words.rs`).
- Files looked at several at once, on half the processors (`at_once.rs`).
- Photographs measured and compared, for retakes and blur (`photos.rs`), and which way a page's
  lines run (`photos/lines.rs`), asked for a PDF's pages and a TIFF's too (`photos/sides.rs`).
- A page's preparation (turn, crop, fold) applied to the decoded picture.
- Never modifies originals.

## `iiif`

- A volume from a library's IIIF manifest address: the manifest read (Presentation 2 and 3,
  collections, labels in several languages, a canvas's images, the Image API's sizes, the
  description offered) with no I/O, and its pages fetched politely into the data folder (`https`
  only, never this computer or the local network, a few requests at a time, resumable, a page
  fetched never replaced).
- Never calls a model.
- A `test-support` feature lets a shell's tests reach a stand-in on this computer.
- No real build enables it.

## `references`

- A bibliography file read (CSL JSON, BibTeX or BibLaTeX, and RIS, as Zotero exports them) from
  the bytes it is handed, an entry that cannot be read set aside alone.
- Each document of a project matched to its reference (an attachment's file name, then the
  title, on equal names only).
- The description parts a reference offers, and the reference whole in CSL JSON (`item.rs`).
- No I/O.
- Never writes, never calls a model.

## `providers`

- One module per cloud provider, each implementing the provider trait.
- And `own`, a server of the researcher's own (Ollama, or any OpenAI-style server), one provider
  per server added: found, each model tried, a reading in part refused, streaming repetition
  guard (`repetition.rs`), echoed image markers stripped (`own/markers.rs`), pages read in blocks
  (`own/blocks.rs`) by a model whose trial placed a bundled page's (`own/page_trial.rs`), OpenAI-style
  `/audio/transcriptions` (`own/transcribe.rs`, the language's name turned into its code in
  `own/heard.rs`), and its embedding models an `Embedder` of their own (`own/embed.rs`, tried in
  `own/embed_trial.rs`).
- What the two Chat Completions speakers (Mistral's chat, `own`) share, written once
  (`chat_completions.rs`).
- What every provider's requests share (`http/`: the client, sending and streaming, with
  `errors.rs` for what a failure means), a diarizing model's times and speakers read alike and its answer
  checked (`turns.rs`), and what one voice says on end cut into lines by the times of its words
  (`turns/lines.rs`).
- A YouTube video's title, asked of YouTube's oEmbed (`youtube.rs`).
- A quick decision asked of Google's Decisions API, its answer read as probabilities alone
  (`gemini/decide.rs`), and of a server of the researcher's own through System One
  (`own/decide.rs`, llama.cpp's server and Ollama, one schema, tried in `own/decide_trial.rs`),
  both answers read, and the System One questions written, by `core`'s `decision::system_one`,
  which the offline decision model shares.
- Ollama asked at its usual address on this computer (`own/here.rs`) and a model downloaded by
  it, there only (`own/pull.rs`).

## `offline`

- Whisper (`whisper/`: short-window language reuse `language.rs`, its prompt `prompt.rs`, its
  place on a graphics processor `graphics.rs`, a window decoded `transcribe.rs`), the
  models transcribe.cpp runs (`transcribe_cpp/`: Cohere Transcribe 2 and GigaAM Multilingual, each a
  `Family` in `models.rs` and a provider of its own) and Omnilingual ASR (`omnilingual/`: its network
  run in the app by RTen `network.rs`, the words read in its scores `decode.rs`, the lines they make
  `lines.rs`), and what the three speech engines share, written once
  (`transcription/`: the one-at-a-time slot that keeps a model loaded `slot.rs`, windows
  `audio.rs`, passages of talk `talk.rs`, Silero VAD, which is given quiet passages made louder,
  `vad.rs`, text clean-up `text.rs`, a window's steps `window.rs`, a
  piece's checks, its lines finished — speakers, then loops, then turns — and output).
- No engine imports from another. `SpeechEngine` is what the shells know of those beside Whisper.
- Every engine's name (`EngineName`), by which `shell`'s one list of them, the command line and the
  interface know it.
- An ONNX network opened and run by RTen, for Omnilingual ASR and the speaker labels (`onnx.rs`).
- Offline speaker diarisation in pure Rust (`diarize/`, shared by the speech models: its two networks
  `network.rs`, the features of a voice `fbank.rs`, the same voices brought together `cluster.rs`, the
  whole pass `pipeline.rs`, the lines given their speaker `align.rs`), Tesseract, the OCR vision models
  (`vision/`), the small language models for analyses, tables of contents, corrections and translations
  (`llm/`), each with its files and how each model runs in `models.rs`, the embedding model for the
  search by meaning (`embed/`: texts `text.rs`, images and recordings `media.rs`, each in a warm
  `llama-server`) and the decision model for quick decisions (`decide/`: llama.cpp's `llama-server`
  started on `127.0.0.1` with a key of each start, kept loaded for a job's pieces and ended when idle,
  with its model removed or with Kalamu, asked over plain HTTP in `llama_server/http.rs`, reached
  through `llm/`'s provider), the last four through llama.cpp run as a separate program, behind the
  same traits as cloud providers.
- What a piece asks of a language model, and what its answers make (`llm/reading.rs`). A model that
  translates well and fills a form badly is asked for plain text, over the turns of one conversation
  (`llm/plain.rs`, [decision](decisions/2026-12-29-sunflower-9b-offline.md)), of a text's paragraphs
  or of a transcript's sentences, shared out over their lines (`llm/plain/parts.rs`).
- What the four features that keep a `llama-server` warm share, written once (`llama_server/`:
  the server `server.rs`, the slot that keeps one per feature, ends it when idle or when its
  file is removed, and has the others ended when their models would not fit in memory together
  `warm.rs` with the host's residents in `host.rs`, the chat servers' arguments and answer
  `chat.rs`).
- Each model file states its memory requirement beside its name and hash (`ModelFile::memory`,
  read by `hardware.rs`), and is hashed when installed or changed, not each session
  (`verified.json` beside the files, `models.rs`).

## `store`

- SQLite job database and result cache, and the project, dictionary and search-by-meaning tables
  beside them.
- The word search's index and the vector index, each a file of its own, opened and replaced only when
  it cannot be read (`index_file.rs`). The vectors of passages (`vectors.rs`) and those of pages and
  recordings (`vectors/media.rs`) are a table each.
- A project saved as one file and opened again (`project_file/`), read as a file from elsewhere:
  its database held to the one Kalamu makes (`schema.rs`), every record read as the store reads
  its own (`readable.rs`), what it may bring in (`foreign.rs`), what its paths, names and
  addresses are on this computer (`settle.rs`), and its answers kept apart from those asked for
  here (`answers.rs`).
- Photographs' preparations (`preparations.rs`).
- The job database kept safe (`protect/`: its copies, its check, the way back from a damaged
  file, the newest copy sent to a second place and a copy brought in from another folder). A
  restore moves files in an order that says how far it came, so one stopped halfway is finished
  at the next launch (`protect/replace.rs`).
- The spending ledger and each job's limits (`spending.rs`), read for Settings › Spending.
- A comparison's frozen reference, linked to #47's snapshots (`frozen_references.rs`).
- The folders a project looks in and the files met there that it does not hold (`new_files.rs`).
- The selections given to a pipeline, each a record that outlives its job (`handoffs.rs`).
- What the researcher found right in a translation (`accepted_doubts.rs`), what they said of the
  passages documents share, with both wordings (`reuse_decisions.rs`), and opt-in register check
  sets attached to a job set-up with recorded finding decisions (`register_checks.rs`).
- A moved data folder's stored paths pointed at the new one (`relocate.rs`).
- Its lists and counts are read on a second, read-only connection, so they neither wait behind a
  running job's writes nor hold them up (`lib.rs`, `counted.rs`), the single-row reads the
  engine writes after staying on the writer.
- One job's line and the jobs' own rows are read without the whole list (`job_summary`,
  `job_heads`), and how much each project holds, one document's links and a project's tags without
  reading the project (`documents.rs`).

## `projects`

- Project workspaces: documents, collections, tags, their links to jobs, preferred results,
  whether a project is kept on this computer; the links of one collection's or one tag's
  documents alone (`links_in`).
- What a document is called until the researcher names it (`titles.rs`).
- What a document's page shows of its project, its name, collections and tags, without its table
  (`ProjectOutline`, `views.rs`).
- Descriptions filled many at once, planned first and undone (`filled.rs`), knowing nothing of
  where the values came from.
- The themes its analyses found, one row each over the documents (`themes.rs`), gathered from
  what is stored (`themes/gather.rs`).
- What a project's coded export holds, gathered from its theme matrix, with the text of the documents
  no analysis answered and those it leaves out (`qda.rs`).
- Keep and Set aside as tags, read and given in every interface language's words handed in
  (`decided.rs`), and a quick decision's sort applied to a job's documents and recorded as a
  memo on the job (`sorted.rs`).
- Its documents on a timeline, groups compared (`timeline.rs`).
- What a look for new files needs of it and what it keeps of one: the files it holds, the folders asked
  about, the files left out, and the job that last read files of a kind (`new_files.rs`).
- The documents as they were decided, what a question said of each and what each is read in, for a pipeline
  (`handed.rs`), the record of a selection given to one (`handed/records.rs`) and its manifest
  (`handed/manifest.rs`).
- The comparison table: the project's documents with what its analyses answered, one row each (`matrix.rs`).
  What is asked of it (`matrix/ask.rs`), the prompts told apart as analyses and versions
  (`matrix/analyses.rs`), the reading that stands for each document (`matrix/standing.rs`), the rows read from
  the stores (`matrix/readings.rs`), filtered, ordered and counted (`matrix/filter.rs`), and its two files
  (`matrix/export.rs`). It and the reviewed selection start from one gathering of the project (`gathered.rs`).
- Organises only: never calls a model or changes a result.

## `dictionary`

- A project's dictionary: the names its analyses listed, gathered through the corrected answers,
  and the researcher's entries, merges and pairs kept apart.
- The names that may be one though written otherwise (`alike.rs`, by the sounds of `alike/keys.rs`):
  shown to the researcher as possibly the same, and sent to a model together (`requests.rs`).
- The replacements of a pseudonymised copy, applied to a text it is given, the copy never
  stored; a word of a name it still holds, replaced too.
- The entries' translations and the glossary they make (`translations.rs`).
- Never calls a model or changes a result.

## `search`

- Project search: the corrected text of every result, kept in a derived local index and searched
  with the project's filters, each match placed in the text shown. Passages are read one after
  another, every match counted and only those the list can show kept (`listing.rs`).
- And by meaning: that text cut into chunks, what a preparation must embed, chunks ranked
  against a question's vector, documents' vectors, their neighbours and their map.
- The texts read as a whole, each document once (`texts.rs`): a word in context with its counts
  (`concordance.rs`) and quotations found and graded word by word (`quotations.rs`).
- The passages a document shares with the others (`reuse.rs`), which its text is read for one after
  the other (`reuse/gather.rs`, `reading.rs`): runs of words both have, joined into passages
  (`chain.rs`) and set side by side (`beside.rs`), what the researcher said of them held against the
  texts as they are now (`decided.rs`), and both written as a table (`table.rs`).
- Never calls a model or changes a result.

## `export`

- One module per output format, each implementing the exporter trait.
- A model's Markdown emphasis read as the review reads it (`emphasis.rs`).
- A table a model wrote in HTML read into rows and cells (`html_table.rs`), set as one in Word
  (`docx/table.rs`) and TEI (`tei/table.rs`), and as lines elsewhere.
- And the one CSV writer for the tables other crates make (`table_csv`).
- A quick decision's table (`decisions.rs`), written as CSV and as a workbook.
- The passages of an analysis that quotes its text, and the answers no passage shows, a table each
  (`cited/evidence.rs`).
- A report as a Word document (`report.rs`), and what every Word file is written with, what reads
  right to left marked so (`word.rs`).
- Where a line may be cut in a script that writes no space (`breaks.rs`).
- A register's entries joined over their page breaks (`records/joined.rs`, backed by
  `core::records::joined`), and its pre-export exceptions table and JSON report
  (`records/exceptions.rs`).
- The works a publication cites (`references.rs`): BibTeX, RIS and CSL JSON (`references/bibtex.rs`, `ris.rs`,
  `csl.rs`) from one reading of a reference's names and dates (`work.rs`, `when.rs`), and the table that says where
  each was read (`table.rs`).
- A text as TEI, by rule (`tei.rs`, its header `tei/header.rs`).

## `speech-protocol`

- What the offline speech engines and their helper programs (`helpers/whisper-vulkan`,
  `helpers/transcribe-helper`) say to each other over standard input and output: how a window is
  asked for, what each decoded line carries, the graphics processors a helper lists, and the
  framing (a length, then JSON or samples).
- A crate of its own so the helpers use it without `offline`, whose whisper.cpp cannot share a
  program with transcribe.cpp.
- No I/O beyond the streams it is handed.

## `diagnostics`

- The diagnostics file a researcher saves to attach to a report: what it holds, every log line
  cut down (paths, keys, text, addresses, the user name), the zip's layout, the size limits of
  `panic.log`.
- And reading the system's version from what each system says.
- No I/O beyond the writer it is handed.

## `storage`

- The data folder on the disk: what each part takes (read from the folders' listings), and
  moving it: the destination checked, the copy with its sizes and fingerprints, the switch at
  the next launch with the databases copied whole through a trait the shell gives (`VACUUM
  INTO`, in `store`), and the pointer beside the usual folder, written last.
- A second place for the safety copies checked (`second_place`).
- The copies made for listening cleared (`clear_listening`).
- Never matches on the system.

## `engine`

- Job orchestration: queue, splitting, calls, retries (one policy and one loop for every call
  that waits on its answer, `retry`, `retry::send`, and one way to keep its answer,
  `Engine::keep_answer`), caching, resume, progress events, cost.
- A job's pieces by set-up and source (`recorded.rs`), which what goes over its documents asks, so
  that a job of thousands is read once and not once for each.
- One pool of calls for a whole job, fed document after document (`run/sources.rs`): a document's
  pieces, then what brings them together, a table of contents' pages combined or a long text's
  parts, while the others go on (`run/opened.rs`).
- One pace per provider for every call to it (`gate`), a records document's pages read in order,
  each with the page before's last entry and keyed by it (`page_before`), and a job paused by
  Kalamu with its reason (`held`).
- Work that would send a kept project's documents off this computer refused where it is made or
  started, whatever asked for it, a text of another project read from one of them too, which says
  what it was read from (`kept.rs`, `ReadFrom`).
- The researcher's consent asked before any work is made or started for a provider off this
  computer, and given for one run (`consent.rs`). A run about to send to a provider that its start
  did not name, as every answer seemed to be there, asks then, and pauses the job
  (`Engine::agreed_to_send`).
- Workflow runs, each step a job.
- The search by meaning's calls (preparation runs and questions), consented to, retried,
  resumable and costed.
- An answer written from the passages of the search it names, one of the project's last few, whose
  passages stay in memory; checked, cached and costed (`meaning/answer.rs`).
- What every call made outside a job shares: one call at a time for an answer however many ask,
  what the cache serves a job served to it too, waited for on quitting, one rule for its estimate
  (`single.rs`). On top of it, a request from the review, a passage corrected or a region read again
  (`asked.rs`), and a project's own, that answer, a cross-interview synthesis or a brief: kept-here
  and consent checks, ceiling, key, retries, ledger line (`project_call.rs`).
- Its servers' embedders and its models replaced while the app runs, a server's model pulled
  again told apart by its version (`meaning/servers.rs`).
- Consent to the search by meaning held for one command and never recorded, beside the recorded one
  and let go when the command ends, for the command line's `--allow-send` (`meaning/consent.rs`).
- Its providers and catalogue replaced while the app runs.
- What a job would cost before it starts (`estimate.rs`): what its files give to read
  (`estimate/read.rs`) and each set-up priced (`estimate/setup.rs`).
- What is spent (`spending.rs`): a ledger line where it pays, a job paused at its ceiling or
  past its estimate. What is in flight, calls and the pieces batches hold, counted before
  anything more is sent (`in_flight.rs`), and room made for it by a run once only its batches hold
  it (`run/room.rs`). Another job's batches count as spent.
- A running job paused once Start would refuse it (`Engine::pause_if_refused`): its files kept on
  this computer since, when a shell says so (`Engine::pause_kept_jobs`), and after each wait for its
  batches.
- The answers that came in a project file, served to the jobs that came with them and to those made
  from them, never to another (`brought.rs`, over `core`'s).
- A subtitle file made into a finished job, with no model, and the recording it was made of paired with it, later
  or at once (`imported.rs`).
- PAGE XML and ALTO XML files looked at offline, imported as a finished placed-extraction job
  (single-page XMLs combined into one ordered document or separate, plus multi-page ALTO), and paired
  with scans or a PDF now or later (`imported_ocr.rs`).
- What sets two texts apart, for the comparison's colours and for the error rates (`compare.rs`), the edits
  between them counted near the shortest way first (`compare/edits.rs`).
- A comparison made from finished work (`compare_with.rs`), its reference frozen from the
  earlier job's corrections (`reference.rs`) and its scores measured against it (`scores.rs`,
  `scores/against.rs`). What two set-ups read is set side by side by the page or the minutes it
  holds, never by its number: they may have cut one recording otherwise (`cuts.rs`).
- Those scores gathered over a project's documents, by what each model was asked, and each two models on
  the pages both read (`scores/by_model.rs`; its export, `scores/by_model/table.rs`).
- The exact model each set-up's provider serves, asked at each run's start and kept with each
  result (`identity.rs`).
- What the cache serves a piece or a call made outside a job, and which answers it does not: another
  model's, one cut off short, one that lost its tables, one its provider says it would give more of now
  (`Provider::gives_more_now`), one the call refuses. Each is then asked for again and kept beside the
  first, in a slot of its own that the next ask finds, whatever was asked in between (`served.rs`).
- The names a job's files take, settled when it is recorded or the project file that brings it is
  opened: neither another kept job's (`output/names.rs`) nor those of a file of the researcher's,
  one that no job's record lists as it now is (`output/there.rs`).
- Every file Kalamu leaves in the researcher's folders, written whole or not at all through one of
  its own beside it (`output/whole.rs`), for the shells too.
- What a retry or a resume leaves as it is: the documents with nothing left to read, not opened,
  and their files, kept when the record beside them says they follow from what is stored and lists
  what stands (`output/untouched.rs`).
- The formats that need the text's place on the page, and the set-ups or files that have none of
  them because they do not report it (`output/unplaced.rs`).
- One format of a job's stored results, or of one of its sources, copied into a chosen folder
  through the names and writes of the job's own files (`Engine::export_to`, `output.rs`), for
  the command line's export.
- The files that jobs with a pipeline's models and prompts have read (`given.rs`), and those that
  Kalamu wrote from a job's files, known by the record beside them (`output/written.rs`), for the
  command line's `--only-new` and `watch`, and for what is new in a project's folders. A job's set-up as a
  pipeline, for other files to be read as its own were (`setup.rs`, `Engine::pipeline_of`).
- A result's text as the researcher left it, frozen for later work to read (`snapshot.rs`), with a
  fingerprint of what it was made from, its pieces' answers, corrections and names, which reads no
  answer (`document/rows.rs`). Whether the text changed since is told by that fingerprint, and the
  text made again only when it differs (`snapshot/freshness.rs`).
- What a selection of documents gives a pipeline: their texts made and kept only once the job is, their files
  as they are now, which of them its models take, and the fingerprint of all it asks (`handed.rs`).
- A text whose passages are quoted: sent with its passages numbered, its answer's quotations checked,
  and refused when a file has no words yet (`cited.rs`, `Engine::check_cited`); the text an answer
  quotes, as the review opens it (`cited/source.rs`).
- A publication's bibliography (`references.rs`): the pages it seems to be on looked for in the text the file has,
  the pages chosen checked, its references as the researcher left them, and one of them changed.
- What the researcher's files say of themselves, read once while Kalamu is open: how a TIFF's pages
  lie, which way each page's lines run, and how long the text of a word processor's file is (`facts.rs`).
- The pages that lie on their side, as they will be read, and how many are looked at (`sides.rs`).
- Photographs' preparations kept, given back to a source, and made for its every page at once
  (`prepared.rs`).
- Jobs deleted with their batches still waiting at a provider stopped there first
  (`Engine::delete_jobs_and_batches`), and a text source's own text read again
  (`Engine::source_text`, `plain_text.rs`), for both shells.
- How a model is running asked once a run after its first answer (`loaded.rs`), and a job on a
  provider for which changing model is costly run model by model, in passes (`run/passes.rs`).
- A comparison's request made from what the researcher chose, for both shells
  (`compare_asked.rs`).
- Model choice (`task_choices`, `resolve_setups`, the catalogue's answers given what the
  engine's providers and keys can run now, `Engine::why_not`), workflow prompt/example starters
  (`preset_pipeline`, `example_workflow`), an interview's analysis and a screening made into
  jobs, and which models can run now (`starts.rs`).
- A quick decision's answers, file by file and page by page, for both shells (`decisions.rs`,
  `Engine::decision_table`, by `decisions/read_rule.rs`), and sorted at the thresholds of one question
  or several (`decisions/sorted.rs`, `Engine::decision_sort`, by `decisions/sort_rule.rs`), and the
  thresholds checked and suggested on a sample decided by hand (`decisions/calibrated.rs`, by
  `decisions/calibrate_rule.rs` for one question and `decisions/calibrate_multi.rs` for several
  questions together).
- The terms of a translation's glossary each page holds, in its request and its cache key
  (`glossary.rs`).
- The text each page of a correction or a translation was made from, read again from its source, a PDF's pages
  together (`before.rs`).
- A job's translations looked at beside those texts by `core`'s rules (`translated.rs`), for the review, *To
  check*, the job's page and the report (`translated/report.rs`). What was told of a page is kept in memory
  while Kalamu is open.
- Opt-in local register checks evaluated on corrected literal values (`register_checks.rs`),
  surfacing broken rules separately from incomplete input in *To check* (`Signal::RegisterChecks`),
  review, the job page, and companion `.exceptions.csv`/`.exceptions.xlsx` exports.
- What there is to check on each page, for the command line: what was noticed on its answer, a translation
  that gives its text back or is worth reading against its original, and its words in letters of another
  alphabet, which the review shows too (`warnings.rs`).
- The rules it alone applies, values in and values out: a table of contents' units
  (`units/rules.rs`), a page corrected line by line (`placed/lines.rs`), a passage corrected
  from the review (`passage/rules.rs`).

## `shell`

- `kalamu-shell` (`crates/shell`): what a shell does without a window, depended on by `app` and
  `cli` and using no Tauri, so the two hold one set of types.
- At launch: the data folder's place on each system, its logs and the system's version
  (`folders/`), settings and the rules a saved setting meets (`settings.rs`), the keychain's
  entries, a key checked, saved and removed (`keychain.rs`), the servers, the providers built,
  the engine's configuration.
- And what both shells do around a call: a project's provenance written again, its file saved
  and opened, its originals found, its review list and descriptions, the models that read it
  (`projects.rs`), what is new in its folders (`new_files.rs`), the list of
  files exports wrote, a table export written beside it, a pipeline's or a workflow's
  record, and a file the researcher gives read as text (`exports.rs`), room on a disk
  (`disk.rs`), the model list downloaded and kept (`catalog.rs`), the diagnostics file
  gathered (`diagnostics.rs`), a project's search index, vectors and embedders opened
  (`search.rs`), a draft's quotations checked and written as a list and a report
  (`quotations.rs`), its theme matrix and what a synthesis or a brief sends, built there
  for both shells and written in the interface's language unless another is asked (`themes.rs`),
  its names in the order the interface lists them (`collate.rs`), a server found, tried, saved
  and removed with its consent withdrawn (`servers.rs`), the one list of offline engines with their
  files and whether each can run (`offline.rs`), a suggested Ollama model's checks (`ollama.rs`), the second place of the
  safety copies (`second_place.rs`), a dictionary's proposals asked (`dictionary.rs`), a
  document's pseudonymised copy and its frozen snapshot (`pseudonyms.rs`), a bibliography file
  matched, filled and undone (`references.rs`), named register check sets kept, shared and imported
  (`register_checks.rs`), the works a job's publications cite, counted and written as one
  file with its table (`bibliographies.rs`), a job's or a project's REFI-QDA file (`qda.rs`),
  export profiles opened, shared and imported (`profiles.rs`), the interview's and the
  screening's jobs with Settings' usual formats, a job made from another joined to its projects
  (`starts.rs`, `projects.rs`), a library's volume fetched
  and made one document (`library.rs`), the question sets' library opened in the data folder,
  shared, and a saved set found by name (`questions.rs`), Keep and Set aside's words in every
  interface language and a quick decision's sort shown and applied (`decided.rs`), the documents
  kept shown as a pipeline would read them, then made into its job and recorded, or shown again when
  something changed (`handoff.rs`, what each document gives in `handoff/given.rs`), the comparison table with
  what only the texts and the pipelines tell of it (`matrix.rs`), whether what each job read is still as it
  read it (`changed.rs`), the
  researcher's consent answered to the engine from the settings as they are now and asked by the
  command line before it agrees for one run (`consent.rs`).
- The middle of a launch, the same in both shells: the providers and embedders made, and the
  engine made and configured (`launch.rs`).
- Each shell keeps its own head (the folder held, the job database opened) and tail (what it
  recovers).
- The order a server's change is published in, consent withdrawn first (`servers.rs`,
  `ToSave::publish`, `ToRemove::publish`).
- The computer kept awake while the engine works at once, whichever shell runs it (`awake/`).
- What differs between systems is in `folders/` and `awake/`, one file per system.

## `app`

- Tauri shell: commands, events, settings, the system keychain, the researcher's servers
  (`servers.json`, `commands/servers.rs`), a quick decision's table and a job's results written
  again into a folder (`commands/decisions.rs`), what differs between Windows and macOS
  (`platform/`), packaging.
- The test build's overrides (`test_overrides.rs`, debug builds only, never released).
- The logs and `panic.log` (`logging.rs`) and gathering the diagnostics file
  (`commands/diagnostics.rs`, `commands/servers_running.rs`).
- The data folder settled at launch and Settings' *Storage* (`storage.rs`,
  `commands/storage.rs`).
- Settings' *Command line*, the one change the app makes outside its folders, the command line
  put on the `PATH` and taken off (`platform/command_line/`, one file per system,
  `commands/command_line.rs`, `nsis/` for the uninstaller's part).
- The local loopback channel that lets `kalamu-cli` hand commands to the running app's live
  engine (`ipc.rs`, #345), a handed command changing the app's own settings, keys, servers and
  offline engines through the `Host` it implements there, and the window told of it
  (`state-changed`).
- Progress gathered on its way to the window, and the window told when some was lost
  (`forward.rs`).
- A search through the researcher's folders, one of a kind at a time, with its Stop and its progress
  (`commands/looking.rs`): a project's missing originals and what is new.
- What a shell does without a window is `shell`'s, which the app calls as `cli` does.
- Ollama found on this computer and a suggested model's download (`commands/ollama_here.rs`,
  `commands/ollama_pull.rs`), outside the engine as the offline engines' downloads are.

## `cli`

- `kalamu-cli`, a second shell beside the app with no window: a saved pipeline run on files or
  on public YouTube links (`https://`, read as New job reads them, with `--out`), with folders
  walked as New job walks them, `--dry-run` for the estimate alone and `--text-of` for a
  finished job's frozen text.
- Jobs listed, followed, resumed, retried, renamed, deleted, those the open app runs paused and
  cancelled, their text printed and exported (`jobs.rs`, the export written by the engine), and their
  pages to check named (`warnings.rs`).
- Projects organised (`projects/`: projects, documents, collections, tags, jobs tied, a project
  file, what is new in its folders, memos, exports, a project's search, search by meaning and themes,
  its texts read as a whole, `reading.rs`, and an answer asked of a model outside a job, waited for and
  said with who wrote it, `answered.rs`).
- Pipelines, prompts and workflows exported and imported, prompts edited, workflows saved and
  their runs started, followed, approved, resumed (`pipelines/`, `prompts/`, `workflows/`).
- Servers of the researcher's own, Ollama on this computer and offline models (`servers/`,
  `ollama.rs`, `offline.rs`).
- Settings read and changed, keys saved, tested and removed, spending, the data folder, the
  database's copies, the diagnostics file (`settings.rs`, `keys.rs`, `spending.rs`,
  `storage.rs`, `copies.rs`, `diagnostics.rs`, `about.rs`).
- The comparisons, scores, agreement and differences (`compare/`), samples (`sample.rs`), an
  interview analysed (`starts.rs`), a quick decision's questions from a saved set or a file and
  its resolution (`pipelines/questions.rs`), the options typed and their checks
  (`pipelines/choices.rs`, `checks.rs`) and each file's answers said once it ends and by `text`
  (`commands/decided.rs`) and kept and set aside at the thresholds of one question or several
  (`decide.rs`), the thresholds checked on a sample (`calibrate.rs`), a library's IIIF volume read
  and run (`library.rs`), export profiles, QDA files and a table of contents' items
  (`projects/profiles.rs`, `projects/qda.rs`, `units.rs`), a quick decision's question sets
  (`questions/`), and under `projects/` descriptions and references, the dictionary, pseudonyms, a
  screening, a selection compared, the documents kept given to a pipeline (`projects/continued.rs`).
- The files a command names, on its line or in a list (`listed.rs`), and the project new work is made
  for, whose documents it reads or whose documents the files become (`projects/chosen.rs`).
- `run` in `commands/` (a saved pipeline, an earlier job's set-up or none; files, a project's documents,
  a library's volume), what is done to every page before it is read (`commands/pages.rs`), the pages to read of
  each file, typed or those of its bibliography (`commands/chosen_pages.rs`), and what of its files the pipeline
  has not read (`commands/given.rs`).
- The works a job's publications cite, listed, corrected and written as one file (`bibliographies.rs`, what it
  takes in `bibliographies/args.rs`, what it says in `bibliographies/said.rs`).
- A job's translations listed against their originals, passages found right, and the report written
  (`translations.rs`, `translations/args.rs`, `translations/said.rs`).
- Subtitle files looked at, imported as transcripts and paired with their recordings (`transcripts.rs`,
  `transcripts/args.rs`, `transcripts/said.rs`).
- PAGE XML and ALTO XML files inspected, imported as placed extractions and paired with scans or PDFs
  (`ocr.rs`, `ocr/args.rs`, `ocr/said.rs`).
- A folder watched (`watch/`): the files that land and have settled (`landed.rs`), whether they could
  be read at all (`check.rs`), each group read by a `kalamu-cli run` of its own (`program.rs`), what is
  said, asked and waited for at the watch's terminal (`terminal.rs`), and what ends the watch
  (`follow.rs`).
- The catalogue's models listed and the list refreshed (`catalog.rs`), in English lines or JSON
  lines with stable exit codes (`exit.rs`).
- Keys from `KALAMU_<PROVIDER>_API_KEY` then the keychain (`keys.rs`).
- The data folder held against the app when standalone, or delegated to the running app's live
  engine over a local loopback channel (`ipc.rs`, `session.rs`, #345).
- What both shells do at launch and around a call it takes from `shell`, as the app does, never
  a copy.
- Shipped beside the app in the Windows installer, the macOS disk image and the `.deb`
  (`scripts/build-kalamu-cli.mjs`, `tauri.cli.*.conf.json`).
- Every feature of the app is to be reachable here too, or listed with why not in
  `docs/command-line-parity.md`.
- Only `app` depends on it (for the IPC runner).

## The helper programs

Beside the crates, two helper programs live under `helpers/` (neither is a library, and each
depends on one internal crate alone, `speech-protocol`):

- `helpers/whisper-vulkan`: whisper.cpp built with Vulkan, shipped next to the app on Windows
  and Linux like llama.cpp's programs and started by `offline` (`speech_helper/`). It speaks to
  it through the `speech-protocol` crate and includes `offline`'s `whisper/engine.rs` by path, so
  both decode the same way.
  It needs LunarG's Vulkan SDK, so `--workspace` commands exclude it where there is none
  ([decision](decisions/2026-11-08-whisper-graphics-processor.md)).
- `helpers/transcribe-helper`: `transcribe-cpp` (Cohere Transcribe 2 and GigaAM, CPU-only),
  shipped next to the app on every system and started by `offline` (`transcribe_cpp/mod.rs`,
  `speech_helper/`). It
  uses the `speech-protocol` crate, as `whisper-vulkan` does, so both helpers speak one protocol
  without linking two ggml libraries into one process
  ([decision](decisions/2026-12-14-cohere-transcribe-2.md)).

`crates/shell/` (`kalamu-shell`) is a crate the app and `kalamu-cli` both depend on, so the two
shells launch the same way and hold the same types: a change to how the app finds its folder, its
settings, its keys, its servers or its providers is made there, and both follow it. Nothing in it
uses Tauri, and it knows neither shell
([decision](decisions/2026-12-12-a-command-line-beside-the-app.md)).

## The traits in `core`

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
  losing it loses only what embedding the text again costs. A passage's vectors leave with its
  job, those of a picture or a recording itself with its document. The text's are held in memory
  between two searches; the media's, far more of them for a book's pages, are lent one at a time
  as the file is read (`each_media`).
- **`ProjectArchive`**: a project saved as one file (its rows, the texts it froze, its
  originals when chosen) and opened again as a new project, all or nothing; implemented by the
  job database, whose tables the file holds.
- **`EmbeddingLog`**: in the job database, each project's model, the researcher's consent to
  send its text (withdrawn for every project when a server's address changes or it is
  removed), and each preparation run with its cost, so the cost outlives the vectors.
- **`SourceDocuments`**: the project documents a job's source is, for the files written from its
  results, the projects kept on this computer (`kept_here`) and a project's documents with their
  links (`material`), both asked before work that would leave it. It writes one thing, the tie of a run's step to its project's documents (`tie`), as
  the engine makes the step's job. `projects` implements it and the shell hands it over, so the
  engine never organises a project.
- **`Consents`**: read only, whether the researcher agreed to send their files to a provider,
  as the shell's settings stand when asked; the shell implements it, so the engine enforces
  consent without keeping it.
