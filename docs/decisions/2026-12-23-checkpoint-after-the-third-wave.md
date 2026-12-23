# Architecture checkpoint after the batch for 2.3.0

**Date:** 23 December 2026
**Scope:** the three batches of [fewer Macs in CI](2026-12-23-fewer-macs-in-ci.md),
[reading a corpus](2026-12-23-reading-a-corpus.md) and
[finishing shipped features](2026-12-23-finishing-shipped-features.md), read against the
specification, the roadmap and `AGENTS.md`

## Found and changed

- **A choice typed beside a saved pipeline could be passed over in silence.** `run --pipeline`
  refuses New job's choices by a list written by hand, which missed `--glossary` and, since quick
  decisions, `--question-set`. Both are refused now, and a test tries every choice `run` takes, so
  the next one cannot be forgotten.
- **The TEI exporter was one file of 670 lines.** Its header, which reads the provenance and
  nothing of the text, is a module of its own (`tei/header.rs`).
- **`deny.toml` names who may use zip 9**, which reading a Word draft made `media` one of.

## Looked at and left

- **Dependencies still point inwards.** No crate gained an internal dependency its row in
  `AGENTS.md` does not allow, and nothing new was added to the third-party ones for the last batch.
- **`core` took only what is shared.** `glossary` is read by the engine and the catalogue's
  requests, `reference` by the projects and both shells; a sample's rule is the engine's, and only its values are in
  `core`.
- **Names are found one way.** The dictionary's pseudonyms, a translation's glossary and the terms a
  page holds go through `core::pseudonym`'s search, so a change to how a name is matched changes
  all three. A project's word in context has its own, since it counts every form as written.
- **Collapsing spaces is written about twenty times**, one line each. A helper in `core` would save
  no rule and be one more name to know: left as it is.
- **Large files.** `NewJob.svelte` (806 lines), `DocumentView.svelte` (683), `choice.rs` (693) and
  `pipelines/make.rs` (667) were each over 500 lines before this batch and grew by 12 to 30. Each
  new part is a component or a module of its own; splitting the four is for the next batch, before
  New job gains another step.

## Every path covered

- A glossary's terms are in a page's cache key, its request and its stored record, sent one by one,
  in a batch and with a transcript's timed lines; each has a test. An empty glossary leaves the
  keys of earlier results as they were.
- Checking thresholds, joining entries, keeping a reference and writing TEI call no provider.
- The job database gains two columns, by migrations tried on the databases of earlier releases.
  The release that carries them adds its own to the fixtures.
