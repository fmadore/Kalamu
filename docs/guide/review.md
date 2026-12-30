---
title: Check and correct the results
nav: Check and correct
lede: Every result stands beside its source. Your corrections never replace what the model wrote, and two models read against each other show you where to look.
description: Check AI transcriptions beside the scan or the recording, compare two models line by line, correct in place, and measure error rates on your own pages.
---

[Français](fr/review.md)

A model's text is a proposal until someone has read it against the page. The review is made for that reading. Open any job, or any document of a project, and you are in it.

## The review, side by side

The source is on the left: the scan on a dark ground, or the player for a recording. The text is on the right.

| To | Do this |
| --- | --- |
| Turn the pages | <kbd>Page Down</kbd> and <kbd>Page Up</kbd>, or the list of pages |
| Look closer | Roll the wheel over the scan with <kbd>Ctrl</kbd> held down (<kbd>⌘</kbd> on a Mac), and drag to move. **Fit width** brings back its whole width |
| Hear a line | Choose it in the transcript: the player goes there |
| Find a word in the document | <kbd>Ctrl</kbd> <kbd>F</kbd>, or <kbd>⌘</kbd> <kbd>F</kbd> on a Mac |
| Take the text elsewhere | **Copy text**. The small arrow beside it copies the whole document |
| Give the speakers their names | **Speakers**, under a transcript |

