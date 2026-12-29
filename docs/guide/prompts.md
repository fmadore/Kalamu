---
title: Prompts and fields
lede: Read exactly what a model is told, change it, or write your own, with the fields an analysis fills in.
description: Read and adapt the prompts Kalamu ships, write your own, and define the fields of an analysis or the columns of a register, then share them as a file.
---

[Français](fr/prompts.md)

A prompt is what a model is told before it reads your page, recording or text: what to do with
it, how to write it down, and what to leave alone. Kalamu ships one or more for every task, tried
on archival material. [Ready-made prompts](https://kalamu.frederickmadore.com/guide/ready-made-prompts.html)
prints them all in full, and you can change any of them.

## Choosing one for a job

In **New job**, the step *Which prompt should the model follow?* lists the prompts made for the
task you chose, each with a sentence saying what it does. One is already chosen; pick the one
closest to your documents. An analysis asks *Which analysis should the model make?* instead, and a
table of contents *What kind of document is it?*. When there are more than ten to choose from,
they are listed in one menu, the chosen one's sentence under it.

**Read or change these instructions in Prompts** opens the prompt itself. *This form stays as you
left it, files included*: **Back to New job**, at the top of Prompts, brings you back to it, the
prompt showing the changes you saved.

Dedicated OCR and speech models, such as Tesseract, Mistral OCR and Whisper, take no prompt. The
step then says so, and there is nothing to choose.

When you compare models, they all follow the same prompt. **Choose separately for each model**
gives each its own, to compare two prompts on one model for instance, and **Choose once for every
model** goes back to one.

## What a prompt is made of

**Prompts**, in the sidebar, lists them by task. Each is marked **Default**, **Edited** when you
have changed it, or **Yours**.

| Part | What it says |
| --- | --- |
| **Instructions (system prompt)** | The rules: what to transcribe or look for, how to mark an illegible word, what never to correct. |
| **Request sent with each page** (or document) | The short sentence that goes with each page and asks for the work. |
| **What is your research about?** and **Your own themes or interview guide** | For an analysis of interviews, and optional: written once here, they go with every interview. What you type in **Analyse this interview** replaces them. |
| **Instructions for combining the pages** | For a table of contents only: how the pages' readings become entries. |
| **Pages full of text** | For newspapers and other pages in close columns: when a job reads several pages in one call, fewer go together. |

Two words in curly brackets are filled in for each job. `{languages}` becomes the languages you
chose in New job, or a request to detect them; `{speakers}` becomes the number of speakers of a
recording, so one prompt can serve several collections.

## Changing a prompt, or writing one

Edit the text and press **Save**. Your version replaces the default until **Reset to default**
brings the original back. To keep both, press **Duplicate** and change the copy.

**New prompt** starts an empty one. Choose under **Used for** the task it belongs to, since New job
offers a prompt for that task only, and write your instructions; the request, and an analysis's
fields, start from the task's default. Say what the material is, from where and when, and what
matters in it: *You read printed newspaper pages from French West Africa, 1940 to 1960.
Transcribe the text exactly as printed, column by column, keeping the original spelling.*

Try a changed prompt on the pages you know best before running it on the rest. Answers are kept,
so only the pages read with the new prompt are paid for.

**Delete** and **Reset to default** ask first, and cannot be undone. Jobs already run keep the
prompt they used, whatever becomes of it: `provenance.json` holds its full text beside the
results. If you leave the page with **Unsaved changes**, Kalamu asks about them too.

## The fields of an analysis

An analysis is a set of fields to fill in for each document, and each field becomes a column in
the spreadsheet. **Add a field** starts from a common one (Summary, People, Places,
Organisations, Keywords, Tone, Answer with supporting passages) or from an empty one, **Other**. Give
it a **Name**, choose the kind of **Answer**, and say under **What belongs here** what counts, in a
sentence: *towns, villages and regions; mosques count as places*.

| Answer | For |
| --- | --- |
| **Text** | A summary, an argument, a date as written. |
| **List of names or terms** | People, places, keywords. **At most** limits how many. |
| **One choice** | A single answer from your own list, such as Positive, Neutral or Negative, typed under **Choices, separated by commas**. |
| **Several choices** | Any number of answers from your list: the themes of a codebook. |
| **Answer with supporting passages** | An answer written out, over the passages of the text it rests on. **How many** asks for **One answer**, such as the central argument, or **Several answers**, such as the sources used, **At most** limiting them. [How it works](analyse.md#answers-with-the-passages-that-show-them). |
| **Passages quoted from the text** | Quotations alone, as in the analyses of an interview. This kind comes with the ready-made analyses that use it and is not made here. |

**Ask for a reason** makes the model say in a few words why it chose an answer. It is worth ticking
for anything that takes judgement, such as tone: the reason shows whether the model read the
passage as you would. It is not offered beside passages, which say more.

Names found by a list field can feed the project's [dictionary](dictionary.md).

### One row per entry

For a register, a directory or a list of members, tick **One row per entry**. The fields become
**Columns**, each page is read on its own, and every entry on it becomes a row, numbered by its
place on the page. Say under **Which entries to read** what counts as one, and use **Add a
column** for each thing to read in it. [A register or a directory as a
table](analyse.md#a-register-or-a-directory-as-a-table) follows such a job through, entries that
run over a page included.

## The dictionary's prompt

One prompt belongs to no job. **Dictionary** is sent when you ask a model to propose which
spellings in a project's [dictionary](dictionary.md) name the same person or place. Its
instructions can be changed, to say for instance that two brothers who share a surname are never
to be merged; the form of its answer cannot, because the dictionary reads it.

## The language of a prompt

The ready-made prompts are written in English, which the models follow best. When Kalamu's
interface is in French, Prompts shows a default you have not edited in French, to read: a note
above it says *Traduction pour la lecture. Le modèle reçoit ce prompt en anglais, tel qu’il est
enregistré.* **Afficher l’original** shows the English, which is what is sent and what you edit,
and **Afficher la traduction** goes back. The marks and values the model must write, such as
`[illegible]` or a field's choices, stay in English in the translation. The same prompt reaches
the model, with the same cost and the same results, whatever the interface language.

**Dupliquer en français**, beside the note, makes a prompt of your own with the French text, and
the fields' names and help in French. It is sent in French, as written, and does not change when
the interface language does. A prompt in French may pull a model's answers towards French, so
check that they stay in the language you asked for.

You can write your own prompts in any language.

## Question sets

The second tab of Prompts, **Question sets**, holds the closed questions of a quick decision: see
[Quick decision](quick-decision.md).

## Sharing prompts

**Export…** writes the prompt open on screen to a small JSON file, its fields included, and
**Import…** adds the prompts of such a file beside yours, never in place of one you have. To cite
how a text was made, the job's `provenance.json` is enough: it already holds the whole prompt.

From a terminal, `kalamu-cli prompts` shows, writes, changes and shares them: see [Prompts](command-line-pipelines.md#prompts-prompts).
