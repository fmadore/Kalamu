---
layout: guide
title: Your first job
order: 2
lede: Read a few scanned pages, check them against the scan, and export the text. Ten minutes, and a few cents with a cloud model.
description: A first text extraction in Kalamu, from choosing files to exporting checked text.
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

### Naming the pages of a document of photos

With several images, *How the images are read* offers **Pages of one document**: the images are
then listed under *Order of the pages*, where you move them with their buttons or by dragging
them. Beside each file is a field, **Label**, for the page's own name as the volume gives it:
*f. 12v*, *p. iii*, *plate 4*. Type the first page's label and press the button beside it
(*Number the pages after IMG_1.jpg from its label*): Kalamu fills in the pages after it,
counting folios recto then verso (*f. 12v*, *f. 13r*, *f. 13v*), page numbers or Roman figures
(*p. iii*, *p. iv*). Change any label afterwards by typing over it; **Clear the labels** empties
them all, and the confirmation offers **Undo**.

A labelled page is named by its label in the review (*Page 3 · f. 12v*) and in the result files:
the page headings of the text, Markdown and Word files say *f. 12v* in place of *Page 3*, the
spreadsheet and JSON files add a `page_label` beside the page's number, ALTO gives it as the
page's printed number and PAGE XML as an item of the page's metadata. A page left without a
label keeps its number. Labels cost nothing and send nothing; typing one never reads a page
again.

### A volume from a digital library

Many libraries and archives (Gallica, the Bodleian, the Internet Archive and others) serve their
digitised volumes through IIIF. Instead of downloading the pages one by one, look on the
volume's page for its IIIF manifest, often a link beside the IIIF logo, and copy its address.
In New job, beside **Add files** and **Add a folder**, choose **Add from a digital library
(IIIF)**, paste the address and press **Read the address**.

Kalamu then shows the volume's rights, as the library states them, before anything is
fetched: you remain responsible for using the images within the library's terms. Below come
the pages with the library's own labels (*f. 1r*, *p. 12*) and small thumbnails. Choose **All
pages**, or **Pages** from one to another, and press **Fetch** (the button says how many, *Fetch
12 pages*). A work in several volumes shows its volumes first: choose one.

![The Internet Archive's *Alice's Adventures in Wonderland* read from its manifest: the rights, the description offered, and the 306 pages to choose from](images/en/library.png)

The pages are fetched a few at a time, at about 3,000 pixels on their long side, and kept in
Kalamu's data folder. **Stop** asks for no more pages: those already asked finish, and the
pages fetched are kept. Nothing is added until you press **Add the 12 pages fetched** (the
button gives the number); fetching the same volume again, even after closing Kalamu, asks
only for the pages still missing. A page the library refuses is
listed with the reason, and you can add the others or **Fetch again**. More than 300 pages
are fetched only once you tick the confirmation.

The pages become one document, in the library's order and named after the volume, the
library's label of each page shown greyed in its **Label** field. A page is named by a label
only once you type one or press **Take the library’s labels**, since libraries often label many
pages alike (*NP*, for an unnumbered page). Choose a folder for the results: the pages lie in the data folder, so
Kalamu asks for one. The `provenance.json` beside the results records the manifest's address
and, for each page, the library's canvas it came from.

Fetching costs nothing and sends nothing of yours. The library sees your computer's address and
what you read, as when you visit its site. Kalamu connects only to `https` addresses on the internet,
never your computer or your local network, whatever the manifest names.

Kalamu inspects your files before sending anything and warns you about issues that could spoil
the reading: two pages photographed as one spread, very low resolution, a skewed page, or—when
correcting or translating a PDF—a text layer that cannot be read (wrong encoding, garbled OCR, or
letters drawn as shapes). Each
warning comes with a suggested fix you can accept (such as switching directly to **Extract text**),
and your original files are never modified.
A photo you turned or cropped is checked as it will be read: a spread split where its two pages
meet is no longer a spread, and a crop that keeps too few pixels is warned about as low
resolution, with the fix to make in **Turn or crop…**.

A text file saved by an older Windows program is often not in UTF-8, today's usual encoding.
Kalamu reads it as Windows-1252, which keeps the accents of French, German and the other
languages of Western Europe, and says so beside the file. If the text is in another language,
such as Arabic or Russian, save it as UTF-8 from the program that wrote it and add it again.

A Word file is read with its tables, its text boxes and its notes: `[^1]` stands where the text
calls a note, and the notes follow the text, the endnotes numbered on from the footnotes.

For photographs, Kalamu also compares images locally and flags when two look like duplicate
shots of the same page, or when one appears blurred. It displays them side by side and suggests
the sharper image; nothing is excluded unless you choose it, and the file stays untouched on
disk. If you exclude a photo by mistake, click **Undo** in the confirmation banner or press
<kbd>Ctrl</kbd> <kbd>Z</kbd> (<kbd>⌘</kbd> <kbd>Z</kbd> on a Mac) while the banner is visible
(hovering over it keeps it open). Every banner with **Undo** works the same way.

![Two photographs that look like the same page, side by side, with the choice of which to keep](images/en/photos-twice.png)
*The same page photographed twice: Kalamu shows both and lets you keep one, or both.*

