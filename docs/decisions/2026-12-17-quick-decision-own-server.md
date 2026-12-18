# Quick decision on a server of the researcher's own

**Date:** 17 December 2026

## Context

A quick decision ran on Google's Gemini Decision 2 alone
([Gemini](2026-12-17-quick-decision-gemini.md)), which a project kept on this computer refuses
and which some material may not be sent to. Two servers a researcher can run themself answer
the same kind of request at `POST /v1/systemone`: llama.cpp's server from 1.2.0 and Ollama from
0.35.0 ([#494](https://github.com/fmadore/Kalamu/issues/494)). Kalamu already speaks to such
servers for its other tasks, each earned in a trial
([a server of the researcher's own](2026-11-26-a-server-of-the-researchers-own.md)). The facts
below were read in llama.cpp's source at `v1.2.0` (`tools/server/README.md`,
`server-decision.cpp`) and in Ollama's documentation (`docs.ollama.com/api/systemone`, its
OpenAPI file); no real server was called.

## Decision

- **One request, two dialects, written once** (`providers/src/own/decide.rs`). Both take the
  model, a `state` (the text read), the questions by key (`noul`, `choice`, `score`) and
  `images`. They differ in one place: llama.cpp takes a picture as a data URL only, Ollama as
  bare base64 only. Ollama is also sent `keep_alive`, as its other requests are. Which a server
  speaks is the `Dialect` found when it was added, never a guess from a name or a port.
- **A picture is sent with the state "The attached picture."** Both servers refuse a request
  without a state; the questions are about the picture.
- **The answer is read as probabilities alone**, by one reader shared with Gemini
  (`providers/src/decisions.rs`, since moved to `core`'s `decision::system_one`, which the offline decision model shares): a yes or no is the probability of yes, a choice a probability
  per option, a scale a probability per level (both servers give the whole distribution). A
  server's own chosen label, `score` and `confidence` are never kept. They are not comparable:
  llama.cpp's `score` is the median level for one model family where its README says the mean,
  and the two servers compute `confidence` by different formulas. Kalamu derives its own from
  the probabilities, as for Gemini, so answers from every provider read the same way.
- **The task is earned in a trial** (`providers/src/own/decide_trial.rs`). A model the server's
  listing marks as a decision model (`decisions` among llama.cpp's
  `architecture.output_modalities`, `decision` among Ollama's `capabilities`) is asked about a
  short invented letter: is it a letter (yes), what kind (a letter), and a scale that is read
  and not checked. If the server says the model reads pictures, it is shown the bundled picture
  of a number and asked what it shows. What it answered correctly is kept as `decides` and
  `decides_pictures` in `servers.json`. The listing chooses which models are tried; it grants
  nothing. A model that only decides can be saved.
- **A server saved earlier is offered nothing until tried again**, through *Try again* in
  Settings or `kalamu-cli servers try`. No migration: both fields default to false.
- **One catalogue entry per model.** A server's decision model has `Task::QuickDecision` added
  to its one entry rather than a second entry in `decision_models`: models are looked up by id
  whatever the task, and two entries for one model would break that. `decision_models` stays
  the list of the cloud's decision models, which releases 1.0.0 to 1.10.1 ignore.
- **Up to 64 questions a request**, Ollama's documented limit, kept for llama.cpp too, whose
  server states no general limit. A longer set is refused when the job is made, as for Gemini,
  not cut into several requests.
- **A PDF page is sent as a picture**, drawn by `media` at the model's *Largest side of a
  picture*, where Gemini is sent a one-page PDF. Its text layer is never sent. No levels of
  detail: the servers have no such notion.
- **Recordings and videos are refused before anything is sent**; they come with a later change.
- **Free unless the researcher priced the server**, and a project kept on this computer may use
  a server on this computer only, through `reach()` as for every other task
  ([kept on this computer](2026-11-28-a-project-kept-on-this-computer.md),
  [a tunnel](2026-12-16-a-server-reached-through-a-tunnel.md)).

## Consequences

- New job and `kalamu-cli run` offer a server's decision models beside Gemini Decision 2, by
  the same code; no app command and no command-line argument was added.
- Kalamu does not read llama.cpp's per-model limits from the server (8 pictures a request; a
  choice of 2, 52 or 255 options depending on the model): a request sends one picture, and a
  choice the model cannot take comes back as the server's error.
- A model's inputs are kept once for all its tasks, so a model that decides on pictures lists
  pictures for its other tasks too; the provider still refuses what a task cannot take. Inputs
  kept per task would be cleaner.
- Not tried against a real llama.cpp server or Ollama: the recorded answers in the tests are
  written from the documentation's examples and say so.
