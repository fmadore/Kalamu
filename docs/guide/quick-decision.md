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
(JPEG, PNG, WebP, HEIC), PDFs, text files, audio recordings (MP3, WAV, M4A, FLAC, OGG, Opus,
AAC, WebM) or video files (MP4, WebM, MOV, MPEG, AVI, WMV). To ask closed questions of public
YouTube videos without downloading them, open **Read a YouTube video**, paste your links, and
choose **Closed questions** under **What to ask of the video**.

In place of a prompt, the form shows your saved question sets under **Question set**, each with
the number of questions it holds: choose the one to ask. With a single saved set, it is already
chosen. **Make or change question sets** opens **Prompts** › **Question sets**; the form keeps
what you chose while you are there. Before you have saved any set, the form says what a question
set is and offers **Make a question set**.

The form's model list offers the models that can answer the questions:

- Google's decision model, *Gemini Decision 2*, in the cloud. It needs a Gemini key in
  **Settings**. It reads pictures, PDF pages, text files, audio recordings (split at pauses into
  pieces of up to 20 minutes), video files (sent whole, up to 50 MB) and YouTube links.
- Liquid AI's *d1-2B*, on this computer: nothing is sent anywhere and nothing is paid, and a
  project kept on this computer may use it. Download it first in **Settings** › **Offline
  models** › **Quick decisions** (about 2.0 GB); until then the list marks it *not downloaded*. It
  reads texts, pictures and PDF pages, up to about 4,000 words of a text at once: a longer text
  is refused before the job is made, so split it or choose Gemini Decision 2. It is a small
  model, weaker than Google's on questions that need knowledge of the world. Its licence is not
  a free one: see [Offline models](offline.md#quick-decisions-on-this-computer).
- Liquid AI's *d1-Omni-2B*, on this computer (about 2.2 GB, same licence as *d1-2B*): adds audio
  recordings (split at pauses into pieces of up to 4 minutes) beside texts, pictures and PDF pages,
  with nothing sent anywhere. Strong on sound events and spoken-language identification, but far
  less sure on long spoken passages (and most of all outside Latin-script languages): use *d1-2B*
  when deciding texts and pictures alone, and *Gemini Decision 2* for spoken content, video files
  or YouTube links.
- NVIDIA's *Nemotron 3.5 Decision 8B*, on this computer (about 5.8 GB, 16 GB+ computers,
  permissive OpenMDW-1.1 licence): four times the size of *d1-2B*, for text-only corpora (up to
  about 4,000 words per file) with calibrated probabilities and nothing sent anywhere. It does not
  read pictures, PDF pages or audio: extract the text of scans first, or choose *d1-2B* /
  *d1-Omni-2B* for images and audio.
