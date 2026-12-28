---
title: Your first job
lede: Read a few scanned pages, check them against the scan, and export the text. Ten minutes, and a few cents with a cloud model.
description: "Read your first scanned pages with Kalamu: add files, choose a model and a prompt, see the cost, correct the text against the scan and export it."
---

[Français](fr/first-job.md)

Take three or four pages that are typical of your material, not the cleanest ones. A first job is there
to show you how well a model reads *your* documents, and what it costs.

This chapter follows scanned pages. A recording goes the same way: choose **Transcribe audio** in the
first step.

## 1. Add your files and check the task

Open **New job** (<kbd>Ctrl</kbd> <kbd>N</kbd>, or <kbd>⌘</kbd> <kbd>N</kbd> on a Mac). Choose **Add
files**, or drop a PDF or some images on the window, and check that **Extract text** is selected. If a
file does not suit the task, Kalamu says so and offers a task that reads it.

A page shot sideways, two pages in one photo, a folder of photographs that is really one document:
[Prepare your files](prepare-files.md) covers these. You can skip it for a first try.

## 2. Choose the model

Under *Which model should do the work?*, the list shows the models your keys can use, with their prices,
and the ones that run on your computer, marked *(not downloaded)* until you fetch them. Type part of a
name in *Find by name or provider* to shorten the list.

Start with a small model, and move up only if the result is not good enough. [Extract
text](extract-text.md#choose-a-model-for-your-pages) says which model suits which pages. Leave *Thinking*
as it is.

## 3. Choose the prompt

*Which prompt should the model follow?* chooses the instructions sent with each page. Pick the one closest
to your documents: printed text, handwriting, newspapers in columns. You can [read it and change
it](prompts.md), but there is no need to for a first job. Tesseract and Mistral OCR take no prompt, and
the step then says so.

In the next step, name the language of the documents if you know it. It helps with names and old
spellings.

## 4. Check the estimate and start

**Estimated cost** is worked out from the number of pages and the provider's published prices. The
provider's invoice is what counts, and it is usually close. **Destination** says where the pages will be
sent, or that they stay on this computer.

**Stop at (USD)** sets the most the job may cost: at that amount it pauses. Leave it empty for no
ceiling. Then press **Start**. The first time you use a provider, Kalamu asks whether your files may be
sent to it.

You can leave New job before starting, to add a key for example: your files, choices and ceiling are there
when you come back. **Start over** empties the form.

The job appears in the sidebar under *Running*. Keep working, start another, or close Kalamu: each page
is saved as it is read, and the job goes on from there when you come back.

## 5. Check the text against the scan

When the job ends, it moves to *For you to check*. Open it: the scan is on the left, the text on the
right.

- Read a few pages properly. Look first at names, numbers and dates, where models go wrong most often and
  where it matters most.
- To correct, type in the text. What the model wrote is kept underneath, and you can always see it again.
- Choose **Mark as reviewed** when a page is right. The job counts the pages you have reviewed.

The quickest way to find errors is to have two models read the same pages and look only where they
differ. [Checking results](review.md) shows how.

## 6. Find your files

Kalamu writes the text in the formats you ticked under **Results**: plain text, Word, Excel, a searchable
PDF and [others](export.md#formats). The files stand beside your originals, or in the folder you chose,
and they are written again after each correction.

Beside them, `provenance.json` records the model, the prompt and the settings, so that you can say exactly
how the text was made.

## What to do next

- **The reading is good.** Run the rest of the collection. **Cheaper**, under **Speed and batching**, costs
  [half as much](costs.md) for an answer within a day.
- **It is not.** Try another prompt or a stronger model on the same pages. What was already read is kept,
  so you pay only for what changes.
- **The document is long.** When a PDF has more than 15 pages, New job offers **Try on 3 pages**, taken from
  across the document. The sample's page then offers **Run the rest with …**, without paying for those three
  pages again, and **Compare with another model**.
- **You have several documents.** Put them in a [project](projects.md), to describe them, search them
  together, and keep every reading of each.

![New job with a 40-page PDF, offering to try the model on 3 pages first](images/en/sample-first.png)
*A long PDF: New job offers to try the model on 3 pages first.*

![The page of a 3-page sample, with Run the rest and Compare with another model](images/en/sample-page.png)
*The sample's page: run the rest, or compare the same three pages with another model.*