### Turning or cropping a photo

A photo taken in a reading room often needs a little preparation: a page shot sideways, the
table or a hand around it, or a book photographed open whose two pages do not meet in the
middle. Each image (and each document made of images) has a **Turn or crop…** button on its
row. It opens the photo as you took it, with what will be read drawn on it:

- **Turn left** and **Turn right** turn the page a quarter at a time.
- **Crop the edges** puts a box over the page: the part kept. Drag the box or its corners; or
  select it and use the arrow keys to move it, and <kbd>Shift</kbd> with the arrow keys
  (<kbd>⇧</kbd> on a Mac) to change its size. What is cut off stays visible, greyed out, so you
  never remove anything without seeing it.
- **Two pages side by side** reads the page as two, split at the dashed line. Move it with
  **Where the two pages meet**, by dragging the slider or with the arrow keys. For a page you
  prepare, Kalamu splits it only if this box is ticked, regardless of **Split double pages** for
  the rest of the file.
- **As photographed** puts the page back as it was. For a document of several images,
  **Previous page** and **Next page** go through its pages, each prepared on its own.
- **Do the same for the 3 other photos** (the number is that of the other images in the list)
  gives every other photo the preparation of the page shown, when they were all taken the same
  way: a whole folder turned, or cropped alike, in one go. For a document of several pages,
  **Do the same for pages** with a first and a last page does the same for a range of its pages.
  The pages you did not open are included; each is kept for its own photo.

**Keep** saves the changes; **Cancel** or <kbd>Esc</kbd> leaves without saving anything. The row
then says how many pages are prepared (*1 page turned or cropped*), and the message that confirms
it offers **Undo**, which puts every page changed back as it was, a preparation of its own
included.

Kalamu keeps the preparation with the photo, not with the job: the same photo added to a later
job, alone or in another document, is read the same way without asking again. Only the pages
whose preparation changed are read (and paid for) again; the others come from what was already
read. Your photo itself is never changed: Kalamu sends a turned or cropped copy made at the
moment of reading, and `provenance.json` lists each prepared page with its file and what was
done to it. The review shows each page as it was read, and ALTO and PAGE XML exports place the
text back on the photo as you took it. Preparing a page sends nothing and costs nothing.

PDF pages cannot be prepared yet; only images and documents made of images.

![Turn or crop modal over a scanned page, showing the crop handles, greyed outer edges and the dashed split line between two pages](images/en/prepare-photo.png)
*Turn or crop: turn a page, drag the kept area, or mark where two pages meet without modifying the original photo.*

![The New job screen, with files, a model, a prompt and the estimated cost](../store/screenshots/windows/en/08-new-job.png)
*New job: the files, the model, the prompt and what it should cost, before anything is sent.*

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
One is already chosen; pick the one closest to your documents. For an analysis the step asks
*Which analysis should the model make?*, and for a table of contents *What kind of document is
it?*. When there are more than ten to choose from, they are listed in one menu, the chosen
one's sentence under it.

Under the choice, **Read or change these instructions in Prompts** opens the prompt in
**Prompts**, where you can read exactly what is sent, adapt it, or copy it. *This form stays as
you left it, files included*: **Back to New job**, at the top of Prompts, brings you back to it,
the prompt showing the changes you saved. If you leave Prompts with changes not yet saved,
Kalamu asks first. It asks too before **Delete** removes a prompt of yours and before
**Reset to default** replaces your version of a default prompt: neither can be undone, but
jobs already run keep the prompt they used.

The default prompts are written in English, which the models follow best. When Kalamu's
interface is in French, Prompts shows a default you have not edited in French, to read: a note
above it says *Traduction pour la lecture. Le modèle reçoit ce prompt en anglais, tel qu’il est
enregistré.* The text cannot be edited while the translation shows; **Afficher l’original**
shows the English, which is what is sent and what you edit, and **Afficher la traduction** goes
back. The marks and values the model must write, such as `[illegible]` or a field's choices,
stay in English in the translation. Nothing changes in what is sent: the same English prompt
reaches the model, with the same cost and the same results, whatever the interface language. A
default you have edited, and your own prompts, are shown as you wrote them.

**Dupliquer en français**, beside the note, makes a prompt of your own with the French text,
and the fields' names and help in French; the choices the model answers with stay in English,
so its answers are read as the default's are. From then on it is your prompt: it is sent in
French, as written, and does not change when the interface language does. A prompt in French
may pull a model's answers towards French, so check that the answers stay in the language you
asked for.

Dedicated OCR and speech models (such as Tesseract, Mistral OCR and Whisper) take no prompt: the step
then says so, and there is nothing to choose.

When you compare models (**Compare with another model**), they all follow the same prompt.
**Choose separately for each model** gives each its own, and **Choose once for every model**
goes back to one.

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
kept already writes files for the same original, or when you have a file of your own under that
name, the new job's files carry its model's name as well, `letter.lightonocr-3-1b.txt`, as a
comparison's do, so nothing is replaced. When that name is taken too, by an earlier comparison
of the same models for instance, a number follows it: `letter.lightonocr-3-1b (2).txt`.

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
