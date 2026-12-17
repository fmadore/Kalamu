# Quick decision offline: d1-2B through llama.cpp's server

**Date:** 17 December 2026

## Context

A quick decision ran on Google's Gemini Decision 2 alone
([Gemini](2026-12-17-quick-decision-gemini.md)), which a project kept on this computer refuses.
llama.cpp 1.2.0 ([decision](2026-12-17-llama-cpp-1-2-0.md)) brought a server that answers
decision requests at `POST /v1/systemone`, and Liquid AI published d1-2B, a small decision model
it runs ([#494](https://github.com/fmadore/Kalamu/issues/494)). The facts below were read on
the model's page (`LiquidAI/d1-2B-GGUF` at revision `929bede7`), in its licence, in llama.cpp's
source at `v1.2.0` (`tools/server/server-decision.cpp`), and from the bundled server run on a
Windows ARM64 PC without a model. **No answer of the real model was tried**: its files were not
downloaded, and every answer in the tests comes from a stand-in.

## Decision

- **The model.** `d1-2B-Q8_0.gguf` (1,846,242,048 bytes) and its picture encoder
  `mmproj-d1-2B-Q8_0.gguf` (203,031,872 bytes), pinned by revision and SHA-256, downloaded on
  request through the path the other offline models use, into a `decision-models` folder of the
  data folder. It reads text and pictures.
- **Not a free licence, and said so.** d1-2B is under the LFM Open License v1.0. Its section 5
  conditions commercial use on staying under a threshold, annual revenue of 10 million US
  dollars with affiliates, and lifts the threshold for a qualified non-profit's non-commercial
  or research use. It is the first model Kalamu offers without a free licence. Kalamu never
  distributes the weights; the download window and `kalamu-cli offline` name the licence, link
  to it and say that limit in plain words before the download, so each researcher judges their
  own case; the specification records the exception.
- **llama.cpp's server is now shipped** beside `llama-embedding` in every installer and package
  (about 15 MB on Windows ARM64), signed and checked as the other programs are.
- **One model, no router.** The bundled build has no subprocess support, so the server's router
  mode does not start; Kalamu starts it with one model.
- **Reachable from this computer only.** `--host 127.0.0.1`, `--port 0` (the system chooses;
  Kalamu reads the port from the server's own line), a key made for each start and sent with
  every request, `--offline`, `--no-webui`, `--no-slots`. Kalamu speaks to it with a small
  HTTP client of its own that connects to `127.0.0.1` and nothing else.
- **It ends with Kalamu.** The server is started as llama.cpp's router starts its children
  (`LLAMA_SERVER_ROUTER_PORT` set): it then watches its standard input and ends when that
  closes, as it does when Kalamu ends for any reason, and refuses requests a browser sends.
  Kalamu closes that input to end it and kills it after five seconds; on Windows the Job Object
  the other programs use ends it too. This leans on a protocol llama.cpp keeps for itself; a
  later version that changes it fails the start's test, not silently.
- **Kept for a job, not started per piece.** One server holds the model while a job's pieces
  ask, each request taking its turn with the other llama.cpp programs, and is ended after 180
  seconds without a request, when the job is stopped (in the middle of a request too) or the
  model is removed. A server that died is started again for the next piece.
- **A request must fit the batch.** The server refuses a pass whose prompt exceeds `-ub`, and a
  picture may take half of it. Kalamu starts it with `-c 8192 -b 8192 -ub 8192`, as the model's
  page does, and the catalogue gives the model 6,000 input tokens: a longer text is refused when
  the job is made, in words a researcher can act on. Pictures are sent at 1,520 pixels on the
  long side, under the model's 1,638,400 pixels. Up to 64 questions a request; the server asks
  the model 16 a pass.
- **The request and the reading live in `core`** (`decision::system_one`): the questions as the
  server takes them, the answers read as probabilities alone, the tokens read. `offline` may
  not depend on `providers`, and a server of the researcher's own speaks the same schema, so
  the two share it.
- **A preview.** The model is listed as a preview until its answers are checked on real
  material, with the memory it needs measured.

## Consequences

- New job offers d1-2B beside Gemini Decision 2 and says when it is not downloaded;
  `kalamu-cli run` and `kalamu-cli offline` do the same by the same code. A project kept on
  this computer may use it.
- **Open: the Mac App Store's sandbox.** The sandboxed build has `network.client` and no
  `network.server`, and a program that listens, even on `127.0.0.1`, most likely needs the
  second. It is untried. Until it is settled on a Mac, the Store's build may refuse the offline
  decision model, and the Store listing's sentence that the bundled programs make no network
  calls and that connections are outgoing only needs rewording if the entitlement is added.
- The key is passed as an argument, which other programs of the same user can read in the
  process list; they can already read Kalamu's data. The server also takes it from the
  environment (`LLAMA_API_KEY`), a possible refinement.
- [#513](https://github.com/fmadore/Kalamu/pull/513), merged first, built the same questions
  and reading in `providers`; this change moves both to `core::decision::system_one`, so
  Google's answers, a server's and the offline model's are read by one function. One difference
  stays: a picture is sent here with no state, as the model's page does, and to a server of the
  researcher's own with a short sentence.
