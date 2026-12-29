# The text a PDF carries

**Date:** 28 December 2026

## Context

*Correct existing text* and *Translate a text* send a model the text layer of a PDF. Kalamu took the letters
in the order the file writes them, which goes wrong in two ways, mostly without a word of warning:

- many files write no space between two words and only place them apart. The newspaper of 1911 given with the
  app as an example arrived with not one space on its page;
- many programs write Arabic from the left, as it is seen. In the seven PDFs with Arabic it was tried on, most
  words came from their last letter.

A model was then paid to repair what the page says well, or to translate nonsense.

## Decision

- **The letters are read from where they stand on the page.** hayro, which already draws Kalamu's pages, hands
  over each letter with its place (`media`'s `pdf/letters.rs`): it knows what each font calls its characters
  and how wide they are, and finds the hidden text of a scan made searchable too. `pdf/lines.rs` makes lines
  of them. A gap wider than those between the line's own letters is a space, so that a title set in spaced
  letters keeps its words. No new dependency.
- **Arabic and Hebrew are put back in the order they are read** by `core`'s `direction` (`as_read`), the way
  back from what it does for the files Kalamu writes, with their numbers, their Latin names and their
  brackets. Where the words then begin with letters that only end one (`ة`, `ى`, `ם`), the file had them in
  order already, and is believed.
- **The text a file gives for a part of its page is taken** (`ActualText`), letters joined in one shape are
  taken apart (`ﬁ`), an accent drawn beside its letter joins it, and a letter that the file leaves without a
  name is `�`, never dropped.
- **Each half of a double page has its own text**, where both had the whole page's. So has a page that shows
  one part of a sheet: none, when that part is blank.
- **A job made before goes on as it began**, as for Word files: its corrections are places in the text it was
  given, and its answers stay paid. A new job records how it reads (`pdf_by_place` with its source,
  `pdf_text_by_place` in the preprocessing of `provenance.json`) and has it in the key its answers are kept
  under, but only when the model is sent the text: what a model answered from the pages themselves is not paid
  twice. An item of a table of contents, cut from a PDF for a new job, is read as the PDF is.
- **What Kalamu looks for in a PDF reads the same text**: New job's warnings, the pages of small print, the
  pages of a bibliography.
- **New job names the pages that still cannot be read.** It looked for characters no text has, and a font that
  names the wrong letters gives good ones. It now looks at how words are made too (`text_quality/words.rs`):
  letters that only end a word standing inside many of them, one word in ten that begins with a vowel sign or
  holds a code of no character, and a fifth of the page's letters in words of more than 30.
- **It judges every script by the same rules.** It knew the marks and signs of a few from a list kept by hand,
  and took what stands between two spaces for a word, so that it called most pages in Chinese, Japanese,
  Tibetan or Telugu unreadable. It now has them from Unicode (`unicode-script`, which `core` already uses),
  parts two words at a script's own signs (`፡`, `་`, `。`), and takes what stands between two spaces in Chinese
  or Thai for a part of a sentence. A row of dots, as in a table of contents, is one sign.

## What it was tried on

- Fourteen texts whose words are known, in Arabic with and without its vowels, Persian, Hebrew, Hindi,
  Japanese across and down the page, French, and languages mixed in one line, each made a PDF by Chromium and
  by LibreOffice: every word is right in the 28 files. `pdftotext`, the usual tool, gets from none to all of
  them.
- 27 public PDFs from Zenodo and the examples given with the app. No page lost any of its text. In Latin
  letters, 98 to 100 % of the words `pdftotext` finds are there, but for the 1911 page (93 %, 4 % before),
  whose own machine reading is noisy, and for an article whose words `pdftotext` gives twice. In Arabic, more
  words are ones a dictionary knows than with `pdftotext` in each of the five files whose fonts say what they
  show (75 to 94 %, against 58 to 87 %).
- It takes no longer than before: 40 pages in half a second, in a build made for tests.
- A correction begun by Kalamu 2.3.0 and stopped part-way, once by a crash in French, once by a pause in
  Arabic, then taken up by this version: no page done was sent again, and the others were sent as 2.3.0 read
  them.
- New job's check, on text that reads well: no page is named of the Universal Declaration of Human Rights in
  532 versions, where 213 of 3,938 were, nor of the Quran; three are of 3,455 pages of encyclopedia articles in
  52 languages, all with code in them, where 918 were.
- The same check on 214 more PDFs from Zenodo, in 21 languages from Amharic to Telugu: 176 of their 1,399 first
  pages are named, where 610 were. Letters are lost or wrong in all but six of them, which hold code, formulas
  or links. On the first 40 pages of eleven of the 27 files above, the new signs name 64, all in the two theses
  below.

## Consequences

- A font that names the wrong letters cannot be read this way: two theses of the 27 give 5 and 12 % of known
  words. New job says so, and *Extract text* reads their pages. It cannot say so when the wrong letters still
  make words that could be, as in a few files in Telugu, Malayalam and Bengali.
- Lines come in the order the file writes them, as before: columns are not put in order here.
- hayro cannot read a few fonts, of old kinds or badly described. It shows some of their words, and may show
  them in the wrong letters. Such a page is read as before, unless that has no letter more. New job names it
  when its lines are run together or its Arabic is back to front, not when words are joined by twos and threes.
  None of the 791 pages of fourteen of these files needed it.
- A project file holding a new job made from a PDF opens only in this version or a later one, which an older
  Kalamu says.
