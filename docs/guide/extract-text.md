---
title: Extract text from scans and photographs
nav: Extract text
lede: Print, handwriting, old newspapers, tables and more than one alphabet, read by a model online or on your computer.
description: "OCR and handwriting recognition for researchers: which model suits clean print, old newspapers, manuscripts, Arabic or African-language archives."
---

[Français](fr/extract-text.md)

**Extract text** turns pages into text, printed or handwritten, from a PDF or from images (JPEG,
PNG, TIFF). Each page is then checked beside its picture.

![A handwritten page beside its transcription](../store/screenshots/windows/en/03-handwriting.png)
*Handwriting, read by a cloud model and checked against the page.*

## Choose a model for your pages

| Your pages | Online | On your own computer |
| --- | --- | --- |
| Clean print, typescript | A small, cheap model, or **Mistral OCR 4.1** | **Tesseract** |
| Old newspapers in columns, faded or damaged print | A mid-sized model | **LightOnOCR-3** |
| Tables and forms | A mid-sized model, or **Mistral OCR 4.1** | **GLM-OCR**, **LightOnOCR-3** |
| Handwriting | One of the strongest models, compared with a second | **LightOnOCR-3 4B**; for German, **Historic German Handwriting 1B** |
| Languages of Africa | A mid-sized or strong model | **Soma-1X Lite**, trained for ten of them |
| Printed Arabic, printed Urdu, older Hebrew print | A mid-sized model | [A model of its own](offline.md#models-for-one-script) for each |

In New job, the list says what each model is good for and what it charges.
[Models and prices](https://kalamu.frederickmadore.com/guide/models.html) sets them side by side,
and [Working offline](offline.md) says what the free ones need. Whichever you choose, try it on
three or four typical pages before you give it the whole box.

## With a prompt, or without

Most online models follow a [prompt](prompts.md), and *Which prompt should the model follow?*
offers one for each kind of page: **Printed or typed document**, **Newspaper or magazine**,
**Handwritten document or manuscript**, and others. You can read it, and change it, for instance to
have abbreviations kept or written out.

Models made only to read pages take no prompt. Several of them also say where the text stands on
the page, which a searchable PDF and the [ALTO and PAGE XML files](export.md#formats) need:
Tesseract gives the place of each word; Mistral OCR 4.1, LightOnOCR-3 and Soma-1X Lite the place of
each block. So does [Soma on a server of your own](other-servers.md#soma-on-a-server-of-your-own).
All of these but Tesseract also mark a page's tables, which the review and your [Word
file](export.md#a-table-on-a-page) then show as tables.

Mistral offers both kinds. **Mistral OCR 4.1**, chosen by default, is fast and gives the places.
**Mistral 5 Nano** and **Mistral 5 Flash** follow your prompt and are sent each page as an image
(a PDF's pages are turned into images first), which suits handwriting and damaged scans.

## How the lines are kept

**Line breaks** gives two choices:

- **Running text** joins the lines into paragraphs and puts back together the words split at the
  end of a line. It is the one to read, to search and to analyse.
- **As on the page** keeps every line where it ends, hyphens included. It is the easiest to check
  against the scan, and what a diplomatic transcription needs.

A model that takes no prompt lays out the lines its own way, so the choice does not apply to it.

## One page at a time, or several

**Pages per call** can stay on **One page at a time**. With **Several pages together**, the model
sees an article whole when it goes on to the next page, and **The whole document** sends as many
pages as it can write in one answer. Kalamu then divides the answer back into pages for the review,
and reads again, on its own, any page the model left out. Images are always read one at a time, as
are PDFs whose double pages are split.

A photograph of an open book holds two pages. Tick **Split double pages** beside the file, or
[mark where they meet](prepare-files.md#turning-or-cropping-a-photo) when the fold is off centre.

## Import PAGE XML or ALTO XML you already have {#import-page-alto-xml}

A PAGE XML file (from eScriptorium, Kraken or Transkribus) or an ALTO XML file (from Gallica,
e-rara, Chronicling America or another digital library) already holds extracted text with its
region and line positions. Kalamu takes it as it is: check it, correct it, translate it, analyse
it and export it (including ALTO XML, PAGE XML and searchable PDF) without reading the scans again.
No model reads the file, nothing is sent and it costs nothing.

1. Choose **Import PAGE / ALTO XML…**, in **New job** under **Extract text**, or in a project under
   **Add**. You can also drop the `.xml` files on the window.
2. Check what Kalamu found: the format and schema version, page, region and line counts, reading
   order, script direction, creator metadata, the first and last lines, and any format-loss notes
   (such as curved baselines omitted or polygons simplified to rectangular boxes).
3. When you add several single-page XML files, **Combine single-page XML files into one ordered
   document** is ticked by default; reorder them if needed, or untick it to import each file as its
   own document. Multi-page ALTO files import with all their pages in order.
4. If you have the PDF or page images, choose **Pair with a scan or PDF…** (a matching file beside
   the XML is found automatically). Scans stay where they are and are not sent during import.
5. Choose **Import the extraction** (or **Import N documents**).

The extraction becomes a finished job. On its page, **Use this text in a new job** lets you run
layout-preserving correction, translation or analysis over it — only what you choose to run next
is sent, and you see the cost first.

- **You can pair a scan or PDF later**, on the job's page or in the review. Until then, the review
  lists each page's imported regions beside the text; once paired, you get full scan overlays,
  editable boxes and searchable PDF export (for paired PDFs). Kalamu warns if page counts or page
  proportions disagree and never distorts the boxes to hide a mismatch.
- **Malformed XML is left out.** The window names the file, element and line number so you can
  inspect or repair it and add it again. Your XML files are never changed.
