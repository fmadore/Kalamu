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

## Running a quick decision

Open **New job** and choose **Quick decision**, the last of the tasks. Add your files: pictures
(JPEG, PNG, WebP, HEIC), PDFs and text files. A recording or a video dropped here is set aside,
as for any task that does not read it.

In place of a prompt, the form shows your saved question sets under **Question set**, each with
the number of questions it holds: choose the one to ask. With a single saved set, it is already
chosen. **Make or change question sets** opens **Prompts** › **Question sets**; the form keeps
what you chose while you are there. Before you have saved any set, the form says what a question
set is and offers **Make a question set**.

The questions are answered by Google's decision model, *Gemini Decision 2*: with only one model
to choose from, the form names it (*Answered by Gemini Decision 2.*) instead of asking. It needs
a Gemini key in **Settings**.

Under **More options**, **Level of detail** says how finely each picture or PDF page is read:
**Low**, **Medium (usual)** or **High**. A higher level reads finer detail and costs more, and
the estimate beside **Start** changes with it.

**What is sent, and what it costs.** Each file goes to Google with the questions. A PDF page is
sent as its picture, never as its text layer. Google bills what the model reads alone:
$0.10 per million tokens, and a page is about 560 tokens at the usual level of detail, so about
$0.06 for a thousand pages, plus the questions themselves. As for every cloud task, Kalamu asks
once before it sends your files to Google, a spending ceiling stops the job at the amount you
set, and a project kept on this computer is never sent. On Google's free tier, Google may use
what you send to improve its products: use a paid key for material that must stay private.

## Reading the answers

When the job runs and once it has finished, its page shows **Answers**: a table with one row per
file and a column per question. Each cell gives the answer and how sure the model is of it, from
0 to 1:

- for a yes or no question, *Yes* or *No* and the probability of that answer; for a file of
  several pages, the page it comes from: the page most likely to say yes;
- for a choice, the most likely choice and its probability;
- for a scale, the most likely level, its probability, and the mean level.

Two cautions, said above the table too. A probability is the model's own estimate, not a
certainty. And for a file of several pages, a yes or no shows the page most likely to say yes: it
is not a probability for the whole file.

Click a column's heading to sort the rows by it (by the file's name, or by the answer and how
sure the model is), once more to reverse the order; the headings are buttons, reached with Tab
and pressed with Enter or Space. Click a file's name to see each of its pages with its own
answers and the probability of every choice or level. A page Google refused to read is said so in
its row (*1 page refused by the provider*), and on its page as *Refused by the provider*, rather
than left as an empty answer; a page that failed is said so too.

**Export the answers** writes the whole table again into a folder you choose, as a CSV table
(*Table for other tools: R, Python… (.csv)*), an Excel workbook (*Spreadsheet for Excel
(.xlsx)*) or JSON: choose the **Format**, then **Export…**. The job also writes the formats chosen
in New job beside your files when it ends. A quick decision has no text to review or correct, so
its files have no **Review** button.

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
