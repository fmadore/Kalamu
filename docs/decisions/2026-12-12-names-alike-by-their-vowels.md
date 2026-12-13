# 2026-12-12 · Names alike by their vowels, and shortened forenames

## Context

In a field too long for one request, the dictionary sends rows far apart in the alphabet again
together when they share a key ([decision](2026-11-18-gemini-file-batches-set-aside-far-apart-names-resume.md)).
The keys compared words by a sound tolerant of transliteration, but that sound keeps vowels
apart, so `Muhammad Bello` (`MUAMAT`) and `Mohamed Bello` (`MUAMIT`) met only by a word alone,
which a common surname makes worthless in a large field. Transliterations of Arabic names into
French and West African spellings differ mostly in their vowels (`Fatoumata`, `Fatimata`;
`Bakary Coulibaly`, `Boukary Kouloubali`) and in `th` written `s` (`Othman`, `Ousmane`).
A triage of #48 also said that nothing brought `A. Traoré` to `Amadou Traoré`, nor `Mamadou`
to `Mamadu`: both already met (a word with initials; one sound). What did not was a forename
shortened with a full stop (`Moh. Traoré`) and an initial a transliteration changes (`O.` for
`Umaru`).

## Decision

- **One vowel left open.** For a word of three consonants or more, its sound key is also given
  with each run of vowels replaced by `*`, one at a time (`MUAM*T`). The whole name and a word
  with initials are keyed again with at most one vowel open in each such word, every
  combination up to 64 keys a form, past that one word at a time. Shorter words never open a
  vowel: `Koné` and `Kane`, `Sow` and `Sy`, `Traoré` and `Touré` differ by little else. Two
  vowels of one word never open together, so `Konaté` and `Kanouté` stay apart. The name
  written as one word opens none, which would open a short word's (`Aminata Sow`, `Aminata Sy`).
- **`th` as `s`** inside a word, tried as `kh` as `k` already is; `Thierno` keeps its `th`.
- **Shortened forenames.** A word of two or three letters before a full stop, followed by
  another word or after a comma, counts as its initial (`Moh. Traoré`, `Traoré, Abd.`); a last
  word's full stop (`Amadou Ba.`) and a title's (`Dr.`) do not.
- **Initials transliterations exchange** are taken alike: `o`, `u` and `w`; `e` and `i`; `c`,
  `k` and `q`. `y` stays itself (`Yacouba`, `Ibrahim`).
- Nothing else changes: a key more than ten rows hold makes no group, pairs kept apart are
  never sent together, and the extra rows stay bounded by the field's own.

## Measured

On a list of 91 names written into the tests (`tests/alike_list.rs`: Muslim West African names
in several transliterations, French names, places, organisations, and names that only look
alike), with 48 true pairs:

| | true | possible | false |
| --- | --- | --- | --- |
| Name keys, before | 29 | 1 | 0 |
| Name keys, after | 40 | 1 | 0 |
| With a word alone, before | 46 | 16 | 37 |
| With a word alone, after | 48 | 16 | 41 |

The name keys (the whole name, a word with initials) are what still works in a large field,
where common words pass the cap; a word alone counts only where few rows hold it. The four
new false pairs by a word alone are `Usman dan Fodio` and `Ousmane Sembène` and the like:
people who share a forename. `Moussa Traoré` and `Moussa Touré`, `Seydou Koné` and `Seydou
Kane`, `Aminata Sow` and `Aminata Sy`, `Karim` and `Karima Diallo`, `Lamine Konaté` and
`Lamine Kanouté` meet by no name key. On the generated field of 414 rows the extra rows rose
from 221 to 229.

## Consequences

- A field too long for one request sends slightly different extra groups, so their cached
  answers from earlier releases are not found again; a field that fits one request is sent
  byte for byte as before.
- Left: a final vowel added (`Ibrahim`, `Ibrahima`; `Ahmad`, `Ahmadou`; `Muhammad`,
  `Mouhammadou`), which would also bring `Karim` to `Karima`; the vowels of words of two
  consonants (`Ahmed`, `Ahmad`); German `ch` read as `kh`; other scripts. What a model makes
  of these groups, only a live run shows.
