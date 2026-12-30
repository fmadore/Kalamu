# 2026-12-30 · Names that sound alike, and few of them at a time for a small model

## Context

Since the December checkpoint ([decision](2026-12-30-architecture-checkpoint.md)) a dictionary field's merges can be
asked of a model on this computer. It was tried with Gemma 4 E4B on a field of 1,200 invented names: people of West
Africa in several transliterations, with surnames many of them share. Kalamu sent as many rows as the model reads,
363 in one request.

| Rows in a request | Pairs that are one person | Pairs the model said | Of them right |
| --- | --- | --- | --- |
| 363 | 102 | 13 | 5 |
| 80 | 15 | 49 | 8 |
| 40 (four requests) | 17 | 49 | 10 |

At forty rows, 6 of the 7 pairs it called *certain* or *likely* were right, and 4 of the 42 it called *possible*: the
others share a surname or a forename and nothing else. A stricter wording of the prompt did no better.

*Possible variants*, which costs nothing and sends nothing, tied only names written alike once capitals, accents,
punctuation and word order are set aside: `Aboubacar Cissé` and `Aboubakar Cissé` were not.

## Decision

- **Names of several words that sound alike are possibly the same.** Two rows are also tied when their forms share a key
  of the whole name, in any order, as the extra groups sent to a model already compare them
  ([decision](2026-12-12-names-alike-by-their-vowels.md)). Titles, particles, initials and figures do not count as words.
- **One word is never enough**, nor a surname with an initial or a title: `Cuba` and `Kouba`, `I. Sanou` and `E. Sanou`,
  `Imam Traoré` and `El Hadj Traoré` sound alike and are not one.
- **Figures are compared as written.** A name with its dates goes with the same name without any, never with other dates'.
- **A model that reads little is asked about few rows**, about eighty at a time (33,000 tokens or fewer read at once: the
  models of this computer, and a small one of the researcher's own server). It takes more requests, which cost time
  and no money. The prompt stays as it was.
- The guide says to start with *Possible variants*, and what to expect of a small model's *Possible*.

## Measured

On the invented names, *Possible variants* now ties 472 pairs instead of 315, all right, of the 712 there are. On three
lists of a public collection's catalogue: 25 more pairs among 2,632 authors and 33 among 4,240 subjects, one of them
wrong (*Forces armées nigériennes*, *Forces armées nigérianes*) and a few that only a researcher can tell (*Mamadou
Zongo*, *Mamady Zango*); none among 1,541 places, nearly all of one word. The dictionary of the 4,240 subjects opens in
144 ms.

## Consequences

- Nothing is merged by it: the pair is shown, and *Keep apart* settles it.
- A field asked of a model on this computer before is cut otherwise, so its answers are not found in the cache.
