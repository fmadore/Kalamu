# Soma on a server of one's own: a model known by where it places its text

**Date:** 25 December 2026
**Issues:** [#84](https://github.com/fmadore/Kalamu/issues/84),
[#607](https://github.com/fmadore/Kalamu/issues/607)

## Context

A user reads a dictionary of an African language with Soma-1X Lite on a rented server, and got its
text without its place on the page: no ALTO, no PAGE XML, no searchable PDF. The Soma that Kalamu
downloads writes all three, because Kalamu asks it with the prompt it was trained with, which makes
it answer in blocks, each with its box ([decision](2026-12-19-soma-1x-lite.md)). On a server it was
taken for any model that reads pictures: it was sent the researcher's prompt, and answered with plain
text.

The issue proposed to lay a model's text on Tesseract's lines. That user had found Tesseract too weak
on those very pages, and Soma knows its own blocks better.

## Decision

- **The trial decides, as for every other ability.** A model that looked at the trial's picture and did
  not fill the form exactly as asked is shown one more thing: a small invented page bundled with
  Kalamu, with Soma's own prompt, at temperature 0. It places its text when it gives the page's title
  and two paragraphs, each in a box that shares at least half its area with the true one, and with at
  least half its words.
- **Never by its name.** Whoever runs a server names a model as they like, and a model trained from
  Soma to answer the same way should be read the same way.
- **A model that places its text is asked for every page that way.** Its catalogue entry says so
  (`page_blocks`): it takes no prompt and no language of the researcher's, and is offered for text
  extraction only. A form it had filled by luck is not counted.
- **A form filled loosely is a doubt that the page settles.** Soma answers the form with a sentence
  around the right word, which passed for filled. A stricter form would have told it apart, and would
  have cost general models what they do well: the figures are below. A general model that fails the
  page keeps what its form showed.
- **A job keeps the way it was read** (`SetupOptions::page_blocks`, frozen with the set-up), whatever
  a later trial of the same model finds.
- **The prompt and the reading of its answer moved to `core`** (`page_blocks`), as `offline` and
  `providers` both need them.
- **The answer is looked for in what the server took for thinking too.** `llama-server` started with
  its defaults puts Soma's whole page there.

## What was measured

Soma-1X Lite (Q8_0) and Qwen3.5-2B, the general model it was trained from, on `llama-server` 1.2.0,
without a graphics card:

| | Soma-1X Lite | Qwen3.5-2B |
| --- | --- | --- |
| The page: area each block shares with the true one | 0.83 to 0.97 | 0.41 at most: it copies the prompt's example, with places it makes up |
| The form filled exactly | 1 of 20 tries | 2 of 6 |
| The form filled loosely, words around the right ones | 10 of 12 tries | 4 of 6 |

The page's answer took 179 tokens, so the trial is hardly longer.

## Consequences

- A server added before this has to try its model again. Jobs already read keep their text without its
  place.
- The trial sends one more thing, Kalamu's own, never the researcher's: the privacy policy says so.
- **LightOnOCR-3 is not recognised on a server**, though it too can place its text: it is asked for it
  in another way. The same trial could hold its question the day someone runs it there.
- **Not measured**: other servers than `llama-server` (vLLM, Ollama), smaller versions of Soma's file,
  and a server with a graphics card.