- A decision model on a server of your own, listed under **Other servers** once it has passed
  its trial ([below](#on-a-server-of-your-own)).

When only one of them can read what you added, the form names it (*Answered by Gemini
Decision 2.*) instead of asking.

Under **More options**, **Level of detail** says how finely each picture or PDF page is read by
Gemini Decision 2: **Low**, **Medium (usual)** or **High**. A higher level reads finer detail and
costs more, and the estimate beside **Start** changes with it.

**What is sent, and what it costs.** With *d1-2B*, *d1-Omni-2B* and *Nemotron 3.5 Decision 8B*, nothing leaves this computer
and nothing is paid. With *Gemini Decision 2*, each file (or audio piece, or public YouTube link)
goes to Google with the questions. A PDF page is sent as its picture, never as its text layer; a
video file goes whole (up to 50 MB). Google bills what the model reads alone: $0.10 per million
tokens, and a page is about 560 tokens at the usual level of detail, so about $0.06 for a
thousand pages (or roughly $0.0002 per minute of audio, and $0.0006–$0.0019 per minute of video
depending on the level of detail), plus the questions themselves. As for every cloud task, Kalamu
asks once before it sends your files to Google, a spending ceiling stops the job at the amount
you set, and a project kept on this computer is never sent. On Google's free tier, Google may use
what you send to improve its products: use a paid key for material that must stay private.

### On a server of your own

A quick decision can also run on a decision model of your own server, added in **Settings** ›
**Ollama and other servers** ([Ollama and other servers](other-servers.md)):

- **`llama.cpp`'s server** (`llama-server`) from version 1.2.0, or **Ollama** from version 0.35.0,
  with a decision model loaded or downloaded. Both answer the same kind of request; Kalamu finds
  which one it is speaking to when you add the server.
- **A trial first.** When the server says a model is a decision model, Kalamu asks it a short
  invented letter's questions, whose answers it knows; a model whose server says it reads
  pictures is then shown a small picture holding a number. Only a model that answers as expected
  is offered: its line reads **Answers quick decisions**, **Yes**, *offered for quick decisions on
  texts*, or *offered for quick decisions on texts, pictures and PDF pages*. A server added
  before Kalamu could try this: choose **Try again** beside it in **Your servers**.
- **What it reads.** Text files, and, when it read the trial's picture, pictures and PDF pages.
  A PDF page goes as a picture drawn by Kalamu, no larger than the model's **Largest side of a
  picture**, never as its text layer. Recordings and videos are not sent. At most 64 questions
  are asked of each file in one request. There is no **Level of detail** to choose.
- **What is sent, and to whom.** Each file and the questions go to your server alone, as for its
  other work: a server on this computer keeps everything on it; for a server on the network,
  Kalamu asks once before it sends your files there, naming it.
- **What it costs.** Nothing to pay, unless you typed a price for the model: the estimate and
  the job's cost say so as for the server's other work.
- **A project kept on this computer** may be answered by a server on this computer only. A
  server on the network, or one whose address you said leads to another computer (an SSH
  tunnel), is refused its documents before anything is sent.
- The answers are read as probabilities alone, as Google's are: Kalamu works out the answer and
  how sure the model is itself, the same way for both.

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

![Quick decision Answers table showing files as rows and probabilities for yes or no, choice and scale questions](images/en/quick-decision-table.png)
*Answers: one row per file, with each answer and its probability, plus Export the answers below.*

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

In CSV and Excel the first column is `file`. If a question has the key `file`, the first
column becomes `.file` so a script can read both the file name and the answer.

## Sorting and deciding

Above the answers, two choices change how they are shown: **Table**, the table above, chosen
first, and **Sort and decide**, which sorts the files by one question so you can keep or set
aside many of them at once.

Choose the question in **Sort by** (and, for a choice, the **Option** whose probability counts).
The files appear as cards, highest first: each with its page (for a file of several pages, the
page its yes comes from; a text file shows its first line), its name, the number it was sorted by
(*Yes: 0.93*, *letter: 0.81*, or *Mean level 2.4* for a scale) and its group, written out and
marked by an icon: *Kept*, *To check* or *Set aside*. A long job shows its first cards, and
**Show … more** the next ones.

Two **Thresholds** split the files:

- **Keep at or above**: a file whose number is at or above it is kept;
- **Set aside below**: a file whose number is below it is set aside;
- between the two, a file is left for you to check by hand. With both thresholds at the same
  value, nothing is left to check.

For a yes or no and a choice the thresholds are probabilities, from 0 to 1; for a scale they are
mean levels, from 1 to the number of levels. Move each with its slider (the arrow keys move it a
step, Page Up and Page Down a tenth) or type it in its box. The counts under them follow as you
move: *Kept: 812 · To check: 97 · Set aside: 3,104*. Moving a threshold decides nothing until you
apply it. A file whose every page Google refused or that failed has no answer and is always left
to check, never decided for you; so is a file with a page not read, unless its yes already reaches
the upper threshold.

**Show** › **To check only** lists the files between the thresholds. On each card, **Keep** or
**Set aside** decides that file yourself, and **Pages** opens its pages and their probabilities,
as a row of the table does. Clicking the same button again takes your decision off.

![Sort and decide view with Keep at or above and Set aside below sliders, live counts and cards sorted by probability](images/en/quick-decision-sort.png)
*Sort and decide: tune the two thresholds, see the live counts update, and apply Kept and Set aside tags to the project.*

**Apply…** gives the tag *Kept* to the kept files and *Set aside* to those set aside, the tags a
[screening](projects.md#documents-and-collections) gives, after a confirmation that says how many
and in which project. The files to check keep whatever decision they had, unless you tick **Take
Keep or Set aside off the files to check**. A decision you gave by hand, on a card or on the
project's page, is not replaced by a later **Apply**, unless you tick **Also replace the decisions
I gave by hand**. Applying again with other thresholds updates the tags. Each application is kept
as a memo on the job in the project (*Quick decision: …*), with the question, the option, the two
thresholds, the counts, the date and the exact model the answers came from, so a methods section
can say how the sort was made. The memos are shown under the cards, where you can add your own,
and **Export memos (.md)…** on a document's page writes them with the project's others.

Keeping and setting aside need the job's files to be a project's documents: a job run on a
project's documents is, and one run on files is added to a project from the project's page with
**Add an existing job**. Without one, the view says so, and the counts stay yours to read.

The tags then work as after a screening: on the project's page, the **Kept** tag's filter shows
the kept documents, and you can [start a job on that selection](projects.md#documents-and-collections),
to transcribe only the kept pages for example. You can change any tag afterwards there.

### Checking the thresholds on a sample

How sure must the model be before you trust it? **Check the thresholds on a sample…** answers from
your own files. It needs the files to be a project's documents.

1. Choose how many **Files to decide**. Kalamu takes them at even steps from the lowest answer to
   the highest, so that they show where the model starts to be wrong. The same files are drawn
   each time.
2. Decide each with **Keep** or **Set aside**, having looked at its page. The model's answer is
   hidden, so that it does not sway you.
3. Read what the two thresholds get right on the files you decided: how many of those **Kept**
   and **Set aside** are wrong, and how high that share may be among all your files. A small
   sample says little: none wrong of 10 still allows more than one in four. **Every threshold** lists
   the count at each value.
4. Set **Accept at most this share wrong**, and Kalamu names the two thresholds that leave you the
   fewest files to check for it. **Use these thresholds** sets the sliders. It decides nothing:
   you still press **Apply…**.

Decide more files whenever you like; the figures follow. When you apply, the memo also says how
many files you decided by hand and what the sample showed, for your methods section. Checking
sends nothing and costs nothing.

A threshold belongs to the question set and the model as they stood: a threshold that sorted one
box well may not suit another question or another version of the model. When a job's answers came
from more than one exact model (a job resumed after Google changed the model behind its name), the
view says so before you apply. Sorting and applying send nothing anywhere and cost nothing: the
answers are already on this computer, and a project kept on this computer may do it too.

## Question sets

Question sets are kept beside the prompts: open **Prompts** in the sidebar, then the **Question
sets** tab. The list on the left holds your saved sets; the one you choose opens on the right.
Making, changing and sharing question sets sends nothing anywhere: they stay on this computer
until a job asks them.

![Prompts › Question sets editor showing a saved question set with its name, description and closed questions](images/en/quick-decision-questions.png)
*Prompts › Question sets: build reusable yes/no, single-choice and scale questions to run across collections.*

### Making a question set

1. Click **New question set**. It starts with one question and the name *My questions*: give it
   a **Name** you will recognise, and, if you like, a **Description**. A new set never replaces
   another: when its name is taken, it is saved as *My questions (2)*.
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
