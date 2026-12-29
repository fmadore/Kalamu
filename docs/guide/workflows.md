---
title: Pipelines and workflows
lede: Save a set-up you use often, chain several on the same files, and stop between them to check the text.
description: Save a job’s settings as a pipeline, chain steps into a workflow that waits for your review, and pay again only for the steps that changed.
---

[Français](fr/workflows.md)

A project rarely needs one job. The letters are read, then checked, then searched for names; the
interviews are transcribed, corrected, then summarised. Kalamu can carry the text from one job to
the next, and remember the chain for the next box.

Three words come up here, and the app explains them too, under *How prompts, saved pipelines and
workflows differ*:

- a [**prompt**](prompts.md) is what a model is told
  for one task;
- a **pipeline** is the whole set-up of one job: the task, the model, the prompt, the languages,
  the formats;
- a **workflow** is several steps run one after another on the same files.

## One job after another

Any text you have checked can go straight into a new job with **Use this text in a new job**:
analyse it, correct it, or translate it, without reading the files again. The new job takes the
text as you corrected it; corrections you make afterwards do not reach it.

You can also ask for the next job before the first has begun. The last section of New job, **Then
(optional)**, offers **Analyse the text** once it is read. Leave **Let me check the text first**
ticked: the analysis then waits for you, reads your corrected text, and sends nothing before you
press **Continue**.

When you repeat the same work often, save it.

## Pipelines: a set-up you can start again

At the foot of New job, **Save as a pipeline** keeps the form's settings under a name: the task,
the model or models, the prompt, the languages, the line breaks, the formats, the folder for the
results. The files are not part of it. Saved pipelines appear at the top of New job, under **Start
from a pipeline**: one click fills in the form, and you add the next batch of files. To change one,
save the new settings under its name: Kalamu asks before replacing it. In a project, a pipeline can
also be given [the documents you kept](projects.md#continue-with-what-you-kept).

Export one to cite it or to hand it to a colleague. Kalamu writes two files:

- a `.json` file that another Kalamu reads with **Import a pipeline**, prompts included;
- the same as Markdown, for a methods section or an appendix: each model and its settings, the full
  text of every prompt, the fields of an analysis, the questions of a quick decision, the glossary
  of a translation and the names a transcription was told to spell.

Neither holds an API key, a file of yours or the name of your folder.

## Workflows: several steps, and your check between them

**Workflows**, in the sidebar, lists the workflows you saved and the runs you started.

![A workflow run stopped after its first step, with Continue, waiting for the text to be checked](../store/screenshots/windows/en/04-workflow.png)
*A workflow: extract, check, then analyse.*

### Start from an example

**Start from an example** offers five workflows, built on the models you have keys for:

| Example | What it does |
| --- | --- |
| **Letters: read, check, then people and places** | Scanned letters or reports, their text checked before names are listed. |
| **Interviews: transcribe, check, then summarise** | Recordings transcribed, the transcript corrected, then summarised for research. |
| **Digital library text: correct, then summarise** | Machine-read text from a digital library, corrected, then summarised. |
| **Documents in another language: read, check, translate, then summarise** | Scanned documents read and checked, translated into the language you choose, then summarised from the translation. |
| **Read and correct, keeping positions** | Tesseract places every word on this computer, then a model corrects the text line by line against the page, so that ALTO, PAGE XML and a searchable PDF keep their boxes. |

**Use this example** opens one. A drawing at the top shows how the steps follow each other, and
where you come in. Change what you like, then **Save**.

### Build your own

**New workflow** starts an empty one. **Add a step** offers every prompt, ready-made or yours, on
the model New job would choose for it, and **Your pipelines**, each with the models you saved in
it. For each step:

- **Works on** says what the step reads: *The files or text you run it on*, or the text of an
  earlier step, *as you corrected it*.
- **Let me check the results before going on** makes the steps that read it wait for you. Tick it
  wherever a mistake would be carried further: a name misread in step 1 is a wrong person in step 2.
- **Prompt** changes the prompt without leaving the page. A translation asks which language to
  **Translate into**, and a reading by Tesseract the **Language** of the documents.

A step can read the text of an extraction, a transcription, a correction or a translation. The
answers of an analysis or a table of contents are results, not a text another step can read.

**Save** makes a new version of the workflow. Runs already started keep the steps and prompts they
started with.

### Run it

**Run on files**, then **Choose files**, starts the workflow on a folder's worth of documents. To
run it on documents already in a project, select them there and choose **Run a workflow**; its jobs
then join the project. To run it on a text already read, choose **Run a workflow on it** under
**Use this text in a new job**.

Before you press **Start**, *What each step sends* lists, step by step, what goes to which
provider and what it will cost. The cost of a step that reads another step's text is known only
once that text exists. If one step reads on this computer and a later one sends its text off it,
Kalamu says so: remove that step when the material must stay with you.

### Check, then continue

Each step is a job like any other, with its own page, review and files. When a step waits for you,
its job stands first in the sidebar, under *For you to check*. Correct the text in the review and
press **Continue**: the next step reads it as you left it.

A run also stops when some pages could not be read. Retry them on the job's page, or press
**Continue with what was read**; the pages left out are then named in the `provenance.json` of the
steps that follow. **Stop the run** cancels the steps in progress and keeps what was read.

### Run it again

Running a workflow again pays only for the steps whose model, prompt or text changed; the rest
comes from the answers already kept. Your corrections belong to the job you made them in, so a new
run starts again from the models' own text. To go on from the text you corrected, choose **Use this
text in a new job** on it instead.

When a provider replaces a step's model, the workflow's page marks it *(replaced)* and offers
**Use …** with the newer one; a model no longer served is marked *(no longer served)*.

### Share it

**Export** writes the workflow as a `.json` file, with its prompts, and a Markdown record beside
it. **Import a workflow** reads one. No keys, files or folders are included. **Duplicate** makes a
copy to change, and **Delete** removes a workflow but keeps its runs and their jobs.

From a terminal, `kalamu-cli workflows` builds workflows step by step and `kalamu-cli runs` runs
them: see [Workflows](command-line-pipelines.md#workflows-workflows).
