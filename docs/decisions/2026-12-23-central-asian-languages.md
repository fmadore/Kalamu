# Central Asian languages

**Date:** 2026-12-23
**Context:** the maintainer asked for the languages of Central Asia. Kalamu listed none of them:
Tesseract's data for them was not offered, and Whisper hardly transcribes them.

## Decision

- **Reading print: Tesseract's own data**, from the pinned `tessdata_best`, for Kazakh, Kyrgyz,
  Uzbek in each alphabet, Tajik, Uyghur, Mongolian and Pashto. Turkmen has none and reads with the
  Latin script model. On declarations of human rights set in type and slightly worn, 0.2 to 1.7%
  of characters were wrong (Pashto 4.9%), against 4.3 to 39.3% with the nearest data offered
  before (Pashto 14.7%).
- **Recordings: GigaAM Multilingual v2** (Sber, MIT; the `handy-computer` GGUF, Q8_0, 828 MB), in
  the `transcribe-helper` that already runs Cohere Transcribe 2: transcribe.cpp 0.6.0 reads both.
- **A provider of its own, one implementation.** `transcribe_cpp/` holds what the two share, and a
  `Family` says what differs: its id, its name in messages, its files and its languages. Offering
  GigaAM under Cohere's name would have told researchers, and provenance, something false.
- **Words timed from tokens.** GigaAM times its SentencePiece tokens, not words: the helper joins
  them at each `▁`, and sentences are timed from the words as for Cohere.

- **Windows of twenty seconds, not two minutes.** GigaAM was trained on 25 seconds at most, and
  transcribe.cpp cuts what is longer by the clock. On a recording of seven and a half minutes in
  Kazakh, two-minute windows lost a fifth of the words (23.3% wrong); windows cut at pauses lose
  none (4.2%).

## Consequences

- An installed copy older than this reads the model list from `main`, so it shows GigaAM and the new
  languages before it can use them. New job says there that GigaAM cannot run on this computer and
  keeps Start off; a Tesseract job in a new language is refused with *Tesseract has no model for*
  and the language.
- On 25 read sentences a language (FLEURS, which the model may have seen in training), 3.8% of
  words were wrong in Kazakh, 5.2% in Kyrgyz, 6.8% in Uzbek and 12.2% in Tajik, where one reader
  says another text than the one written.
  Interviews, dialects and mixed Russian and Kazakh have not been tried.
- Uyghur and Mongolian recordings still need a cloud model.
- Larger OCR models for one language were left out for now: `uzocr-8b` (9.9 GB) for its size, and
  `OCRia` (Chagatai and Persian) because its author approves each access and its licence is unclear.
