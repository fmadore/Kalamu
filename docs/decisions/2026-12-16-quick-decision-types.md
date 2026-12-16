# Quick decision: the types first

**Date:** 16 December 2026

## Context

A researcher with thousands of files often wants the same few closed questions answered of
each one before reading any closely: is this page handwritten, which kind of document is it,
how legible is it. Decision models answer such questions with probabilities rather than text,
cheaply ([#494](https://github.com/fmadore/Kalamu/issues/494)). Google's Decisions API,
llama.cpp and Ollama each offer one, with different request and answer shapes. This first step
adds the task's types and its path through the engine, with nothing a researcher can see yet:
no New job mode, no command-line subcommand, no real provider. The providers, the interface
and the command line follow.

## Decision

- **A task of its own, `Task::QuickDecision`, kept out of every list a researcher sees**
  (`Task::offered`, which `coreLists.json` and New job's modes follow) until its interface
  comes. Every other task's requests, cache keys and stored records are unchanged: the question
  set is a field of `SetupOptions` and the answers a field of `ProcessOutput`, each left out of
  the JSON when there are none.
- **The question set is part of the set-up**, frozen with it: keys made from the text where a
  question has none (`[A-Za-z0-9_-]`, at most 64, never shown to the model), checked, and held
  to the most questions one request to the model takes, which its catalogue entry gives. Being
  in the set-up's options, it enters the cache key, so changed questions are asked again and
  the same ones are read from the cache. A yes/no question, a choice of 2 to 255 options and a
  scale of 2 to 10 levels: 10 because llama.cpp and Ollama take no more.
- **Decision models are listed in a `decision_models` list of their own**, never in `models`
  with a new task value. Released versions 1.0.0 to 1.10.1 refuse a task value they do not
  know in `models`, and ignore a top-level list they do not know, as they already ignore
  `embedding_models`; a list that brought a decision model would otherwise be refused whole by
  every older release. In memory each entry is an ordinary model answering for
  `QuickDecision` alone, so lookups, successors, aliases and prices need nothing new, and no
  model of `models` may list the task. It is priced by input tokens only.
- **Only probabilities are stored**: the probability of yes, one per option, one per level.
  The answer chosen, a scale's mean and a confidence are derived when read, by one rule for
  every provider: `max(p, 1 − p)` for a yes or no, the winning probability otherwise. The
  providers' own `confidence` and `score` fields mean different things from one to the next and
  are not kept. An answer that does not fit its questions (another kind, other options, another
  number of levels, a probability outside 0 to 1) fails its piece and is not stored.
- **A file's answer is combined from its pieces when read, never stored.** A yes or no is the
  piece most likely to say yes, named beside it: the highest of several pieces is not a
  calibrated probability for the whole file. A choice and a scale are the mean of their pieces,
  weighted by their length (a window's seconds; a page counts one). The CSV table writes one
  row per file this way; the JSON keeps each piece's probabilities as given.
- **Saved question sets are a library of their own** beside the prompts, in a file format of
  their own (`kalamu-questions`): each import refuses the other's file by name. No question set
  ships with Kalamu.
- **Never batched**, and checked like any work that leaves the computer: a project kept on
  this computer refuses a quick decision on a provider that is not on it.

## Consequences

- Every provider says it does not answer quick decisions yet; each one that can comes with its
  own request and answer shapes.
- The table export is the CSV alone; the workbook and the interface wait for the next step.
- The specification describes the task when a researcher can reach it.
