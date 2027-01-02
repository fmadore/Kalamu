---
title: Prepare your files
lede: Straighten and crop your photographs, name the folios, or fetch a digitised volume from a library, all before any page is read or paid for.
description: Turn, crop and split photographs of documents, set duplicates aside, name folios, and fetch a digitised volume from a library through its IIIF manifest.
---

[Français](fr/prepare-files.md)

Nothing on this page is sent to a model, and nothing is paid for. Your own files are never changed.

## Good pictures and recordings

Most errors in a reading come from the picture. If you can still choose how the pages are
photographed:

- one page in each picture, upright, flat and fully in the frame, not an open book;
- even light, without shadows or the glare of a flash;
- 300 to 400 dpi, in colour or greyscale, above all for faded ink and handwriting.

For recordings: a microphone close to the speakers, a quiet room, and one file for each interview.

Kalamu reads PDFs, images (JPEG, PNG, TIFF, WebP, HEIC), recordings, video files and texts (TXT,
Markdown, Word, LibreOffice, RTF, EPUB, saved web pages in HTML, CSV). **Add files** takes single files, and **Add a folder** a whole folder.
With more than 200 files, the list shows the first 200, and **Show 200 more** adds the next ones; one that
Kalamu cannot read, or has something to say about, is shown from the start. Subtitle files (SRT, WebVTT) are
[imported as transcripts](transcribe.md#import-a-transcript-you-already-have).

A Word (`.docx`), LibreOffice (`.odt`) or RTF (`.rtf`) file is read with its tables, its text boxes and its notes. `[^1]`
stands where the text calls a note, and the notes follow the text, the endnotes numbered on from the
footnotes. Its pictures, the comments in its margins and its headers and footers are not read; its row says
how many pictures and comments it holds. For an analysis that looks at the pictures too, save the file as a
PDF and add that. An older `.doc` is read once you save it as `.docx`, `.odt` or `.rtf`.

An EPUB book (`.epub`) is read chapter by chapter in spine order, with its table-of-contents titles, tables
and notes, so quotations and results name the chapter they come from; books protected by DRM cannot be read.
A saved web page (`.html`, `.htm`) is read for its main article text, leaving out menus, sidebars, cookie
notices and footers. For both, pictures are counted on the file’s row and not read.

![The New job screen, with files, a model, a prompt and the estimated cost](../store/screenshots/windows/en/08-new-job.png)
*New job: the files, the model, the prompt and what it should cost, before anything is sent.*

## What Kalamu checks for you

Before anything is sent, Kalamu looks at your files and says what could spoil the reading:

- two pages photographed side by side, very low resolution, or a page that leans;
- a page that lies on its side. Models misread it in words that look right: *windshield* for
  *windscreen*. [Turn it](#turning-or-cropping-a-photo) before you start;
- a PDF that already holds text, so that you may not need to extract it;
- for a correction or a translation, a text layer that cannot be read;
- a text file that is not in UTF-8, as older Windows programs save them. Kalamu reads it as
  Windows-1252, which keeps the accents of French, German and the other languages of Western Europe.
  If it is in another language, such as Arabic or Russian, save it as UTF-8 and add it again;
- a very quiet recording (tick **Even out the volume**), or one without sound.

Where it can, a warning offers the remedy. Photographs are also compared with each other. When two
look like the same page, or one looks blurred, Kalamu shows them side by side and suggests the
sharper one. Nothing is left out unless you say so, and the file stays on your disk. **Undo**, in the
message that confirms it, brings a photo back.

![Two photographs that look like the same page, side by side, with the choice of which to keep](images/en/photos-twice.png)
*The same page photographed twice: Kalamu shows both and lets you keep one, or both.*

## Turning or cropping a photo

A photo taken in a reading room often needs a little preparation: a page shot sideways, the table or a
hand around it, an open book whose two pages do not meet in the middle. Every image in New job has a
**Turn or crop…** button on its row.

![Turn or crop modal over a scanned page, showing the crop handles, greyed outer edges and the dashed split line between two pages](images/en/prepare-photo.png)
*Turn or crop: turn a page, drag the kept area, or mark where two pages meet without modifying the original photo.*

| Choose | To |
| --- | --- |
| **Turn left**, **Turn right** | Turn the page a quarter at a time |
| **Crop the edges** | Draw a box around the part to keep. What is cut off stays visible, greyed out |
| **Two pages side by side** | Read the photo as two pages. Drag the dashed line to **Where the two pages meet** |
| **Do the same for the 3 other photos** | Treat the whole folder alike. In a document of several images, **Do the same for pages** takes a range |
| **Do the same for the 2 other photos turned on their side** | Turn those alike and leave the ones that stand. Kalamu cannot tell a page that is upside down: look at them afterwards |
| **As photographed** | Put the page back as it was |

**Keep** saves your changes. The arrow keys move the box, and <kbd>Shift</kbd> with the arrow keys
changes its size.

Some files say which way up their page goes: a photo from a phone held sideways, or a TIFF that the
scanner marked as lying on its side. Kalamu turns those upright by itself. If the file is wrong, turn the
page yourself, and your choice is kept.

Kalamu cannot turn the pages of a PDF yet. When it says that some lie on their side, turn them in a PDF
editor and add the file again. A script written from top to bottom, such as older Chinese or Japanese, can
be taken for a page on its side: leave it as it is.

Kalamu remembers the preparation with the photo, not with the job, so a photo added again later is read
the same way. If you change the preparation of a page, only that page is read and paid for again. ALTO
and PAGE XML files place the text on the photo as you took it, and `provenance.json` lists what was
done to each page.

The pages of a PDF cannot be prepared yet, only images. For an open book scanned as a PDF, tick **Split
double pages** beside the file. From a terminal, `kalamu-cli` turns or splits
[every image of a folder](command-line-jobs.md#sideways-and-double-pages) at once.

## Reading only some pages

A file may hold far more than you need: one chapter of a book, the bibliography of a thesis. Press **Choose
pages…** on its row, and type the pages under **Pages to read**, as in `24-31, 60`. The others are neither
sent nor paid for. Leave the field empty to read them all.

Pages are counted from the start of the file, whatever number is printed on them. The button is there when the
task reads a file page by page: to extract its text, correct or translate it, make its table of contents, or
read a register or a [bibliography](references.md). An analysis that reads a document whole does not have it.

## Naming the pages of a document of photos

A folder of photographs can be one document. Under *How the images are read*, choose **Pages of one
document**: the images are put in the order of the numbers in their names, and you move a page with its
buttons or by dragging it.

Each page has a **Label**, for the name the volume itself gives it: *f. 12v*, *p. iii*, *plate 4*. Type
the first one and press the button beside it (*Number the pages after IMG_1.jpg from its label*).
Kalamu counts on from there: recto then verso for folios (*f. 12v*, *f. 13r*, *f. 13v*), or page
numbers, or Roman figures. Type over any label to change it.

The label then names the page everywhere: in the review (*Page 3 · f. 12v*), in the headings of the
text and Word files, in a `page_label` column of the spreadsheets, and in ALTO and PAGE XML. A page
without one keeps its number. Labels never cause a page to be read again.

## A volume from a digital library

Gallica, the Bodleian, the Internet Archive and many other libraries publish their digitised volumes in
a common form, IIIF. You can fetch one without downloading its pages one by one.

1. On the volume's page, look for its **IIIF manifest**, often a link beside the IIIF logo, and copy its
   address.
2. In New job, choose **Add from a digital library (IIIF)**, paste the address and press **Read the
   address**. A work in several volumes shows its volumes first: choose one.
3. Read the rights, as the library states them. You remain responsible for using the images within its
   terms.
4. Choose **All pages**, or **Pages** from one to another, and press **Fetch 12 pages** (the button
   gives the number).
5. Press **Add the 12 pages fetched**, and choose a folder for the results.

![A register of 1904 read from its manifest: the rights, the description offered, and the six pages to choose from](images/en/library.png)
*The rights, the description the library gives, and the pages to choose from, before anything is fetched.*

The pages become one document, named after the volume. They are fetched a few at a time, at about 3,000
pixels on their long side, and kept in Kalamu's data folder. If you press **Stop**, or close Kalamu, the
pages already fetched are kept, and fetching the volume again asks only for the rest. A page the library
refuses is listed with the reason. More than 300 pages wait until you tick a confirmation.

The library's own name for each page is shown greyed in its **Label** field. It is used only once you
press **Take the library’s labels** or type one, since many libraries label a whole run of pages alike.

The library sees your computer's address and which pages you fetch, as it does when you visit its site.
Kalamu fetches only from `https` addresses on the internet, never from your computer or your local
network, whatever a manifest names. `provenance.json` records the manifest's address and where each page
came from.
