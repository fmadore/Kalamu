# Reading a corpus: words in context, quotations and a timeline

**Date:** 23 December 2026
**Issues:** [#479](https://github.com/fmadore/Kalamu/issues/479),
[#478](https://github.com/fmadore/Kalamu/issues/478),
[#482](https://github.com/fmadore/Kalamu/issues/482)

## Context

The project search finds passages. Researchers also ask how a word is used and how often, whether
what they quote is what the source says, and where their collection is thin. All three read every
text of a project, or its dates, and need no model. They were designed together, so that they share
what they read and how.

The architecture was reviewed before they were written. The rules they needed did not exist in one
place: a date was a string wherever it appeared, and which of a document's results is its text was
decided inside `projects`.

## Decision

**What is shared, in `core`.**

- `dated` reads a description's date into the days it may cover, its precision and whether it is
  uncertain. French and English, figures and words, decades, centuries, ranges, and German and
  Arabic month names. It returns *undated*, *not read* or the date: never a guess. A date in a
  calendar it does not convert, such as Hijri, is *not read*. `3/5/1957` could be May or March:
  only the year is kept.
- `tied` says which result is a document's text. `projects` had the rule; `search` now needs it.

**One reading per document.** The word search lists every reading, which is right for finding and
wrong for counting. Here each document counts once: its preferred reading, or its only one. A
document with several and none preferred is left out and named, rather than chosen for the
researcher.

**Words in context, in `search`.** Exact by default, accents included, since *ou* and *où* differ
and a rate must mean something; the word search stays tolerant. The index finds the pages worth
reading, and the words are then matched on the text itself. Early print spellings cannot use the
index, so every page is read. A rate is per 10,000 words, and a chart shows only documents whose
date falls in one bar. The words beside it are compared with the other words of the same pages, not
of the whole project, which would need a count of every word kept up to date.

**Quotations, in `search`.** The issue proposed finding each quotation through the index, a piece at
a time. A misread word every few words defeats that, and Kalamu's sources are full of them. Instead
all the texts are read once for all the quotations together: pages are ranked by the words and pairs
of words they share with each, and only the ten closest are aligned word by word. The last eighty
words of the page before are read with each page, so a quotation over two pages is found.

- *Exact* means every word in order. Capitals, punctuation, spaces and a hyphen at a line's end are
  not compared. Accents are, and a word joined or split (*porte-parole* and *porteparole*) is the same
  word.
- A cited page is compared with the page found. A scan's pages rarely carry the printed numbers, so
  when most of a document's quotations are off by the same number the numbering is said to differ, and
  a page alone in its document is only *to check*.
- The draft is read, never written and never stored. Its report is written in English, as the other
  tables' headings are.

**The timeline, in `projects`.** The issue asked for one line per group. Bars in one plot per group,
on the same years and the same scale, are used instead: up to five overlapping lines over sparse
years would be told apart by colour alone, and a year without documents would look like a value
between its neighbours. It is drawn in HTML, with no charting library: each bar is a button, reached
by keyboard and read aloud, and its documents are listed. A bar is counted only when the whole date
falls in it; the rest are drawn as ranges or listed.

**One new dependency**, `quick-xml` (MIT), in `media`, to read a Word file's XML. Other versions of it
were already in the lock file. `zip`, already used by `export`, opens the file.

## Measured

A synthetic project of 1,000 documents and 100,000 pages of about 1,500 characters, on Linux x86-64
with 4 threads (`cargo test -p kalamu-search --release -- --ignored --nocapture concordance_scale`):

| | |
| --- | --- |
| The index prepared, once | 27 s |
| A word on every page, 100,000 occurrences | 8.6 s |
| A word found nowhere | 0.6 s |
| Early print spellings, every page read | about 5 s |
| A draft of 100 quotations, one word changed in each: all found, all *close* | 25 s |

The corpus is made of some thirty words, so every page shares words with every quotation: a real
one leaves fewer candidates.

## Consequences

- The word search's index is made again at the first search after the update (its version went up):
  it now keeps what lets the texts be read in order.
- `core` gained four small modules. None does I/O, and each is used by at least two crates.
- `concordance.rs` and `quotations.rs` passed 500 lines and were split: what they count and find,
  and the tables they give.
- Left for later: `.odt` drafts, quotations an author translated, the dates of records' rows, Hijri
  dates converted, and a corpus's keywords.
