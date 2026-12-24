---
title: Correct and translate texts
nav: Correct and translate
lede: Repair text that a machine read badly, or translate it page by page, with the original always in view.
description: Correct the OCR of a PDF or a text file with every change shown, keep words in their place on the page, and translate with your own glossary.
---

[Français](fr/correct.md)

## Correct existing text

For text that a machine already read badly: the text layer of a PDF, a text file from a digital
library, or a text frozen from an earlier extraction. Before sending anything, Kalamu checks the
first pages of a PDF locally and warns if a page’s text layer cannot be read (wrong encoding,
garbled OCR, or letters drawn as shapes), naming the affected pages and offering **Extract text**
instead. A model corrects it page by page, keeping
the spelling and wording of the time, and every change is shown against the original so you can
inspect each one before accepting it. Choose **Printed document or newspaper** for printed text,
**Handwritten document or manuscript** for a transcription of handwriting, or **OCR correction
keeping the layout** to fix misread words line by line without moving words across lines so ALTO
XML, PAGE XML and a searchable PDF keep their positions.

When your source is a PDF or a frozen extraction and your chosen model reads images, **Page
images** offers **Send each page’s image alongside its text**. Ticking it sends each page’s
rendered image alongside its OCR text so the model can verify unclear words against the scan; it
costs more than correcting text alone (the estimate includes the image tokens), and **New job**
states above **Start** that each page’s image will be sent.

**Keeping word positions (ALTO, PAGE XML, searchable PDF).** If the text comes from a placed
extraction (Tesseract, LightOnOCR-3, Soma-1X Lite or Mistral OCR), **Results** offers **ALTO XML**, **PAGE
XML** and **Searchable PDF** (for PDFs) on the correction job too, laying the corrected text
back onto the frozen boxes (and falling back to a whole-page estimated block if a page was
heavily rewritten). In **Workflows**, the **Read and correct, keeping positions** example runs
Tesseract offline followed by vision-assisted line-for-line correction; in the workflow editor you
can set the document language for Tesseract and choose whether Step 2 sends each page’s image. Use
it only on pages
Tesseract already reads legibly: on degraded scans, complex columns, tables or handwriting that
Tesseract misreads heavily, extract directly with LightOnOCR-3 (offline) or Mistral OCR instead.

## Translate a text

Translate a text file, a PDF text layer, or your corrected output from an earlier job into your
chosen language, page by page, without summarising or omitting content and keeping proper names
as written. As with **Correct existing text**, Kalamu checks a PDF’s first pages locally before
sending and warns if the text layer cannot be read, offering **Extract text** instead. The review
screen displays the translation beside its source.

**A glossary, so a term is always translated the same way.** Under **Glossary**, write the terms
and names whose translation you want to choose, one a line, as *medersa | médersa = madrasa*: a
bar separates the spellings of one term, and the translation to use comes after the equals sign.
Capitals, accents and line breaks do not matter. Each page is sent only the terms found on it, so
a long glossary adds a few words to a page, which the estimate does not count, and a page that
holds none is sent as before. The model is asked to follow the glossary, and may inflect a term
to fit its sentence; the review is where you check that it did. Change a term later and start
again: only the pages that hold it are translated, and paid for, again. The terms sent with each
page are kept in `provenance.json`, and a pipeline you save keeps its glossary.

If you started the job from a project, **Add this project’s translations into …** fills the
glossary from [the project's dictionary](dictionary.md#translations-for-a-glossary).
