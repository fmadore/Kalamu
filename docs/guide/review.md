---
title: Checking results
lede: The review is where Kalamu earns its keep. Every result sits beside its source, your corrections never overwrite what the model wrote, and two models read against each other show you where to look.
description: Check AI transcriptions beside the scan or the recording, compare two models line by line, correct in place, and measure error rates on your own pages.
---

[Français](fr/review.md)

## The review, side by side

Open any job to review it. The source is on the left: the scan on a dark background, or the
player for a recording. The text is on the right.

In a narrow window the result opens first. Choose **Source** to see the scan or player,
**Text** to return to the transcript or extraction, or **Split view** to see both. For other
tasks the result button names what you are checking, such as **Answers**. When comparing
readings, **Text compared** shows the other reading. You can check the source while editing
and come back to your draft. Changing the view sends nothing to a model and costs nothing.

On a smaller laptop the job list folds away during review. You can still open it with
<kbd>Ctrl</kbd> <kbd>B</kbd> (<kbd>⌘</kbd> <kbd>B</kbd> on a Mac). In a short window,
page numbers and check marks replace thumbnails and zoom controls sit below the scan.

If a workflow is waiting, expand the step above the source to see what happens next.
**Mark as reviewed** applies to the current page or part. **Continue** lets the workflow
go on using the results as you left them. The next step can send data to its provider
and incur charges. Use **See the workflow** to check the steps first.

- **Move between pages** with <kbd>Page Down</kbd> and <kbd>Page Up</kbd>, or the page list.
- **Zoom** the scan around the pointer, and drag to move it. <kbd>Ctrl</kbd> <kbd>0</kbd>
  (<kbd>⌘</kbd> <kbd>0</kbd> on a Mac) or **Fit width** fits the page to the pane's width again.
- **Search** the whole document with <kbd>Ctrl</kbd> <kbd>F</kbd> (<kbd>⌘</kbd> <kbd>F</kbd> on a
  Mac).
- **Copy text**, the button with two pages beside the search, copies the text shown as plain
  text, with your corrections and the names you gave the speakers, exactly as the job's `.txt`
  file has it. The small arrow beside it offers **Copy the text shown** and **Copy the whole
  document’s text**: every page in order, separated as in the `.txt` file (`--- Page 2 ---`).
  The text goes to the clipboard only. Nothing is sent and nothing costs anything. The review of
  an analysis or of a table of contents has no page text, and no such button.
- Where the model placed its text on the page (Tesseract, Mistral OCR, LightOnOCR-3, Soma-1X Lite), you can
  show the regions over the scan and choose one to find its words in the text. At the pane's
  width they are blocks; zoomed past 175% they are lines, and past 350% words. Where Mistral
  OCR, LightOnOCR-3 or Soma-1X Lite placed a block whole, Kalamu estimates its lines and words and draws them
  dashed.
- A title a model wrote as a Markdown heading (Mistral OCR writes "# The Daily Nebraskan") is
  shown in bold without its `#`, and words it wrote between emphasis marks in italics or bold
  without their marks (LightOnOCR-3 writes "\*Dakar, le 3 mai 1957\*" for a date in italics). An
  asterisk or underscore that is part of the page, such as a footnote mark, stays as written.
  The text, the files and **Correct** keep the marks as written, except the Word file, which
  sets those words in italics or bold as the review does.

Every shortcut is listed in the **Glossary**, under *Keyboard*, written for your system.

**A narrower window.** The bar at the top keeps to one row: first the shortcut beside **Mark as
reviewed** is left out, then **Compare** and **Correct** show only their icon, and pointing at one
shows its name. Narrower still, the job's name and the file's take a row of their own.

**Larger text.** <kbd>Ctrl</kbd> <kbd>+</kbd> and <kbd>Ctrl</kbd> <kbd>−</kbd> (<kbd>⌘</kbd>
<kbd>+</kbd> and <kbd>⌘</kbd> <kbd>−</kbd> on a Mac) make the whole interface larger or smaller,
from 80% to 150%, and <kbd>Ctrl</kbd> <kbd>0</kbd> (<kbd>⌘</kbd> <kbd>0</kbd> on a Mac) goes back to 100%; in the review of a scan
these keys zoom the scan instead. The text you check has a size of its own, on top of that one:
**Settings › General › Appearance and language**, *Size of the text being read*. Both are remembered
on this computer. Nothing is sent and nothing costs anything.

## Correct the text

