# 2026-12-09 · The job page's latest result, as the researcher left it

## Context

On the Mac test day of 6 December (C5, [#386](https://github.com/fmadore/Kalamu/issues/386)),
a word corrected in the review (*tattitude* to *latitude*) was in the exported text and shown
as corrected in the review, but the job's page still showed the model's *tattitude* under
**Latest result** when the job was opened again.

The block showed the text the engine's progress event carried when the piece finished: the
model's own, kept in the interface's memory for the rest of the session. Nothing read it again,
so a correction saved afterwards, or speakers named afterwards, never reached it. It was the one
place that showed a result's text without the shared reading (`speakers::text_as_left`) the
review, the exports, search and profiles use.

## Decision

- **The engine reads the piece again.** `Engine::piece_as_left` gives the start of one piece's
  text as the researcher left it (`PieceAsLeft`: the text, cut as the event's preview is, and
  whether it is corrected): the correction over the model's text, an analysis's corrected
  answers set out again, speakers renamed. The interface keeps which piece the last event was
  about and asks for it when the job's page opens and at each new piece, through the
  `piece_as_left` command. Until the answer comes, or if it fails, the event's text is shown as
  before.
- **One corrected text for a correction.** What a correction puts in place of the model's text
  (its own text, or an analysis's answers set out again by the schema) is
  `Correction::text_left` in `core`, which the export document now uses too, so the job page and
  the files cannot read a correction differently.
- **Said, not only shown.** A corrected piece's text is headed *As corrected in the review*, as
  the review marks a corrected page.

## Consequences

- When the block is shown is unchanged: on a job that reported a piece since the app was
  started. A job opened in a later session still shows no latest result.
- The block can lag a new piece by one read of the store, during which it shows the event's
  text, which is the model's and has no correction yet.
- Tested in the engine (`tests/latest.rs`: the model's text, then a correction with a speaker
  named, a piece only marked reviewed, a piece and a set-up the job does not have) and in the
  interface's state (the piece kept with the event's text). The shell's command is checked by
  CI's Windows and macOS builds.
