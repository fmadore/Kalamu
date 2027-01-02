---
title: Quick decision
lede: "Ask every file the same closed questions, such as \"Is this page handwritten?\", and sort thousands of them before you read one closely."
description: Sort thousands of scans, recordings or texts with closed questions, each answered with how sure the model is, and thresholds checked on a sample.
---

[Français](fr/quick-decision.md)

Is this page handwritten? Which kind of document is it? How legible is it? A decision model answers such questions for each file. It writes no text, only the answer and how sure it is. That makes it quick and cheap enough to sort a whole box of scans before you pay
to have any of it read.

## Write your questions

Questions are kept in a **question set**, to be used again from one job to the next. Open **Prompts**, then the **Question sets** tab, and press **New question set**. A new set never replaces another: when its name is taken, a number follows it, as in *My questions (2)*.

![Prompts › Question sets editor showing a saved question set with its name, description and closed questions](images/en/quick-decision-questions.png)
*A question set: its name, and the questions it asks.*

There are three kinds of answer:

| Answer | Example | What you get |
| --- | --- | --- |
| **Yes or no** | *Is this page handwritten?* | How likely a yes is. For a file of several pages, the page most likely to say yes |
| **One choice among several** | *What kind of document is this?* A letter, a report, a printed form… | How likely each choice is. From 2 to 255 choices |
| **A scale** | *How legible is this page?* From *Illegible* to *Easy to read* | How likely each level is, and the mean level. From 2 to 10 levels |

- **Ask what the file alone can answer.** The model sees the page, the picture or the text, and knows nothing else about it.
- **Say what an answer means** when the question does not. *Most of the text is written by hand* settles what counts as a yes.
- **Name the choices in plain words.** *Printed form* works better than *PF*.
- **Do not change a set you rely on.** Adding a question shifts the other answers slightly. **Duplicate** the set, and change the copy.

**Export…** writes a set to a file for a colleague, and **Import…** adds it to theirs. Under **Advanced**, **Name in exports** is the name of the question's column in your tables. It stays the same when you reword the question.

## Run it

1. In **New job**, choose **Quick decision** and add your files: pictures, PDFs, texts, recordings or videos. For YouTube videos, choose **Read a YouTube video**, then **Closed questions**.
2. Choose the **Question set**.
3. Choose the model, look at the estimate, and press **Start**.

| Model | Where | Reads |
| --- | --- | --- |
| **Gemini Decision 2** | Online, with a Gemini key | Everything, YouTube links and videos of up to 50 MB included |
| **d1-2B** | On this computer | Pictures, PDF pages, texts of about 4,000 words at most |
| **d1-Omni-2B** | On this computer | The same, and recordings |
| **Nemotron 3.5 Decision 8B** | On this computer, with 16 GB of memory | Texts of about 4,000 words at most |

