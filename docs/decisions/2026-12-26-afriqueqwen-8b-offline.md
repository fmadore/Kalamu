# AfriqueQwen 8B, an offline language model for African languages

**Date:** 2026-12-26
**Context:** the maintainer asked for McGill NLP's
[AfriqueQwen 8B](https://huggingface.co/McGill-NLP/AfriqueQwen-8B) among the offline language
models. It is Qwen 3 8B trained further on texts in twenty African languages. Kalamu could already
read pages in some of them on the computer (Soma-1X Lite). For their texts it had the Gemma 4 models:
E4B by default, and 12B for a computer with 16 GB of memory, as this one asks for.

## What was measured

Kalamu's own pipelines, run by `kalamu-cli` with the bundled llama.cpp (b13598) on four processor
cores, with *Translation for research*. Three English stories of 150 words, translated by hand into
each language ([Google SMOL](https://huggingface.co/datasets/google/smol)), were put back into
English and compared with the originals (chrF: 100 is the same text). A dash is a text not tried.

| From | AfriqueQwen 8B | The same, language named | Gemma 4 E4B | Gemma 4 12B |
| --- | --- | --- | --- | --- |
| Yoruba | 72, 64, 87 | – | 50, 60, 73 | 55, 62, 75 |
| Zulu | 80, 72 | – | 63, 63 | 76, 62 |
| Kinyarwanda | 68, empty | 64, 69 | 49, 63 | 58, 66 |
| Igbo | empty, 67, untranslated | 73, 66, 93 | 47, 53, 77 | 61, 61, – |
| Hausa | untranslated, 71, untranslated | empty, 69, 69 | 71, 66, 69 | 62, 67, – |
| Somali | 77 | – | 73 | 74 |
| Swahili | 71, 72 | – | 68, 71 | 74, – |
| Amharic | 69, 71 | – | 72, 75 | 72, – |

- **It gave 5 of the 18 texts back empty or word for word untranslated.** The Gemma models translated
  every text.
- **Where it translated, it was mostly the closest to the original**: closer than Gemma 4 E4B on 11 texts of
  13 (72 on average, against 64), and than Gemma 4 12B on 9 of 11 (73, against 67). The Gemma models were
  better from Amharic, and 12B from Swahili.
- **Naming the language in the prompt's request cured four of the five** (*The text above is in Hausa.
  Translate it from Hausa into English…*), and changed the others little.
- It took about half as long again as Gemma 4 E4B, and less than half as long as 12B.
- It is weaker at analyses. Its summary of a French newspaper bulletin left out the first section, and
  its lists of names were shorter than Gemma 4 E4B's.

These are 18 short texts and one measure, which counts letters and not meaning. Every model made
mistakes that only a reader catches: AfriqueQwen 8B left out half a sentence of a Yoruba text, and
Gemma 4 E4B made an Igbo woman of 25 *twelve years old*.

McGill NLP's instruction-tuned AfriqueQwen 3.5 9B (`AfriqueQwen3.5-9B-50Langs-Instruct-v1`)
was tried too. It left the Hausa text untranslated and put the Yoruba one into Igbo, so it is not
offered.

## Decision

- **AfriqueQwen 8B is offered under *Choose a larger language model*, never as the default**, for
  what it does best: translating from Yoruba, Zulu and other African languages. Its description says
  that it reads texts only, and how many came back empty or untranslated. *Since 29 December,
  for Tigrinya alone: [Sunflower 9B](2026-12-29-sunflower-9b-offline.md) translates the others better.*
- **Kalamu says so when it happens**, whatever the model
  ([decision](2026-12-26-a-translation-that-comes-back-empty.md)), and the guide says how to name the
  language. The ready-made prompt stays as it is: a translation does not ask what language its text is
  in.
- **The file is a community conversion.** McGill NLP publishes no GGUF. Kalamu downloads
  `mradermacher/AfriqueQwen-8B-GGUF`'s Q4_K_M, pinned by its commit, size and SHA-256 as every
  model's is.
- **An offline language model may read texts only.** Its recipe then has no image encoder
  (`llm/models.rs`), and its catalogue entry lists `text/plain` alone, so New job, the command line
  and the engine offer it no page, picture or recording.
- **The warm servers keep no earlier prompt** (`--cache-ram 0`, `llama_server/chat.rs`). By default
  llama.cpp's server keeps up to 8 GB of them beside the model, for conversations taken up again. A
  job asks each text once. With that default, AfriqueQwen 8B's server went from 10.1 to 13.2 GB over one
  job, its file included, and once the system ended it for want of memory, on a computer with 16 GB.
  With 0, its own memory stayed at about 8 GB over five texts.

## Consequences

- CC BY 4.0 asks for credit: Settings and `kalamu-cli models` name the licence and link to McGill NLP's
  page. Kalamu does not distribute the model.
- A text in Amharic or Yoruba takes more room than its length suggests: about 1.3 and 0.7 tokens
  for each character, against 0.4 in Hausa or Swahili. The model's window is full sooner, and
  Kalamu then asks to split the text.
- It was not tried on a graphics card, on Windows nor on a Mac. It is offered Vulkan because
  llama.cpp runs its architecture (Qwen 3) there.
- An installed copy older than this lists the model as unable to run.
