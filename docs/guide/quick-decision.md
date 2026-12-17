---
layout: guide
title: Quick decision
order: 3.5
lede: A few closed questions asked of every file, such as "Is this page handwritten?", answered with how sure the model is. Useful to sort thousands of files before reading any of them closely.
description: Making a question set for a quick decision in Kalamu, each kind of question with an example, and what to keep in mind when writing them.
---

[Français](fr/quick-decision.md)

A quick decision asks the same short list of closed questions of each file: is this page
handwritten, which kind of document is it, how legible is it. A decision model answers each
question for each file with probabilities rather than a text, so you can sort a box of scans
before reading any of it closely.

The questions are kept as a **question set**, saved under a name and used again from one job to
the next.

## Question sets

Question sets are kept beside the prompts: open **Prompts** in the sidebar, then the **Question
sets** tab. The list on the left holds your saved sets; the one you choose opens on the right.
Making, changing and sharing question sets sends nothing anywhere: they stay on this computer
until a job asks them.

### Making a question set

1. Click **New question set**. It starts with one question and the name *My questions*: give it
   a **Name** you will recognise, and, if you like, a **Description**.
2. Write the first **Question** as the model should read it, for example *Is this page
   handwritten?*.
3. Choose its **Answer**: **Yes or no**, **One choice among several** or **A scale** (each is
   described below).
4. Click **Add a question** for each further question. **Move question 2 up**, **Move question 2
   down** and **Remove question 2** (the arrows and the cross beside each question) put them in
   order or take one out.
5. Click **Save**. If something keeps the set from being saved, the sentence that says what
   appears beside it, and the cursor goes there.

**Duplicate** makes a copy of the set to change without touching the first, and **Delete**
removes it once you have confirmed. Jobs already run keep the questions they asked.

### The three kinds of question

**Yes or no.** *Is this page handwritten?* Two optional fields, **What “yes” means (optional)**
and **What “no” means (optional)**, say what each answer means when the question alone does
not: for example *Most of the text is written by hand*. The answer is the probability of a yes.

**One choice among several.** *What kind of document is this page?*, with **Choices** such as
*letter*, *report* and *printed form*. Each choice has a name and, if needed, what it means
(*A form printed, then filled in*). A question takes 2 to 255 choices; **Add a choice** adds
one, and the arrows and the cross beside each move or remove it. The answer gives a probability
for each choice.

**A scale.** *How legible is this page?*, with **Levels, from lowest to highest** such as
*Illegible*, *Hard to read* and *Easy to read*. A scale has 2 to 10 levels, each described in a
few words; **Add a level** adds one. Ten is the most so that a set works with every decision
model, some of which take no more. The answer gives a probability for each level.

### Writing good questions

- **Ask what the file alone can answer.** The model sees the page, the picture or the text, nothing
  else about it.
- **Name choices in plain words.** The model reads each choice's name and what it means, so
  *printed form* works better than *PF*.
- **Keep the set as it is once you rely on its answers.** Adding or removing a question changes
  the other answers slightly, so a threshold you chose (keep the pages above 0.8, say) belongs to
  the set as it stood when you chose it. To try a variation, **Duplicate** the set and change the
  copy.

### The name in exports

Under **Advanced**, each question has a **Name in exports**: the column that holds its answers
in exported tables, such as `is_this_page_handwritten`. Leave it empty and Kalamu gives one
from the question's text when the set is saved. The model never sees it. Once given, it stays
the same when you reword the question, so the exports made before and after still match; change
it only if you want another column name. It may hold letters, digits, `-` and `_`, up to 64 of
them, without spaces or accents.

### Sharing a question set

**Export…** writes the chosen set to a file to send to a colleague or keep beside your data.
**Import…** adds the sets of such a file as sets of your own, under a new name when one of yours
already has it, so an import never replaces your own. A file of prompts is refused here, and a
file of question sets is refused by the prompts' **Import…**.

On the command line, `kalamu-cli questions` does all of this:
see [Models, pipelines and workflows](command-line-pipelines.md#question-sets-questions).
