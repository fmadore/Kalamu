# Reprints and reused passages

**Date:** 30 December 2026
**Issue:** [#672](https://github.com/fmadore/Kalamu/issues/672)

## Context

Six newspapers carry nearly the same account of an event: independent reports, one communiqué edited six
times, or a masthead? A search for a phrase finds a reprint only when the researcher guesses words that nobody
changed and no model misread. What they need is to give an article and see every document that shares a
substantial part of it, what each changed, and to keep what they conclude.

## Decision

- **One document asked about, not every pair.** *Reused passages*, a fifth way of searching a project, takes a
  document or some words of it and reads the others once each. A look at every pair of a collection at once is
  left for later, with the circulation timeline.
- **Local, and with no index of its own.** The search by words already keeps the corrected text of every
  result. Reading all of it takes a tenth of a second for five million words, so nothing more is prepared,
  stored or kept in step.
- **Found by runs of three words, then set side by side.** A document is looked at more closely only where
  three words in a row are the asked one's too. Runs with at most fifteen other words between them make a
  stretch, which ends where the words that differ outnumber those shared. Stretches that follow each other in
  both texts make one passage: a reprint with a paragraph cut is one, two articles that happen to stand in the
  same two issues are two. The words between are then compared by the aligner that grades quotations (#478).
- **Twenty-five words in common.** A passage holds one stretch of at least that many; the researcher can ask
  for ten to a hundred, the command line for eight. Accents, capitals, punctuation, early spellings and words
  cut at a line's end are not compared, but shown as each text has them. The tolerances stand above the list.
- **The most telling first.** Words that many documents share weigh less, so a newspaper's name on every issue
  comes after an article that two carry. Each passage says how many other documents have it too.
- **Four things to say**: likely reuse, boilerplate, unrelated, undecided, with a note. What was called
  boilerplate once is known again in other passages and listed last, never hidden.
- **Kalamu never says which came first, nor who took from whom.** The date is shown as it is recorded and
  orders nothing. The two texts are marked alike, since neither is the original.
- **A decision keeps both wordings.** It holds while both texts read the same there, to the letter. Once one
  is corrected or read by another model, the passage says that a text has changed and asks whether the
  decision still holds. It is kept with the project and travels in its file, and goes with either document.
- **One reading per document**, as for a concordance: the preferred one, or the only one. Another model's
  reading of the same page is never found as a reprint of it.
- **Dates narrow it**, and now a concordance and a check of quotations too. A document whose date cannot be
  read is then left out, and counted.

## What was measured

On 7,582 press articles from West Africa, 4.9 million words, most of them in French, read from scans: a public
collection, used for the trial alone. None of it is in the repository.

**Time and memory.** Prepared once in 10 to 13 s. A search then took 1.4 s or less for half of 190 articles,
2.3 s at the most, and 137 MB. For whole issues, 1,337 of them and 15.5 million words: prepared in 24 s, 4.2 s
for half of the searches, 5.7 s at the most, 150 MB.

**What is found**, for 190 articles taken at regular intervals. With 25 words, 42 share something with
another. All 101 passages listed among the first ten of each were read by eye:

| | Passages |
| --- | --- |
| Reused: a reprint, a communiqué, one article under two dates, a background paragraph used again | about 74 |
| Not reused: an official's titles, a law's or an institution's name, a council of ministers' formulas, a verse, an article of the constitution each quotes | about 27 |

33 of the 42 articles have a useful passage. Between 20 and 24 words, nearly all of what is added is titles
and formulas; from 25 to 29, about half is reuse; above 30, most of it. At 30 words 36 articles share
something, at 40 words 25.

**Known reprints.** 180 pairs of articles whose vocabulary is alike, found by another method, were looked for
from 164 of them:

| | Found |
| --- | --- |
| *Reused passages*, first in the list | 136 |
| Second to fifth | 30 |
| Missed | 14 |
| A phrase search of eight words: the title's | 14 |
| the first eight of the article | 64 |
| eight from its middle | 87 |
| either of the last two | 103 |

The fourteen missed are not reprints: wishes for the new year, prize draws and yearly reports, alike in
subject and written anew.

The longest find of the trial is an article of 1,767 words in a students' journal of 2007, taken up almost
whole by a weekly in 2008.

## Consequences

- **Whole issues of small periodicals crowd the list** with mastheads and standing notices, repeated in up to
  24 issues. Calling one *Boilerplate* moves it to the end for every document. Articles as documents of their
  own (#50) would help most.
- **A text misread in one of the two is found by what was read right.** With damage in every few words nothing
  is left in runs of three, and the pair is missed.
- **A translation is not a reprint.** *Text read* looks for shared words among translations, but two
  translations of one text differ too much to be found by their words. The search by meaning is for that.
- The command line has the same search, decisions and tables: `projects reuse`.
