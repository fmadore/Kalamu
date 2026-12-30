---
title: Models, pipelines and workflows
nav: Models and pipelines
lede: List the models Kalamu offers, save pipelines and prompts of your own, share them to cite your method, and chain pipelines into workflows that wait for your review, from a terminal.
description: List models, save and share pipelines and prompts, and chain them into workflows from a terminal, with kalamu-cli models, pipelines, prompts, workflows and runs.
---

[Français](fr/command-line-pipelines.md)

What [the command line](command-line.md) says once holds here: how things are named, consent and
keys, and costs. Nothing on this page sends anything or costs anything, except `models --refresh`,
which downloads the model list, and the workflow runs at its end.

## Models (`models`)

`models` lists the models Kalamu offers for new work, from its model list and from the servers you
added in **Settings › Ollama and other servers**, with each model's provider id, its model id, the
tasks it does and the **Thinking** levels it takes (`reasoning: low medium high`), or for a decision
model that reads pictures more or less finely, what `--resolution` takes (`resolution: low medium*
high`). Under an offline model, a line says what it is good for.

```bash
kalamu-cli models --task text_extraction
kalamu-cli models --refresh
```

- `--task <TASK>`: only the models of one task: `text_extraction`, `audio_transcription`,
  `analysis`, `contents`, `text_correction`, `translation` or `quick_decision` (`text-extraction` with
  hyphens is accepted too). A star then marks the level a job of that task starts at.
- `--refresh` first does what **Check for an updated model list** does in **Settings › General**:
  it downloads the model list from Kalamu's repository on GitHub, checks it, and keeps it when it is
  newer than the one in use, for the app too. Nothing of yours is sent. A list that fails Kalamu's
  checks is not used, and `models` says so.

A model is named everywhere by its id as `models` lists it, or as `provider/id` when two providers
share an id. A model Kalamu no longer offers is refused, with the one that replaced it.

## Pipelines (`pipelines`)

A pipeline is what **Save as a pipeline** keeps in **New job**: one model or several, a prompt, a
**Thinking** level, languages, formats and a folder for the results. Pipelines made here are offered
in the app's **New job**, and the other way round.

```bash
kalamu-cli pipelines                      # the saved pipelines
kalamu-cli pipelines show Letters         # its models, prompt, reasoning, languages, formats, folder
kalamu-cli pipelines delete Letters       # the jobs made with it keep what they ran
```

### Making a pipeline

`pipelines new` saves a pipeline from the choices you type, as **Save as a pipeline** would. OCR
and HTR are one task, `text_extraction`; the prompt tells printed text from handwriting. The
ready-made prompts are `text_extraction.printed`, `text_extraction.newspaper` and
`text_extraction.handwritten`, and a pipeline can name them by their last word.

```bash
kalamu-cli models --task text_extraction
kalamu-cli pipelines new --name "Letters (HTR)" --model gemini-helium --prompt handwritten --reasoning low --language fr,ar --format txt,docx,page-xml --out results
kalamu-cli pipelines show "Letters (HTR)"
kalamu-cli run -p "Letters (HTR)" --name "Box 12" scans
```

- `--name <NAME>`: the pipeline's name, as `run --pipeline` takes it (any case).
- `--model <MODEL>`: a model as `models` lists it. Give `--model` again for each model to compare,
  as **Compare with another model** adds them in **New job**: each runs on the same files and
  writes its own files. Left out, the pipeline starts with the model **New job** would choose for
  the task.
- `--task <TASK>`: needed only when the model does several tasks and no prompt says which.
- `--prompt <PROMPT>`: a prompt as `prompts` lists it, by its id, its name or a ready-made one's
  last word (`handwritten` is the text extraction's, before the correction's); the task's default
  otherwise.
- `--reasoning <LEVEL>`: **Thinking** in **New job**, among the levels `models` lists for that
  model. Left out, the job starts at the suggested level, as in the app. More thinking costs more
  and takes longer.
