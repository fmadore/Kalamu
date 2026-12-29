# A long text's passages are counted once, and the estimate is in three parts

**Date:** 29 December 2026
**Context:** the estimate of a job (`engine/estimate.rs`) was the engine's longest file, 770 lines, and
one function of it took 352. Comparing it with its replacement on requests drawn at random showed a
text of 40,000 characters in short paragraphs taking seconds to price, before as after. The estimate
was not the cause: every place in a frozen text is a number of characters, and each paragraph was
found by counting them from the text's first.

## Decisions

- **The place of one character in 256 is kept while a text is read** (`core/snapshot/spans.rs`), and a
  paragraph is counted from the nearest. A cited analysis reads every paragraph to number them, to
  know whether the text fits its model, and to find a quotation that is not where the model said:
  each time, the work grew as the square of the text.
- **A quotation is made ready once, and a paragraph that lacks its longest word is refused at once**
  (`forgiving::Quote`). Both were folded again, spaces and accents included, for each paragraph and
  each run of two, three and four. The word is one that folding leaves alone, and a text with a note's
  call, which may stand inside a word, is always folded.
- **The estimate is cut where its jobs part**: what a job's files give to read (`estimate/read.rs`), one
  set-up priced (`estimate/setup.rs`), and the total (`estimate.rs`).

| Measured | Before | After |
| --- | ---: | ---: |
| An interview's 800 paragraphs numbered | 48 ms | 0.4 ms |
| A quotation that interview does not hold | 675 ms | 0.6 ms |
| A book's 5,000 paragraphs numbered (1.1 million characters) | 2.5 s | 3 ms |
| A quotation that book does not hold | 32 s | 4 ms |

In a Linux container, a release build without link-time optimisation. An estimate numbers a text twice
for each set-up that quotes it.

## Consequences

- Nothing a researcher reads changes. The old search and the new one gave the same place, or none, for
  150,000 quotations of texts drawn at random, and the old estimate and the new one the same figures for
  6,500 requests. The two old copies were kept only for that.
- The interface still counts a quotation's place from the text's start, once for each quotation opened.
