# A server of one's own, by hand

A server of the researcher's own (Settings › *Ollama and other servers*,
[decision](decisions/2026-11-26-a-server-of-the-researchers-own.md)) was tried by hand against
Ollama on Windows on 10 December 2026 (recorded answers in `crates/providers/tests/fixtures/own/`);
OpenAI-style servers are still tested against recorded responses only. To try it, on a Mac or a
Windows PC, with [Ollama](https://ollama.com) installed:

```bash
ollama serve                 # not needed when the Ollama app is running
ollama pull gemma3:4b        # reads pictures
ollama pull gemma3:270m      # text only, small
```

In Kalamu, add the server at `http://localhost:11434`, tick both models and try them: the first
should read pages and fill the form, the second fill the form at most. Across a network, start
Ollama on the other computer with `OLLAMA_HOST=0.0.0.0:11434` (for the Mac app,
`launchctl setenv OLLAMA_HOST 0.0.0.0:11434`, then quit and reopen Ollama) and add it here at
`http://<its address>:11434`: consent is asked, naming that host. Then run, writing down what
fails: a job of pages and an analysis, on this computer and across the network; a model too
small for its page (lower what the model reads, in Settings, until a page with its prompt no
longer fits, a few hundred tokens for `gemma3`, which counts a picture as about 256: the page
must fail with where to raise the limit, never come back short); a model updated between two
runs (`ollama cp` another model under the first one's name, then run again and try it again).

Write down from the first run, in the decision, the three points the answers were written
without:

- that a model without thinking (`gemma3`) accepts `think: false`: its trial's first request
  passes;
- that `/api/chat` reads `truncate` and `shift` at the top level of the request: the page too
  long fails with an error 400 instead of being answered. Outside Kalamu, the same check:
  `curl http://localhost:11434/api/chat -d '{"model":"gemma3:270m","stream":false,"truncate":false,"shift":false,"options":{"num_ctx":256},"messages":[{"role":"user","content":"<a text of a few thousand words>"}]}'`;
- the exact words of Ollama's error for a text too long, shown in brackets in the page's failure
  and in Ollama's log, so `overflows` in `crates/providers/src/own/failure.rs` reads them and
  the fixture `crates/providers/tests/fixtures/own/ollama_overflow.json` is replaced by the real
  answer.

Since 9 December Ollama's answers are streamed
([decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#after-the-first-run-9-december-2026)),
and the streams in `crates/providers/tests/fixtures/own/ollama_stream_*.ndjson` are written, not
recorded. On the next run, also:

- **a stop**: pause a job while Ollama writes a page. The job pauses within a second, Ollama's
  log shows the request ended, and `ollama ps` shows the model no longer busy; resumed, the
  page is read again whole;
- **a slow page**: one that takes more than 15 minutes (a large model on the processor alone)
  ends with its answer, not with "did not answer in time";
- **a loop**: the page of the first run that looped (`dodington-1755.jpg` at 300 dpi, with
  `gemma3:4b` on the processor alone) fails within a few minutes saying that the model wrote the
  same words over and over, rather than after fourteen; *Retry failed pages* asks it again.
  Keep the stream (Ollama's log, or `curl` as below) to replace the written
  `ollama_stream_loop.ndjson`;
- **a proxy**: on a computer whose system names a proxy, Ollama on this computer still answers;
- **a picture's marker**: `gemma3:4b`'s transcriptions no longer begin with `<start_of_image>`;
  if a model echoes another marker, add its name to `crates/providers/src/own/markers.rs`;
- **the streams themselves**, captured to replace the written fixtures, for instance
  `curl http://localhost:11434/api/chat -d '{"model":"gemma3:4b","stream":true,"think":false,"messages":[{"role":"user","content":"Write two lines of a letter."}]}' > ollama_stream_page.ndjson`.

What discovery reads of each model ([#368](https://github.com/fmadore/Kalamu/issues/368)) was
written from the first run's `/api/show` answers alone. On the next run, also:

- **a model that reads only pages** (`ollama pull glm-ocr` or another OCR model marked
  *vision*): its trial passes on the picture, offered for text extraction only, even if it
  answers nothing to the text question. Keep its `/api/show` answer as a fixture;
- **a thinking model that can stop** (one whose `/api/show` lists `false` among
  `thinking.values`; `curl http://localhost:11434/api/show -d '{"model":"<name>"}'` shows them):
  its requests carry `think: false` and its answers come without reasoning; a thinking-only
  model (`qwen3:4b`, `values: [true]`) is sent `think: true` since #371 (below). Keep both
  answers as fixtures;
- **an embedding model** (`embeddinggemma-2:270m`, the one suggested) offered for the search by meaning alone (below);
- **a server with many models**: Connect answers within a few seconds.

The context and picture size a server's model is suggested
([#370](https://github.com/fmadore/Kalamu/issues/370)) rest on two machines and one model
family. On the next run, on the 8 GB Mac and the 16 GB Windows PC, also:

- **the trial at 4,096 tokens**: a model added there passes its trial, and `ollama ps` shows it
  loaded with a context of 4,096 during the trial;
- **the memory a page takes** at the suggested *Reads up to* (16,384 for `gemma3:4b`, or the
  server's own `num_ctx` where `OLLAMA_CONTEXT_LENGTH` or a Modelfile sets one): `ollama ps`'s
  size and the time a page takes, written down beside the first run's 3.1 GB and 80 s at
  32,768. A model the machine cannot hold should fail with *has not the memory to run*; keep
  Ollama's words as a fixture, so `own/failure.rs` reads the real ones;
- **pages at 2,048 pixels**: a page of small handwriting and a dense newspaper page read at the
  default *Largest side of a picture* and at 3,072, compared by eye; the size in each result's
  `provenance.json` (`image_max_side`);
- **a context the server sets**: with `OLLAMA_CONTEXT_LENGTH=8192` set before Ollama starts,
  Connect suggests 8,192 for *Reads up to* where `/api/show`'s `parameters` give `num_ctx`
  (it may not: then keep the answer, so discovery reads the setting from where Ollama does say
  it).

Reasoning levels ([#371](https://github.com/fmadore/Kalamu/issues/371)) were written from the
one shape seen, `qwen3:4b`'s `[true]`. On the next run, also:

- **a model that thinks and can stop**: tried again, New job offers *Thinking* with *None* and
  *High*, *None* suggested for pages and analyses; a page at *None* comes back without
  reasoning, an analysis at *High* with `think: true` in its `provenance.json`;
- **a model that names its levels**, if Ollama has one (`gpt-oss` was documented so): its
  `/api/show` kept as a fixture, its levels offered by name and sent so;
- **the tokens thinking takes**: an analysis at *High*, its `eval_count` (Ollama's log, or a
  `curl` of `/api/chat` with `"think": true`) compared with the answer's own length, to confirm
  that the thinking is counted among the tokens written;
- **levels and the analysis default**: the same analysis at each level, compared, to decide
  whether analyses should start above *None*.

The exact model behind a name ([#372](https://github.com/fmadore/Kalamu/issues/372)) was
written against recorded answers and stand-ins. On the next run, also:

- **the identity at a run's start**: a job of two pages, then its `provenance.json`: `read_on`
  names the server, the model's `digest` (`ollama list` shows its start), its quantisation and size,
  Ollama's version and, for `qwen3:4b`, `temperature` `0.6`; each answer's record says
  `temperature: not sent…` and `seed: not sent…`. The three requests (`/api/version`,
  `/api/tags`, `/api/show`) appear in Ollama's log before the first page;
- **a model pulled between two runs**: `ollama cp` of another model over a name already tried,
  then a new job on the same pages: New job says the model changed, *Try again first* opens
  Settings › Ollama and other servers, *Start anyway* reads every page again (none *From cache*),
  and the first job keeps its text. Copied back, a third job is served the first answers;
- **a page failing on a changed model**: as on the test day of 6 December, a model that reads
  no pictures copied over one that did: the job's page says the model changed above its failed
  pages; *Try again* in Settings leaves it out and says why on screen (*Its server says this
  model reads no pictures.*);
- **a server renamed between a job's pause and its resume**: `read_on` lists the pages read
  before under the old name and those after under the new;
- **an OpenAI-style server** (llama.cpp's `llama-server`, vLLM): `read_on`'s `model.listed`
  holds what `/models` says of the model, and nothing when it says nothing;
- **temperature**: the same pages read at the server's default and, with a set-up that gives
  one (none can yet from the interface), at a low temperature, compared for the reading and for
  answers that repeat themselves ([#411](https://github.com/fmadore/Kalamu/issues/411)), to
  decide whether pages should be sent one.

A server's embedding models for the search by meaning
([#373](https://github.com/fmadore/Kalamu/issues/373),
[decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#a-servers-embedding-models-for-the-search-by-meaning-10-december-2026))
were written from Ollama's documentation: `fixtures/own/ollama_embed.json` and
`ollama_embed_overflow.json` are not recorded. With `ollama pull embeddinggemma` (and, for a
second family, `nomic-embed-text`), on the next run:

- **the trial**: the model is listed with its vector length (*turns texts into 768 numbers*),
  can be ticked, and its trial passes; keep `curl http://localhost:11434/api/embed -d
  '{"model":"embeddinggemma","input":["Réunion à Bamako."],"truncate":false}'` as
  `ollama_embed.json`;
- **a passage too long**: set its *Reads up to* to 256 and prepare a project with long
  paragraphs: the preparation stops saying *A passage is longer than*… and nothing of it is
  embedded; keep Ollama's answer as `ollama_embed_overflow.json` (or a `curl` with a long input
  and `"options":{"num_ctx":256}`), so `overflows` reads its real words;
- **a preparation**: a project of a few hundred pages prepared on the processor alone, the time
  written down, then a search, its neighbours and its map; *Pause* during a call stops within a
  second and `ollama ps` shows the model no longer busy;
- **a model pulled again**: `ollama cp nomic-embed-text embeddinggemma` (or a pull of a newer
  version) after a preparation: a question says the model changed, preparing again makes a
  second set of numbers listed beside the first;
- **across a network**: the consent names the server and its host, is asked again after the
  address changes, and a project kept on this computer does not offer the model.

Ollama without a terminal ([#374](https://github.com/fmadore/Kalamu/issues/374),
[decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#ollama-without-a-terminal-10-december-2026))
was written from Ollama's documentation of `/api/version` and `/api/pull`: the streams in
`fixtures/own/ollama_pull*.ndjson` are not recorded, and the shell's commands
(`commands/ollama_here.rs`, `commands/ollama_pull.rs`) were not compiled where they were
written. On the next run, on the Windows PC and on the Mac (and in the Mac App Store build), with
no server saved at `http://localhost:11434`:

- **found**: with Ollama running, Settings › *Ollama and other servers* says *Ollama is running on
  this computer.* within a second or two; *Add it* fills the name and the address and lists the
  models. With Ollama quit, only the link to the guide shows, and the tab opens as quickly. With a
  server saved at `http://127.0.0.1:11434`, nothing is said;
- **a download**: on a computer where `qwen3:4b` is not there, *Download* beside it shows the
  stages and the bytes; Ollama's log shows the pull. Keep the stream, to replace the written
  `ollama_pull.ndjson`: `curl http://localhost:11434/api/pull -d '{"model":"qwen3:4b"}' >
  ollama_pull.ndjson`. Once downloaded, the model is ticked and tried;
- **a stop and a resume**: *Stop* halfway; Ollama's log shows the request ended and `ollama
  list` does not list the model; *Download* again starts from about where it stopped (the bytes
  shown begin there), as Ollama's documentation says. Keep that stream as
  `ollama_pull_resumed.ndjson`;
- **a refusal**: a name Ollama does not know, asked with `curl` as above, to keep its error line
  as `ollama_pull_error.ndjson` (Kalamu itself only asks for the names it suggests);
- **a full disk**: on a disk with less room than the model and a quarter of a gigabyte, Kalamu
  refuses before asking Ollama, saying the room free and the room needed. With `OLLAMA_MODELS`
  set for Ollama only (not where Kalamu sees it) on a fuller disk, Ollama's own failure is shown
  in its words: keep them;
- **the suggested list**: the sizes said match what `ollama list` gives once downloaded, and
  each model's trial gives what the list suggests it for (`qwen3:4b` filling the form has not
  been seen yet);
- **Gemma 4**, which no run by hand has yet read a page with (the list's memory figures are the
  guide's recommendations, not measurements): each suggested Gemma 4 model's trial (whether it
  reads the page and fills the form); the time and the memory a page takes with `gemma4:12b`
  (and `gemma4:e2b`) on the 16 GB PC and with `gemma4:e2b` on the 8 GB Mac; whether
  `gemma4:e2b` is usable on 8 GB at all; and whether Gemma 4's thinking can be turned off: keep
  `curl http://localhost:11434/api/show -d '{"model":"gemma4:e2b"}'` as a fixture, to read its
  `thinking.values` (the list's `thinks` is false for Gemma 4 only because it is not known);
- **Qwen 4**, never run with Kalamu (its 64 GB is a recommendation from its 37 GB download): on
  a computer with 64 GB, `qwen4:35b-a3b`'s trial (whether it reads the page and fills the form),
  the time and the memory a page takes, and what
  `curl http://localhost:11434/api/show -d '{"model":"qwen4:35b-a3b"}'` says of its thinking
  (keep it as a fixture; its `thinks` is false only because it is not known);
- **`embeddinggemma-2:270m` on the processor alone**: the time a preparation for the search by
  meaning takes with it on a computer without a graphics card (its 8 GB and "on the processor
  alone" are the maintainer's statement for `embeddinggemma:latest`, suggested before it, not a
  run timed by Kalamu);
- **EmbeddingGemma 2 on Ollama** ([#507](https://github.com/fmadore/Kalamu/issues/507)): run on
  18 December 2026 against Ollama 0.40.23 (Apple Silicon MLX) — `/api/show` reports the 512-dim
  backbone width (`embedding_gemma2.embedding_length: 512`) and `262,144` context while
  `/api/tags` (`details.embedding_length: 768`) and `/api/embed` return 768-dim vectors. Fixed
  `vector_length` to prefer `<arch>.embedding_length_out` and `details.embedding_length` over
  `<arch>.embedding_length`, and recorded `ollama_tags_embeddinggemma_2.json`,
  `ollama_show_embeddinggemma_2.json` and `ollama_embed_embeddinggemma_2.json` in
  `crates/providers/tests/fixtures/own/`. Still to check on a GGUF Ollama build on Windows/Linux.
- **Nemotron 3.5 Decision 8B on Ollama and bundled `llama-server v1.2.0`**
  ([#549](https://github.com/fmadore/Kalamu/issues/549)): verified live on 21 December 2026 on
  `btsam2` (Apple M5 Max, 128 GB unified memory). On Ollama 0.40.23 (Apple Silicon MLX, 7.2 GB),
  `nemotron-3.5-decision:8b` reports `capabilities: ["decision"]`, `parameter_size: "8.5B"`,
  `nemotron.context_length: 131072`, and answers Kalamu's trial in 0.19 s warm (0.30 s on a
  4-question French archive passage); recorded `ollama_tags_nemotron_decision.json`,
  `ollama_show_nemotron_decision.json` and `systemone_ollama_nemotron.json` in
  `crates/providers/tests/fixtures/own/`. On Kalamu's already-pinned `llama-server v1.2.0`
  (`llama-v1.2.0-2`, which includes `ggml-org/llama.cpp#33620`), `NVIDIA-Nemotron-3.5-Decision-8B-Q4_K_M.gguf`
  (5.77 GB) starts in 0.53 s, uses 6.60 GiB idle / 6.93 GiB peak RSS at `-c 8192` on Metal, and
  matches `Q8_0` probabilities within ~0.0002 on yes/no and choice questions. Still to check on a
  GGUF Ollama build on Windows/Linux (`nvfp4` software fallback).

Why a model is slow, how long a page takes, and a model kept loaded
([#375](https://github.com/fmadore/Kalamu/issues/375),
[decision](decisions/2026-11-26-a-server-of-the-researchers-own.md#why-a-model-is-slow-how-long-a-page-takes-and-a-model-kept-loaded-10-december-2026))
were written from Ollama's documentation: `fixtures/own/ollama_ps.json` is not recorded. On the
next run:

- **`/api/ps` kept**: with a model loaded, `curl http://localhost:11434/api/ps` kept as
  `ollama_ps.json`, so the fixture holds a real answer;
- **a model partly in the graphics memory**: on a computer with a graphics card, a model larger
  than its memory (or *Reads up to* raised until `ollama ps` shows a split such as `40%/60%
  CPU/GPU`): its trial and the job's page say *Only N% of…*, with the same share as `ollama ps`;
  lowered *Reads up to*, or a smaller model, says it is wholly in the graphics memory. On the
  Windows ARM64 PC, where `ollama ps` says `100% CPU`, the sentence says it runs on the processor,
  not as a fault;
- **a job across a pause longer than five minutes**: a job on a server on this computer paused
  for six minutes: `ollama ps` still lists the model (until about fifteen minutes after the last
  page), and the first page after *Resume* says no long loading in its record's `timing`; each
  answer's record lists `keep_alive` `15m`. The same with the server on the network: nothing
  sent, the model unloaded after Ollama's own five minutes;
- **two set-ups on one server**: a comparison of two models on one Ollama over a few photographs:
  Ollama's log shows every page read by the first model, then every page by the second (one
  model loaded once each), and New job, opened again, says *about N s a page on this server* for
  each, the loading apart;
- **the diagnostics file**: saved with a server added, its `about.json`'s `own_servers_running`
  holds Ollama's version and the models in memory; read the whole zip for anything that names
  the machine (the computer's name, the server's name or address, the user name) and remove it
  if found.