- `--language <CODE>`: the documents' languages (`fr`, `ar`), repeated or separated by commas;
  detected otherwise.
- `--pace <PACE>`: `fast`, or `economy` (also `batch`) for **Speed and price › Cheaper** in
  **New job**: every page is sent together to the provider's batch service, at about half the
  price, and the results can take up to a day. Refused for a model whose provider has no batch
  service for the task (an offline engine, for one). Fast otherwise.
- `--format <FORMAT>`: the formats to write (`txt`, `docx`, `page-xml`…), repeated or separated by
  commas; the formats **New job** ticks for the task otherwise.
- `--out <FOLDER>`: the folder for the results; beside the files read otherwise. `run --out` still
  overrides it for one run.
- `--replace`: replace the pipeline already saved under that name; without it, a name in use is
  refused.

With several models, give `--prompt` and `--reasoning` once for all of them, or once per `--model`,
in the same order:

```bash
kalamu-cli pipelines new --name "Two hands" --model gemini-helium --model gemini-4-carbon --prompt handwritten --reasoning low --reasoning high
```

Each model's set-up is the one **New job** opens for it: a transcription asks for the speakers and
their times when the model gives them, and a table of contents is combined by its provider's
cheapest model. A choice the model or the task does not take (a **Thinking** level the model lacks,
a format the task does not write, the same model asked the same thing twice) is refused with what
would be accepted, and nothing is saved (exit `2`).

### Sharing a pipeline