Edit the text directly in place, then press **Save correction** (<kbd>Ctrl</kbd> <kbd>Enter</kbd>,
<kbd>⌘</kbd> <kbd>Enter</kbd> on a Mac), which also marks the page reviewed; **Discard changes**
reverts your edits. Both buttons stay pinned at the foot of the text pane as you scroll, however
long the page. Three things follow:

- the model's own text is **kept unchanged** underneath, and you can always see it again;
- exports use your corrected text and record that it was corrected;
- anything made later from this text (an analysis, a translation) knows if you corrected the
  text after it was made, and says so.

A correction not saved is never lost unasked. Turning the page, leaving the review, closing the
window or quitting Kalamu first asks before discarding it: **Discard changes** goes on, **Keep
editing** stays with your correction. On a Mac the red button only hides the window, so it does
not ask; <kbd>⌘</kbd> <kbd>Q</kbd> does.

**Mark as reviewed** tells Kalamu, and later you, that a page has been checked by a person. A
project counts reviewed pages, and its list of [what to check](projects.md#what-to-check) is
built on it.

## Compare models

The fastest way to spot errors is to run two models on the same pages and check only where they
disagree. Where two independent readings match, they are usually right; where they differ, at
least one is wrong.

1. In **New job**, choose **Compare with another model** and add a second model (from another
   provider if you can: their mistakes are less alike).
2. In the review, the differences are highlighted. Point at one to see each model's reading;
   choose the right one with **Use this reading**, or type your own.
3. Step through the differences from the keyboard, page after page.

With **Compare**, the other model's text opens beside yours as **Text compared**. Right-click
in it (Control-click on a Mac, or press the menu key on Windows and Linux) to **Copy** the words you
selected, **Copy the whole text compared**, and, on a highlighted difference, **Use this
reading** or **Show the readings here**.

Once you have corrected some pages, Kalamu also shows each model's **error rate** against your
corrected text, which is an honest basis for choosing the model for the rest of a collection:
measured on your documents, not on someone else's benchmark.

> **A caution.** Two models can share a mistake, especially on a faded word or an unusual
> name. Agreement lowers the risk; it does not replace reading a sample yourself.

### Compare a finished job with another model

Months later, a newer model, or the same model with more thinking, may read your documents
better. You can find out on the pages you already corrected, without correcting them again.

1. On a finished job's page, choose **Compare with another model** at the top. A sample's page
   offers the same in its banner, and a project offers it for a selection of documents (see
   [Projects](projects.md#documents-and-collections)). A job's menu offers it too, in the
   sidebar and in **All jobs**: right-click the job (Control-click on a Mac, or the menu key on
   Windows and Linux) or use its ⋯ button, then choose **Compare with another model**.
2. Choose the model. To compare a model with itself asked otherwise, choose the same model,
   then open **Other settings** and change its **Prompt** or its **Thinking**. The same model
   with the same prompt and settings is refused, since it would be compared with itself.
3. When the job has several documents, choose **Only the documents you corrected or reviewed**
   (the default when there are any) or **Every document**. The number of each is in brackets.
4. Before **Start**, the dialog says what the comparison is scored against, what the new model
   costs, and that the earlier model's results cost nothing. **Start** makes the comparison,
   starts it and opens its page.

What it sends and costs: only the new model is sent the documents chosen, and only it is paid
for. The earlier model's pages come from what Kalamu kept, at no cost, even when that model is
no longer served by its provider; the dialog then says so. If Kalamu no longer keeps some of
the earlier pages (the cache was cleared), the dialog says how many: they are read again with
the earlier model and paid for on top of the price shown, and a model no longer served leaves
them unread.

The comparison is scored against the pages you had corrected or marked as reviewed in the
earlier job, as they stood when you started it. Its page says so: *Measured against the text
you corrected or marked as reviewed in “…”, as it stood on …*, with how many pages and
documents, the earlier job's name a link to its page. A correction you make later, in either
job, does not change that reference; deleting the earlier job does not remove it (the line then
says *in a job since deleted*). A model that cut a document into pages otherwise (a recording
split at other times, say) is scored over the whole document, and pages that could not be scored
are counted under its score. When nothing was corrected or marked as reviewed, the dialog says
there will be differences but no error rates.

From a terminal, `kalamu-cli compare` makes the same comparison and prints its error rates,
agreement and differences: see [Comparing models](command-line-jobs.md#comparing-models-compare).

## Check an analysis

An analysis is reviewed field by field beside its document. Correct an answer, and for a list
of names, rename or remove one from its menu (a click, <kbd>Enter</kbd>, or a right-click on the
name, or Control-click on a Mac). Each answer comes with the model's reason, which helps you
judge it but is not evidence: go back to the text.

To add a name, a keyword or a theme the model missed, use **Add** at the end of the list. What
you add or rename is underlined as yours, and goes into exports, the dictionary and the search.

In an interview's analysis, every quotation is the transcript's own words: Kalamu looks for
each one in the text (whether one turn or a short exchange across adjacent turns) and leaves out
those it does not find. To add a quotation the model missed, select the passage in the transcript
(within one turn or up to six adjacent turns), right-click (Control-click on a Mac) and choose
**Add as a quotation** (to add to an existing entry) or **New entry with this passage…** (to create
a new entry anchored to that passage). You can also add an entry without selecting text first
using **Add entry** beneath the cards. In **Speakers**, you can pair each named label with a role
(**Interviewer**, **Interlocutor**, **Interpreter**, **Other participant**); when the transcript
is sent to an analysis, those roles tell the model who is speaking. What you add is marked as
**Added by you**, in the review and in every export.
A very long interview is read in several parts and brought together; if a part could not be
read, the review says which minutes are missing and offers **Read it again**.

## Your own regions over a scan

With **Show text regions** (or **Show regions**, on a page with none from the model) you can
also mark parts of the page yourself, to note what is there or to have it read again. Nothing
of this shows until the regions are shown.

- **Draw a region**, then drag over the page to draw a box. Pressed a second time, it places a
  box in the middle of the page, which the arrow keys move; <kbd>Esc</kbd> cancels.
- **Move or resize** a box by dragging it, or its corners and sides. From the keyboard, the
  arrow keys move it, with <kbd>Shift</kbd> (<kbd>⇧</kbd> on a Mac) they resize it,
  <kbd>Enter</kbd> saves.
- Type in **What is written here (optional)** if you like, or **Remove** the region.
- Right-click a region (Control-click on a Mac; on Windows and Linux, the menu key or <kbd>Shift</kbd>
  <kbd>F10</kbd> also works) for what its card offers and **Copy its text**.
- When the card covers what you are reading, drag it up or down by its grip (**Move this
  card**) or its empty parts; the arrow keys move it from the grip, and a double-click puts it
  back.
- A box the model drew can be moved or resized too. Its own box is kept, and **Put back the
  model's box** brings it back.

![A newspaper page with the model's text regions outlined, and a region drawn over a headline](images/en/region.png)
*Show text regions: the blocks the model found, outlined, and a region of your own over a headline.*

![A region drawn over a headline, its card below it with What is written here and Read this region again](images/en/region-panel.png)
*A region of your own, with its card: what is written there, move, remove, or read it again.*

**Read this region again…** cuts that part of the page from the original and sends it alone to
the model you choose, as a picture; nothing else of the document is sent. Kalamu says what it
should cost first, or that it is free with a model on your computer. The answer is a proposal:
**Use as this region's text**, **Replace these words in the page's text**, **Edit first**, or
**Discard**. The ALTO, PAGE XML and searchable PDF exports include your regions. A box of the
model's that you moved or resized is written where you put it, its words with it. A region of
yours with text takes precedence over the words the model read beneath it: those exports leave
them out, so the page's text is not there twice. Kalamu itself keeps the model's words and
boxes as they were read.

## Have a model correct one passage

When a few lines are badly read and the rest is fine, select them in the text and right-click
(Control-click on a Mac) to choose **Correct this passage with a model…**, or use **Correct with
a model…**, which appears with a selection. Choose a model and a
correction prompt: **Handwritten document or manuscript** is offered first for a page read
with the handwritten prompt, **Printed document or newspaper** otherwise. Kalamu says what is
sent (the passage and a little of the text around it)
and what it should cost. The model's answer is a proposal shown against your selection:
accept it, edit it first, or discard it. Accepting writes it as your correction, which you can
undo; nothing changes by itself.

## What can go wrong, and how Kalamu tells you

- **A page failed** (the provider refused it, or the connection dropped): it is marked, with
  the reason in the interface's language, and pressing **Retry failed pages** retries only the
  failed pages. The files written and `provenance.json` keep the reason in English, whatever
  language the interface speaks, and a page that failed under an earlier version of Kalamu
  shows it in English too.
- **An answer was cut off** because it reached the model's output limit: the page says so. Read
  fewer pages per call, or use a model with a longer output.
- **A model wrote text that is not on the page.** Nothing can flag this automatically, which is
  why the review exists. Small offline models do it more often than the large cloud ones.
- **Inappropriate output** can be reported from the review with **Report a problem**.