In a narrow window, **Source**, **Text** and **Split view** choose what is shown. The other keys are in the [list of shortcuts](https://kalamu.frederickmadore.com/guide/shortcuts.html), and the text can be made
[larger](around.md#the-size-of-the-text).

### See where the words came from

Tesseract, Mistral OCR, LightOnOCR-3 and Soma-1X Lite note where their text stands on the page. Press **Show text regions**, choose a block on the scan, and its words are marked in the text. Zoom in and the blocks become lines, then words. A dashed
outline means that Kalamu worked the place out from the block around it.

![A newspaper page with the model's text regions outlined, and a region drawn over a headline](images/en/region.png)
*The blocks the model found, outlined, and a region of your own over a headline.*

## Correct the text

Press **Correct**, change the text where it stands, then **Save correction** (<kbd>Ctrl</kbd> <kbd>Enter</kbd>, or <kbd>⌘</kbd> <kbd>Return</kbd> on a Mac). That marks the page as reviewed too. If a page is right as it is, **Mark as reviewed** says so. Your project
counts these pages, and its list of [what to check](projects.md#what-to-check) rests on them.

- **The model's text is kept underneath.** **Back to model output** shows it again at any time.
- **Exports use your text**, and record that it was corrected.
- **What was made from the text knows it changed.** An analysis or a translation says when you corrected its source afterwards.
- **A transcript keeps its times.** Each line keeps its times and its speaker under your words. [Correct a transcript](transcribe.md#correct-a-transcript) says how to add a sentence the model missed.
- **A table is corrected between its marks.** The text shows it as a table. Under **Correct**, each row stands between `<tr>` and `</tr>`, and each cell between `<td>` and `</td>`: change the words, and leave the marks around them.

Kalamu asks before it drops a correction you have not saved, whether you turn the page, leave the review or close the window.

### Have a model correct one passage

Sometimes a few lines are badly read and the rest is good. Select them, choose **Correct with a model…**, then a model and a prompt. Only the passage and a little of the text around it are sent, and you see the cost first. The answer is
shown against your selection: accept it, edit it, or discard it.

The words you select can also be looked for in the other documents of the project, to see whether another newspaper printed them: press **Find elsewhere** ([Reprints and reused passages](search.md#reprints-and-reused-passages)).

## Compare models

The quickest way to find mistakes is to have two models read the same pages, and look where they disagree. Where two separate readings match, they are usually right. Where they differ, at least one is wrong.

1. In **New job**, choose **Compare with another model** and add a second one, from another provider if you can: their mistakes are less alike.
2. In the review, each difference is highlighted. Choose one to see what each model read, then press **Use this reading**, or type your own.
3. Press <kbd>F</kbd> to go to the next, page after page.

**Compare** opens the other model's text beside yours, to read them line by line.

> **A caution.** Two models can share a mistake, above all on a faded word or an unusual name. Their agreement lowers the risk. It does not replace a sample that you read yourself.

### Which model reads your documents best

Correct a few pages, or mark them as reviewed, and Kalamu counts what each model got wrong on them: its **error rate**, by character and by word. It is measured on your documents, not on someone else's test, which makes it a fair reason to choose
a model for the rest. A mistake that you did not catch is not counted. In a transcript only the words count, not the times or the speakers' names.

Two models may cut one recording at different times. Kalamu never compares different minutes with each other. The review then shows one model's text at a time, and **Show its text**, under **Models**, opens the other's. The error rates count the whole recording
once you have corrected or reviewed all the parts of one of them.

Each job gives the rates of its own pages. A project gathers them all: see [the models of a project](#the-models-of-a-project).

For an analysis, the job's page has an **Agreement between models** instead. For each field, it says how often the two gave the same answer, with Cohen's kappa for a choice: the agreement left once chance is set aside. A field where they often disagree is one
to describe better, or to code by hand.

### Compare a finished job with another model

Months later, a newer model may read your documents better. Find out on the pages you already corrected, without correcting them again.

1. On the page of a finished job, press **Compare with another model**. The menu of a job offers it too, and a project offers it for the documents you select.
2. Kalamu proposes a model the job has not used; choose another if you prefer. To test the same model with another prompt or more thinking, choose it again and open **Other settings**.
3. With several documents, keep **Only the documents you corrected or reviewed**, or take **Every document**. Then press **Start**.

Only the new model is sent anything, and only it is paid for. The earlier readings come from what Kalamu kept, even if their model is no longer offered. If some were cleared from the disk, or [lack something an earlier version lost](help.md#the-text-is-cut-off-or-lines-are-missing), the dialog says how many pages would be read again, at that model's price.

The scores are measured against your corrections as they stood on the day you started, and the page says so. Correcting more afterwards does not change them.

You can compare a comparison in its turn. The pages you corrected in it since then count too, and the page names each job your corrections come from, with its date.

From a terminal, `kalamu-cli compare` does the same: see [Comparing models](command-line-jobs.md#comparing-models-compare).

### The models of a project

After a few months, the pages you corrected are spread over many jobs. **Models**, in the project's side panel, sets every model that read them in one table: how many pages you checked, how much it got wrong, and what a page cost you. There is a table for each
task, and a line for each prompt and set of options, since the same model asked otherwise reads otherwise. Nothing is sent, and it costs nothing.

![The models that read a project, each with the pages checked, the errors made on them, what a page cost and how it compares on the same pages](images/en/models.png)
*One model may be ahead on the pages both read, and cost more for each.*

- The sentence at the top answers the question: which of two models made fewer errors **on the pages both read**. Rates over different pages do not compare: one model may have had the clean typescripts, and the other the stained letters. **Compare with** sets
  the others beside the model you choose, on the pages they share with it.
- **Ahead** marks a model that no other did better than, on ten pages or more that both read. **Few pages** marks one with fewer than ten checked: a single page hard to read then weighs heavily.
- **Documents** and **Tag** narrow the table to one hand, one language or one newspaper. The model that reads your typescripts best may not be the one for your letters.
- If the models read different pages, the table says so. **Compare with another model**, on a finished job, has a second one read the pages you already corrected.
- **Export the table…** writes it as an Excel workbook, with a CSV beside it.

> **A caution.** The text you correct was written by one of the models. If one of its mistakes escapes you, the others are counted wrong for reading that word right. Correct the pages you compare on with care.

Translations are left out: a text has more than one right translation. From a terminal, `kalamu-cli projects models` gives the same table: see [Which model read best](command-line-projects.md#models).

## Check an analysis

The answers stand field by field beside the document. Each one comes with the model's reason. That helps you judge it, but it is not evidence: go back to the text.

- **Correct an answer** where it stands. In a list of names, open a name's menu to rename or remove it, and use **Add** for one the model missed. What you add or rename is underlined as yours, in the exports too.
- **Quotations are the document's own words.** Kalamu looks for each one in the text and leaves out those it does not find. **Show in the text** leads to it, **Open the page** to the scan it was read from, and **Listen** plays it in a recording. To add one, select the passage, right-click (Control-click on a Mac) and choose **Add as a quotation**, or **New entry with this
  passage…**. **Add entry** makes an empty one.
- **Say who is speaking.** Under **Speakers**, a role (**Interviewer**, **Interlocutor**, **Interpreter**, **Other participant**) tells the next analysis whose words count.
- **A very long text is read in parts**, in an analysis that quotes it. If one failed, the review says which pages or minutes are missing, and offers **Read it again**.

The works read from a bibliography have a review of their own, reference by reference: see [Check the references](references.md#check-the-references).

### Do the passages support the answer?

An analysis with [supporting passages](analyse.md#answers-with-the-passages-that-show-them) lays each answer over the words it rests on. Kalamu has checked that those words are in the text. The rest is reading, and it is yours.

1. Read the passages, then the answer. If it says more than they do, or the wrong thing, press **Edit** and correct it: a source the authors only discuss, a finding that is someone else's. What the model wrote stays below, for the record.
2. Press **Confirm** when the passages support what the answer says. It is marked as confirmed in the exports too.
3. Look under **2 answers without a passage**, at the end of a question. The model gave these answers, but no words of the text show them; the words it gave as the text's are there to judge. **Put back** keeps one, for you to add its passage.

Two notes ask for a closer look:

- *These words stand in several places, and the model did not say which.* A sentence of the abstract often returns in the conclusion. Check that the page is the right one.
- *The text has been corrected here since the analysis read it.* The answer and its passage stay as they were; run the analysis again if the correction changes what they say.

A project lists these analyses under **To check**, as [**Passages to check**](projects.md#what-to-check).

## Your own regions over a scan

You can also mark a part of the page yourself, to note what is there or to have it read again.

![A region drawn over a headline, its card below it with What is written here and Read this region again](images/en/region-panel.png)
*A region of your own, with its card.*

1. Press **Show text regions** (**Show regions** on a page where the model placed none), then **Draw a region**.
2. Drag over the page to draw the box. Drag its sides or corners to change it.
3. Type **What is written here (optional)**, or press **Read this region again…**.

Reading it again cuts that part out of the original and sends it, alone, to the model you choose. You see the cost first. The answer is a proposal: **Use as this region's text**, **Replace these words in the page's text**, **Edit first** or **Discard**.

The model's own boxes can be moved and resized too, and **Put back the model's box** undoes that. The ALTO, PAGE XML and searchable PDF files follow your regions: where one of yours holds text, it takes the place of what the model read beneath it.

From the keyboard, press **Draw a region** twice to place a box in the middle of the page. The arrow keys move it, and with <kbd>Shift</kbd> they resize it.

## What can go wrong, and how Kalamu tells you

- **A page failed.** The provider refused it, or the connection dropped. The page is marked, with the reason, and **Retry failed pages** sends only those again. The files of the documents they belong to are then written again; those of the other documents stay as they are.
- **An answer was cut off** at the longest text the model can write. The page says so. Send fewer pages at a time, or take a model that writes longer answers.
- **A transcript has no words for a minute or more.** Above it, the review says from when to when. The recording may be silent there, or the model may have left out what is said: press the line before, and listen.
- **A word holds letters of another alphabet**, such as a Cyrillic *а* in a Yoruba word, or a Romanian *ș* for its *ṣ*. It looks right, and no search finds it. The page names such words, in a text read, a transcript or a correction, until you correct them or mark the page as reviewed. Choose the **Language** in New job, so that Kalamu knows which letters to expect: with **Detect automatically**, it names only the words that mix alphabets which look alike.
- **A translation came back as it was**, word for word. Above the text, the page says so. It is right when the page was already in the language you asked for. When it was not, the page is not translated: [name its language](offline.md#texts-in-african-languages) in the prompt, or try another model.
- **A translation left a paragraph out, or changed a number.** The passages to read again are listed over the two texts: see [The passages to read again](correct.md#the-passages-to-read-again).
- **A model wrote something that is not on the page.** Nothing can flag this for you, which is why the review exists. Small offline models do it more often than large online ones.
- **A model wrote something offensive or dangerous.** **Report a problem**, in the review, tells us about it.
