# Screening from a script: several questions, a list of files, one command for a project

**Date:** 30 December 2026

## Context

A researcher screened several thousand press articles from a script, with a quick decision on Gemini Decision 2,
and reported four things that stood in the way:

1. `kalamu-cli models` listed no decision model, with `--task quick_decision` either, although `run` took them.
2. `decide`, like the page's *Sort and decide*, sorted by one question. Articles set in one of five countries *and*
   about a given subject had to be worked out in a script of their own.
3. Windows takes 32,767 characters in one command. Eight hundred files chosen among five thousand had to be read in
   jobs of a hundred and fifty.
4. Reading new files for a project took three commands, and its documents were called after their files, which were
   web addresses.

## Decision

**Models are listed and found over the whole catalogue.** The command line walked the list of the other tasks'
models, where the decision models are not. `models` now shows them with the resolutions they read at, and a decision
model of a server is found by its id alone, which failed for the same reason.

**Several questions sort the files together** (`SortAsked` in `core`, the rule in the engine's `sort_rule.rs`).

- Each question keeps its own thresholds and places every file alone first. Then *every question keeps it*: kept when
  all keep it, set aside as soon as one sets it aside. Or *at least one keeps it*: kept as soon as one keeps it, set
  aside when all do. What is left is to check. A question unsure of a file so leaves it to the researcher, unless
  another settles it.
- A yes or no can be sorted by its *no*, which says "and not about sport" without a third way to join questions.
- No formula with brackets. Two ways can be said in one sentence of a methods section, and a formula would have to be
  explained on the screen too. A second sort over the files kept does the rest.
- Of several questions, each file of the sample is decided for what they look for together: a
  document carries one decision, not one a question. The sample is drawn along the answer that
  counts, the lowest when every question must keep a file and the highest when one is enough, so
  moving a threshold draws the same files. It suggests no thresholds: fifty files say too little of
  four at once.
- The screen has one box a question, side by side, each with what it says alone. The memo names every question, its
  thresholds, what it says alone and how they go together.

**A list of files is a text file, one a line** (`--files-from`, `-` for the standard input), in every command that
takes files to read. It is what `decide --list`, `ls` and PowerShell print, and what a spreadsheet saves: a second
column, after a tab, gives a document its title. It is read as UTF-8, UTF-16 or Windows-1252, since the programs that
write such lists on Windows use all three. `decide --list` and `calibrate --to-decide` write one with `--out`: Windows
PowerShell's `>` loses the accents of what a program prints. Neither writes over a file already
there without `--replace`: it may be the list the files came from, with its titles. Files that are
gone are named together, not one a run.

**`run --project` with files makes them the project's documents** and ties the job to them. The project is made only
with `--make-project`: a name mistyped would otherwise split a corpus in two without a word. It is made once nothing
stands in the way of the job (consent, a project kept on this computer), and taken back, which is
said, should the start still be refused; so is a collection made for the job. All the job's files go
to the collection named, those the project had already too.

**A document is given a readable title when its file is named after a web address.** The name must be small letters
and figures joined by hyphens or underscores, with four words or more and at most a quarter of its parts figures:
`burkina-faso-une-attaque-a-djibo` becomes *Burkina faso une attaque a djibo*, a date keeping its hyphens. Any other name,
a shelfmark or one written with care, stays as it is, and so does a video's title. Neither accents
nor capitals are guessed: that would need to know the language. Documents already in a project keep
their titles, and a title the researcher gave is never replaced.

## Consequences

- With one question, `decide --json` says what it said before, and `answers` and `criteria` beside it.
- Nothing stored changes: the sort is not kept, only the tags and the memo's text.
- An example of the whole screening is in the guide's
  [scripts page](../guide/command-line-scripts.md#screen-then-read).
