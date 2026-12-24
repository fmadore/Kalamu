---
title: Prepare your files
lede: Straighten and crop your photographs, name the folios, or fetch a digitised volume from a library, all before any page is read or paid for.
description: Turn, crop and split photographs of documents, set duplicates aside, name folios, and fetch a digitised volume from a library through its IIIF manifest.
---

[Français](fr/prepare-files.md)

## Turning or cropping a photo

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

## Naming the pages of a document of photos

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

## A volume from a digital library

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

For photographs, Kalamu also compares images locally and flags when two look like duplicate
shots of the same page, or when one appears blurred. It displays them side by side and suggests
the sharper image; nothing is excluded unless you choose it, and the file stays untouched on
disk. If you exclude a photo by mistake, click **Undo** in the confirmation banner or press
<kbd>Ctrl</kbd> <kbd>Z</kbd> (<kbd>⌘</kbd> <kbd>Z</kbd> on a Mac) while the banner is visible
(hovering over it keeps it open). Every banner with **Undo** works the same way.

![Two photographs that look like the same page, side by side, with the choice of which to keep](images/en/photos-twice.png)
*The same page photographed twice: Kalamu shows both and lets you keep one, or both.*