Gemini Decision 2 costs about $0.06 for a thousand pages, and the three others nothing. They are weaker on questions that need knowledge of the world: see [Quick decisions on this computer](offline.md#quick-decisions-on-this-computer), which also gives their licences. For Google, a PDF page goes as
a picture, with your questions. **Level of detail**, under **More options**, lets it see finer print, for a little more. For a video, **Low** and **Medium (usual)** come to the same, and **High** makes out small writing on screen for about three times the price.

> On Google's free tier, Google may use what you send to improve its products. Use a paid key for anything that must stay private.

## Read the answers

The job's page shows them as a table: a row for each file, a column for each question, and in each cell the answer with how sure the model is, from 0 to 1.

![Quick decision Answers table showing files as rows and probabilities for yes or no, choice and scale questions](images/en/quick-decision-table.png)
*One row for each file. Choose a column's heading to sort by it, and a file's name to see its pages.*

With more than 200 files, the table shows the first 200, and **Show 200 more** adds the next ones. Sorting always covers every file, shown or not.

The figure is the model's own estimate, not a certainty. A page that failed, or that Google refused, says so instead of giving an answer.

On a document's page in a project, **View answers** opens the source (scan, text, recording or video) beside each question's answer, confidence and full probability breakdown across every option or level. For multi-page documents, each page's probabilities sit above the **Whole document** summary, with direct jumps to the page named for a yes or no; for comparisons, every model's answers appear together. When the document belongs to a project, **Keep** and **Set aside** sit right above the answers, and **Sort and decide** and **Answers table** open the job's views. Opening it sends nothing and costs nothing.

**Export the answers** writes the table as CSV, Excel or JSON. Kalamu asks before it replaces a file already in the folder you choose.

## Sorting and deciding

**Sort and decide**, above the answers, sorts the files by one question or several, so that you can
keep or set aside many of them at once. The files must be documents of a project: if they are not,
use **Add an existing job** on the project's page.

![Sort and decide view with Keep at or above and Set aside below sliders, live counts and cards sorted by probability](images/en/quick-decision-sort.png)
*Two thresholds share the files out. The counts follow as you move them.*

1. Choose the question under **Sort by**. Beside it, **Option** names the option you look for, and
   **Answer** whether you keep the *yes* or the *no*.
2. Set the two **Thresholds**. From **Keep at or above** upwards a file is kept. Under **Set aside below** it is set aside. Between the two, it is left for you to check.
3. Under **Show**, choose **To check only**, and decide those yourself with **Keep** or **Set aside**.
4. Press **Apply…**. The files get the tags *Kept* and *Set aside*, as in a [screening](projects.md#which-of-these-speak-of-my-question).

What you decided by hand is never replaced, unless you ask for it. Applying again with other
thresholds updates the tags. Each time, Kalamu adds a memo to the project with the questions, their
thresholds, the counts, the date and the model, for your methods section.

You can then [give the kept documents to a saved pipeline](projects.md#continue-with-what-you-kept), with a record of what went on: the link under the thresholds takes you there. Sorting sends nothing and costs nothing.

### Sorting by several questions

One answer is often not enough: you want the letters, but only those written by hand. **Sort by
another question too** adds a question with its own thresholds.

![Two questions side by side, each with its option and its two thresholds, then the choice Keep a file when and the cards showing both answers](images/en/quick-decision-several.png)
*Under each question, what it says alone. On each card, both answers and where they leave the file
together.*

**Keep a file when** says how they go together:

- **every question keeps it**: the file must pass them all. It is set aside as soon as one question
  sets it aside.
- **at least one question keeps it**: one is enough. It is set aside only when every question sets
  it aside.

What is neither kept nor set aside is left for you to check. **Remove** takes a question away.

### Checking the thresholds on a sample

How sure must the model be before you trust it? **Check the thresholds on a sample…** answers from your own files.

1. Choose how many **Files to decide**. Kalamu takes them at even steps, from the lowest answer to the highest, to show where the model starts to be wrong.
2. Look at each, and decide with **Keep** or **Set aside**. The model's answer is hidden, so that it does not sway you.
3. Read how many the thresholds get wrong, and how high that share may be among all your files. A small sample says little: no mistake in 10 still allows more than one in four.
4. Under **Accept at most this share wrong**, set what you can live with. Kalamu names the thresholds that leave you the fewest files to check — one pair for a single question, or one pair for each question when several questions sort together. **Use these thresholds** sets them all.

With several questions, decide each file for all of them together: keep it only if every question should keep it, or if at least one should, as you chose. Move any threshold and read the numbers again: the sample stays the same. Because suggested thresholds are fitted on the sample itself, their error rate is slightly optimistic; a larger sample narrows the uncertainty.

Under **Compare with a colleague**, two people can decide the same sample independently without seeing the model's answers or each other's:

1. Press **Export blank sample…** to save a plain CSV (`file,decision,source_id`, with no probabilities) for a colleague to fill in, or **Export my decisions…** to share your own hand decisions.
2. Once your colleague sends back their CSV or TSV (written in English, French or German, or with *yes*/*no*), press **Compare with a colleague’s file…**.
3. Kalamu reports how many files both decided, exact agreement, Cohen's κ, the 2×2 breakdown and every file you disagreed on. Tick **Show disagreements only** to inspect and resolve those cards directly. When you press **Apply…** with a comparison loaded, Kalamu records the inter-rater agreement in the job's memo alongside the sample counts. Nothing is sent and nothing is spent.

A threshold holds for the question set and the model you tried it with. Another box, another question or a newer version of the model may need another.

## On a server of your own

A decision model on your own server can answer too, once it is added in **Settings › Ollama and other servers** ([how to add one](other-servers.md)). It takes `llama-server` from version 1.2.0, or Ollama from version 0.35.0.

- **Kalamu tries it first**, with a short invented letter whose answers it knows, and a small picture if the model reads pictures. Its line then says **Answers quick decisions**. For a server you added long ago, press **Try again**.
- **It reads texts**, and pictures and PDF pages if it passed that trial. Recordings and videos are not sent.
- **It asks 64 questions at most** of each file.
- **Nothing to pay**, unless you gave the model a price.
- **A project kept on this computer** accepts only a server on this computer.

On the command line, `kalamu-cli questions` makes and shares [question sets](command-line-pipelines.md#question-sets-questions), and `kalamu-cli decide` [sorts and decides](command-line-jobs.md#keeping-and-setting-aside-at-a-threshold-decide) as this page does.