`pipelines export` writes what **Export “…”: models, settings and full prompts, to cite or share**
writes in **New job**: a JSON file that another Kalamu imports, and the same record as Markdown
beside it, for a methods section ([Citing your method](export.md#citing-your-method)).

```bash
kalamu-cli pipelines export "Letters (HTR)" methods/letters-htr
kalamu-cli pipelines import letters-htr.json
```

- `pipelines export <PIPELINE> <FILE>`: `.json` is added to the file's name, and the Markdown goes
  beside it as `<name>.md`. A Markdown file of yours already there is kept, and the record goes under
  `<name> (2).md`; a record Kalamu wrote there before is replaced. A JSON file already there is
  replaced only with `--replace`, as the app's save dialog asks first.
- `pipelines import <FILE>` is **Import a pipeline**: the pipeline is added under a name not yet
  taken (`Letters (2)`), its results written beside the files read rather than in the sharer's
  folder, with the prompts it brings. A prompt identical to one you have is used as it is; any
  other becomes a prompt of your own, so an import never changes your prompts or the ready-made
  ones.

To run a shared pipeline, import it first, then `run` it by name.

## Prompts (`prompts`)

These do what **Prompts** does in the app. `prompts` lists the prompts of every task, or of one
with `--task`, each marked `default`, `edited` or `yours` as **Prompts** marks them.

```bash
kalamu-cli prompts --task text_extraction
kalamu-cli prompts show handwritten                  # the instructions and the message sent with each page
kalamu-cli prompts show handwritten --instructions   # the instructions alone, ready to edit
```

`prompts show <PROMPT>` prints one in full: the instructions (the system prompt) and the message
sent with each page. `--instructions` prints the instructions alone, and `--fields` an analysis's or
a table of contents' fields, as JSON. A name that answers for several tasks (`handwritten`) takes
`--task`.

### A prompt of your own

Put its instructions in a text or Markdown file and save it under a name:

```bash
kalamu-cli prompts show handwritten --instructions > my-hand.md
# edit my-hand.md, then:
kalamu-cli prompts new --name "Dupuis's hand" --task text_extraction --from my-hand.md --like handwritten
kalamu-cli pipelines new --name Diaries --model gemini-helium --prompt "Dupuis's hand"
```

- `--name <NAME>` and `--task <TASK>`: the prompt's name, as `pipelines new --prompt` takes it, and
  the task it is for.
- `--from <FILE>`: the instructions, sent as the system prompt; they may use `{languages}`. Pass
  `-` to read them from the standard input.
- `--like <PROMPT>`: the prompt to start from, for what the file does not replace (the message sent
  with each page, an analysis's fields); the task's default otherwise.
- `--request <FILE>`: a file with the message sent with each page, instead of the starting prompt's.
- `--description <TEXT>`: a line saying what it is for, shown in **Prompts**.
- `--fields <FILE>`: for an analysis or a table of contents, its fields, as a JSON file
  `prompts show --fields` writes; the starting prompt's otherwise.
- `--replace`: replace your prompt of that name, to improve it and run the pipeline again. A
  ready-made prompt is not replaced by `prompts new`: change it with `prompts edit`.

### Changing a prompt

`prompts edit <PROMPT>` changes a prompt as **Prompts** does, keeping what you do not name. A
ready-made prompt you change becomes your version of it, marked `edited`, until you reset it.

```bash
kalamu-cli prompts edit handwritten --from my-hand.md
kalamu-cli prompts show "People and places" --fields > fields.json
# edit fields.json, then:
kalamu-cli prompts edit "People and places" --fields fields.json --question "Trade in Kankan"
```

- `--name <NAME>`, `--description <TEXT>`: a new name, a new line saying what it is for.
- `--from <FILE>`, `--request <FILE>`: new instructions, a new message sent with each page.
- `--fields <FILE>`: an analysis's or a table of contents' fields, as `prompts show --fields` writes
  them (each field's label, instructions and kind). They are checked as **Prompts** checks them: an
  analysis needs at least one field, each with a name, and nothing is saved otherwise (exit `2`).
- `--combine <FILE>`: for a table of contents, the instructions that combine the pages' readings
  into entries.
- `--question <TEXT>`, `--themes <FILE>`: for an analysis, what your research is about and your
  themes or interview guide, one per line, sent with every document; `""` or an empty file for
  none.

### Questions answered with their passages

An [answer with supporting passages](analyse.md#answers-with-the-passages-that-show-them) is a field
of the kind `cited`, with `"answer": true`:

```json
[
  {
    "label": "Archives",
    "instructions": "The archives the authors worked from, or only discuss.",
    "kind": {
      "type": "cited",
      "answer": true,
      "max": 5,
      "fields": [
        { "label": "Archive", "kind": { "type": "text" } },
        { "label": "Role", "kind": { "type": "choice", "values": ["Worked from", "Only discussed"] } }
      ]
    }
  }
]
```

- A label and a kind are enough for each field: Kalamu fills in the rest.
- `max` is the most answers to give, `1` for a single one.
- `fields` is what each answer says, the answer itself first. The editor in **Prompts** makes the
  first alone; here you can put others beside it, a choice for instance.

```bash
kalamu-cli prompts new --name Archives --task analysis --from archives.md --fields archives.json
kalamu-cli run --task analysis --model gemini-helium --prompt Archives --text-of 3f2a91c0 --format csv
```

The second line reads the text of a finished job. A scan, a PDF or a recording given to such a prompt
is refused (exit `2`): it has no words to quote yet. The passages are in the file ending in
`.quotations.csv`, and the answers no passage shows in `.exceptions.csv` ([their
columns](../formats.md#an-analysis-that-quotes-its-text)).

### Copying, deleting and sharing prompts

```bash
kalamu-cli prompts duplicate handwritten --name "Dupuis's hand (2)"
kalamu-cli prompts delete "Dupuis's hand (2)"
kalamu-cli prompts export "Dupuis's hand" "People and places" --to my-prompts.json
kalamu-cli prompts import my-prompts.json
```

- `prompts duplicate <PROMPT> --name <NAME>` is **Duplicate**: a copy of any prompt, yours to
  change.
- `prompts delete <PROMPT>` is **Delete** for a prompt of yours, which cannot be undone, or
  **Reset to default** for a ready-made one you changed. It asks first, or takes `--yes`. A saved
  pipeline that named the prompt is named, since it cannot run until it names another. Jobs already
  run keep the prompt they used.
- `prompts export <PROMPT>... --to <FILE>` is **Export…**: the prompts named, in one JSON file to
  share (`--replace` replaces a file already there).
- `prompts import <FILE>` is **Import…**: each prompt of the file added as one of yours, never
  replacing one you have.

## Question sets (`questions`)

These do what **Prompts › Question sets** does in the app: the closed questions a
[quick decision](quick-decision.md) asks of each file, saved under a name. `questions` lists the
saved sets, and `questions show <SET>` prints one, its questions numbered from 1, each with its
kind, its key (its name in exports) and its choices or levels.

```bash
kalamu-cli questions
kalamu-cli questions show "Sorting pages"
kalamu-cli questions show "Sorting pages" --json   # the set as the app saves it
```

### Making a question set

`questions new` saves a set with its first question; `questions add` adds the others, each after
the last. A question is yes or no unless you give its choices or its levels.

```bash
kalamu-cli questions new --name "Sorting pages" --text "Is this page handwritten?" \
  --yes-means "Most of the text is written by hand"
kalamu-cli questions add "Sorting pages" --text "What kind of document is this page?" --key kind \
  --option letter --option report --option "printed form=A form printed, then filled in"
kalamu-cli questions add "Sorting pages" --text "How legible is this page?" \
  --level Illegible --level "Hard to read" --level "Easy to read"
```

- `--name <NAME>`: the set's name; `--description <TEXT>`: a line saying what it is for.
- `--text <TEXT>`: the question as the model reads it.
- `--option <OPTION>`, once per choice, 2 to 255 of them: a one-choice question. Write a choice as
  its name, or as `name=what it means`; the model reads both.
- `--level <LEVEL>`, once per level, lowest first, 2 to 10 of them: a scale.
- `--yes-means <TEXT>`, `--no-means <TEXT>`: for a yes or no question, what each answer means
  where the question alone does not say.
- `--key <KEY>`: the question's name in exported tables (letters, digits, `-` and `_`, up to 64).
  Without it, one is made from the text (`is_this_page_handwritten`) and kept afterwards.
- `--from <FILE>` (for `new`, instead of `--text`): every question from a file, either one that
  **Export…** or `questions export` wrote holding one set, or JSON with a `questions` list, as
  `questions show --json` writes it inside `question_set`.
- `--replace` (for `new`): replace your set of that name.

Each change is saved at once and checked as the app's **Save** checks it: a choice of one option,
a scale of eleven levels or a key with a space is refused in words, and nothing is saved (exit
`2`).

### Changing a question set

A question is named by its number, as `questions show` lists it, or by its key.

```bash
kalamu-cli questions change "Sorting pages" 1 --text "Is most of this page written by hand?"
kalamu-cli questions change "Sorting pages" kind --option letter --option report --option form
kalamu-cli questions move "Sorting pages" kind --to 1
kalamu-cli questions remove "Sorting pages" 3
```

- `questions change <SET> <QUESTION>` changes what you name and keeps the rest: `--text`, `--key`,
  `--option` or `--level` (all the choices or levels at once), `--yes-no` to make it a yes or no
  question, `--yes-means` and `--no-means`. A reworded question keeps its key, so earlier exports
  still match; `--key` gives it another.
- `questions move <SET> <QUESTION> --to <N>` puts it at place `N`, from 1.
- `questions remove <SET> <QUESTION>` takes it out.

Adding or removing a question changes the other answers slightly: to try a variation of a set you
rely on, copy it first.

### Copying, deleting and sharing question sets

```bash
kalamu-cli questions rename "Sorting pages" "Sorting the 1950s box"
kalamu-cli questions duplicate "Sorting the 1950s box" --name "Sorting, second try"
kalamu-cli questions delete "Sorting, second try"
kalamu-cli questions export "Sorting the 1950s box" --to sorting.json
kalamu-cli questions import sorting.json
```

- `questions rename <SET> <NAME>`: another name, `name (2)` when yours is taken.
- `questions duplicate <SET> --name <NAME>` is **Duplicate**.
- `questions delete <SET>` is **Delete**. It asks first, or takes `--yes`; jobs already run keep
  the questions they asked.
- `questions export <SET>... --to <FILE>` is **Export…** (`--replace` replaces a file already
  there), and `questions import <FILE>` is **Import…**: each set of the file added as one of yours,
  under a new name when one of yours has it. A file of prompts is refused, and `prompts import`
  refuses a file of question sets.

## Workflows (`workflows`)

A workflow runs pipelines one after another on the same files, as **Workflows** does in the app:
extract the text, check it, then analyse it ([One job after another](workflows.md#one-job-after-another)).

```bash
kalamu-cli workflows                       # the saved workflows, with their versions and steps
kalamu-cli workflows show "Read and list"  # each step's model, prompt, what it reads, its review
```

### Building a workflow step by step

A workflow is built from saved pipelines, as the app's workflow editor builds one; each step is a
saved pipeline (`pipelines new` makes one from a model and a prompt). The editor's rules hold here,
decided by the same code: a step added reads the latest text before it that it can read (an
analysis reads the extraction's text, a translation the correction), and any other reads the
files. Each change is checked as **Save** checks it and saved as the workflow's next version; runs
already started keep the steps they started with.

```bash
kalamu-cli workflows new "Read and list" --step Letters --step "People and places"
kalamu-cli workflows step set "Read and list" 1 --review
kalamu-cli workflows step move "Read and list" 2 --to 1
kalamu-cli workflows show "Read and list"
```

Steps are numbered from 1, as `workflows show` numbers them. What the editor would not offer is
refused with the reason, and nothing is saved.

- `workflows new <NAME> --step <PIPELINE>...` is **New workflow**, one `--step` for each step, in
  order. A name already used is refused: change that workflow's steps instead.
- `workflows new [NAME] --example <EXAMPLE> [--language <CODE>]` starts from one of Kalamu's
  ready-made examples (`letters`, `interviews`, `library`, `translated`, or `ocr-keep-layout`),
  built on the models **New job** would offer. Pass `--language` for `ocr-keep-layout` (Tesseract's
  reading language) or `translated` (the target language).
- `workflows step add <WORKFLOW> <PIPELINE>` (or `--prompt <PRESET>`) is **Add a step**, as the
  last one: either a saved pipeline, or a prompt turned into a step on the model **New job** would
  offer for its task.
- `workflows step move <WORKFLOW> <STEP> --to <PLACE>` is **Move step *n* up** and **Move step *n*
  down**, to any place. What each step reads follows the step it read; a step that would then read
  one after it reads the files.
- `workflows step remove <WORKFLOW> <STEP>` is **Remove step *n***; a step that read it reads the
  files. A workflow keeps at least one step: delete it with `workflows delete`.
- `workflows step set <WORKFLOW> <STEP>` changes one step:
  - `--reads files` or `--reads <N>`: **Works on**, the files or the text of an earlier step, among
    those the editor offers (an analysis's fields are not a text another step reads, and a table of
    contents reads only scans).
  - `--review` or `--no-review`: **Let me check the results before going on**, for a step a later
    step reads.
  - `--prompt <PROMPT>`: **Prompt**, another prompt of the step's task, for a step of one model. A
    step still named after its prompt takes the new prompt's name.
  - `--language <CODE>`: **Translate into** for a translation, or the documents' language for a
    model that does not detect it (Tesseract).

### A workflow as a file

`workflows show --json` writes a workflow as JSON, which `workflows save` reads back: change a
step's model, prompt, input or review in a text editor, then save it.

```bash
kalamu-cli --json workflows show "Read and list" > read-and-list.json
# edit read-and-list.json, then:
kalamu-cli workflows save read-and-list.json --replace
```

- `workflows save <FILE>` saves a workflow from a JSON file (`-` for the standard input), checked
  as the app checks it: a name, a model for each step, a step that reads text reads an earlier step,
  a translation has its language, and its models and prompts are ones Kalamu has. Saving under the
  name of a saved workflow makes its next version, only with `--replace`; runs already started keep
  the steps and prompts they started with.
- `workflows duplicate <WORKFLOW> --name <NAME>` is **Duplicate**: a copy as its own first version,
  numbered when the name is taken.
- `workflows delete <WORKFLOW>` is **Delete**; its runs and their jobs are kept. It asks first, or
  takes `--yes`.
- `workflows export <WORKFLOW> <FILE>` is **Export**: the JSON another Kalamu imports and the
  Markdown beside it, written as `pipelines export` writes them.
- `workflows import <FILE>` is **Import a workflow**: under a name not yet taken, with its prompts,
  without the sharer's output folders. To run a shared workflow, import it first.

## Running a workflow (`runs`)

`runs start` runs a saved workflow, as **Run on files** and **Start** do, and follows it until
nothing more runs on its own: every step done, or a step that waits for you. Each step is a job like
any other: `jobs` lists it, `text` and `export` read it.

```bash
kalamu-cli runs start "Read and list" scans --name "Box 12" --out results
kalamu-cli runs                                # the runs, newest first
kalamu-cli runs show 7c41e2d9                  # each step's state and job
kalamu-cli text 5d0b9e13 > step1.txt           # check step 1's text, or in the app's review
kalamu-cli runs approve 7c41e2d9 1             # Continue: the next steps read it
```

- `runs start <WORKFLOW> <FILE>...`: the files or folders, read as `run` reads them, for the first
  step that reads the files. `--name` names the run and each step's job (`Box 12 · Extract`);
  `--out <FOLDER>` writes every step's results there. `--turn` and `--split-double-pages`
  [prepare the images](command-line-jobs.md#sideways-and-double-pages) as for `run`.
- `runs start <WORKFLOW> --project <PROJECT>`: a project's documents instead of files, chosen with
  `--document`, `--collection` and `--tag` as for
  [`run --project`](command-line-jobs.md#a-projects-documents---project), as **Run a workflow**
  starts it from the **Projects** page. Each step's job is tied to the project (in the collection
  chosen) as it starts, also when `runs approve` or `runs resume` starts it.
- A step that waits for **Let me check the results before going on** stops the run (exit `9`):
  check and correct its results, in the app or with `text`, then `runs approve <RUN> <STEP>`
  (**Continue**). A step with pages that could not be read stops it too (exit `6`): `retry <JOB>`
  reads them again, or `runs approve` goes on with what was read (**Continue with what was read**).
- `runs resume <RUN>` goes on with a run where it stopped: a step paused at its ceiling (exit `7`)
  or by <kbd>Ctrl</kbd>+<kbd>C</kbd>, or a run whose terminal was closed. The jobs of steps whose
  input is ready are made, as the app makes them when it opens, and every step's job that is
  paused, interrupted or not started is started again, without sending again what was read.
  `--ceiling <USD>` gives those jobs a new ceiling.
- `runs show <RUN>` shows a run; `runs show --job <JOB>` the run and step a job belongs to. A run is
  named by its id, its first characters or its name.
- `runs cancel <RUN>` is **Stop the run**: no further step starts, and what was read is kept.
  `runs delete <RUN>` is **Remove from this list**: its jobs and their results are kept. Both ask
  first, or take `--yes`.

A step's job runs only while `kalamu-cli` follows the run, so `runs start`, `runs approve` and
`runs resume` stay until the run finishes or waits for you. Consent is asked for every provider the
steps send to before the run starts, and before `approve` or `resume` for the steps they may start;
`--allow-send` agrees for the run. A project kept on this computer is refused (exit `5`), the limits
of **Settings › Spending** apply to each step's job, and <kbd>Ctrl</kbd>+<kbd>C</kbd> pauses the
running steps (exit `130`).
