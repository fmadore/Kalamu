# A page on its side

**Date:** 28 December 2026
**Issue:** [#607](https://github.com/fmadore/Kalamu/issues/607), a comment on it

## Context

A user found where a model's wrong words came from: pages scanned lying on their side. It wrote *windshield*
for *windscreen* and *Traveler* for *Traveller*, and read the same pages as printed once they stood. Such
mistakes look right, so nobody goes back to the scan. New job warned of double pages, low resolution and
blur, not of this.

## Decision

- **New job says which pages look turned on their side**, on the file's row: photographs with their checks
  against each other, PDFs and images of several pages in a look of their own, drawn small. It runs on this
  computer, after the files are added, and never holds up Start. A task that reads a PDF's text and not its
  pages (correction, translation) is not told.
- **It is a warning, never a turn.** Turning by itself was left out before
  ([decision](2026-12-25-every-page-turned-from-the-command-line.md)), and stays so: a wrong guess would turn
  a page that stands. The row names what turns it: *Turn or crop…* for an image, a PDF editor for a PDF,
  whose pages Kalamu cannot turn yet. From one photograph on its side, the dialog offers the same turn for
  *the others on their side*, leaving those that stand.
- **How it is told** (`media`'s `photos/lines.rs`). Lines of writing make a page's ink rise and fall evenly
  from line to line, and hardly at all along them. Each square of the page is averaged both ways, ruled lines
  taken away first, and two things are compared: how much the average varies, and how regularly it comes back.
  The first alone took tables of figures for pages on their side, since their columns vary as much as their
  rows; the second tells them apart.
- **Unsure says nothing.** A page is named only past a threshold on both sides of which 980 pictures from
  public collections were tried (among them cBAD 2019 and cTDaR 2019, Zenodo records 3568023 and 3239032): 536
  to settle it, 444 to check it.

  | Pages | On their side, found | Standing, wrongly named |
  | --- | --- | --- |
  | Newspapers and books | 98 to 100% | none |
  | Typescripts | 100% | none |
  | Arabic manuscripts | 90% | none |
  | Archival tables | 73 to 85% | none |
  | Letters and manuscripts in Latin script | 75% | none |
  | Tables of figures | 33 to 45% | none |
  | Objects and press photographs, with no text | | 2 of 980 (a stick, a skating scene) |

  Two pages that do lie on their side were found among those believed to stand: a table printed across a
  page, and an address written down a letter's margin.
- **At most 600 pages are looked at for a batch of files**, an equal share of each, spread through it; the row
  then says how many. A page takes about a tenth of a second.

## What it does not see

- **To which side a page was turned, or a page upside down.** Its lines run the same way. The dialog says to
  look at the photographs turned together.
- **That a page is written from top to bottom.** Of 36 pages of Chinese woodblock print (record 14452717), 9
  were named though they stand, and nothing measured tells them from Latin print on its side. So the warning
  says *unless it is written that way*.

## Consequences

- `WarningKind::Sideways` carries the pages, and `kalamu-cli` names them with what turns them.
- A PDF's pages turned in Kalamu, on the roadmap, would give PDFs the button images have.
