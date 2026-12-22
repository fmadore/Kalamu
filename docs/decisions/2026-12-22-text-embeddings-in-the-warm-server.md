# The offline search by meaning reads its texts in the warm server

**Date:** 22 December 2026
**Issue:** [#551](https://github.com/fmadore/Kalamu/issues/551), first item

## Context

EmbeddingGemma 2 read texts in llama.cpp's `llama-embedding`, started for each call: every
question of the search loaded the 310 MB model again before it was read. The other offline models,
and this one's own images and recordings, already ran in a `llama-server` kept loaded.

## Measured

llama.cpp 1.2.0 as shipped, on Linux x86-64, on the processor with 4 threads:

| | `llama-embedding` | `llama-server`, one slot | `llama-server`, four slots |
| --- | --- | --- | --- |
| A question | 2.1 to 2.7 s | 0.06 s, after 1.6 to 2.0 s once to start | 0.07 s |
| 8 passages | 9.6 s | 7.3 s | 8.3 s |
| 32 long passages | 41.4 s | 36.7 s | not measured |
| Memory while loaded | none between calls | about 510 MB | about 645 MB |

A text read by the one-slot server gets the vector `llama-embedding` gave it alone (cosine
similarity 1.0000000). Read with others in one batch, as Kalamu ran it, `llama-embedding` itself
differed from that by as much as 0.0002 (0.9998 to 0.9999), so the difference between an index prepared before
and a new vector is the old program's own batching.

## Decision

- Texts are read in a warm `llama-server` of their own, one slot, one request each, with the
  prefixes and the clean-up they always had. Indexes prepared before stay valid: nothing is
  embedded again.
- Texts and images keep separate servers. The projector takes 555 MB that a researcher who
  searches text alone does not download.
- A pause between two passages leaves the server running; one during a passage ends it, as for the
  other models. A text too long for the model is refused and leaves the server running.
- `llama-embedding` is no longer installed, as `llama-completion` before it. The pinned archives
  still hold it; the next pin can leave it out.

## Consequences

- About 510 MB stay in use for three minutes after the last question. The slot is swept, and ended
  when another model needs the memory, by the rules every offline model shares (`warm.rs`).
- The texts are no longer written to a temporary file.
- Not measured on Windows, on a Mac (Metal) or on ARM64.
