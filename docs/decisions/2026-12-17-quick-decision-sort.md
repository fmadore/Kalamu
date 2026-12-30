# Quick decision: files kept and set aside at a threshold

**Date:** 17 December 2026

*Extended on 30 December 2026: several questions sort the files together, and a yes or no by its no
([decision](2026-12-30-screening-from-a-script.md)).*

## Context

A quick decision's table answers "what did the model say of each file"
([types](2026-12-16-quick-decision-types.md), [Gemini](2026-12-17-quick-decision-gemini.md)).
With several thousand files the researcher's question is another one: which files do I keep,
which do I set aside, and which must I look at myself
([#494](https://github.com/fmadore/Kalamu/issues/494)). A screening already keeps such a decision
as two tags, *Kept* and *Set aside*, but the rule that made them lived in the interface
(`src/lib/screening.ts`), where the command line could not reach it.

## Decision

- **The tag rule moved into `projects`** (`decided.rs`): which words mean kept and set aside, a
  document's decision read from its tags, a decision given. The crate knows no language: the
  words of every interface language are handed in from `headless/decided.rs`, where both shells
  share them, and a test holds them equal to the catalogs. A decision given in French is still
  read in English. Screening's screens call the same rule through a command.
- **Where a file falls is a pure rule in `core`** (`decision/sort.rs`): one question, for a
  choice one option, and two thresholds. A yes or no is measured by its probability of yes, a
  choice by the option's probability, a scale by its mean level, with thresholds then given in
  levels. Kept at or above the upper threshold, set aside below the lower, to check between
  them; equal thresholds leave no band.
- **A file without an answer is never decided by default.** It is to check, as is a file some
  of whose pages were not read, unless what was read already keeps it: one page that says yes is
  enough for a yes or no, and no unread page can take that back.
- **Applying tags the project's documents and nothing else.** Files to check keep the decision
  they had unless the researcher asks to clear it. A decision given by hand is kept unless the
  researcher asks to overwrite it; one counts as given by hand when the latest record that
  names the document did not give that same decision.
- **What was decided is a memo on the job** (`MemoTarget::Job`), written through the memo
  functions that exist: the question, the option, the thresholds, the counts, the date, the
  exact models, each document decided. No table was added. It is written in English.
- **A threshold belongs to a model and a question set as they stood.** The table lists the
  exact models its answers came from, and more than one is said before applying. Calibrating a
  threshold on a labelled sample is left for later.
- **The grid shows 60 files at a time**, through the paging the app has, with the thumbnails
  the review already makes, at a size of their own; no second thumbnail path and no new
  dependency.
- **The default thresholds are 30 % and 70 % of the question's range**: a wide band, so the
  first look sends more to the researcher's own eye than to either tag.
- **Nothing is sent**, so no consent is asked and a project kept on this computer can be sorted.

## Consequences

- `kalamu-cli decide` applies the same rule; `projects decide` gives one document's decision by
  hand. The thumbnail grid and dragging a threshold are screens by nature: the parity list says
  what the command line gives instead (the counts with `--dry-run`, a group's files with
  `--list`).
- A memo attached to a job is a new value in a stored record: a Kalamu before this one does not
  read it, in the job database or in a project file that carries it.
- Google's Decisions call reports no version of its model, so the exact model recorded is the
  model's name for now.
- A job whose files are in no project can be looked at and counted, not tagged: the view says to
  add the job to a project first.
