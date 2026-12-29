# A translation looked at beside its original

**Date:** 29 December 2026
**Issue:** [#679](https://github.com/fmadore/Kalamu/issues/679)

## Context

A translation reads well whatever it lost. A paragraph left out, 1957 become 1975 or a glossary set aside
leaves no trace in the sentence, and a researcher finds it only by reading both texts from end to end. Kalamu
has both, and some of what differs can be told without understanding either.

A list of what may be wrong also misleads. If it holds too much, nobody reads it. If it is taken for a
certificate, what it cannot see goes unread.

## Decision

- **Four things are told**, from the two texts alone: paragraphs that nothing seems to translate; a number that
  the translating passage does not hold; a term of the glossary sent with the page whose translation is nowhere
  on it; a page much shorter or longer than is usual.
- **The passages are matched first**, in order, by their lengths and by the numbers and names both texts keep. A
  paragraph joined to the next, or cut in two, is still translated. A transcript's turns are matched like
  paragraphs, without their times and speakers.
- **What is usual comes from the pages themselves**: those one model translated of the same document, or of the
  job when it has too few, in the same alphabet. No table of languages is kept, so any pair of languages is
  looked at.
- **Numbers are compared as numbers**: 12 500, 12,500 and ١٢٥٠٠; 2.5万 and 25,000; the XIXe and the 19th century;
  22 h 30 and 10:30 p.m. Those below 13 are left alone, as often written in words. Where a translation lacks more
  than a quarter of its numbers in figures, it is in a language that writes them in words, and only a number that
  another one stands for is told.
- **A term counts as used once a word of the page comes near its translation**, inflected or not. What is told is
  a term that no word of the page comes near.
- **It asks for a reading and never judges.** The words are *to read again*, never *wrong*. The band says that
  what is not listed may still be wrong. The report gives a line to every page that could not be compared.
- **The researcher answers in place**: *It is right*, or a correction. What was found right is kept by the words
  of the passage and of its translation, so it is asked again once either changes. The model's answer and the
  corrections are left as they are. A page marked as reviewed has nothing left to read again.
- **It stands wherever a translation is checked**: over both texts in the review, on the job's page, in *To
  check*, in `kalamu-cli`, in a report to save. Translations made before are looked at too, as long as their
  original can still be read and has not changed.

The rules are in `core` (`translated`), pure and shared by both shells. The engine reads the texts again and
keeps in memory what it told, until Kalamu closes. Only what was found right is stored
(`accepted_doubts`), and it goes into project files with the reviews.

## What was measured

The settings were chosen on published translations made by people
([WMT24++](https://huggingface.co/datasets/google/wmt24pp),
[FLORES-200](https://github.com/facebookresearch/flores), whose sentences stood for paragraphs), then tried on
translations by models:

| Texts | Pages | Told wrongly | Seen when a paragraph is taken out |
| --- | --- | --- | --- |
| WMT24++, English into 54 languages | 4,590 | no paragraph, no length; numbers on 262 pages | 96.7% of 31,428 |
| WMT24++, 53 languages into French | 4,384 | 2 paragraphs, no length; numbers on 476 pages | 96.0% |
| WMT24++, 54 languages into English | 4,475 | no paragraph, no length; numbers on 320 pages | 96.2% |
| FLORES-200, French into Arabic and eight languages of Africa | 774 | 1 paragraph, no length; numbers on 106 pages | 93.1% |
| FLORES-200, Arabic, Hausa, Wolof, Yoruba and Dyula into French or English | 595 | no paragraph, no length; numbers on 30 pages | 94.4% |

- A number told is most often a distance or a sum converted, or a number written in words.
- Two paragraphs joined by the translation were taken for one left out on 1.2% of the pages from English. A
  setting that does it on 0.2% sees 85% of the paragraphs left out.
- Into Yoruba, numbers were told on 41 pages of 86, and into Dyula on 53, before the rule on numbers written in
  words: on 4 and on 1 since.
- Of 510 pages translated by three models into German and Spanish, 8 had paragraphs told, 9 a length and 16 a
  number. The paragraphs and lengths were nearly all faults of one model, which repeated or dropped text, and
  nearly all of the numbers deserved a look.
- Of 7,506 pages, two are past the lengths told: one published translation cut short, and one short page in
  Chinese.
- Ten thousand pages take 1.2 to 1.8 seconds the first time, and 0.2 to 0.5 when the list is opened again.

## Consequences

- The job database gains a table, `accepted_doubts`. An earlier Kalamu does not open a project file saved with
  it.
- *To check* lists more pages for a project with translations, those made before included.
- The rules carry a version (`CHECKS`), written in the report. Raise it when the same translation may be told
  something else.

## Limits

- What the meaning lost is not seen: a *not* left out, a name put for another, a sentence dropped inside a
  paragraph that stays about as long.
- A paragraph of fewer than 60 characters is not missed, nor one that a repeated passage of the same length
  stands for.
- The review time it saves was not measured. That takes researchers reading their own translations.
