# Omnilingual ASR for African speech

**Date:** 29 December 2026

## Context

The maintainer asked for a model that understands African speech, and named Sunbird AI's Sunflower Gemma 4.
None of the offline engines did: Whisper Large v3 had 88% of the words wrong in Hausa and 97% in Wolof, and
none lists the languages of much West African fieldwork (Mooré, Dioula, Fon, Zarma).

## What was considered

| Model | For it | Against it |
| --- | --- | --- |
| Sunflower Gemma 4 E2B (Sunbird) | 51 languages, writes and translates | A preview whose weights will change; access is granted by request, and no converted file is public; more mistakes than Sunbird's own Whisper by its published figures |
| SunflowerASR (Sunbird) | A Whisper Large v3 trained further, the best published figures in most of its 51 languages; Kalamu's Whisper engine could run it | Access is granted by request, and no converted file is public. No Mooré, Dioula, Fon, Zarma, Baoulé or Kabiyè |
| Omnilingual ASR (Meta) | More than 1,600 languages, those of West Africa among them; Apache 2.0; a converted file anyone may download | Neither punctuation nor capitals; more mistakes than SunflowerASR in most languages both know |

Sunbird's paper ([Hu and others, 2026](https://proceedings.mlr.press/v362/hu26a.html)) gives 22.7% of words
wrong to SunflowerASR and 33.9% to Omnilingual ASR 1B over fourteen languages; 10.8 and 9.7% in Swahili, 28.8
and 36.6% in Hausa, 31.6 and 36.5% in Yoruba, 34.3 and 56.9% in Fula.

## Decision

- **Omnilingual ASR 1B is added** (`omniASR_CTC_1B_v2`, 8-bit, 1.0 GB), pinned and verified like the others.
  SunflowerASR can be added beside it the day a converted file may be downloaded: Kalamu's Whisper engine
  ran one made for the trial.
- **It runs in the app, through [RTen](https://github.com/robertknight/rten)** (MIT or Apache 2.0), a runtime
  for ONNX files written in Rust: nothing to bundle, sign or build for each system. The other ways were
  tried or read first. `tract`, which labels the speakers, needed 73 seconds for 10 seconds of sound, where
  RTen needs under 3. ONNX Runtime is a native library to ship and sign for each system. transcribe.cpp does
  not know this architecture, and calling ggml ourselves would need `unsafe` code, which the workspace
  forbids.
- **Only the letters of the language chosen are kept.** The model is not told the language, and on a short
  passage may write one in another's alphabet, or a number as `2ili` for *mbili*. With the language left to
  detect, everything it knows is written.
- **It is given passages of talk with their silences.** Whisper's way, only the speech, joined, gave it more
  mistakes. Whole windows gave no more, but put minutes of silence and noise through the model. A passage is
  about twenty seconds, cut where nobody speaks for longest; three seconds without a voice are left out.

  | Words wrong | Swahili | Hausa | Wolof | Amharic |
  | --- | --- | --- | --- | --- |
  | Windows of 20 s, with their silences | 21% | 24% | 36% | 24% |
  | Only the speech, joined | 25% | 27% | 42% | 61% |
  | Passages, as Kalamu gives them | 15% | 26% | 32% | 34% |

  Passages of 36 seconds, near the most the model takes, lost whole phrases in Fula (65% wrong, against 53%);
  30 seconds did no better than 20 and needs more memory.
- **29 languages join Kalamu's list**, Zarma, Baoulé, Kabiyè, Bariba, Soninke and Dagbani among them, and
  Tesseract reads those written in Latin letters with its Latin script model.

## What was measured

Kalamu's own engine, on public recordings made of clips put one after the other, one to seven minutes a
language. Capitals and punctuation do not count; a word spelled another way does.

| Language | How it was spoken | Words wrong | Letters wrong |
| --- | --- | --- | --- |
| Swahili | Read | 13% | 3% |
| Hausa | Read | 24% | 5% |
| Wolof | Read | 32% | 14% |
| Shona | Freely | 33% | 6% |
| Igbo | Read | 37% | 9% |
| Yoruba | Read | 37% | 12% |
| Lingala | Freely | 37% | 20% |
| Dioula | Read, 16 voices | 39% | 10% |
| Twi | Freely | 39% | 12% |
| Malagasy | Freely | 43% | 9% |
| Ewe | Read | 50% | 9% |
| Amharic | Freely | 51% | 21% |
| Fula | Freely | 51% | 15% |
| Fon | Read | 64% | 19% |
| Bambara | Told by griots, 10 recordings | 69% | 32% |
| Zarma | Freely, one voice | 73% | 28% |
| Baoulé | Read | 81% | 25% |
| Dagbani | Freely | 84% | 34% |

The recordings come from Google's WaxalNLP, Common Voice 22 (Dioula), Meta's own corpus (Zarma), Jeli-ASR
(Bambara), a corpus of read Fon, and FLEURS (Wolof), which the model saw in training. Writing only the letters
that Bambara uses, rather than all Latin ones, was tried: it corrected fewer than one word in a hundred.

An hour of talk takes about 25 minutes on four cores with AVX2, and 1.2 GB of memory. `kalamu-cli` took 26 on two
recent ones, from an MP3 file to the subtitles.

## Consequences

- One new dependency, `rten`, made of nine small crates.
- An installed copy older than this reads the model list from `main`, so it shows the model before it can run
  it. New job says there that it cannot run on this computer, and keeps Start off.
- Not tried, for want of a recording anyone may use: Mooré, Kabiyè, Soninke and the others the table does not
  name. The guide says so, and advises a few minutes of one's own first.
