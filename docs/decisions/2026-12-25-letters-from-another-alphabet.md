# Letters from another alphabet

**Date:** 25 December 2026
**Issue:** [#607](https://github.com/fmadore/Kalamu/issues/607), a comment on it

## Context

A researcher read a Yoruba dictionary with Soma-1X Lite and found letters of other alphabets among its
words: *dálare* written `dáлары`, whose last four letters are Cyrillic, an Arabic `۲` for the page number,
a few Chinese characters. Qwen wrote the Romanian `ș`, with a comma, for the `ṣ` of Yoruba, ten times in six
pages. The eye passes over them, no search finds the word, and Kalamu said nothing.

## Decision

- **The page names the words, by alphabet**, in the review and in `kalamu-cli`, for a text read, a
  transcript or a correction. Nothing is changed: only the source says which letter stands there.
- **It is worked out from the stored text whenever the page is shown**, never kept with the answer. So it
  covers what was read before, follows each correction, and is gone once the page is marked as reviewed.
- **The job's languages say which letters to expect.** Latin is at home on any page. With the language
  detected, only the words that mix alphabets that look alike (Latin, Greek, Cyrillic) are named, since
  no language does that.
- **`ș` and `ț` count as another alphabet's**, though they are Latin: only Romanian has them, and they look
  like the `ṣ` and `ṭ` of Yoruba and of Arabic in transliteration.
- **What a page may well hold is not named**: an alphabet with a fifth of the page's letters, three words
  running in another one (most often a quotation), the Greek letters of measures and of phonetic writing
  (`kΩ`, `θæŋk`), a Roman numeral with its Russian ending (`XIXв`), the signs of a transliteration. A
  warning that is often wrong is soon not read.

## Not chosen

- **Putting the right letter back**: a guess, and an AI's answer is never changed.
- **The other letters of the same alphabet that the language does not use**, such as an `ö` or a Turkish `ş`
  in Yoruba: names and borrowed words are full of them.
- **Checking that a page is in the languages chosen**: a dictionary, a quotation and a name are not.
- **Listing these pages in *To check***, or on the job's page: the other warnings about an answer are not
  there either ([#466](https://github.com/fmadore/Kalamu/issues/466)).

## Consequences

- One rule in `core` (`alphabets`). `media` asks it too which letters a PDF's text layer holds, in place of
  a short list of its own. Which letter is of which alphabet comes from Unicode, through the
  `unicode-script` crate.
- A language added to the catalogue needs its alphabets there. A test fails without them.
