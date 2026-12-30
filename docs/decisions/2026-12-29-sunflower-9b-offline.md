# Sunflower 9B, for translations of African languages on this computer

**Date:** 2026-12-29
**Context:** the maintainer asked for Sunbird AI's Sunflower, for its African languages. The one they named,
Sunflower Gemma 4, understands speech; it is a preview behind an access form, and
[another model](2026-12-29-omnilingual-asr-for-african-speech.md) was taken for speech. Sunbird AI also
publishes [Sunflower 9B](https://huggingface.co/Sunbird/Sunflower-Qwen3.5-9B-GGUF), a Qwen 3.5 9B trained to
translate between English and 67 African languages, under Apache 2.0, with a GGUF file of its own making.
Kalamu had [AfriqueQwen 8B](2026-12-26-afriqueqwen-8b-offline.md) for these texts, which had left 5 of 18
empty or untranslated.

## What was measured

Two English stories of 150 words, translated by hand into thirteen languages
([Google SMOL](https://huggingface.co/datasets/google/smol)), were put back into English with *Translation for
research* and the bundled llama.cpp on four processor cores, and compared with the originals (chrF: 100 is
the same text). The figures are the first story's and the second's. A dash is a text that came back empty, or a
language the model does not know.

| From | Sunflower 9B | AfriqueQwen 8B | Gemma 4 E4B |
| --- | --- | --- | --- |
| Amharic | 79.4 and 76.4 | 82.5 and 67.9 | 78.5 and 71.1 |
| Bambara | 76.7 and 68.2 | — | 44.5 and 24.4 |
| Ewe | 77.1 and 51.6 | — | 37.3 and 24.4 |
| Fula | 71.8 and 41.1 | — | 51.1 and 24.9 |
| Hausa | 82.8 and 60.6 | 81.4 and 45.8 | 74.5 and 45.7 |
| Igbo | 86.6 and 81.2 | 74.7 and — | 55.0 and 43.5 |
| Lingala | 73.7 and 79.6 | — | 54.8 and 42.6 |
| Luganda | 78.0 and 73.5 | — | 49.4 and 36.4 |
| Swahili | 83.3 and 74.2 | 85.0 and — | 80.9 and 61.5 |
| Twi | 76.4 and 64.1 | — | 46.5 and 28.6 |
| Wolof | 73.7 and 48.5 | — | 53.3 and 26.2 |
| Yoruba | 89.0 and 79.7 | 76.6 and 66.6 | 66.6 and 47.5 |
| Zulu | 88.5 and 78.8 | 82.3 and — | 61.6 and 65.7 |
| **Mean** | **73.6** | | **49.9** |

- **Sunflower 9B was the closest to the original nearly everywhere**: on 26 stories of 26 against Gemma 4 E4B,
  and on 7 of the 9 that AfriqueQwen 8B translated.
- **Gemma 4 E4B wrote other stories.** From Bambara, Wolof, Fula, Ewe, Twi and Yoruba it wrote fluent English
  that tells something else, with no sign of it. On a day's news it gave as dead someone the Yoruba text says
  survived. Read one by one, Sunflower 9B's 26 answers all tell the story they were given, with a detail left
  out, added or wrong here and there.
- **On seven news items of the day, in four languages, such details matter.** The Hausa and the Swahili ones
  came back right, but for the name of an authority. From Yoruba, a plane that fell short of an airport became
  one of the air force, just taken off; from Bambara, 31 people hurt became 31 missing.
- **Into an African language, only a speaker can tell.** Its Yoruba translation of an English story had 33 and
  34 for 23 and 22.

These are 26 short texts and one measure, which counts letters and not meaning, and nobody knows whether
the models met these stories in their training.

**It fills a form badly.** Every offline model was asked for its answer in one JSON field. Asked so,
Sunflower 9B ran the paragraphs of a text together, and could end its answer at the text's first quotation
mark. Asked in plain text, and told to keep a blank line between paragraphs, it gave back every paragraph of
nearly every text tried, up to the twelve of a long one. A transcript's short lines are another matter: it
joined them and numbered them anew, whatever it was told, so that 29 came back as 16, and 23 as 6.

**Where a text stops in the middle of a sentence, it goes on by itself.** Most lines of a transcript do. One
in Hausa, of 80 lines, was given to it in three ways:

| How it was given | What came back |
| --- | --- |
| Line by line | 80 lines, the cut sentences finished by the model: the name of a director nobody had named, *14 passengers and two crew members* for about five people |
| By whole sentences | The 25 sentences as they were said |
| Its punctuation taken out, about 600 letters at a time | What was said, but two sentences left out; several pieces given together came back as one |

It did the same at the end of a page: *about 10 people were on board*, where the text stops after *about*. Told
in so many words that the text stops there, it changed nothing; given an ellipsis after the last word, it
wrote *The statement also said about …*.

**From speech to English, on this computer.** Omnilingual ASR writes no punctuation, but ends its lines where
the speaker pauses. Twelve sentences read aloud in Hausa and twelve in Swahili
([FLEURS](https://huggingface.co/datasets/google/fleurs)) were written down by it, put into English by
Sunflower 9B, and compared with a person's English, capitals and punctuation aside (chrF):

| | Hausa | Swahili |
| --- | --- | --- |
| The sentences as they are written | 60 | 75 |
| What was heard, about 600 letters at a time | 54 | 66 |
| What was heard, from one pause of a second to the next | 55 | 67 |

Cut at the pauses, each line has its own words, and a mistake stays where it is made. At 600 letters, *the
Solar System moved around the Sun* became *the sun revolved around the earth*. Kalamu itself, on the same
recordings, gave 54 and 70: read one by one, 20 of the 24 sentences said what the speaker said, some names and
a number aside.

**It could write dots without end.** Given a table of contents as it is printed, with forty dots before each
page's number, it wrote dots until its limit. Given the same table with three dots, it gave it all back.

**It is better with the text around.** Paragraphs given one at a time in a conversation were translated a
little less well than all together (77.7 against 79.5, over eight stories). Where the paragraphs given together
had come back joined, asking for each with that answer in the conversation kept the right State for a crash;
without it, the model named another.

## Decision

- **Sunflower 9B is offered under *Choose a larger language model*, for translations only.** Sunbird AI
  tuned it for that, and names a larger model for the rest. Its catalogue entry says `only_for`:
  `translation`, a field older copies of Kalamu leave out, beside the task they know. An analysis of
  such a text is made from its translation, with a Gemma 4.
- **A model may be asked for a translation in plain text** (`plain_translations` in `llm/models.rs`,
  `llm/plain.rs`). The text is given over the turns of one conversation, each time between the document's tags,
  without which an order in it (*Translate this into French*) was answered and not translated: paragraphs
  together, up to about 500 words a turn. Those that do not all come back are asked for again one at a time.
  The engine receives the field it asked for, and `provenance.json` says *plain text, in parts*.
- **A transcript is given by sentences, shared out over their lines** by the length of each, and cut after a
  comma when one is near (`llm/plain/parts.rs`). A sentence ends with a line that ends one, and where another
  person speaks. In a transcript without a full stop, it ends at a pause of a second, or once it has 600
  letters, and each is given by itself, one after the other. The lines every model is given to translate say so
  too: a blank line stands there (`units` in `crates/core/src/aligned.rs`).
- **What stops in the middle of a sentence is given with an ellipsis**, which is taken off its translation:
  the end of a page, a list cut because it is long, a transcript's lines without a full stop.
- **A row of dots, lines or stars is given as three of them**, spaced or not, and each answer is held to a
  length its text could take: at most 256 tokens and two for each byte. The most seen was 0.8 a byte, in
  Amharic. An answer that reaches it is asked for again paragraph by paragraph, and then fails the page, which
  says where. Without it, a model that repeats itself would do so for half an hour.
- **A part that comes back empty fails the page**, which names it, rather than being left out. A row of stars
  or a page's number has nothing to translate, and stays as it is.
- **AfriqueQwen 8B stays, for Tigrinya**, which Sunflower 9B was not taught. On the same two stories it did
  better than Gemma 4 E4B in one (67.6 against 55.5) and left two sentences out of the other (52.6 against
  56.8). It was taught the Arabic of Morocco, Tunisia and Egypt too, but there Gemma 4 E4B did as well (80
  against 80) on a smaller computer, and gave no text back empty: the guide names it. Asked in plain text,
  AfriqueQwen 8B copied the request and the text instead of translating, so it keeps its JSON field.
- **Not taken:** Sunflower 27B, for want of a computer to try it on, and Sunflower Gemma 4.

## Consequences

- It was not taught Mooré, Dioula nor Fon. The guide says which languages Sunbird AI finds it good, fair and
  weak in.
- A word of a translated transcript may stand a line before or after the one it was said in, never further
  than its sentence. Times and speakers do not move.
- It asks for 10 GB of free memory: 5.7 GB of file, and what a conversation needs.
- It was not tried on a graphics card, on Windows nor on a Mac. It is offered Vulkan because llama.cpp runs its
  architecture (Qwen 3.5) there.
- An installed copy older than this lists the model as unable to run.
