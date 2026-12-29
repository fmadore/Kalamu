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
  to fit its sentence. The review is where you see whether it did.
- **It costs very little.** Each page is sent only the terms found on it. The estimate does not count
  these few words.
- **Change a term, and pay only for its pages.** Start the job again: only the pages that hold the
  term are translated again.
- **It is kept.** `provenance.json` records the terms sent with each page, and a
  [pipeline](workflows.md#pipelines-a-set-up-you-can-start-again) you save keeps its glossary.
