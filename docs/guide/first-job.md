---
title: Your first job
lede: Read a few scanned pages, check them against the scan, and export the text. Ten minutes, and a few cents with a cloud model.
description: "Read your first scanned pages with Kalamu: add files, choose a model and a prompt, see the cost, correct the text against the scan and export it."
---

[Français](fr/first-job.md)

Start small. Take three or four pages that are typical of your material, not the cleanest ones:
a first job is there to show you how well a model reads *your* documents and what it costs.

## 1. Add your files and check the task

Open **New job** (<kbd>Ctrl</kbd> <kbd>N</kbd>, or <kbd>⌘</kbd> <kbd>N</kbd> on a Mac).
Choose **Add files** or drop a PDF or some images (JPEG, PNG, TIFF) on the window.
Check that **Extract text** is selected. A folder of photographed pages can be read
as one document, its pages in the order of their names.

If a recording is missing from the file picker, choose **All supported files**.
When you add a recording and a PDF together, Kalamu tells you which file the current
task cannot read and offers a task for it. Adding local files and checking these
suggestions costs nothing and sends nothing to a provider.

## 2. Choose the model

Under *Which model should do the work?*, **the model** does the reading. The list shows the
models your keys can use (with their prices), the offline models (marking any not yet on your
computer as *(not downloaded)*), and the models of any [server of your own](other-servers.md). A smaller model is the sensible first
try; move up only if the result is not good enough. The list opens with a field, *Find by name
or provider*: type part of a model's name or of its provider's (capitals and accents do not
matter) to narrow it, then choose with the arrow keys and <kbd>Enter</kbd>. <kbd>Esc</kbd>
clears what you typed, and a second <kbd>Esc</kbd> closes the list. Some models also offer
*Thinking*: leave it as suggested for a first job.

## 3. Choose the prompt

The next step, *Which prompt should the model follow?*, chooses **the prompt**: the
instructions sent with each page. Kalamu ships prompts for common material (printed text,
handwriting, newspapers in columns and so on), each shown with a sentence saying what it does.
One is already chosen; pick the one closest to your documents. [Prompts and fields](prompts.md)
says how to read exactly what is sent, change it, or write your own.

Dedicated OCR and speech models (such as Tesseract, Mistral OCR and Whisper) take no prompt: the
step then says so, and there is nothing to choose.

**The languages** of the document, in the step after, help with names and old spellings if you
know them.

## 4. Check the estimate and start

Check the file count, **Destination** and **Output** beside the estimate. An installed
model can be available even when the current job will send files to an online provider.
To compare results, expand **Compare models** in the model section. If a provider
offers batches, expand **Speed and batching** to compare prices before starting.

At the bottom, **Estimated cost** is worked out from the number of pages and the provider's
published prices. It is an estimate; the provider's invoice is what counts, and it is usually
close. Above **Start**, **Stop at (USD)** lets you set the most the job may cost: once it reaches
that, the job pauses (see [Keeping to a budget](costs.md#keeping-to-a-budget)). Leave it empty
for no ceiling. Press **Start**.

The job appears in the sidebar under *Running*, page by page. You can keep working, start
another job, or close the app: what is done is saved, and the job resumes when you come back.

While it runs, the job's page shows the start of the page read last under **Latest result**.
Once you correct that page in the review, the job's page shows your correction instead of the
model's text, headed *As corrected in the review*.

## 5. Check the text against the scan

When the job ends it moves to *For you to check*. Open it: the scan is on the left, the text on
the right.

- Read a few pages properly, looking at names, numbers and dates first. Those are where models
  go wrong most often and where it matters most.
- To fix an error, edit the text directly in place. Your correction is stored separately from
  the model's output, which stays preserved underneath.
- **Mark as reviewed** when a page is right. The job shows how many pages you have reviewed.
- <kbd>Ctrl</kbd> <kbd>F</kbd> (<kbd>⌘</kbd> <kbd>F</kbd> on a Mac) searches the whole document.

[Checking results](review.md) covers the review in detail, including the best way to find
errors quickly: reading the same pages with two models and looking only at where they differ.

## 6. Export

Kalamu writes the text in the formats you ticked under **Results** in New job, beside your
originals or in a folder you chose, and writes them again after your corrections: plain text,
Markdown, Word, an Excel spreadsheet, JSON, CSV, a searchable PDF, or ALTO and PAGE XML with each word's place on the page. Every export comes
with a `provenance.json` that records the model, the prompt and the settings, so you can cite
exactly how the text was made. See [Exporting and citing](export.md).

The files are named after the original: `letter.txt` for `letter.pdf`. When another job you
kept already writes files for the same original, the new job's files carry its model's name
as well, `letter.lightonocr-3-1b.txt`, as a comparison's do, so neither replaces the other.
When that name is taken too, by an earlier comparison of the same models for instance, a
number follows it: `letter.lightonocr-3-1b (2).txt`.

## What to do next

- For long documents, Kalamu helps you test first: when a PDF has more than 15 pages, New job
  offers **Try on 3 pages**, sampled from across the document. On the resulting job page,
  **Run the rest with …** (naming the model) reads the remaining pages without paying for those
  three again, and **Compare with another model** runs the same three pages through a second model.
- If the reading is good: run the rest of the collection, and consider the
  [cheaper mode](costs.md), which costs half for an answer within a day.
- If it is not: try another prompt or a stronger model on the same pages. Because results are
  cached, only what changes is paid for.
- Put the documents in a [project](projects.md) to keep every reading of them together.
- To run the same pipeline on folder after folder from a terminal, overnight or in a script, see
  [the command line](command-line.md#a-first-run-end-to-end).

![New job with a 40-page PDF, offering to try the model on 3 pages first](images/en/sample-first.png)
*A long PDF: New job offers to try the model on 3 pages first.*

![The page of a 3-page sample, with Run the rest and Compare with another model](images/en/sample-page.png)
*The sample's page: run the rest, or compare the same three pages with another model.*
