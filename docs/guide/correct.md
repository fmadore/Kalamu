---
title: Correct and translate texts
nav: Correct and translate
lede: Repair text that a machine read badly, or translate it page by page, with the original always in view.
description: Correct the OCR of a PDF or a text file with every change shown, keep words in their place on the page, and translate with your own glossary.
---

[Français](fr/correct.md)

## Correct existing text

Use **Correct existing text** when a machine has already read the page, and read it badly. The text
can be:

- the text layer of a PDF, the text you can select in it;
- a text file from a digital library or an old project;
- the text of an earlier job, sent on with **Use this text in a new job**.

Text copied from a PDF often comes with its words run together, or with its Arabic back to front. Kalamu
reads it from where the letters stand on the page: the words are apart, and in the order you read them.

A model corrects it page by page and keeps the spelling and wording of the time. The review marks
everything it changed from the original, so you check the changes and not the whole page. Three
prompts are ready:

| Prompt | For |
| --- | --- |
| **Printed document or newspaper** | Printed text, with columns put back in order |
| **Handwritten document or manuscript** | The transcription of a manuscript: only the misread words change, never the writer's spelling or abbreviations |
| **OCR correction keeping the layout** | Text whose lines must not move, for ALTO XML, PAGE XML and a searchable PDF |

Some PDFs hold text that looks right on screen and is nonsense underneath, because of a wrong
encoding, words run together, garbled OCR, or letters drawn as shapes. Kalamu checks the first pages
on your computer before anything is sent, names the pages it cannot read, and offers **Extract text**
instead.

### Let the model see the page

A model that has only the text can guess at a misread word. If it can read images too, it can look.
Under **Page images**, tick **Send each page’s image alongside its text**, for a PDF or the text of an
earlier extraction. It costs more than the text alone. The estimate counts the images, and New job
says above **Start** that they will be sent.

### Keep the words in their place

Tesseract, LightOnOCR-3, Soma-1X Lite and Mistral OCR say where the text stands on the page. When
you correct text that came from one of them, **Results** offers **ALTO XML**, **PAGE XML** and, for a
PDF, **Searchable PDF** again: the corrected words go back into the places of the misread ones. If a
page was largely rewritten, its text is laid over the whole page, as an estimate.

The workflow example **Read and correct, keeping positions** does this in two steps: Tesseract reads
on your computer, then a model corrects line by line. You choose the language of the documents for
the first step, and whether the second sees each page's image.

It works on pages Tesseract already reads fairly well. For damaged scans, complicated columns, tables
or handwriting, extract the text with LightOnOCR-3 or Mistral OCR instead.

## Translate a text

**Translate a text** takes a text file, a PDF's text layer, or the text you corrected in an earlier
job, and puts it into the language you choose, page by page. Nothing is summarised or left out, and
names stay as they are written. The review shows the translation beside the text. As for a
correction, a PDF whose text cannot be read is caught before anything is sent.

Correct first, then translate: a translation is only as good as the text it starts from. A transcript
keeps its speakers and times when it is translated, so the translation can be written as
[subtitles](export.md#formats) as well.

### A glossary of your own terms

A term should be translated the same way on every page. Under **Glossary**, write one term a line,
with the translation you want after an equals sign, and a bar between its spellings:

```text
medersa | médersa = madrasa
```

Capitals, accents and line breaks do not matter, nor does a note’s number that touches a term. In a
project, **Add this project’s translations into …** fills the list from
[its dictionary](dictionary.md#translations-for-a-glossary).

- **Check that it was followed.** The model is asked to use your translation, and may inflect a term
  to fit its sentence. Kalamu lists the terms it used nowhere on their page, among
  [the passages to read again](#the-passages-to-read-again).
- **It costs very little.** Each page is sent only the terms found on it. The estimate does not count
  these few words.
- **Change a term, and pay only for its pages.** Start the job again: only the pages that hold the
  term are translated again.
- **It is kept.** `provenance.json` records the terms sent with each page, and a
  [pipeline](workflows.md#pipelines-a-set-up-you-can-start-again) you save keeps its glossary.

### The passages to read again

A translation can read well and leave a paragraph out, or turn 1957 into 1975. When a page is
translated, Kalamu compares it with its original on your computer, and lists the passages to read
again over the two texts:

| The list says | What may have happened |
| --- | --- |
| **A paragraph that nothing seems to translate** | It was left out. A yellow line in the translation shows where it would stand |
| **“1957” is not in the translation, which has “1975” there** | A date or a figure was changed |
| **The glossary has “madrasa” for “médersa”, which the translation does not use** | The model chose another word |
| **The page is 48% as long as usual here** | A part is missing, or said twice |

![Two passages to read again over a page and its translation, with 1957 marked in the original and the sentence that has 1975 marked beside it](images/en/translation.png)
*The report says 1957, and the translation 1975.*

Choose a passage to see it marked in both texts. If the translation is wrong, press **Correct**: the list
follows what you change. If it is right, press **It is right**: the passage leaves the list, and comes back
only if its text changes. **Next: Page 12** goes to the next page that has something, and a page you mark
as reviewed has nothing left.

- **A passage on the list is often right.** Miles stand for kilometres, or a number is written in
  words. When a translation writes many of its numbers in words, as into Yoruba or Dyula, only those
  that have another number in their place are listed.
- **A passage that is not on it may still be wrong.** Kalamu compares paragraphs, numbers, terms and
  lengths. It never judges the meaning, so a *not* left out goes unseen. Numbers below 13 are left
  alone, because translators write them in words.
- **The whole job.** On the job’s page, **Against the original** says how many passages are left.
  **Read them** opens the first, and **Save the report…** writes them all, those you found right
  included. In a project, [**To check**](projects.md#what-to-check) lists these pages as
  **Translation to check**.
- **Your earlier translations too.** They are compared the same way, as long as the file they were
  made from has not changed. Nothing is sent, and nothing is paid.
