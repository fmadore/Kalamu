# 2026-12-15 · Pipelines and prompts made on the command line

## Context

`kalamu-cli`'s first increment ([decision](2026-12-12-a-command-line-beside-the-app.md)) ran only
pipelines saved in the app's New job. A researcher who wanted another model, prompt or Thinking
level for a batch of scans had to open the app, or write a pipeline's JSON file by hand, which
nothing checked. Two shapes were weighed: options on `run` that make a one-off job without a
pipeline, or commands that make the pipeline (and the prompt it names) first.

## Decision

- **The command line makes pipelines; `run` still runs one.** `pipelines new` takes `--model`,
  `--task`, `--prompt`, `--reasoning`, `--language`, `--pace`, `--format` and `--out` and saves
  the file New job's **Save as a pipeline** writes; `pipelines show` and `delete` go with it. A
  script then names the pipeline, so the same settings run again exactly, and the app offers it
  too. `run` keeps `--name` and `--out` for one run.
- **Prompts from a file.** `prompts new` reads the instructions from a text or Markdown file (or
  the standard input) and takes what the file does not replace (the message sent with each page,
  an analysis's fields) from the prompt `--like` names, the task's default otherwise. `prompts`
  and `prompts show` list and print them; `--instructions` prints the instructions alone, a file
  `prompts new` reads back.
- **Strict choices.** Each choice is checked against the catalogue, the task's rules and the
  prompts, and refused with what would be accepted: a Thinking level the model lacks is not
  replaced by the nearest, as the engine does for a level a catalogue update removed, because a
  pipeline made from what was typed should run what was typed. A model no longer offered is
  refused with its successor. A name already saved is replaced only with `--replace`; a
  ready-made prompt never (the app edits those).
- **Short names.** A model is named alone, or `provider/id` when two providers share an id. A
  ready-made prompt may be named by the last word of its id; when several tasks have it, the
  first task in New job's order is meant (`handwritten` is the text extraction's).
- **Batch mode where the provider has it.** `--pace economy` (New job's **Cheaper**) is saved
  only when `Provider::batches` says the provider batches the task with the model, as New job
  offers it; `run` then prints the estimate at the batch price (`total_economy_usd`), and a job
  paused while its batch waits is collected by `resume` without sending again.
- **`models` shows what a pipeline can take**: only models offered for new work, each with its
  reasoning levels, the suggested one starred for the task named.

## Consequences

- No crate below the shell changed: everything goes through `PromptLibrary`, `PipelineLibrary`,
  the catalogue and `Engine::task_rules`. The code is in `crates/cli/src/choose.rs` (reading the
  choices), `pipelines.rs` and `prompts.rs`.
- Still the app's: a pipeline of several set-ups (a comparison), a page sample, line breaks,
  pages per call, an analysis's fields edited. A one-off job without a pipeline stays open, if
  asked: it would build the same `Pipeline` in memory.
