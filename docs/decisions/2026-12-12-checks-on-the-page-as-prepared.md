# 2026-12-12 · The input checks look at the page as prepared

## Context

New job's checks on an image (`media::checks`) measured the photograph as it was taken: a book
photographed open was warned as two pages side by side, and its resolution taken from its long
side, even after the researcher split it at its fold with *Turn or crop…* (#53). The interface
hid the double-page warning on any prepared page, which also hid it where it still held (a page
turned or cropped into a wide one), and nothing warned of a crop that kept too few pixels. The
checks ran only when a file was inspected, so a preparation kept afterwards never changed them
([decision on preparations](2026-12-02-image-preparation-kept.md), *What is left*).

## Decision

- **Measured as it will be read, without decoding.** `ImageSource::read_sizes` works out each
  piece a page is read as (one, or the two halves of a fold), turned and cropped, from the
  page's size and its preparation, with the same arithmetic `upright` cuts the picture with
  (`region::pixel_box`, `fold_at`). The checks still read only the image's header: nothing is
  decoded, once or twice.
- **A spread.** A page without a preparation is checked as before (its file's *Split double
  pages* decides). A prepared page is a spread only when it is still read as one wide page: no
  fold, not kept whole on purpose, and wider than 1.25 times its height as turned and cropped.
- **The resolution** is taken from the long side of each piece read, a half of a fold being a
  page: a crop that keeps too few pixels is warned about as the low resolution it leaves.
- **Made again when a preparation changes.** `Engine::source_warnings` (command
  `source_warnings`) reads the source's preparations from the database, never the interface's,
  and checks again; New job calls it for each source whose preparations *Keep* or *Undo*
  changed. Inspection and the document of images already attached the saved preparations, so
  their checks follow them too.
- **The fix follows what was done.** On pages turned or cropped, the double-page warning says
  to tick *Two pages side by side* in *Turn or crop…* and offers no *Split double pages*, which a
  prepared page does not follow; the low-resolution warning says to crop less or photograph
  closer, not to rescan. The interface tells the two apart by the pages' preparations it
  already holds; the warnings themselves are unchanged in shape, so nothing stored or exported
  changes.

## Consequences

- A PDF's pages are checked as before: they cannot be prepared yet.
- A page without a preparation in a file split by *Split double pages* is still measured whole
  for its resolution, as before this change.
- No schema change, no new stored record.
