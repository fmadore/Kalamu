# 2026-12-12 · Gemini 4 Carbon in place of Argon

## Context

On [24 November](2026-11-24-gemini-4-argon-replaced-by-neon.md) Gemini 4 Argon was given Neon
as its `successor`, by the maintainer's choice, because Google named no replacement for it.
That has changed. Google's deprecations page, read on 12 December 2026
(https://aistudio.google.com/docs/deprecations), says that `gemini-4-argon` "is deprecated.
Effective December 15, 2026, it will no longer be available to select in Google AI Studio. API
requests to `gemini-4-argon` will automatically route to `gemini-4-carbon` at Gemini 4 Carbon
rates". Its table gives `gemini-4-carbon` as the recommended replacement and suggests Neon only
"for faster responses". Google's pricing page, read the same day, gives Argon and Carbon the
same prices: $4 / $20 per million tokens, $0.20 for cached input. The model watch (#342)
reported the note's date as coming up.

The maintainer's word: "Drop Argon. Carbon is the replacement", and then "Remove argon from the
choice".

## Decision

- **Argon's `successor` is now `gemini-4-carbon`**, Google's own replacement. This supersedes
  the 24 November decision on that one point. Argon stays `deprecated` and is not `retired`:
  Google still answers its requests, by sending them to Carbon.
- **"Drop" is done with the successor mark, not by removing or retiring the model.** A model
  with a successor is hidden from every choice (New job, set-up cards, comparisons, pipelines'
  and workflows' editors, the defaults). What already names it (a saved pipeline, preset,
  workflow step, comparison or past job, and its provenance) still finds its entry, with its
  name and prices, marked *replaced*, with Carbon a click away. Two other mechanisms were set
  aside:
  - `retired` would make the engine refuse every saved pipeline that names Argon
    (`provider.retired`), though Google still answers it.
  - An alias from `gemini-4-argon` to Carbon would move saved set-ups to Carbon silently. Their
    provenance would lose Argon's name, against the [successors
    decision](2026-11-11-model-successors.md)'s "kept, not upgraded".
- **The pricing note has no date.** The model watch reports a date left in a note as due every
  day until the note changes, so the note now says that Google is moving Argon's requests to
  Carbon at Carbon's rates. The description, which the watch does not read, keeps the date, in
  English and French.
- **Gemini 3.1 Pro keeps Neon.** Its successor was already `gemini-4-neon` itself, not Argon.
  Google names no replacement for it, and the maintainer's word was about Argon only.

## Consequences

- A researcher who opens a pipeline saved with Argon sees it marked *replaced*, with Carbon
  offered in its place instead of Neon. Carbon costs what Argon did; Neon costs less
  ($3 / $15).
- `revision` 14 carries the change to every copy. Nothing older releases refuse is added: the
  field and the status already existed.
- The successor is now Google's word again, as the successors decision first required.
- Tests pin it: Argon absent from what the pickers list, and a set-up that names it resolving to
  Carbon (`crates/catalog/src/lineage.rs`, `src/lib/newJobModels.test.ts`).
