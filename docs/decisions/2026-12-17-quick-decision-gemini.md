# Quick decision: Google's Decisions API, New job and the command line

**Date:** 17 December 2026

## Context

The types came first ([decision](2026-12-16-quick-decision-types.md)). This step makes a quick
decision usable ([#494](https://github.com/fmadore/Kalamu/issues/494)): a first provider,
Google's Decisions API with Gemini Decision 2, question sets a researcher can make, New job's
mode, a table of results, and all of it on the command line. The request and answer shapes were
read from Google's documentation and its SDK's source; nothing was tried against the live
service, and the tests answer from responses written from that documentation.

## Decision

- **One request per piece, inline, never a batch.** `POST /v1beta/decisions` with the piece as
  one block and the questions by their keys. A picture is an `image` block, a PDF page (cut by
  the engine into a PDF of one page, as for Gemini's other page work) a `document` block, a text
  a `text` block without its file's name. No Files API: a piece over the inline limit is
  refused as every Gemini request is.
- **A PDF page is read as its picture alone** (`processing.page_options.content_layers`).
  Google's default reads the page's picture and its extracted text and bills both, which would
  double a page's cost against the estimate and let a poor OCR layer weigh on the answer. A
  researcher who wants a text judged sends the text.
- **A level of detail, medium unless chosen otherwise**: low, medium and high, as the model's
  catalogue entry lists them with the tokens a page costs at each (280, 560, 1,120), so the
  estimate follows the choice and nothing in the engine knows the model's name. `ultra_high`,
  which Google takes for pictures only, is not offered: one choice serves pictures and pages.
  The level is part of the set-up, so of the cache key.
- **Probabilities read, the rest left.** `noul` is the probability of yes; a choice's
  `probabilities` by option; a score's by level, put in the question's order through its
  `legend`. Google's `confidence`, `choice` and `score` are not kept.
- **A page Google's filters refuse fails as a refusal and is not asked again**, whether Google
  says so with a 400 and a code or with a `prompt_feedback` in an answer.
- **These requests cannot ask Google not to log them.** The Decisions API has no `store` field
  and Google's logs policy does not mention it. The privacy policy says so instead of promising
  what Kalamu cannot check.
- **Question sets are edited by rules written once, in Rust** (`kalamu_prompts::QuestionEdit`),
  which the editor and `kalamu-cli questions` both follow; the library is reached through
  `headless/questions.rs` by both shells. The editor lives beside the prompts, as a second tab,
  so the path of someone who never asks a quick decision is unchanged.
- **One reading of a file's answer** (`core::decision::source_answer`) serves the table on
  screen, the CSV and workbook, and the command line's lines.
- **The command line in the same step**: `questions` for the sets, `run` with a saved set or a
  file, the estimate alone with `--dry-run`, every probability with `--json`, and the exports.
  What stays a screen (sorting the table by a click) is in the parity list with what the
  command line gives instead.

## Consequences

- The catalogue's `revision` is 20: `gemini-decision-2` is the first entry of `decision_models`,
  with fields only that list holds, which releases before it do not read.
- The estimate uses the tokens per page of Google's document-processing page; the Decisions
  page gives slightly lower figures (about 266 and 520), so an estimate errs a little high.
- Not tried: Google's live service, a real window, a Mac. The first live check of the call is
  the maintainer's to run.
- Next: results for volume (threshold, *Kept* / *Set aside*), a decision model offline and on a
  server of the researcher's own, recordings and videos.
