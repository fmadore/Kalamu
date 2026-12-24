---
title: Extract text from scans and photographs
nav: Extract text
lede: Print, handwriting, old newspapers, tables and more than one alphabet, read by a model online or on your computer.
description: "OCR and handwriting recognition for researchers: which model suits clean print, old newspapers, manuscripts, Arabic or African-language archives."
---

[Français](fr/extract-text.md)

## Extract text

For printed and handwritten documents as PDFs or images. Lines can be kept as on the page or
joined into running text. Pages are read one at a time or several together, and always
reviewed page by page.

With Mistral, **Mistral OCR 4.1** is the default for fast, unprompted OCR that returns layout
blocks (needed for searchable PDFs, ALTO and PAGE XML), while **Mistral 5 Nano** and **Mistral 5
Flash** take your prompt and read each page as an image (PDF pages are rendered to images before
sending) so the model reads handwriting and degraded scans directly.

Offline, **Tesseract** reads clean print for free and gives each word its place on the page.
For degraded print, old newspapers in columns, tables and African-language archives, three offline
OCR vision models (**LightOnOCR-3** 1B & 4B, **GLM-OCR** and **Soma-1X Lite**) also run on your
computer. Handwritten German, printed Arabic, printed Urdu and older Hebrew print each have a
[model of their own](offline.md#models-for-one-script). See [Working offline](offline.md).

![A handwritten page beside its transcription](../store/screenshots/windows/en/03-handwriting.png)
*Handwriting, read by a cloud model and checked against the page.*
