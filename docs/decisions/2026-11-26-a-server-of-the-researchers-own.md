# 2026-11-26 · A server of the researcher's own: Ollama first, then any OpenAI-style address

## Context

Kalamu reaches four companies' services at addresses written as constants, and runs a few small
models itself. Universities and computing centres run models for their members, usually behind
an OpenAI-style address, and some researchers may send their material only there; others run
Ollama on a stronger machine in the office
([#283](https://github.com/fmadore/Kalamu/issues/283), first of the new directions of the
[review of 25 November](2026-11-25-review-safety-nets.md)). A colleague's Mac with Ollama is the
first real server to try.

What the code holds today, checked on 26 November:

- The engine's providers are fixed at launch (`Engine.providers`, no setter); only the model
  list can be replaced while the app runs (`Engine::set_catalog`).
- Every picker offers the models of the catalogue the engine holds, each for the tasks and the
  types of file its entry names (`task_rules`, `piece::accepted_inputs`). A model outside the
  catalogue is never offered; a refresh replaces the catalogue whole.
- "Offline or cloud" is one answer, `Provider::needs_key()`: it decides consent, the `engine`
  of provenance and whether a price is shown. The interface reads `ProviderInfo.local` for the
  same question.
- Provenance names a provider and a model, never an address; a result's cache key likewise.
- `openai.rs` speaks the Responses API. Chat Completions, which such servers speak, is spoken
  only by `mistral/chat.rs`.

What the servers do, read in their documentation and source on 26 November (Ollama 0.40.18):

- **Ollama cuts a request that is too long, and says nothing.** Its context is 4k, 32k or 256k
  tokens by the machine's memory. Past it, older messages are dropped, or the middle of a long
  text is removed, with a line in the server's log and nothing in the answer
  ([ollama#3839](https://github.com/ollama/ollama/issues/3839), still open). Its OpenAI-style
  address (`/v1/chat/completions`) cannot set the context nor refuse the cut. Its own address
  (`/api/chat`) can: `options.num_ctx` sets the context, and `truncate: false` with
  `shift: false` turns every overflow into an error 400.
- Ollama says what each model can do: `/api/show` lists `capabilities` (`vision`, `thinking`,
  `audio`, `embedding`…) and the model's trained context; `/api/tags` lists the models, and a
  `remote_host` for those that run at ollama.com rather than on the server.
- OpenAI-style servers differ. vLLM and llama.cpp refuse a request that is too long; OpenRouter
  compresses its middle on small models unless told not to; LM Studio's behaviour is not
  documented. Some say a model's context in their list (vLLM `max_model_len`, OpenRouter
  `context_length`, llama.cpp `meta.n_ctx_train`), none in the same field. Ollama's `/v1`
  ignores `max_completion_tokens`; `max_tokens` is read by all.
- Ollama listens on `127.0.0.1:11434`, without a key and in plain HTTP; on a network it is
  reached once its owner sets `OLLAMA_HOST`.

## Decision

### What the researcher does

One tab in Settings, **Other servers**, the only place the feature shows until a server is
added. Three steps, and nothing to describe by hand:

1. **Name and address.** A name of the researcher's choosing, an address
   (`http://localhost:11434` shown as the example), and a key only under *This server asks for
   a key*. *Connect*.
2. **Kalamu asks the server what it is and what it has.** `GET <address>/api/version` answered
   means Ollama; else `GET <address>/models`, then `<address>/v1/models`, means an OpenAI-style
   server; else the failure is said in plain words (nothing answers there; it answers but is
   not a server Kalamu knows; it refuses the key). No kind to choose. The models are listed,
   and the researcher ticks those to use.
3. **Kalamu tries each ticked model before it is listed** (*Try and add*), with three small
   requests: an answer at all; a small picture bundled with Kalamu that holds a number, which
   the answer must contain; a form of two fields, which must come back filled. Each model then
   shows what it does in two lines, *Reads pages* and *Fills an analysis's form*, each yes or
   no.

**A model is offered only for what it did in its trial.** Reading pages (text extraction, and
a region read again) needs the picture read; analyses, corrections and translations of text
need the form filled; an analysis of images and the pages of a table of contents need both,
and a table of contents' combining step the form alone; a model that did neither is not
listed. Its catalogue entry is written
from the trial (`tasks`, `inputs`), so New job, workflows and every dialog obey it through the
rules the four providers' models already obey, and the engine converts a page to a picture or
refuses a type of file as it does for them. The researcher cannot tick an ability; *Try again*
repeats the trial, after a model was updated on the server. Where Ollama says a model has no
`vision`, the picture is not sent and the answer is no.

**Transcription is not in this increment**, and no model of such a server is offered for it.
The same rule is ready for it: a model would be offered for recordings only after a short
bundled clip came back transcribed. It waits for a real server to try, since Ollama's `audio`
models and the `/v1/audio/transcriptions` of other servers return neither times nor speakers
in one agreed form. Whisper, in Kalamu itself, covers the need meanwhile. Also left out:
batches (economy mode), embeddings for the search by meaning, and the models Ollama runs at
ollama.com (`remote_host` set), which are shown in the list as not on this server and cannot
be ticked: a local address must not send a page to a company unseen.

Under *More choices*, per model, each with a value Kalamu filled: *Reads up to* (tokens),
*Longest answer* (tokens), *Price* per million tokens in and out (none by default, and the
job's cost then reads as not priced, or as nothing to pay on this computer since 9 December,
below); per server, *Requests at the same time* (1 by default).
Since 9 December, per model, *Largest side of a picture* too (2,048 pixels by default;
[#370](https://github.com/fmadore/Kalamu/issues/370), below).

### Never a reading in part

- **Ollama is spoken at its own address**, `/api/chat`, never `/v1`. Every request carries
  `options.num_ctx` (the model's *Reads up to*), `truncate: false`, `shift: false`,
  `stream: false` (streamed since 9 December, below), `options.num_predict` (the *Longest
  answer*) and `think: false` (since 9 December only to a model that thinks and takes it,
  below). An overflow
  is then an error 400, said as: the page or text is longer than this model reads on this
  server, with where to raise it. `done_reason: "length"` keeps the text marked as cut off, as
  for every provider.
- *Reads up to* starts at the model's trained context, capped at 32 768 tokens, since a larger
  context takes memory the machine may not have; *Longest answer* at 8 192, or a quarter of the
  context if smaller. The catalogue entry's `max_input_tokens` is the first minus the second,
  so the engine's own checks refuse or split a long text before anything is sent.
  **Changed on 9 December** ([#370](https://github.com/fmadore/Kalamu/issues/370), *A context
  and pictures that fit the machine's memory*, below): *Reads up to* now starts at what the
  server already runs the model with, else the trained context capped at 16,384; *Longest
  answer* at 4,096; the trial asks with a context of 4,096.
- **An OpenAI-style server** is sent `max_tokens`, and no field that only some accept. Its
  *Reads up to* is taken from the server's list where it gives one, else 8 192 until the
  researcher changes it. After each answer of a request that carried a text, the tokens the
  server says it read (`usage.prompt_tokens`) are compared with the text sent: fewer than one
  token for eight characters is refused as a reading in part, since no language is written so
  compactly. An answer without `usage` is accepted, and the guide says that such a server is
  trusted on its word. Requests to `openrouter.ai` turn its compression off.
- Thinking is kept out of the answer: `message.thinking`, `reasoning` and `reasoning_content`
  are never read, and a leading `<think>…</think>` is removed, as is reasoning that opens with
  no tag and ends at a lone `</think>` (qwen3 on Ollama under `think: false`, found on
  9 December). No reasoning level is offered
  for these models in this increment.
- A model reads one page a call.

### On this computer, or on the network

A third kind beside offline and cloud, in two halves, decided by the address alone:

- `localhost`, `127.0.0.0/8` and `::1`: **on this computer**. Nothing leaves it, no consent is
  asked, and an offline-only project ([#282](https://github.com/fmadore/Kalamu/issues/282))
  may use it.
- any other address: **on the network**. Consent is asked once, naming the server by the
  researcher's name for it and its host, in words of its own (the files go to a server someone
  runs, under that person's rules, not to a company under the researcher's account). Changing
  the address asks again.

Kalamu knows only the address: what a program at `localhost` does with a page is its owner's
affair, and the privacy policy says so. Plain `http://` is accepted, Ollama speaking nothing
else; for an address on the network Settings says that the files travel unencrypted, and with
a key, that the key does too. Only `http` and `https`, without a user name in the address.

Provenance records it: `engine` is `own`, and a new `server` holds the name and the address as
they were when the piece was read, so a result opened later, or on another computer, still
says where it was made.

### Where it lives

- **`core`**: `Reach` (`ThisComputer`, `Cloud`, `Network`), asked through
  `Provider::reach()`, whose default follows `needs_key()` so nothing existing changes; the
  engine and the shell ask it wherever they asked `needs_key()` to mean "sends something
  out". `Provider::server()` gives the name and address for provenance, `None` by default.
  `needs_key()` keeps its one meaning: a key must be there.
- **`providers`**: one module, `own`, with one file per way of speaking (`ollama.rs`,
  `chat.rs`), the finding of a server and its models (`discover`), and the trial (`trial`).
  One provider per server added, `own-<8 hex digits>` made once and kept through renames and a
  changed address, so results, the cache, consent and the key (`own-…-api-key` in the
  keychain) hang on it. Its failures name the server by the researcher's name, never "the
  provider", and a server that does not answer is not blamed on the internet connection. Its
  own limit on requests at the same time, since a waiting request would otherwise run out its
  time in the server's queue. `own::providers(client, &servers)` is the registration line.
- **`catalog`**: `OwnServer` and `OwnModel`, the researcher's entries, kept in `servers.json`
  beside the cached model list, never refreshed; and `Catalog::with_servers`, which adds each
  server as a provider (with `own`: its address, whether on this computer, whether it holds a
  key) and each tried model as a model. They are added after the list's checks, which hold a
  downloaded list and say nothing of what the researcher typed, and again after every refresh:
  the shell has one function that hands the engine a catalogue, and it merges.
- **`engine`**: `Engine::set_providers`, as `set_catalog`, so a server is usable the moment it
  is added. A job in flight keeps the provider it started with.
- **`app`**: `servers.json` read and written, the commands (find a server, try a model, save,
  remove), and the wiring. As built: `core` also holds `Dialect` and `checked_address` (with
  the `url` crate), so the address discovery keeps and the address `servers.json` may hold are
  one rule; `catalog` holds what Settings sends and receives (`FoundServer`, `TrialServer`,
  `ModelTrial`, `ServerDraft`) and `OwnServers::apply`, which takes each model's abilities from
  a trial made in the session at that address, or the one stored while the address stays, never
  from the draft. The shell maps the stored entries to the providers' configuration, one
  function for the catalogue (`use_catalog`) and one for the providers. Consent is withdrawn
  for a server whose address changed or that was removed, and `save_settings` no longer adds
  consent back from the copy it is sent. A saved pipeline or workflow that names a server since removed
  fails in plain words (`server.removed`), as a job left on it does.
- **Interface**: the tab; in New job a server is a provider like the others, under its name.
  No expert mode.

### Sharing with the app driven in CI

The packaged app's tests ([#277](https://github.com/fmadore/Kalamu/issues/277)) need a
provider at an address that is a setting. This is it: the stand-in gains the two ways of
speaking, and the packaged app is driven by adding it as a server. That work follows this
increment; `Addresses` stays for the test build, which redirects the four providers.

## Kalamu differs deliberately

- From `iwac-ai-pipelines` and `zmo-ai-pipelines`, which name each service in code and trust a
  model to read what it is sent: here a model earns each task in a trial.
- From clients that speak `/v1` to everything, Ollama included: that address cannot refuse a
  cut.

## Consequences

- A change of the specification (providers, privacy, what each task accepts), the guide in
  both languages (a page of its own, *Other servers*), `docs/privacy.md` with a new effective
  date, the roadmap and `AGENTS.md`'s table.
- `Provenance` gains a field and `engine` a value; both are added, nothing stored is rewritten,
  so no fixture database is owed.
- Two servers' models under the same name are apart in the cache, their providers' ids
  differing. A model updated on the server under its old name keeps its cached answers, as an
  alias at a cloud provider does; provenance records the digest Ollama gives. *Superseded on
  10 December 2026 (*The exact model behind a name*, below): a changed digest is another model
  for the cache, and its pages are read again.*
- To try by hand, and to write down with what failed: a job of pages and an analysis against
  Ollama on a Mac, on this computer and across a network; a model too small for its page; a
  model updated between two runs. The OpenAI-style way is written from documentation and
  recorded answers until a university's server is tried.
- Later, each with its own entry: transcription, embeddings, reasoning levels, Ollama's
  ollama.com models with consent, and the services that need their own sign-in (Azure OpenAI,
  Vertex AI, Bedrock).

Built differently from the decision above, as found when the documents were written on
26 November:

- **Provenance records the server as it stands when the files are written**, not as it was
  when each piece was read (`Engine::where_read`, `Engine::server_of`). A record per piece needs
  a stored field on each result and a migration of the job database, with a fixture for CI;
  it is left for later. Until then, a server renamed or moved between reading the pages and
  writing the files is named in `provenance.json` by its new name and address. A server no
  longer registered when the files are written (removed) leaves `engine` as `cloud` and no
  `server`, as for any provider the engine does not know. *Since 10 December 2026 each result
  also keeps the server as it stood when it was read, and provenance lists it per piece
  (`read_on`, below).*
- **The digest Ollama gives is not in provenance.** `/api/chat`'s answer carries none, so a
  page read by Ollama records no model version; the digest `/api/tags` gave at the trial is
  kept with the model in `servers.json` (`OwnModel::digest`), where it tells a model updated
  under the same name, not in the files. *Since 10 December 2026 the digest `/api/tags` gives at
  each run's start is kept with each result and is in provenance (below).*
- **A model's catalogue entry lists `TextExtraction` and `Analysis` only.** Contents,
  corrections and translations follow from `Analysis` through `Task::request_task`, as for
  every model, which is how a table of contents comes to need both abilities (*Decision* above
  says so since 26 November).
- **A job in flight takes the providers as they are at each piece**, not as they were when it
  started: the call already sent keeps its provider, and the next piece looks the list up
  again. As first built, a server changed while its job ran sent the remaining pages to the new
  address unasked, and one removed stopped the job in a state no resume could finish. Fixed on
  26 November by refusing the change instead: `save_server` and `remove_server` ask the engine
  which models of the server the running jobs use, or may start a workflow step with
  (`Engine::models_in_use`, over `kalamu_core::ahead`, tested against the job database in
  memory), and refuse (`server.in_use`, naming the server) a removal, another address or way
  of speaking, or a model in use unticked (`Saved::changes_under`, tested in `catalog`); a
  rename, limits, prices or a model added stay free. A paused or interrupted job does not hold
  the server: a changed address is caught by the consent below when it is resumed; a removed
  server makes it fail with `server.removed`, which says that a server added again is a new
  one, under a new id, to start a new job with. The confirmation before a removal says that
  such a job cannot be finished.
- **Consent was first asked only when a job, a workflow run or a dictionary proposal was
  created**, not when a job was started, resumed or retried, so a job made before its server's
  address changed sent to the new address unasked. Fixed on 26 November: `start_job`,
  `retry_failed` and `approve_step` refuse as creation does (`require_agreed`), for the job's
  providers and those of the workflow steps it, or the approval, may start (steps that have no
  job yet: `kalamu_core::ahead`), and the interface asks first through the same question as
  New job (`mayResume`, `mayGoOn`, from `providers_ahead` and `run_providers_ahead`), so the
  researcher sees the question, and declining leaves the job as it was. A provider the engine
  no longer knows is not asked about but refused (`server.removed` for a server's id). A
  passage or a region asked again was already checked at each request; the search by meaning
  checks its own per-project consent at each preparation run and question; at launch nothing
  is sent without the researcher (workflow steps are made, not started; batches are collected,
  which downloads answers and sends nothing). The checks run in the shell, which was compiled
  outside the repository against the real crates and a stand-in for Tauri; the interface's
  question is tested in Vitest and, against the sample data, in Playwright (a server moved
  under a paused job, the job resumed, the question naming the new host, declined).
- **`save_settings` keeps the consent the shell holds** and ignores the copy it is sent:
  consent is given by `consent_providers` alone and withdrawn only by a server's change of
  address or removal. This holds for the four providers too: saving settings can neither add
  nor remove an agreement any more.

## Tried by hand, 9 December 2026

The first run against a real server ([#367](https://github.com/fmadore/Kalamu/issues/367)), on
the maintainer's Windows ARM64 PC (Snapdragon X Elite, 16 GB, Adreno graphics) with Ollama
0.40.21 and Kalamu 1.13.0; every model ran on the processor alone. Across a network is left for
the Mac.

The three points the answers were written without:

- **`think: false` on a model without thinking** is accepted (`gemma3:270m`, HTTP 200);
  `think: true` there is refused with HTTP 400, `"gemma3:270m" does not support thinking`. On a
  model that thinks (`qwen3:4b`), `think: false` does not stop it: it reasoned for 4,214 tokens
  and wrote them into `message.content`, with no opening tag and a lone `</think>` before the
  answer. Kalamu now removes that too (above).
- **`truncate` and `shift` at the top level** are read: with both `false`, a text longer than
  the context is refused with HTTP 400; with neither, Ollama cuts the prompt silently (4,810
  tokens to 131) and answers with HTTP 200.
- **Ollama's words for a text too long**: "the prompt is longer than the context length
  currently available to the model; shorten the prompt, adjust the context length in settings,
  or use a model with a longer context length", which `overflows` recognises.

The recorded answers replace the written fixtures in `crates/providers/tests/fixtures/own/`.

What else the run showed, and what was done:

- **Trials** gave what was expected: `gemma3:4b` reads pages and fills the form (about 54 s,
  most of it loading the model and reading the picture), `gemma3:270m` fills the form only
  (2 s). An embedding model (`embeddinggemma`) was offered to tick like the others; discovery
  now leaves out a model whose capabilities are known and lack `completion`.
- **A page at 300 dpi** looped for 14 minutes at about 10 tokens a second until the longest
  answer (8,192), and was marked cut off, not passed as whole. A smaller page took 80 s.
- **A model too small for its page cannot happen with Ollama and a page**: Ollama raises a
  context below 2,048 tokens to 2,048 (`n_ctx_slot = 2048` for a *Reads up to* of 400), and a
  page's request is about 1,400 tokens (instructions and 256 of picture). With a longest
  answer of 200 the pages came back cut off and said so. A text too long is refused in New job
  before anything is sent; the sentence now adds, for a model of a server of the researcher's
  own, that *Reads up to* can be raised in Settings › Other servers.
- **A *Reads up to* no larger than the longest answer** was refused on saving, but the message
  stood at the foot of the form while the field kept its new value. The form now checks the two
  limits as they are typed and says so under them.
- **A model changed on the server** (`ollama cp` of another model under the name) kept its
  cached answers, as decided above; a page not read before failed with "returned no text", and
  nothing said why. Settings › Other servers now asks each saved server for its models when it
  opens and says, under a model whose digest is not its trial's, that it changed and should be
  tried again; the server form tries such a model again rather than keeping its trial. (Since 25
  December only a server on this computer or its network is asked as Settings opens, and above a
  job whose pages failed: [why](2026-12-24-faults-an-audit-found.md#what-goes-out-and-what-stays).)
  A job still does not compare digests ([#372](https://github.com/fmadore/Kalamu/issues/372); it does
  since 10 December, below).
- Left for issues: Gemma 3's `<start_of_image>` at the start of its transcriptions; nothing
  stops an answer that repeats itself before the longest answer; a model on this computer with
  no prices shows *not priced* rather than nothing to pay; *Reads up to* and *Longest answer*
  are not in the cache key, so a page read again after they change comes from the cache.

## After the first run, 9 December 2026

What the first run by hand left for issues, decided and built the same day. Nothing below has
met a real server yet: the streamed answers are written from Ollama's documentation
(docs.ollama.com/api/chat, `"stream": true`) and from the answers recorded unstreamed, and are
to be captured on the next run by hand ([development.md](../development.md#a-server-of-ones-own-by-hand)).

### Ollama's answers streamed ([#369](https://github.com/fmadore/Kalamu/issues/369))

Asked with `stream: false` through the shared client, a request ended at the client's 15
minutes, though a laptop without a graphics card can take longer over a page that is still
being read; and a stop was looked at only while a request waited for its turn, so a job paused
or cancelled left Ollama computing to the end on the researcher's own machine. Decided:

- **`/api/chat` with `stream: true`**, its JSON lines read as they come (`own/stream.rs`):
  `message.content` gathered, `message.thinking` never read, `done_reason` and the token counts
  from the last line (`done: true`), its durations written to the log for
  [#375](https://github.com/fmadore/Kalamu/issues/375). Thinking written into the content (a
  leading `<think>` block, or reasoning ended by a lone `</think>`) is removed from the gathered
  text, as before. A server that answers whole (a proxy that holds the stream back) is read as
  one line.
- **Silence, not total time, ends a request**: the streamed cloud providers' values, reused
  (`STREAMED_IDLE`, ten minutes without a byte, the answer's headers included, so a model being
  loaded has ten minutes before its first word; `STREAMED_LIMIT`, four hours in all). The time
  a large model takes to load on a slow computer is still to be measured on the Mac
  ([#367](https://github.com/fmadore/Kalamu/issues/367)).
- **A stop stops the server.** The stop signal is looked at between lines, and every fifth of a
  second while no line comes, as it already was while a request waited for its turn. On a stop
  the response is dropped, which closes the connection, which is how Ollama is told to stop
  computing; the piece returns *interrupted* and is read again from its start when the job
  resumes, as any interrupted piece. Part of an answer is never kept.
- **An `{"error": …}` line** in the middle of an answer is the failure it names, read in the
  same words as an error Ollama answers with at once: a text longer than the model reads or a
  lack of memory in plain words, never retried; anything else (the model's runner stopped)
  passing, and retried. A stream that ends without its last line is passing too.
- **The trial** goes through the same body and the same reading, as all its requests always did.
- **A server on this computer is never asked through a proxy.** The system's proxy settings can
  send even `localhost` through a university's proxy, which cannot reach it. Kalamu decides by
  the address alone (`Reach::ThisComputer`): such a server's requests, its discovery and its
  trial go through one client without a proxy, shared by every such server; a server on the
  network keeps the shared client and the system's settings, as the network may require.
- **One reading of streams.** Server-sent events (the cloud providers) and Ollama's lines are
  both cut into whole records by one `Frames` (`crates/providers/src/frames.rs`), which the
  three cloud readers now use too. `receive_streamed` is not reused for Ollama: it waits for a
  whole message and knows no stop signal, where Ollama's reading needs both to stop and to end
  early.
- **The OpenAI-style way stays unstreamed.** Chat Completions' stream differs from server to
  server: the token counts come only when `stream_options.include_usage` is asked, which some
  servers ignore, and the check of a reading in part needs `usage.prompt_tokens`. Its requests
  keep `stream: false`, the client's 15 minutes and a stop seen only before sending; streaming
  them is a later question, to be decided once a university's server is tried.
- **Where it lives**: `own/stream.rs` (the reading), `own/failure.rs` (a server's failures,
  moved out of `own.rs`, which was near 500 lines), `frames.rs`.

Tested on Linux against streams written as fixtures (`fixtures/own/ollama_stream_*.ndjson`: a
whole answer, an answer cut at its length, an analysis, an error line), on a paused clock for a
stream that goes silent (ended at ten minutes, not at nine) and for a stop between two lines;
against a stand-in server that sends part of an answer and waits, to show that a stop closes the
connection; against a stand-in proxy, to show that a server on this computer is reached directly
and one on the network through the proxy; and in the engine, through the real provider, a page
paused in the middle of its answer and read again on resume, nothing lost and nothing repeated.
To try by hand: a job paused while Ollama writes (its log shows the request ended, `ollama ps`
the model idle), a page that takes more than 15 minutes, and a computer whose system names a
proxy.

### An answer that repeats itself, stopped ([#411](https://github.com/fmadore/Kalamu/issues/411))

The page at 300 dpi of the first run looped on `"assais.` for 14 minutes until the longest
answer, and was marked cut off only then. With the answer streamed, Kalamu now watches it as it
grows. Decided:

- **Noticed at the end of the answer** (`crates/providers/src/repetition.rs`, no I/O, knowing no
  provider): the same stretch, of at most 400 bytes (a token, a word, a long line), ending the
  answer at least 100 times in a row and over at least 4,000 bytes (in a Latin script 4,000
  characters, about a page and a half of plain text; in Arabic about half as many). Looked for
  after every line that brings content; the comparison stops at the first byte that breaks the
  pattern, so it costs little.
- **Both thresholds, chosen so that a page is never stopped for what it holds.** A page holds a
  hundred lines or so: a register's column of *do*, *idem* or ditto marks, a ruled table's empty
  rows, dotted leaders, lines of dashes or underscores ruling a blank form, a refrain sung many
  times. Each repeats, but none reaches a hundred repeats of one stretch with 4,000 bytes of it
  unbroken at the end of the answer: eighty identical empty rows of a wide table are short of
  the repeats, five hundred dots or a hundred and fifty ditto lines short of the bytes. Each of
  these is a test, beside the recorded loop, a word, a space and a long line repeated without
  end, and a loop in the middle of an answer that then goes on. The cost of the margin: a loop
  runs to about 4,000 bytes, roughly a thousand tokens, before it is stopped, a minute or two on
  the computer of the first run instead of fourteen.
- **Stopped as a stop is**: the connection closed, so Ollama stops computing. The piece fails,
  never kept, not even in part: `ProviderError::CutOff` with a new reason, `CutReason::Repetition`,
  beside `Limit`, `Filter` and `Other`, and the code `provider.cut_off_repetition`. The failure
  says what happened and what to try: another model, or the page turned or cropped, then *Retry
  failed pages*. Not retried at once (a cut-off answer is not), which would likely loop again on
  the researcher's machine; *Retry failed pages* reads it again. Its usage counts the lines of
  content received, one token each as Ollama sends them, so a priced server's cost still counts
  what was written.
- **No change to what is stored.** A reason is added to an enum that results keep, but no result
  is ever kept with it: the piece fails instead, and its error is the sentence. No migration and
  no fixture database. The interface says the reason all the same where it says the others (the
  review's note, the queue's reason), in English and French.
- **Not asked of the server.** Ollama's `repeat_penalty` and `repeat_last_n`, and an
  OpenAI-style `frequency_penalty`, change the reading itself and would have to be recorded in
  provenance; [#372](https://github.com/fmadore/Kalamu/issues/372) decides such settings with
  temperature and seed. Nothing is sent for it.
- **Only Ollama, for now.** The detector serves any streamed answer, but the cloud providers'
  readers put the whole message back together before reading it, and would each need to gather
  the text as it comes and end early; they are left out, and so is the OpenAI-style way, which
  is not streamed. A loop there still runs to the longest answer and is marked cut off.

Tested on Linux: the detector alone (the loop, the legitimate repeats above), the stream reader
on a paused clock with the loop as a fixture (`ollama_stream_loop.ndjson`, the first run's loop
written from what was seen, shortened: the real answer ran to 8,192 tokens and was not kept),
the provider against a stand-in, and the engine through the real provider: the looping page
fails with its reason, nothing of it in the files written, then is read on *Retry failed
pages*.

### A picture's marker at the edges of an answer ([#410](https://github.com/fmadore/Kalamu/issues/410))

On the first run, a model's transcriptions began with `<start_of_image>`, the marker its picture
was handed to it under, echoed as text. Decided:

- **Left out at the very start and the very end only** (`crates/providers/src/own/markers.rs`),
  after the thinking is: a marker standing alone there, with the spaces and the line break
  after it, and any number of them in a row. Inside the text a marker is kept, as the page's
  own words: a page about these models may well print one, and a marker in the middle of a
  reading is a sign the researcher should see.
- **Known by its shape, never by a model's name**: a name a model family uses for its picture
  (`image`, `img`, `start_of_image`, `end_of_image`, `begin_of_image`, `image_start`,
  `image_end`, `image_pad`, `vision_start`, `vision_end`, `vision_pad`) between `<` and `>`,
  as `<|…|>` or closing as `</…>`, in any case; and `[IMG]`, `[IMG_BREAK]`, `[IMG_END]`. A
  word between brackets that is not one of these stays.
- **In both ways of speaking**, beside `without_thinking`: Ollama's answer gathered from its
  stream (`own/ollama.rs`) and an OpenAI-style answer (`own/chat.rs`). An answer of markers
  alone is no answer, and fails as an empty one does. The form an analysis fills is read after
  the same step, so a marker before its JSON no longer breaks it.
- **The cloud providers are left alone**: no marker has been seen in their answers, and their
  services keep such tokens out of the text.

Tested on Linux: the step alone (start, end, inside kept, markers alone, words that look like
markers kept), and both ways of speaking against a stand-in, Ollama's with a stream written as
the first run's answer looked (`ollama_stream_marker.ndjson`); not yet against a real server.

### What each model can do, read at discovery ([#368](https://github.com/fmadore/Kalamu/issues/368))

Discovery read only `vision`, `audio` and the trained context from `/api/show`, one model after
the other, and every request carried `think: false`. Since #409 a model known to lack
`completion` was left out of the list without a word. Decided, from the shapes Ollama 0.40.21
gave on the first run (`fixtures/own/ollama_show*.json`), not from documentation:

- **What is read** (`own/discover.rs`): `capabilities` (`completion`, `vision`, `thinking`,
  `embedding`, `audio`), `thinking.values` (the `think` a model takes), `details.parameter_size`
  and `details.quantization_level`, and `num_ctx` among `parameters` (used by #370, below). The
  recorded thinking model (`qwen3:4b`, a thinking-only release) gives `thinking: {"values":
  [true], "default": true}`; no recorded model lists `false` or a level among its values, so a
  model that takes `false` is read from the field's shape, not seen. Ollama's `/api/show` also
  gave the embedding model a `serving_context_length`; no other fixture has it, and it is not
  read.
- **`think` only where the server says it is taken**, a catalogue field of the model's entry
  (`think`, written from discovery at the trial, kept in `servers.json`, handed to the provider
  in `Tuning`), never a test on a name. A model that does not say it thinks is sent no `think`
  (`gemma3:270m` accepts `false` and refuses `true` with an error 400; nothing is safer). A
  model that thinks is sent `think: false`, as before, unless its `thinking.values` is given
  and lacks `false`: such a model cannot stop (the recorded `qwen3:4b` reasoned for 4,214
  tokens under `think: false`), and is sent nothing, so that provenance does not record a
  `false` the model ignored. This goes one step past the rule set for the change ("a model that
  thinks is sent `think: false` as now"), on the issue's own words, "with a value it accepts".
  Levels are [#371](https://github.com/fmadore/Kalamu/issues/371). Provenance records `think`
  only where it was sent. An entry saved before the field reads as `think: false`, as every
  request carried until now, so nothing an existing server sends changes until its model is
  tried again; a model tried since is written with `think` or `null`.
- **A model that writes no answer is shown apart, not dropped**: discovery keeps it, the
  catalogue says what it is (`Apart`: embeddings, speech, or another without `completion`), and
  Settings lists it under *Not offered for work*, with no box to tick. A model whose server
  does not say is offered, for its trial to decide. A speech model is known by `audio` without
  `completion`, a shape no fixture holds.
- **`/api/show` four at a time**, in the list's order, and never for a model with a
  `remote_host` (run at ollama.com), which stays shown and greyed out.
- **The trial, for a model that reads only pages**: where the server says the model reads
  pictures, a failed or empty answer to the text question no longer ends the trial; the picture
  is shown, and a model that reads it is offered for reading pages only, the form (a text) not
  tried. Where the server does not say, the trial ends at the question as before. Still earned
  in the trial, never declared.
- **What the server gives about each model** is shown beside its name: size on disk, size in
  parameters, quantisation, then what it says of pictures.

Tested on Linux: discovery against the recorded fixtures (what each recorded model is read as,
the embedding model kept with what it is, `num_ctx` read, no `/api/show` for a model at
ollama.com, one `/api/show` per model on the server), `think` sent and recorded only from the
catalogue's field, the trial of a model that answers only the picture, the catalogue's entry
and `servers.json` (an old entry reads `false`, a new one writes `null`), and the list in
Vitest and, against the sample data, in Playwright. Not against a real server: a model that
reads only pages (`glm-ocr`, `deepseek-ocr`), a thinking model that takes `false`, and a server
with dozens of models are for the next run by hand.

### A context and pictures that fit the machine's memory ([#370](https://github.com/fmadore/Kalamu/issues/370))

Two things Kalamu sends decide whether a model fits in the machine's memory, and both were set
without regard for it: the context (`options.num_ctx`, the *Reads up to* of every request, the
trial's included), which Ollama's memory for a loaded model grows with, and the picture, a page
drawn at 300 dpi sent whole to a server that set no limit. **This changes what *Never a reading
in part* says of *Reads up to* above**: it no longer starts at the trained context capped at
32,768, nor *Longest answer* at 8,192.

The evidence is thin, and said so: two machines and one model family. On the maintainer's
16 GB Windows ARM64 PC, processor only, `gemma3:4b` took 3.1 GB at a context of 32,768 tokens
and a page 80 s; a page's request is about 1,400 tokens for Gemma (256 of them the picture);
Ollama raises any context below 2,048 to 2,048. An 8 GB M1 Mac ran at 4,096. The figures below
are to be revisited after the next run by hand, on the Mac and with another model family.

Decided:

- **The trial asks with a context of 4,096** (`own::TRIAL_CONTEXT`), whatever *Reads up to*
  will be: enough for its picture and its form, so that trying a model does not fail for the
  memory a larger context takes. `try_model` now takes the model's name alone and sets the
  context itself; the shell no longer sends one (`TrialModel.context` is gone). Its answers
  stay at 1,024 tokens.
- ***Reads up to* suggested** (`own/limits.rs`): what the server already runs the model with,
  where `/api/show`'s `parameters` give a `num_ctx`, never above the trained context; otherwise
  the trained context capped at 16,384 (was 32,768); 8,192 where neither is known, as before.
  The trained maximum, which Settings did not show, is now said under the field ("Trained to
  read up to … tokens."), before the line that more takes more of the server's memory.
- ***Longest answer* suggested**: 4,096 (was 8,192), or a quarter of *Reads up to* if that is
  less, so it stays below *Reads up to*, which the list's checks still require.
- **Existing saved servers keep their values**: nothing is rewritten; a model's limits change
  only when the researcher changes them.
- **One context for a whole job**: every request to a model carries its entry's *Reads up to*,
  read from the server's configuration, never from the piece. A test sends a page and a text
  with different longest answers and finds the same `num_ctx` in both bodies and both records;
  the engine's test of a job on Ollama finds it in every page's request and result.
- **A largest side for the pictures sent**, a field of the model's catalogue entry
  (`image_max_side`), as the engine on this computer has one for its own models (1,536 for the
  language models, recorded in provenance): 2,048 pixels by default for a server's models, as a
  page's print and handwriting should stay legible there (a 300 dpi A4 page is 2,480 by 3,508).
  The local engine makes its picture smaller inside its provider; `providers` may not depend on
  `media`, so here the engine does it, where pieces are prepared for a request (a job's pages,
  economy mode's, a region read again: `piece::fitted`, with `media::within_side`), before
  anything is sent, for any model whose entry has a side. The provider records
  `image_max_side` in the settings of each request that carried a picture, so provenance says
  what was sent. PNG stays PNG and JPEG stays JPEG: no JPEG in this change, since nothing here
  could judge what it loses. The picture is made smaller with a triangle filter, as a
  photograph shown in Kalamu is (Lanczos took several times longer, and a page is rarely made
  much smaller); a page made smaller no longer states the resolution it was drawn at, which only
  Tesseract's ALTO reads. A researcher sets the side per model under *More choices*, beside the
  limits (*Largest side of a picture*, 512 to 7,680 pixels; past 7,680 no page Kalamu prepares
  is larger), and the list's checks refuse a side outside those bounds
  (`server.picture_side`).
- **Entries saved before the field take the default**, 2,048, rather than staying unlimited:
  provenance records what was sent, and a picture sent at 300 dpi is what #370 was about. What
  that does to the cache: a page's cache key holds the source, the piece, the set-up and the
  page's preparation (`prepared` in `core`), not the picture's size, nor *Reads up to* or
  *Longest answer* (a finding of the first run, left to its own issue). So a page read before
  the change at its full size is served from the cache when read again with the same set-up,
  with the settings stored with that answer, which name no `image_max_side`: nothing is
  invalidated wrongly, and nothing is recorded as sent that was not; but a changed picture size
  does not, by itself, make a page be read again. A region read again is keyed by the picture
  sent, so there a changed size is a new key.
- **"Not the memory to run"**: no fixture holds Ollama's words for a lack of memory; the
  message (`own/failure.rs`) still reads "more system memory" and "out of memory", as written
  from Ollama's source, and is left as it is until a real answer is recorded.

Tested on Linux: the suggestions and the trial's context in `providers`, the context the same
for every request to a model whatever the piece, a picture made to fit in `media` (PNG and JPEG
kept, a picture that fits untouched), the field's default and bounds in `catalog` (an old entry
takes 2,048), a job on Ollama through the real provider in `engine`, each page sent at 2,048
pixels on its longest side with `num_ctx` and `image_max_side` in every request and record, and
the form in Vitest and, against the sample data, in Playwright. The shell's part was written
without compiling it here. Not against a real server: the memory a page takes at the new
values, and whether 2,048 pixels keeps small handwriting legible, are for the next run by hand.

## Nothing to pay on this computer, and a cut-off page read again, 9 December 2026

Two of the points the run by hand left for issues, decided the same day.

**A model on this computer given no price has nothing to pay**
([#412](https://github.com/fmadore/Kalamu/issues/412)). New job showed `gemma3:4b` on a server on
this computer as *not priced*, as it would a company's model whose price is unknown, and a
researcher who chose Ollama so as not to pay was left in doubt. Now:

- A model of a server whose `Provider::reach()` is `ThisComputer`, with neither price typed,
  is priced at nothing by the engine itself: the catalogue it estimates and costs with gives
  it a price of $0 in and out (`spending::priced_here`, made again whenever the catalogue or
  the providers change), while `Engine::catalog()` still hands Settings the catalogue as it
  was, so the form's fields stay empty. Never by a provider's name, never through
  `needs_key()`.
- New job says *nothing to pay, on this computer* for such a row (`EstimateRow.nothing_to_pay`,
  set by the engine), and for Kalamu's own engines too, which until then showed a price of
  $0.000: the same words for the same fact. A job's summary and `provenance.json` read a cost
  of 0. A passage, a region or an answer from the search's passages asked of such a model reads
  as the engines' *at no cost*.
- Settings › Spending counts calls on this computer without a cost in a column of their own,
  *On this computer*, beside *Not priced*, which keeps only the servers on the network given no
  price. The ledger writes such a line without a cost, as it did for the engines, so the month's
  ceiling and a job's own are never reached by it, and a job is never paused past an estimate
  of nothing. Which column a line falls in is read when Spending opens, from where its server
  is now: a server moved from this computer to the network, or removed, moves its earlier calls
  to *Not priced*. A ledger line keeps the provider, not its reach; adding one for a column was
  not worth a schema change.
- A server on the network given no price keeps *not priced*: a university's or a company's
  service may charge, and Kalamu cannot know. A price typed always wins, on this computer too.

**A cut-off answer is read again when the longest answer is raised**
([#413](https://github.com/fmadore/Kalamu/issues/413)). What the engine did: a result's cache key
(`CacheKey::compute`) holds the pipeline's version, the task, the source's fingerprint, the
piece, the provider, the model, the prompt, the set-up's options (temperature, reasoning,
diarisation, timestamps, speakers, vocabulary, translation, question), the languages, the
fixes applied and the form's schema; neither *Reads up to* nor *Longest answer*. An answer cut
off (`truncated`) is stored like any other, under that key, and was served to a later job as
it was; the first answer under a key is never replaced (`INSERT OR IGNORE`). A result records
the longest answer it was asked with only among the settings its request carried
(`StoredResult.request`, the *what was sent* of `provenance.json`), under each provider's own
name; there is no column for it. An analysis cut off is an error and never stored. Within a
job, nothing reads a cut-off page again: it is finished, so *Retry failed* and resuming pass it
by.

Decided:

- **Neither limit enters the key.** *Reads up to* changes no answer that was given: a text too
  long is refused, not cut, and a refusal is not a result. A key holding *Longest answer* would
  have every paid page of every job read again after a catalogue refresh raised a model's limit.
- **A cached answer cut off at its limit is not served when the longest answer the model would
  be asked for now is larger than the one it was cut at**; the piece is read again. With the
  same limit or a smaller one, the answer is served as before. The rule is the same for every
  provider: the limit it was cut at is read from the settings its request recorded, under the
  names providers use (`max_output_tokens`, `max_tokens`, `generationConfig.maxOutputTokens`,
  `options.num_predict`, in `core`'s `cut_off`), and the limit now from what the provider
  would send now (`Provider::request_settings`). A cut-off answer whose limit cannot be read
  (one stored before requests were recorded) is read again whenever a limit would be asked; a
  request that would name no limit is served the answer kept. An answer cut off by a
  provider's filter is served as before: a longer answer would not change it. A model no
  longer served is never asked again.
- **The answer read again is kept under a key of its own**, the set-up's key followed by `+`
  and the longest answer it was asked with (`CacheKey::longer`), so the first job keeps its
  answer as it was, its corrections on it, and a third job with the same raised limit is served
  the longer answer. No column and no migration: a key is a string the job database already
  keeps, and older releases never meet one, since a key is never sent between computers.
- New job's estimate of the rest of a project and of a comparison made from finished work counts
  such a page as to be paid for again; resuming a job does not read a page it has finished.
- Saying in New job or a job's page that a result came from earlier work, with an offer to read
  it again, is left out: the job's page already marks a piece taken from the cache (*From
  cache*), and the estimates say what is taken from it.

The asks made from the review (a passage, a region) and an answer from the search's passages
keep their own keys and stored answers, and are not covered by the rule.

## Reasoning levels for the models that think, 10 December 2026

[#371](https://github.com/fmadore/Kalamu/issues/371). A model of a server of the researcher's
own had `reasoning: None`, so New job offered no level, and the engine's second try at more
thought (`more_thought`, `engine/src/piece.rs`) never applied to it. **This changes the line of
*Never a reading in part* above that offers no reasoning level, and the rule of 9 December that
sends `think: false` to a model that thinks and takes it**: such a model now gets the level
chosen. Decided:

- **The values `/api/show` gives become the entry's `reasoning`**, in the catalogue's words
  (`crates/catalog/src/own/thinking.rs`): `false` is `none`; a level the server names (`low`,
  `medium`, `high`, and `minimal` or `xhigh` should one appear) is kept by its name and sent by
  it; a model that takes only `true` has one level above `none`, `high`, as Mistral's models that
  think or do not (`none` and `high`), and is sent `true` for it. A word the scale does not know
  is left out, never sent. A thinking model whose server lists nothing is read as taking `false`
  (its trial was sent it) and `true`. Which way a level goes is a catalogue field, `think_levels`
  (the server takes names), handed to the provider in `Tuning`, never a test on a model's name.
  New job offers the levels through the same `ThinkingField` as for every model, and the engine
  asks again at the next level up to `high` when an analysis comes back empty, with no rule of
  its own for these models.
- **Off by default for every task where the model accepts off**: a new field of `Reasoning`,
  `lowest_first`, makes the lowest level the suggestion for analyses and tables of contents too
  (the bundled models keep `low` there). No run by hand has yet compared levels on these models;
  the default for analyses is **to be revisited after the next runs by hand**. A model that
  cannot stop thinking is offered only its levels, its lowest by default, for pages too, and is
  sent it (`think: true` for `qwen3:4b`, whose `/api/show` gives `[true]`): until now it was sent
  nothing, so that provenance recorded no `false` it ignored; it now records the `true` it gets.
- **Only the shape `[true]` was seen on a real server** (`fixtures/own/ollama_show_thinking.json`,
  Ollama 0.40.21). `[true, false]` and named levels are handled by rule, from Ollama's
  documentation, and tested only against answers written for the tests.
- **`message.thinking` stays out of the answer.** Its time is in the durations Ollama gives for
  the answer (`eval_duration`, logged since 9 December) and its tokens, as far as Ollama's
  documentation says, in `eval_count`, which Kalamu counts as tokens written; to be checked on
  the next run by hand. The answer that repeats itself is still looked for in the content only:
  thinking that loops runs to the longest answer.
- **An entry saved before this keeps working as it was.** `servers.json` gains `think_values`
  per model (absent before), written at each trial from what discovery read; an entry without it
  has no levels and is sent its `think`, as before. Levels are not inferred from `think`: until
  9 December every entry was saved or read as `think: false`, thinking or not, so `false` there
  says nothing of thinking. Such a model gains its levels when it is tried again (*Try again*).
- **An OpenAI-style server**: out of scope, as the issue says. Its models have no levels and are
  sent nothing about thinking.

Tested on Linux: the levels read from each shape and the suggestion for every task
(`catalog`), a trial's values kept through a save and an older `servers.json` read without them,
and the `think` sent and recorded for each kind of level against a stand-in server
(`providers`). Not against a real server: a model that takes `false` or names its levels, and
whether thinking's tokens are in `eval_count`.

## The exact model behind a name, 10 December 2026

[#372](https://github.com/fmadore/Kalamu/issues/372). A name on a server of the researcher's own
(`gemma3:12b`, or `kalamu-test` made with `ollama create`) can be pulled again or copied over
and become another model; on the Mac test day of 6 December, `kalamu-test` re-created over a
model that reads no pictures failed every page with a temporary problem, and *Try again* then
removed it saying why only in `kalamu.log`. **This supersedes the consequence of 26 November
that a model updated under its old name keeps its cached answers, and the two points of
*Built differently* that put the server in provenance as it stands when the files are written
and the digest nowhere in the files.** Decided:

- **A provider may say what it serves under a model's name.** `Provider::identity` (in `core`,
  `None` by default) is asked once for each set-up's model at the start of each run: a job
  started, resumed or its failed pages retried (`engine/src/identity.rs`). A server of the
  researcher's own answers through `providers/src/own/identity.rs`: on Ollama, the model's
  `digest`, quantisation and size in parameters (`/api/tags`), the temperature its settings
  state (`/api/show`'s `parameters`) and Ollama's version (`/api/version`), three requests at
  once, each with ten seconds, each left unsaid when it fails; on an OpenAI-style server, what
  its list of models (`/models`) says of the model, scalar values in its own words and one level
  down by a dotted name (llama.cpp's `meta.n_params`), at most sixteen, and nothing more, since
  such servers share no form for it. A company's service says nothing (its answers name their
  versions in `model_version`), nor does an engine inside Kalamu. No test on a provider's name.
- **Each result keeps where it was read** (`StoredResult::read_on`: the server's name and
  address as they stood, and the model's identity as said at that run's start), in a new
  column of the job database's `results`, written as JSON, empty for every result before it and
  for every provider that says nothing. Provenance lists the pieces read alike under `read_on`
  (and a table of contents' combining step under `merge.read_on`), so a page read after the
  server was renamed or its model pulled says so; `server` stays the server as it stands when
  the files are written. This is the provenance per piece the roadmap owed.
- **A changed digest is another model for the cache.** Rather than a second mechanism beside
  the rule of 9 December for answers cut off, the two are one walk over the keys a piece's
  answers may be kept under (`engine/src/served.rs`), all made from the set-up's key, its root:
  the root itself, holding the first answer for the piece whatever model gave it; the root
  followed by `@` and the digest (`CacheKey::identified`), holding the answer of a model whose
  digest differs from the first answer's; and either followed by `+` and a longest answer
  (`CacheKey::longer`), holding an answer read again longer. An answer whose record names a
  digest other than the one said at the run's start is never served; the piece is read again
  and kept beside it, each model then served its own answers, the cut-off rule applying to
  each. The digest is not in the cache key itself, so that nothing already read is thrown away:
  **an answer whose record names no digest** (read before this, or by a provider that cannot
  tell) **is served whatever the digest now**, and a run whose provider gave no digest is
  served any answer. An unknown model is never taken for another one, and no key read before
  changes. A new key holds no separator the root uses (only letters and digits of a digest are
  kept), and a piece that holds such a key finds the root again with `identity::root_of`.
- **Before a job starts, resumes or retries its failed pages**, the interface asks each server
  of the researcher's own the job uses what it holds now (as Settings › Other servers does when
  it opens), and a model whose digest is no longer its trial's is said, with *Try again first*,
  which opens Settings › Other servers, or *Start anyway*. The job is never refused for it, and
  a server that does not answer says nothing: the job's first page will say it if it matters.
  Above a job whose pages failed, the same comparison: a changed model may be why, and *Open
  Other servers* is offered. Ollama's own failures (its crash on a picture sent to a model that
  reads none) are not diagnosed.
- **A trial says its reasons on screen.** The trial gives each reason a model was not found to
  read pages or fill forms by a code (`no_pictures`, `picture_misread`, `picture_failed`,
  `form_wrong`, `form_failed`, `text_failed`) with the model's or the server's words, and the
  interface words them under the trial's results, in English and French. A model *Try again*
  leaves out is said under its server's list with what the trial found, since its own line is
  gone. The log keeps its sentence as before.
- **The temperature is sent only when the set-up gives one.** No set-up gives one today (the
  interface sends none, and no provider sent it): a server of the researcher's own is sent
  `options.temperature` (Ollama) or `temperature` (OpenAI-style) when it does, and each answer
  records it. Otherwise nothing is sent, the answer's record says `temperature: not sent: the
  server's default for the model applies`, and the value the server applies is in `read_on`'s
  model where `/api/show`'s `parameters` state one (`0.6` for `qwen3:4b`). **No low temperature
  is forced for reading pages**: nothing has yet measured what it does to a reading, or to the
  answers that repeat themselves ([#411](https://github.com/fmadore/Kalamu/issues/411)); this is
  **open for the next run by hand**.
- **No seed is sent**, and each answer's record says so with the reason: a fixed seed gives the
  same answer again on one machine, not across machines, so it would promise a researcher more
  than it keeps.

Consequences:

- The job database's schema changes (`ALTER TABLE results ADD COLUMN read_on TEXT`): older
  databases migrate, every fixture of `crates/store/fixtures/` with them, and the release that
  ships it adds its own fixture (`make.sh <tag>`). A project file carries the column with its
  results, as it carries every column; one from before migrates on opening.
- Each run on a server of the researcher's own makes up to four small requests before its
  first page (`/api/version`, `/api/tags`, `/api/show`, or `/models`), to the server the job is
  sent to and with nothing of the researcher's in them; the interface makes the same requests
  Settings › Other servers makes before a job starts.
- Tested on Linux: the identity read from Ollama's and OpenAI-style servers' recorded answers
  (`providers`), the column written and read and every fixture migrating (`store`), and in the
  engine the same digest served, a changed digest read again and kept beside the first, an
  answer with no digest served, a cut-off answer and a changed digest together, and each page
  keeping its server and digest across a retry after the server was renamed and its model
  pulled (`engine/src/tests/identity.rs`). Not against a real server: the three requests on a
  real Ollama, and a model pulled between two runs.

## A server's embedding models for the search by meaning, 10 December 2026

[#373](https://github.com/fmadore/Kalamu/issues/373): until now a model that only embeds was
listed under *Not offered for work* (#368, above), and the search by meaning, the documents'
neighbours and their map had only the companies' embedding models and Kalamu's own on this
computer. Ollama embeds through `POST /api/embed`. Decided:

- **Offered for the search by meaning only.** A model whose `/api/show` lists `embedding`
  among its capabilities and not `completion` is found as an embedding model
  (`FoundServerModel.embeds`), leaves *Not offered for work*, and can be ticked; Settings says
  beside its name what the server says of it ("An embedding model: it turns texts into 768
  numbers, the server says. Tried for the search by meaning only."), and its *More choices*
  hold *Reads up to* alone. The length of its vectors is read from `/api/show`'s `model_info`,
  the key ending in `.embedding_length` (`gemma3.embedding_length: 768` in the recorded
  `ollama_show_embedding.json`); its context as for any model, *Reads up to* suggested the same
  way. It is offered for nothing else: a job, a workflow step, a passage asked never see it.
- **Earned in a trial, never declared.** Its trial is one `/api/embed` request with a short
  text at the trial's context (4,096): one vector must come back, of the length the server
  said where it said one, every number finite and not all zeros, read with the checks every
  embedder shares (`providers/src/embed.rs`). What came back is kept: `servers.json` records
  the length in the model's entry (`embeds`), and only a model with it is offered. A server
  whose only models embed is saved. The interface's words for it: *For the search by meaning*,
  "turned the trial's text into 768 numbers".
- **The catalogue** (`catalog/src/own/embedding.rs`) lists such a model among its embedding
  models (`Catalog::with_servers`, so through the shell's one `use_catalog`): one length of
  vector, its trial's; its longest text from *Reads up to* by the rule every embedder counts
  with (two tokens a character); no price; `local` set by the address alone, as everything a
  server sends; its languages not claimed, since the server does not say.
- **The embedder** (`providers/src/own/embed.rs`) is the server's provider seen as an
  `Embedder`, one per server speaking Ollama's way: eight texts a call
  (`own::TEXTS_PER_CALL`), the model's *Reads up to* as `options.num_ctx`, `truncate: false`,
  so a passage longer than the model reads is refused ("A passage is longer than … reads on …:
  nothing of it was embedded.") rather than embedded in part; other refusals read with the chat
  way's failures; the tokens read (`prompt_eval_count`) counted; the client without a proxy for
  a server on this computer; a stop closes the connection, as for answers. Its pace is its own:
  the embedder is a second instance of the server's provider, so a preparation and a job on the
  same server each keep *At once* rather than sharing it. Left so, since a preparation is
  started by hand and rarely runs beside a job on the same small server.
- **No answer of `/api/embed` was recorded.** The run by hand of 9 December recorded
  `/api/show` for an embedding model and never asked it to embed, so
  `fixtures/own/ollama_embed.json` is written from Ollama's documentation (its fields; the
  vectors made up), and `ollama_embed_overflow.json` from Ollama's source (the embed handler's
  words, "the input length exceeds the context length", with status 400). Both are to be
  replaced by real answers at the next run by hand.
- **A model pulled again is another space.** A name on a server (`embeddinggemma:latest`) can
  later stand for another model, whose numbers cannot be compared with the old. An embedder now
  says what version of a model it serves (`Embedder::version`, none by default: a company's or
  Kalamu's own names stand for one model); a server's is the digest `/api/tags` lists for the
  model, asked before each preparation and each question. The version is carried in the
  space's model, as `embeddinggemma:latest@85462619ee72` (the id, `@`, the digest's first 12
  hexadecimal digits, as `ollama list` shows them: `EmbeddingSpace::versioned`, read back by
  `model_id`). So **no stored format changed**: the job database's `meaning_spaces` and
  `embedding_runs` and the vector index file keep the space's model as the string they kept,
  and no release needs a new fixture; the spending ledger's line names the model without its
  version. Where the digest differs from the project's space, the preparation moves the
  project to the new space and prepares it there, the consent given standing (it was given to
  the server, which is the same); the old vectors stay apart in their own space, listed with
  the others and removable as today. A question asked before that is refused with
  `meaning.model_changed` ("The model changed on its server since this project's text was
  prepared…"), as an outdated preparation is said. A model removed from the server fails the
  preparation with its name. A model changed on the server during a preparation is not seen
  until the next: the digest is asked once a run, not once a call.
- **Replaced while the app runs.** The search by meaning's models and its servers' embedders
  are handed in whenever the engine's providers and catalogue are (`Meaning::set_models`,
  `Meaning::set_server_embedders`, from the shell's `hand_over` and `use_catalog`), so a server
  added in Settings is offered at once. A model unticked or a server removed while a project's
  vectors were made with it does what a company's model retired does: the project keeps its
  vectors, its map and its neighbours, and is asked to choose another model before preparing
  or searching. A server's address changed, or the server removed, is refused while a
  preparation embeds with one of its models, as for a job (`Meaning::models_in_use` added to
  the engine's), and otherwise withdraws every project's consent to send its text there
  (`EmbeddingLog::withdraw_consent`), besides the consent its jobs had.
- **Consent and a project kept on this computer.** Whether the project's text needs consent is
  now asked of the embedder's `reach()`, not of the model's `local`. A server on this computer
  asks none and is offered for a project kept on this computer; one on the network asks consent
  naming the server and its host ("Send this project's text to … at …?"), and is refused for a
  kept project in the engine, for a preparation and for a question (`tests/kept.rs`).
- **Cost**, by #412's rule: such a model on this computer reads as nothing to pay and nothing
  billed, one on the network as not priced ("The price of this model is not known.").
  `spending::priced_here` is not called: it prices `Catalog.models`, a job's models, while an
  embedding model carries the same rule as its `local` flag and its empty price, which the
  search by meaning already read that way.
- **An OpenAI-style server's `/v1/embeddings` is left out.** Its `/v1/models` does not say
  which models embed, so each would have to be tried as a chat model is; the cloud OpenAI
  embedder's request asks for a key and a length of vector the model may not take; and its
  answer's count of tokens cannot be held to the text sent as `prompt_eval_count` is. Its own
  issue, if a researcher asks. `Apart::Embeddings` is no longer given (an embedding model is
  not apart) and is kept for the interface's type.

### Architecture checkpoint: the first embedder whose models are not in the downloaded list

Reviewed against AGENTS.md before writing:

- **Dependencies still point inwards.** `providers` gained the embedder and its trial in two
  new modules, `catalog` the embedding model in one, `engine` what changes under the search by
  meaning in one (`meaning/servers.rs`); the shell wires them in two places. No crate gained an
  internal dependency.
- **`Embedder` held**, with one addition: `version()`, defaulted, so the cloud and local
  embedders are untouched. `reach()` was already on the trait and is now what consent asks,
  as for jobs. The engine never matches on a provider's or model's name.
- **What was fixed at launch is not any more.** The search by meaning took its embedders and
  models once, at start-up; a server's come and go, so the engine's `Meaning` holds the fixed
  embedders and, apart, the servers' and the models, replaced as `Engine::set_providers` and
  `set_catalog` are. The rule *the shell hands the engine its catalogue in one place* holds:
  `use_catalog` now hands the search by meaning its models too.
- **The space's identity was the provider, the model's name and the length.** A name is not a
  model on a server of the researcher's own; the version joins the name rather than becoming a
  column, which kept every stored format and every reader of a space. A space is compared
  whole (`==`), and a model matched by `is_model`, which reads past the version.
- **Duplication**: none new. The embedder reuses the shared checks of `providers/src/embed.rs`,
  the server's client, failures and stop; the trial reuses the trial's context and failures.
  `local` and `reach()` say the same thing of a server's model from two places (the catalogue
  and the provider), both from the address; they cannot disagree, but the engine now asks only
  `reach()`.
- **Resume, cache, progress and provenance**: a preparation on a server is recorded, resumed,
  paused and costed as any other; the version is decided before it starts, so a run resumed
  after a model was pulled again moves to the new space rather than mixing.

Tested on Linux: the embedder against the written fixtures and a stand-in server (several texts
a call, `truncate` and `num_ctx` sent, a passage too long refused, a stop, the digest read), the
trial (length, zeros, a length other than said), discovery, the catalogue's entry and its
checks, the store's consent withdrawn, and in the engine a server added while running, consent
asked on the network and withdrawn, a model pulled again prepared apart and its question
refused, a preparation holding its model, and the kept project's rule; the interface in Vitest
and type checks. The shell's part (`commands/servers.rs`, `setup.rs`) was written without
compiling it here. Not against a real server: an embedding model's answers, its refusal of a
passage too long, the speed of a preparation on a processor alone, and Windows and a Mac.

## Ollama without a terminal, 10 December 2026

[#374](https://github.com/fmadore/Kalamu/issues/374): Ollama's set-up asked two commands in a
terminal (`ollama pull`, `ollama list`) and an address typed by hand. A researcher who installed
Ollama should be able to add it and get a model from Kalamu. Decided:

- **Found, not searched for.** When Settings › *Other servers* opens, one request asks
  `http://localhost:11434/api/version` (`own::OLLAMA_HERE`, `own::ollama_here`), through the
  client without a proxy for this computer, for two seconds at most; a server that answers
  without a `version` is not Ollama. No other port, host or address is asked, and the network
  is never searched: an Ollama elsewhere is added by its address, as before. If it answers and
  no saved server is at that address, *Ollama is running on this computer.* and *Add it*
  (`OllamaFound.svelte`) fill the form with *Ollama on this computer* and the address and
  connect through the usual find-and-try path (`ServerForm`'s `prefill`); nothing is declared,
  every task is still earned in a trial. If nothing answers, only a link to the guide shows.
- **One rule for "the same server".** Whether a saved server is at Ollama's address is asked of
  `core::address::same_server`: both addresses checked by `checked_address`, the same scheme,
  port (the scheme's default where none is written) and path, and the same host or two names of
  this computer (`localhost`, `127.0.0.0/8`, `::1`), so a server saved at
  `http://127.0.0.1:11434/` hides the line. `OwnServers::ollama_here` in the catalogue crate
  decides from the version and the saved servers; the shell's command (`ollama_here`,
  `commands/ollama_here.rs`) only asks and hands over.
- **A suggested model downloaded by Ollama, on this computer only.** The form shows *Download a
  model* (`OllamaDownload.svelte`) for Ollama at an address of this computer, before the server
  is saved. *Download* asks Ollama with `POST /api/pull`, `{"model": …, "stream": true}`
  (`own::pull`), refused in the providers crate for any address not of this computer
  (`ollama.pull_not_here`), and again in the shell before the disk is looked at. The stream is
  read line by line with the reader the answers use (`own/frames.rs`, `watched` in
  `own/stream.rs`): `pulling manifest` is *Starting*, `pulling <digest>` with `total` and
  `completed` is *Downloading*, the bytes summed over the files, `verifying sha256 digest` is
  *Checking*, `writing manifest` and `removing any unused layers` *Finishing*, `success` *Done*
  (`core::pull`). Progress is told only when the stage or the thousandths change, and goes to
  the interface as the event `ollama-pull`, as the offline downloads' progress does. A line
  `{"error": …}` is the failure in Ollama's words (`ollama.pull_refused`, the words as its
  detail), as is an HTTP error; ten minutes of silence (`STREAMED_IDLE`) ends it; a stream that
  stops before `success` is unfinished; the request has 24 hours in all, a download's length
  not being a failure. One download at a time (`ollama.pull_busy`). Once done, the form asks
  the server again for its models and ticks and tries the new one through the usual trial.
- **Stop closes the connection.** *Stop* ends the request, as a job's pause does. What Ollama
  then does is its documentation's to say, and it says, of `/api/pull`: "Cancelled pulls are
  resumed from where they left off, and multiple calls will share the same download progress"
  (docs/api.md in Ollama's repository). The interface says that Ollama keeps what came down and
  that *Download* again goes on from there; nothing more is claimed.
- **The suggested list** is a file shipped with the app, `crates/catalog/ollama_suggested.json`,
  read by `catalog::ollama_suggested` and never by the downloaded catalogue, whose checks refuse
  a server; a model already on the server (its name compared with `:latest` added to a name
  without a tag, case ignored) is not offered again, and the shell refuses a model not on it
  (`ollama.pull_not_suggested`). Its content was first decided here from the models the runs
  by hand used (`gemma3:4b`, `qwen3:4b`, `embeddinggemma:latest`, each with the least memory of
  a computer it was seen running on); **on 10 December the maintainer chose Gemma 4 instead of
  Gemma 3, kept `qwen3:4b`**, and the list became the one the guide already recommended by
  memory; **the same day the maintainer added Qwen 4 for a powerful laptop or computer
  (`qwen4:35b-a3b`, for 64 GB or more) and gave `embeddinggemma:latest` a memory figure**. Each model now says the memory of a computer it is suggested for (`for_memory_gb`,
  renamed from `seen_on_memory_gb`, which these figures would have made false):

  | Model | Suggested for | Download | For a computer with | Source |
  | --- | --- | --- | --- | --- |
  | `gemma4:e2b` | reading pages, analyses | 4,587,156,505 bytes | 8 GB or more | size: the sum of its layers in Ollama's registry manifest (registry.ollama.ai, read on 10 December), equal, to the byte, to the size Ollama 0.40.21 listed on 9 December (`fixtures/own/ollama_tags.json`); memory: the guide's table extended to 8 GB |
  | `gemma4:12b` | reading pages, analyses | 8,021,618,941 bytes | 16 GB or more | size: the registry manifest, 10 December; memory: the guide's table (16 GB) |
  | `gemma4:26b` | reading pages, analyses | 18,731,025,629 bytes | 32 GB or more | size: the registry manifest, 10 December (the guide said about 17 GB, now about 18.7 GB); memory: the guide's table (32 GB, before Qwen 4 took 64 GB or more) |
  | `qwen4:35b-a3b` | reading pages, analyses | 36,981,025,364 bytes | 64 GB or more | size: the sum of the layers and config in Ollama's registry manifest for `qwen4:35b-a3b` (registry.ollama.ai, read on 10 December; `qwen4:latest` is the same manifest), which Ollama's library page lists as "36GB - 37GB", with text and image input, a context of a million tokens, thinking and tools, published in early December 2026; tasks: what the library page lists (image input); memory: a recommendation from the size of the download, about 37 GB, with room for the context, never run with Kalamu |
  | `qwen3:4b` | analyses (it thinks) | 2,497,293,931 bytes | 8 GB or more | size: `ollama_tags.json`; memory: a recommendation from its 2.5 GB download, though it was seen running only on the 16 GB Windows PC on 9 December (above); its trial's form is not recorded, so *analyses* rests on its having answered, to be checked |
  | `embeddinggemma:latest` | the search by meaning | 621,875,917 bytes | 8 GB or more | size: the registry manifest, equal, to the byte, to `ollama_tags.json`'s; memory: the maintainer's statement of 10 December that this 0.62 GB model runs on the processor alone, without a graphics card, on 8 GB, not a run timed by Kalamu |

  **On 17 December `embeddinggemma-2:270m` replaced `embeddinggemma:latest`**
  ([#507](https://github.com/fmadore/Kalamu/issues/507)): Kalamu's offline model for the search
  by meaning is EmbeddingGemma 2, and suggesting the first version to Ollama gave a researcher
  the older model there. Its 303,957,280 bytes are the one GGUF layer of its registry manifest
  (read on 17 December), the same layer `embeddinggemma-2:270m-q8_0-text` names: the text model
  in 8 bits, as the offline model is, though not the same file as ggml-org's conversion. The tag
  without a size (`latest`, the 740m model with an image encoder, 1.3 GB) and the 440m and 570m
  models (images, audio) were not chosen: the search by meaning sends text. Its 8 GB is the
  first version's, for a model half its size. Never run with Kalamu: its vectors, the context
  Ollama reports (its tag list says 256K, its description 8,192 tokens; Settings suggests
  what the server runs it with, else 16,384 at most, and chunks stay near 1,200 characters
  whatever the context, so no text comes near either) and its trial
  are to be checked by hand, and no answer of it is recorded. Names are compared, not what a
  tag holds: `embeddinggemma:latest` on a server leaves version 2 offered, and another tag of
  version 2 (`:570m`, `:latest`, even `:270m-q8_0-text`) is another model, as any other size
  is. A project prepared with the first version keeps it.

  **On 21 December `nemotron-3.5-decision:8b` was added for quick decisions**
  ([#549](https://github.com/fmadore/Kalamu/issues/549),
  [decision](2026-12-21-nemotron-3-5-decision-8b.md)): `SuggestedTask::QuickDecision`
  (`quick_decision`), 8,860,081,141 bytes in the GGUF registry manifest (one model layer of
  8,860,077,664 bytes plus two licence blobs of 2,618 and 859 bytes; 7,162,450,301 bytes MLX
  safetensors on Apple Silicon), `for_memory_gb: 16`, `thinks: false`. Live-verified on `btsam2`
  with Ollama 0.40.23 on 21 December 2026; fixtures recorded in
  `crates/providers/tests/fixtures/own/ollama_*nemotron*.json` and
  `systemone_ollama_nemotron.json`.

  **The memory figures are recommendations, not measurements.** No run by hand has yet read a
  page with a Gemma 4 model: the runs of 6 and 9 December used `gemma3:4b`, `gemma3:270m` and
  `qwen3:4b`. `gemma4:e2b` is only listed by the real Ollama of 9 December, not tried, and
  `qwen4:35b-a3b` has never been run with Kalamu. Gemma 4's
  tasks are suggested from what Ollama lists for `gemma4:e2b` (`vision`, `thinking`), and each
  is earned in its trial once downloaded. Ollama lists `thinking` for `gemma4:e2b`, but no
  recorded `/api/show` of a Gemma 4 model says whether its thinking can be turned off (only
  `qwen3:4b`'s, `values: [true]`, `fixtures/own/ollama_show_thinking.json`): its `thinks`, which
  says that a model cannot be told not to think, is left false as not known, and `qwen3:4b`'s
  stays true. `gemma3:4b` is no longer suggested; the pull's fixtures, written with its files'
  names, still stand in for any model, the providers' pull taking any name. Qwen 4 is treated
  as Gemma 4: Ollama's library lists thinking among its capabilities, no recorded `/api/show`
  says whether it can be turned off, so its `thinks` is false as not known. Its tag is the
  named size, not `latest`, so that the name keeps meaning the same model; its context of a
  million tokens is what it was trained for, not what Kalamu asks (*Reads up to* is suggested
  at 16,384 at most, above). `qwen3:4b` stays, the small Qwen for analyses. The guide's 8 GB row
  named `qwen3-vl:4b` or `gemma3:4b`; it names `gemma4:e2b`, and `qwen3:4b`, which reads no
  pictures, is in the suggested list only. Its *32 GB or more* row became *32 GB*, and a *64 GB
  or more* row names `qwen4:35b-a3b`. A download of 37 GB is the largest yet: its size is a
  `u64` in Rust and a `number` in the interface, exact far past it (2^53), and is said "37.0 GB
  to download".
- **The computer's memory is not read.** Nothing in Kalamu reads it (the offline engines'
  downloads do not), and reading it would be a new platform item for each system. The list is
  shown whole; each model says the memory of a computer it is suggested for, and the form says
  where the system shows the memory (`os.about`: Settings › System › About, Apple menu › About
  This Mac).
- **The room on the disk, checked where it can be.** Before asking Ollama, the shell checks, as
  the offline engines' downloads do (`storage::room_at`, `disk::room_to_write`: the size and a
  quarter of a gigabyte), the disk of Ollama's models folder: the folder `OLLAMA_MODELS` names in
  Kalamu's own environment, or else Ollama's default, `.ollama/models` in the user's folder on
  both systems (Ollama's FAQ) (`own::ollama_models_folder`). Ollama started with another
  `OLLAMA_MODELS` (set for the Ollama app alone, or a service) cannot be known from Kalamu: the
  check then measures the wrong disk, and a full disk is said by Ollama's own failure. In the
  Mac App Store build the user's folder Kalamu is given is presumably its sandbox's container,
  where no `.ollama` folder exists: the nearest folder above it that exists is measured, as for
  any folder not made yet, which on an ordinary Mac is the same disk as Ollama's; a disk that
  cannot say lets the download go. Not tried on a Mac.
- **Privacy.** The download is Ollama's, from ollama.com, under Ollama's terms; Kalamu sends
  Ollama on this computer only the model's name. The form, the guide and the privacy policy
  (new entry of 10 December) say so; the request at Settings' opening is in *Other
  connections*.
- **The Mac App Store build.** `src-tauri/appstore/Entitlements.plist` grants
  `com.apple.security.network.client`, which covers outgoing connections, `localhost` included;
  Kalamu listens on no port, so no server entitlement is needed. The requests are made by
  `reqwest` in the shell, not by the webview, so App Transport Security's rules for the
  webview's `http://` are not in the way, as far as can be told without a Mac. Nothing was
  changed: the sandbox could not be tried here.
- **Left out**, as the issue says: removing a model (`/api/delete`; `ollama rm` in a terminal,
  the guide says), any server on the network, and models that run at ollama.com, still refused.

### Architecture checkpoint

- **Dependencies still point inwards**, and no crate gained an internal one. `core` gained the
  download's progress (`pull`) and `same_server` beside the one address rule; `providers` two
  modules (`own/here.rs`, `own/pull.rs`), sharing the stream's reader with the answers (two
  items of `own/stream.rs` made visible to their parent module); `catalog` two
  (`own/here.rs`, `own/suggested.rs`) and the list's file; the shell two command modules
  (`commands/ollama_here.rs`, `commands/ollama_pull.rs`) and one event, kept apart from
  `commands/servers.rs`, which is past 500 lines.
- **The trial still decides.** Nothing found or downloaded declares a task: the suggested list
  says what a model is suggested for, and the trial what it is offered for.
- **Not through the engine.** A download is not work on the researcher's material, sends none
  of it, costs nothing, and is Ollama's to resume: like the offline engines' downloads, it is
  the shell's, not a job, and nothing is cached or recorded in the job database.
- **Duplication**: none new. The interface's new parts are two components, `ServerForm` gaining
  only a prefill and the call that tries a downloaded model.

Tested on Linux: `same_server`, the version read against the recorded `ollama_version.json` and
a stand-in (a web page, a closed port), the stream against fixtures **written from Ollama's
documentation of `/api/pull`, not recorded** (`fixtures/own/ollama_pull*.ndjson`: the digests
are `gemma3:4b`'s from `ollama_show.json`, how its 3,350,272,403 bytes split between its files
is made up, and the error's words are not Ollama's recorded ones), in chunks of every size,
resumed, throttled, an error line, a stop between lines and in silence, silence and a stream cut
short; the request against a stand-in (the body sent, an HTTP error, a network address refused,
a closed port, a stop that closes the connection); the list and its comparisons; the interface
in Vitest and Playwright against the sample data (found, added, a download with its progress
and the model tried, a stop, nothing for a network address). The shell's part
(`commands/ollama_here.rs`, `commands/ollama_pull.rs`, their registration and the event) was
written without compiling it here. Not against a real Ollama, nor on Windows or a Mac
([development.md](../development.md#a-server-of-ones-own-by-hand)).

## Why a model is slow, how long a page takes, and a model kept loaded, 10 December 2026

[#375](https://github.com/fmadore/Kalamu/issues/375). In the run of 9 December on the
maintainer's Windows ARM64 PC, Ollama ran every model on the processor (the PC has no graphics
card Ollama can use) and a page took minutes; nothing in Kalamu said why, nor how long the next
job would take, and a model left unused for Ollama's five minutes was unloaded and loaded again
at the next page. Each point is a comfort, none a failure; decided:

- **A provider may say how a model is running.** `Provider::loaded` (in `core`, `None` by
  default) gives what the server holds in memory, each as a `ModelLoad`: the model, its size in
  memory, the part of it in the graphics memory, the context it was loaded with and when it will
  be unloaded; where it runs (`LoadPlace`: wholly in the graphics memory, partly, or on the
  processor) is worked out in `core` from the two sizes, so every reader says the same. A server
  of the researcher's own answers through `providers/src/own/loaded.rs`: Ollama's `GET /api/ps`,
  with ten seconds, nothing said when it fails; an OpenAI-style server says nothing, since such
  servers share no form for it. A company's service and an engine inside Kalamu say nothing. No
  test on a provider's name.
- **Asked after a trial, and once in each run of a job**, never on a timer that would add load:
  the trial's result keeps what the server said of the model (`ModelTrial.load`, shown, never
  saved with the server); a job asks after the first answer of each server and model in a run,
  when the model is surely loaded (`engine/src/loaded.rs`), and reports it as a progress event
  (`model_loaded`) and in `kalamu.log`, without the server's name. The interface says it in one
  sentence after the trial in Settings › Other servers and on the running job's page: a model
  partly out of the graphics memory is set apart as a warning with what helps (a smaller model,
  a lower *Reads up to*); a model on the processor is said as what it is on a computer without a
  graphics card, not as a fault; a model wholly in the graphics memory plainly.
- **The fixture is written from Ollama's documentation**, not recorded:
  `providers/tests/fixtures/own/ollama_ps.json` follows the shape of *List Running Models* in
  Ollama's API reference (`models[]` with `name`, `model`, `size`, `size_vram`,
  `context_length`, `expires_at`). No real server was reachable where this was written.
- **Each answer keeps its durations.** Ollama's last streamed line already carried
  `total_duration`, `load_duration`, `prompt_eval_duration` and `eval_duration` in nanoseconds;
  they are kept in milliseconds as the answer's `timing` (`AnswerTiming`), inside the result's
  stored output, the JSON every result already keeps: **no column and no migration**, only an
  optional field in a stored record, in the same unreleased version as `read_on`. A result from
  before, or from a provider that gives none, has none. A document's `provenance.json` sums its
  pieces' durations (`timing`: pieces, pieces whose model was loaded first, and the four sums).
- **New job says how long a page takes** on a server, for a model that has read pages there for
  the same task: *about N s a page on this server*, from its last twenty answers
  (`JobStore::answer_timings`, read from `results` through `pieces` and `jobs`), the loading of
  the model left out of the seconds and said apart when one of those answers loaded it
  (`PagePace`; an answer counts as loading the model when it spent more than a second on it).
  It is asked once per model and kept until an answer with durations is stored. New job said no
  time for any engine before; the offline models keep their words in Settings › Offline models.
- **A model on this computer is kept loaded through a job's pauses.** Each request of a job to
  a server **on this computer** carries `keep_alive: "15m"` (Ollama's own value for how long a
  model stays loaded after a request), and each answer's record lists it among what was sent. A
  server **on the network keeps its own setting**: it is shared, and a model held there for one
  researcher holds memory others may need. A trial sends none, so trying a model leaves the
  server's setting as it is. **Kalamu never unloads a model**: it leaves when its time runs out.
  This is **the provider's own knowledge, not a catalogue field or a value in `Tuning`**: where a
  server is follows from its address, which only the provider holds and from which it already
  answers `reach()`; a catalogue field would be the same for every server that serves the model,
  and the engine may not ask which provider it is talking to.
- **Models on one server, read one after the other.** Found before deciding: the engine opened a
  job's sources a few at a time and read each source's pieces set-up by set-up, so a job with
  two set-ups on one server alternated its two models at every source, which for photographs is
  every page; a table of contents alternated its page model and its combining model at every
  document. Ollama, short of memory, unloads one model to load the other. Now a provider says
  that changing models is costly (`Provider::changing_model_is_costly`, `false` by default,
  `true` for a server of the researcher's own), and the engine runs such a job in passes
  (`engine/src/run/passes.rs`): one pass for each model of such a provider, every source read in
  each, the set-ups of other providers going with the first. Every set-up's pieces are recorded
  before the first pass, so the job's totals and progress say what they said; a pass skips what
  is stored, so a job paused or stopped in its second pass resumes there, and *Retry failed
  pages* reads only the pages that failed. A table of contents whose combining model is another
  model on such a server is combined after the last pass. Results are keyed by piece and set-up
  as before, so a comparison's results are the same; only the order in which pages are read
  changes. **Left as it is: a workflow's steps** that read the same sources start together as
  jobs of their own, and the engine does not order one job's requests against another's.
- **The diagnostics file says what the servers hold.** `about.json` gains
  `own_servers_running`: for each saved server that answers, matched to `own_servers` by its
  place in the list, Ollama's version and the models in memory with their size, the part in the
  graphics memory and the context. The shell asks the servers (`commands/servers_running.rs`)
  and hands `kalamu_diagnostics` plain values, which it cuts down as every line: no name,
  address or key.

Consequences:

- The job database's schema does not change. A result's stored output and a document's
  `provenance.json` gain an optional field each; `EstimateRow`, `ModelTrial` and the progress
  events gain one each for the interface.
- Each run of a job on an Ollama server makes one more small request (`/api/ps`) per model, the
  trial one more, and saving the diagnostics file one per saved server (with the ten seconds of
  each, so a server that does not answer can hold the file that long).
- Tested on Linux: the fixture read, `keep_alive` sent to a server on this computer and not to
  one on the network nor by a trial, the durations kept (`providers`); the durations read back
  for a model and task (`store`); in the engine, two set-ups on one server read model by model
  with their files written as before, the same job on a provider that says nothing reading as
  before, the model's place reported once, provenance's sums, New job's seconds, and a page of
  the second pass that failed read again alone (`engine/src/tests/model_by_model.rs`); the
  diagnostics file's new part cut down (`diagnostics`); the sentences in Vitest and against the
  sample data in Playwright. The shell's part (`commands/servers_running.rs`, `diagnostics.rs`,
  `servers.rs`) was written without compiling it here. Not against a real server: `/api/ps` on
  Ollama, a model partly in the graphics memory, a job across a pause longer than five minutes,
  and Windows and a Mac.

## Tried by hand again, 10 December 2026

The second run against a real server, on a Windows x64 PC (Intel Core Ultra 7 155H, 32 GB,
Intel Arc graphics that Ollama does not use) with Ollama 0.40.21, installed with `winget`, and a
test build of `main` after #416. The PC was running another heavy task at the same time, so
the times below are slower than the machine alone would give, and are not measurements.

What worked as written:

- **Found and added**: *Ollama is running on this computer.* within about a second; *Add it*
  filled the name and the address and listed the models with their size, parameters and
  quantisation.
- **A download**: `embeddinggemma:latest` from the suggested list, its stages and bytes shown,
  then tried at once (*turns texts into 768 numbers*). `qwen3:4b` stopped at 248 MB and
  downloaded again from 261 MB; Ollama's log shows the first request ended. The sizes said
  match `ollama list`. An unknown name gives Ollama the same error line as
  `ollama_pull_error.ndjson`.
- **Gemma 4's thinking**: `gemma4:e2b`'s `/api/show` lists `thinking.values` `[false, true]`
  with `default: true`, and capabilities `completion`, `vision`, `audio`, `tools`, `thinking`.
  It can be told not to think: its trial sent `think: false`, it read the picture and filled
  the form, and New job offers *Thinking* with *None (suggested)* and *High*.
- **A page** of `bulletin-page.jpg` with `gemma4:e2b` on the processor alone: about two
  minutes, a faithful transcription; `provenance.json`'s `read_on` names the server, the
  digest, `Q4_K_M`, `4.6B`, Ollama's version and the temperature `1`; the request lists
  `keep_alive` `15m`, `think` `false`, `image_max_side` `2048`, and the temperature and seed
  as not sent; `timing` keeps Ollama's durations. New job then said *about 91 s a page on this
  server, and 35 s more for the first while the model loads* and *nothing to pay, on this
  computer*.
- **A pause** while Ollama wrote a page: the job paused within three seconds and Ollama's log
  shows the request ended in the same second; resumed, the page was read again whole.
- **A comparison from finished work** ([#361](https://github.com/fmadore/Kalamu/issues/361)):
  a job read by a cloud model (the stand-in), one page corrected, then *Compare with another
  model* with `gemma4:e2b`: the earlier model's page came from the cache at nothing, the new
  one was read, and the engine scored both against the frozen correction.
- **The search by meaning** with `embeddinggemma:latest`: the project prepared in one call to
  `/api/embed` (about 15 s, the model's loading included), a question answered with the right
  passage first, and *Write an answer from these passages* with `gemma4:e2b` wrote two
  sentences whose quotations Kalamu found word for word.
- **A model changed on its server** (`ollama cp qwen3:4b gemma4:e2b`): New job asked before
  starting, *Try again first* opened Settings › Other servers, which said the model changed;
  tried again, it was taken off the list with *Its server says this model reads no pictures.*
- **The diagnostics file** lists Ollama's version and the model in memory, and names neither
  the computer, the user, nor the server's name or address.

What failed, and what was done:

- **`qwen3:4b`, the model suggested for analyses, failed its trial**: it cannot stop thinking,
  Ollama counts its reasoning against `num_predict`, and over the two-field form it reasoned
  past the trial's 1,024 tokens and came back with no text (`done_reason: length`); it is sent
  no `think`, since it takes only `true`, and thinks by default. A trial now asks any model not
  told `think: false` for up to 3,072 tokens, within the trial's context of 4,096; a model that
  does not think stops long before. Tried again so, `qwen3:4b` filled the form.
- **A comparison's page said that neither model's page could be scored** until the job's page
  was left and opened again, though the engine scored both: the page read the scores once, when
  it opened, while the new model's page was still unread. It now reads them again as pages
  come in and when the job ends, as it already did for an analysis's agreement.
- **The comparison's dialog priced a model on this computer as *About $0.000***; it now says
  there is nothing to pay, as New job does.
- Left for [#418](https://github.com/fmadore/Kalamu/issues/418): smaller things the run showed
  in the interface (an answer's *Cost: $0.000* on this computer, a download's line left after
  its trial, a server's embedding model listed by its bare name, and others).

The same day, with the maintainer's keys, the comparison was run again against the real
services, the test build reading the keychain for the run alone. *Live Gemini*, one page of
`dodington-1755.jpg` read by Gemini 4 Hydrogen ($0.017) and corrected, was compared with
GPT-6.2 Sol: Gemini's page came from the cache, only GPT's was paid ($0.012), and the page showed
both scores as soon as the job ended (2.9 % and 11.3 % of characters wrong). That comparison was
then compared with Claude Sonnet 5.5 ($0.020, 9.9 %), and *Live Gemini* with `gemma4:e2b` on
Ollama (35.5 %, nothing to pay): each was scored against the correction made in *Live Gemini*.
One fault: the dialog opened from the comparison said *Nothing in these documents was corrected
or marked as reviewed*, though the comparison it made was scored. The documents it offers first
now count the reference a comparison carries on, as the engine already scored against it.

What #418 listed is done: an answer written on this computer with no price says no cost rather
than *Cost: $0.000*; a download's line says the model was tried once its trial is over; the
search by meaning lists a server's model with the server's name; the server's own choices read
*More choices for this server*, apart from the last model's; editing a saved server ends with
*Try and save*; *Thinking* says *More thinking takes longer.* for a model with nothing to pay;
`/api/show` waits 30 s, the server's first answers still 10; and an error rate past 100 % reads
*more than 100%*.

## EmbeddingGemma 2 on Ollama, 18 December 2026

On the `v2.0.0-rc1` test against Ollama 0.40.23 (Apple Silicon MLX), `embeddinggemma-2:270m`
failed its embedding trial (`it gave a vector of 768 numbers where 512 were said`): `/api/show`'s
`model_info` carries only the backbone hidden width (`embedding_gemma2.embedding_length: 512`),
whereas `/api/tags`'s `details.embedding_length` reports the projected output dimension (`768`),
which matches `/api/embed` (and GGUF builds expose `<arch>.embedding_length_out: 768` beside
`<arch>.embedding_length: 512`). `vector_length` now reads `<arch>.embedding_length_out` first,
then `details.embedding_length` from `/api/show` or `/api/tags`, and falls back to
`<arch>.embedding_length`. Real answers from Ollama 0.40.23 are recorded as
`ollama_tags_embeddinggemma_2.json`, `ollama_show_embeddinggemma_2.json` and
`ollama_embed_embeddinggemma_2.json` in `crates/providers/tests/fixtures/own/`.
