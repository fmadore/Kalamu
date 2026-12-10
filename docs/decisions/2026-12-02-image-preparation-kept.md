# 2026-12-02 · A photograph's preparation, kept with it

## Context

Photographs taken in a reading room are not scans: a page comes out sideways, with the table, a
hand or a ruler around it, and a book photographed open puts two pages in one picture with the
fold rarely in the middle. What Kalamu had for them
([#53](https://github.com/fmadore/Kalamu/issues/53)):

- **A spread split in the middle.** `SourceFile::split_spreads`, ticked in New job under the
  double-page warning, cuts every page of the file wider than 1.25 times its height into two
  halves at its exact middle (`ImageSource::upright`). The choice is the whole file's, and it
  enters every piece's cache key as the fix `split_spreads`.
- **The file's own orientation.** An image is turned upright by its EXIF orientation before it
  is read, and sent decoded so every reader sees it so.
- **The review's turn, for the eyes only.** *Turn left* and *Turn right* in the review's zoom
  bar turn the scan on screen, remembered on this computer per source
  (`kalamu.review.rotation`). Nothing is sent turned: the model has already read the page as
  it was.

Nothing crops, nothing turns what is sent, and nothing is kept between jobs: the same folder
added to the next job is split, or not, from scratch. The reference projects do not prepare
photographs either; the one thing they do, splitting a two-up page by its crop box, Kalamu
already does for a PDF.

## Decision

### What a preparation is

A preparation (`kalamu_core::prepared::Preparation`) is what is done to one page of a
photograph before it is read, in this order, each step optional:

1. **The file as photographed**: decoded and turned upright by its EXIF orientation, as before.
   Everything below is measured on this picture.
2. **Turned** by quarter turns clockwise (`turns`, 0 to 3).
3. **Cropped** to the part kept (`crop`), given as `[left, top, right, bottom]` of the page *once
   turned*.
4. **Split** in two at the fold (`fold`), given as a share of the kept part's width: the left
   half from its left edge to the fold, the right half from the fold to its right edge.
5. Made smaller when its longest side passes 7,680 pixels, as before.

Positions are whole numbers of ten-thousandths (0 to 10,000), not floating-point fractions, so
a preparation compares, hashes and serialises exactly, and saving it twice changes nothing. A
crop keeps at least a tenth of the page each way, and a fold stands between 5% and 95% of the
kept width: anything else is refused (`PreparationError`), never clamped, so what the
researcher saw is what is kept.

A preparation is explicit about the fold. A page with a preparation is split exactly when its
`fold` says so, whatever the file's *Split double pages*; a page without one follows that
choice as before (split at its middle when it is a spread). So a fold-out map can be kept
whole in a file whose other pages are split, and a spread the 1.25 test misses (a book
photographed with a wide margin of table, which the crop removes) can be split.

### Kept with the photograph, frozen into the job

- **Saved by the photograph's content, not its name or place.** A table of the job database,
  `page_preparations (sha256, frame, data, updated_at)`, keyed by the file's SHA-256 and the
  page of the file (a multi-page TIFF's frame, 1 for a photograph): the page's identity, the
  same one a document of pages (#52) already reads a page under (`SourceFile::cache_identity`).
  The same photograph added again, alone or in a document, moved, renamed or copied, finds its
  preparation; an edited photograph is another file and has none. Saving *As photographed*
  deletes the row. Migration 30, after the dictionary's replacements (#214).
- **The job freezes what is saved.** `Engine::create_job` reads the saved preparations of every
  image source's pages and writes them into the job's own `SourceFile::prepared`
  (`Vec<PreparedPage>`, each with its page's SHA-256 and frame), whatever the interface sent:
  the store is the one truth, as `settle_pages` is for a document's order. The job's row keeps
  them as JSON, so an older job reads with none and nothing migrates. A job's pieces, review,
  thumbnails, regions read again and exports all follow the job's frozen preparation, so a
  preparation changed after a job ran changes the next job, never one already read, and the
  boxes stored on its pages stay where they were drawn.
- **New job shows them.** Inspecting an image (`Engine::inspect`) and making a document of
  images (`Engine::image_document`) attach the saved preparations, so the file's row can say
  how many of its pages are prepared and the estimate counts a page split by its preparation.
- **Only images, for now.** A PDF's page is sent as a PDF page, which a crop and a turn would
  have to rewrite; `create_job` freezes nothing for a PDF and `media` ignores preparations on
  one. See *What is left*.

### The cache: a changed page is another piece, an unchanged one is not

- **Only a prepared page's key changes.** When the engine records a piece of a page that has a
  preparation, the piece's fixes gain one more entry, `prepared:1:t<turns>:c<l>,<t>,<r>,<b>:f<fold>`
  (`Preparation::fix`, version 1 first, so a later change to how a preparation is applied makes
  new keys rather than reusing old answers). A page with no preparation gets nothing added:
  its key is exactly what it was before this change, so everything already read stays in the
  cache, and preparing page 3 of a 40-page document reads page 3 again and costs nothing for
  the 39 others. The fix is per piece, unlike `split_spreads`, which stays the whole file's
  fix as before so no stored key moves.
- **The same preparation is the same key.** A preparation saved again unchanged, or found
  again on the same photograph in another job or another document, makes the same fix, so the
  page comes from the cache. *As photographed* removes the fix, so the page's earlier answer is
  found again.
- **Provenance says what was done.** `provenance.json` gains `prepared`: each prepared page
  read, by its number in the document, with the file's name and SHA-256, the page of the file,
  and the preparation (turns, crop and fold). `preprocessing` lists `prepared_pages` when one
  was. A result can be traced to exactly what was sent.

### Coordinates

- **What the engines read is what the review shows.** The review's preview, its thumbnails and
  *Read this region again…* are made by `media` from the job's source (`piece_preview`,
  `piece_thumbnail`, `prepare_region`), which now applies the job's preparation. A region's
  fractions are therefore of the piece as read (the page turned, cropped and halved) and
  nothing in the review changes. The review's own *Turn* stays the reader's, laid over the
  prepared page and never saved with it.
- **Exports put regions back on the photograph.** ALTO and PAGE XML measure a page in the
  pixels of its image file turned upright by its EXIF orientation. `TextRegion::onto_photograph`
  (which replaces `onto_whole_page`) takes a region from the piece back through the fold, the
  crop and the turn, in that reverse order, to fractions of the photograph; a page with no
  preparation is put back as before (a half from the middle). Each box's corners are carried
  through, so a box turned a quarter is still a box. The searchable PDF is written for PDFs
  only, which have no preparation yet.

### Originals are never modified

`media` only reads the photograph, decodes it and works on the decoded picture in memory; what
it sends is a new PNG or JPEG. The preparation lives in the job database and the job's row,
never in the file, its metadata or a copy beside it. *As photographed* always gives the page
back exactly as before.

### In the interface: one control, nothing new on the way

- A researcher who never prepares a page sees one small button more on an image's row in New
  job, *Turn or crop…*, and nothing else changes: the same checks, the same steps, the same
  keys.
- The button opens a dialog with the page drawn as photographed and what will be sent marked
  on it: *Turn left*, *Turn right*, *Crop the edges* (a box over the page, the part cut off
  dimmed but still shown, so nothing is removed unseen), and *Two pages side by side* with
  *Where the two pages meet* (a slider, and the fold drawn as a line). *As photographed* puts
  the page back; *Cancel* and Escape leave without saving; *Keep* saves. A document's pages
  are turned with *Previous page* and *Next page*, each page kept separately. After *Keep*, a
  message offers *Undo*.
- Keyboard alone: every control is a button, a checkbox or a slider; the crop box takes the
  focus, the arrows move it, Shift and the arrows resize it (the steps of the review's drawn
  regions, `regionBox.ts`). In forced colours the box and the fold are drawn in the system's
  colours, the dimmed part with a hatch rather than a shade alone.
- The row then says how many pages are prepared (*2 pages turned or cropped*).

## Consequences

- A photograph prepared once is read the same way in every later job, without being asked
  again, and a changed preparation reads only the pages it changed.
- The job database gains one small table and one migration (`CREATE TABLE IF NOT EXISTS`); a
  database written by this version and opened by an older one ignores the table, and an older
  job keeps reading as it did. The store's tests that wind a database back to an earlier schema
  now name the migration they wind back to (`migrations::before`) rather than counting from the
  last, so a migration added after theirs does not break them.
- `SourceFile` and `Provenance` gain one optional field each; both are left out when empty, so
  every job, golden file and `provenance.json` without a preparation is byte for byte as
  before.
- The preparation is the job's, frozen, as its prompt and model are: to read a page with a new
  preparation, the researcher starts a new job, which costs only the pages changed.

## What is left

- **PDF pages**: a preparation for a scanned PDF's page (turn and crop the page box when it is
  sent as a PDF, apply them to the drawing when it is sent as an image), with the searchable
  PDF's text put back through it.
- **Several pages at once**: done on 10 December (see the amendment below); left, moving a
  fold from the review.
- **Straightening** by a small angle (manual first), then automatic crop and deskew, measured
  on real photographs before either is offered by default.
- **The project file** carries the preparations of its documents' photographs, so a project
  opened on another computer reads them the same way.
- **Evaluation on real material**: the issue's acceptance asks for French diacritics,
  Arabic-script margins, stamps and handwritten notes near a crop's edge, odd widths and
  off-centre folds read by real models. This increment is tested with generated pictures only.
- The input checks (double page, resolution) still look at the photograph as photographed,
  not as prepared.

## Amendment, 10 December 2026: several pages at once

A folder from a reading room is usually photographed the same way throughout: every page
sideways, or the same strip of table along one edge. Preparing it page by page meant opening
each photo's dialog in turn.

- **The other photos of the list.** *Do the same for the N other photos*, under the page shown,
  gives its preparation to every page of every other image in New job's list that can be
  prepared, whether the list reads them as separate documents or as the pages of one (*Pages of
  one document* keeps one row a photo, so a folder never opens as one source). A crop is kept in
  fractions of the page, so photos of other sizes are cropped alike, not by the same pixels.
- **A range of a document's pages.** For a source of several pages (a multi-page TIFF, a
  document of images), *Do the same for pages … to …* gives the page shown's preparation to
  that range, the pages never opened included; it wins over a change made to a page within it,
  and pages outside it keep their own.
- **The page shown as photographed** is given as nothing: the pages chosen are read as
  photographed, each following its file's *Split double pages*, rather than all split at the
  middle because the page shown was a spread.
- **One call a source, checked before anything is kept.** `Engine::save_preparations` (command
  `save_preparations`, in place of `save_preparation`) takes a source's changes, checks every
  one before keeping any, and gives back what each page had before. *Keep* calls it once for
  the source shown and once for each other photo; should one fail, what the earlier calls kept
  is put back, so nothing is half prepared. *Undo* saves what each call gave back, which puts
  back a preparation a page had of its own.
- **Nothing else moves.** The table, the cache key and the job's frozen preparation are as
  before: a page given a preparation by the range is a page prepared like any other, and only
  the pages whose preparation changed are read again.

