---
title: Pipelines and workflows
lede: Save a set-up you use often, chain several on the same files, and stop between them to check the text.
description: Save a job’s settings as a pipeline, chain steps into a workflow that waits for your review, and pay again only for the steps that changed.
---

[Français](fr/workflows.md)

## One job after another

Any text you have checked can go straight into a new job with **Use this text in a new job**:
analyse it, correct it, or translate it, without reading the files again.

When you repeat the same chain often, save it:

- a **pipeline** is a job's settings (task, model, prompt, options) saved under a name, to
  start the next batch in one click and to export for a methods section;
- a **workflow** runs several pipelines one after another on a folder or on a selection of a
  project's documents, pausing where you asked to check the text first. Each step is a job of
  its own, and running a workflow again pays only for the steps that changed. When a provider
  replaces a step's model, the workflow's page marks it *(replaced)* and offers **Use …** with
  the newer one; a model no longer served is marked *(no longer served)*.

![A workflow run stopped after its first step, with Continue, waiting for the text to be checked](../store/screenshots/windows/en/04-workflow.png)
*A workflow: extract, check, then analyse.*

From a terminal, `kalamu-cli workflows` builds workflows step by step and `kalamu-cli runs` runs
them: see [Workflows](command-line-pipelines.md#workflows-workflows).
