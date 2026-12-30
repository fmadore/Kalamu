---
title: Working offline
lede: Some sources cannot be sent to a company's servers, and some budgets are zero. Kalamu can read, transcribe and analyse on your own computer, with models you download once.
description: "Transcribe, read scans and analyse texts on your own computer with Whisper, Cohere Transcribe, Tesseract, LightOnOCR and Gemma: free, with nothing sent."
---

[Français](fr/offline.md)

With an offline model, nothing is sent and nothing is paid. There is no key and no account, and once the model is downloaded, no connection either. The price is time and, for the harder work, quality.

![Settings: the offline models, each with its size and a download button](../store/screenshots/windows/en/10-offline.png)
*Settings › Offline models: download what you need, remove what you do not.*

## What runs offline

| For | Start with | And if that is not enough |
| --- | --- | --- |
| Recordings | **Whisper Large v3 Turbo**, in most languages | **Cohere Transcribe 2** or **GigaAM**, in [their languages](#languages-of-the-speech-models) |
| Recordings in African languages, such as Mooré, Dioula, Hausa, Yoruba or Wolof | **Omnilingual ASR 1B**, for [a draft to correct](#recordings-in-african-languages) | An online model |
| Who is speaking | **Speaker labelling**, beside any of these | An online model |
| Clean print | **Tesseract**, with the data of [each language](#languages-of-tesseract) | **LightOnOCR-3 1B** |
| Worn print, columns, tables, forms | **LightOnOCR-3 1B** | **LightOnOCR-3 4B**, on a computer with 16 GB of memory |
| Hausa, Yoruba, Wolof, Swahili and other African languages | **Soma-1X Lite** | An online model |
| Chinese, Japanese or Korean pages, and formulas | **GLM-OCR** | An online model |
| Handwritten German, printed Arabic or Urdu, old Hebrew print | A model made for [that one script](#models-for-one-script) | An online model |
| Analyses, tables of contents, corrections, translations | **Gemma 4 E4B**, on an ordinary laptop | A larger Gemma 4, Qwen 4 or Mistral 5 Nano, if you have the memory |
| Translations from and into African languages | **Sunflower 9B**, on a computer with 16 GB of memory ([which languages](#texts-in-african-languages)) | An online model |
| Sorting by closed questions | **d1-2B** ([Quick decisions](#quick-decisions-on-this-computer)) | **Nemotron 3.5 Decision 8B**, for texts |
| The [search by meaning](search.md#search-by-meaning-and-the-map) | **EmbeddingGemma 2** | – |

The [list of models](https://kalamu.frederickmadore.com/guide/models.html#on-this-computer) gives the size of each, the memory it needs and its licence.

> **Check a sample.** Like the online ones, these models can write text that is not on the page, and the small ones do it more often.

### Languages of the speech models

Whisper covers most languages, some of them poorly. The three others are for the languages it reads badly or not at all, or read theirs better. They refuse a job in another language when it starts, cannot take a list of names to spell, and do not translate.

- **Cohere Transcribe 2**: English, French, German, Spanish, Italian, Portuguese, Dutch, Polish, Greek, Arabic, Chinese, Japanese, Korean and Vietnamese.
- **GigaAM Multilingual v2**: Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen, which Whisper hardly reads, with Azerbaijani, Tatar, Bashkir, Armenian, Georgian, Belarusian, Russian, English, French, German, Spanish, Italian, Dutch, Polish, Portuguese
  and Romanian.
- **Omnilingual ASR 1B**: the [languages of West Africa](#recordings-in-african-languages) that no other model here reads, and nearly all the others in Kalamu's list.

### Recordings in African languages

**Omnilingual ASR 1B** is Meta's model for more than 1,600 languages, a download of 1.0 GB that runs on the processor of any computer: about 25 minutes for an hour of talk, on four cores. Among those Kalamu lists are:

- **West Africa**: Adja, Bambara, Baoulé, Bariba, Dagbani, Dendi, Dioula, Ewe, Fon, Fula, Gourmanchéma, Hausa, Igbo, Kabiyè, Kanuri, Kotokoli, Krio, Mandinka, Mina, Mooré, Nigerian Pidgin, Serer, Songhay, Soninke, Susu, Twi, Wolof, Yoruba and Zarma.
- **The rest of Africa**: Afrikaans, Amharic, Bemba, Chichewa, Kabyle, Kikuyu, Kinyarwanda, Kirundi, Lingala, Luganda, Luo, Malagasy, Oromo, Sango, Shona, Somali, Swahili, Tigrinya, Tswana, Xhosa and Zulu.

Its text is a draft to correct. It has no capitals and no punctuation, and a new line begins at each pause or when another person speaks. These are the words that had a mistake in Kalamu's own trials, often of one letter:

| Words with a mistake | Languages |
| --- | --- |
| One in eight | Swahili |
| One in four to one in three | Hausa, Shona, Wolof |
| Two in five | Dioula, Igbo, Lingala, Malagasy, Twi, Yoruba |
| One in two | Amharic, Ewe, Fula |
| Two in three, or more | Bambara, Baoulé, Dagbani, Fon, Zarma |

Mooré, and the other languages not in this table, were not tried.

- **Name the language** in New job. Kalamu then keeps only the letters that language is written with. For a language that Kalamu does not list, leave it to be detected.
- **Start with a few minutes** of your own recording, corrected by someone who speaks the language. Where half the words are wrong, typing the text may be quicker than correcting it.
- **Correct the names first.** The model knows none of them, and it takes no list of names to spell.

### Languages of Tesseract

Each language is a download of its own, of 3 to 15 MB:

- **Europe**: English, French, German, Spanish, Italian, Portuguese, Dutch, Polish, Russian, Greek and Latin.
- **The Middle East and South Asia**: Arabic, Persian, Turkish, Hebrew, Urdu and Hindi.
- **Central Asia**: Kazakh, Kyrgyz, Uzbek in either alphabet, Tajik, Uyghur, Mongolian and Pashto.
- **East and South-East Asia**: Chinese, Japanese, Korean, Indonesian and Malay.
- **Africa**: Afrikaans, Amharic, Swahili and Yoruba.

The other African languages of the list that are written in Latin letters, such as Bambara, Dioula, Ewe, Fon, Fula, Hausa, Igbo, Lingala, Mooré, Somali, Twi, Wolof and Zulu, have no data of their own, and neither has Turkmen. Kalamu reads them with one download of 100 MB, made for every language written in Latin letters.

## Models for one script

Four downloads are made for one kind of page. Each reads it better than the general models, and nothing else.

| For | Download | What Kalamu's own tests showed |
| --- | --- | --- |
| Handwriting in German, mostly of the 19th century, in Kurrent or Latin script | **Historic German Handwriting 1B** | On two pages of Swiss minutes, 16% and 31% of the characters wrong, against 33% and 45% with LightOnOCR-3 1B. Readable, to be corrected against the page |
| Printed Arabic, with or without vowel marks | **Nuqta OCR 0.8B** | 0.4% of the characters wrong on a clean page, against 3% with Tesseract, and 4 to 16% on three harder ones, against 32 to 77%. On manuscripts it skipped lines and invented text |
| Modern printed Urdu in Nastaliq | **Urdu Nastaliq OCR 2B** | 3 to 9% of the characters wrong on newspaper cuttings, against 35% with Tesseract. Slow on a processor. Old books were not measured |
| Older Hebrew print, in square type | **Hebrew (older print)**, a language of Tesseract | 79 to 88% of the words right in rabbinic books of 1794 to 1935, against 62 to 78% with **Hebrew**. Keep **Hebrew** for recent pages, and add **English** where the page has Latin letters |

These are small samples, a few pages each. Try your own first: **New job** can read the same pages with two models ([Compare models](review.md#compare-models)). The first three return the text alone, without its place on the page, so they
give no searchable PDF, ALTO or PAGE XML.

**Historic German Handwriting 1B** keeps the spelling and the lines of the page, and marks what the writer did:

| Sign | Meaning |
| --- | --- |
| `⟦…⟧` | struck out |
| `⟨…⟩` | inserted |
| `〔…〕` | underlined |
| `⌈…⌉` and `⌊…⌋` | raised, lowered |
| `⌈+⌉` | the writer's own sign for an insertion |
| `▨` | a spot it could not read |

## Texts in African languages

**Sunflower 9B** is Sunbird AI's model for translating between English and 67 African languages; it writes French too. New job offers it for **Translate a text** only. It is a download of 5.7 GB, for a computer with 16 GB of memory, and is listed under **Choose a larger language model**.

| Sunbird AI finds it | In |
| --- | --- |
| Good | Acholi, Afrikaans, Amharic, Chichewa, Ewe, Hausa, Igbo, Kikuyu, Kinyarwanda, Kirundi, Lingala, Luganda, Luo, Lusoga, Malagasy, Ndebele, Nigerian Pidgin, Oromo, Rukiga, Runyankole, Runyoro, Shona, Somali, Sotho, Swahili, Tswana, Xhosa, Yoruba, Zulu |
| Fair | Akan (Twi), Bambara, Bari, Bemba, Kabyle, Wolof, and fourteen languages of Uganda, such as Ateso, Lango and Lugbara |
| Weak | Berber, Dagaare, Dagbani, Dinka, Fula, Kanuri, and twelve others, such as Alur, Kalenjin and Luhya |

It was not taught Mooré, Dioula or Fon. For those, use an online model.

Kalamu tried it on 26 short stories in thirteen of these languages, put back into English. Every one came closer to the original than with Gemma 4 E4B, which runs on a smaller computer.

- **Good English proves nothing.** From Bambara, Wolof, Fula, Ewe, Twi and Yoruba, Gemma 4 E4B often wrote a fluent text that tells another story. Sunflower 9B told the right story each time, with some details wrong or left out: in a day's news in Bambara, 31 people hurt became 31 missing. Have someone who knows the language check a sample.
- **Into an African language, check the numbers first.** In a story put into Yoruba, 22 and 23 became 33 and 34.
- **It only translates.** To summarise texts or list the names in them, translate them first, then analyse the translations with a Gemma 4. A [workflow](workflows.md) does one after the other.
- **It reads texts only.** First [extract the text](extract-text.md) of your scans, with **Soma-1X Lite** for example, or [transcribe](transcribe.md) your recordings, with **Omnilingual ASR 1B**. On two recordings of sentences read aloud, in Hausa and in Swahili, the English then told what 20 of the 24 sentences said, with some names and a number wrong.
- **In a transcript, it translates whole sentences**, or what is said between two pauses when there are no full stops. Kalamu shares them out over their lines, which keep their times. A word may stand a line too early or too late.
- **Where a text stops in the middle of a sentence, it may guess the rest.** Kalamu tells it that the text stops there, and most often that is enough. Check the last sentence of such a page.

**For Tigrinya, try AfriqueQwen 8B**, McGill NLP's model (5.0 GB, for a computer with 16 GB of memory), beside Gemma 4 E4B: Sunflower 9B does not know this language. Of two short stories, it told one better than Gemma 4 E4B, and left two sentences out of the other. It can also return a text empty or untranslated. An empty page fails, and [an untranslated one says so](review.md#what-can-go-wrong-and-how-kalamu-tells-you).

**For the Arabic of Morocco, Tunisia or Egypt, take Gemma 4 E4B.** It translated six short stories out of six, as well as AfriqueQwen 8B and on a smaller computer.

## Download a model

1. Open **Settings › Offline models** and pick your task under **By task**. Each model says what it is good for, its size and its licence.
2. Look at the badge, which compares the model with your computer. **Comfortable** fits. **Slow or tight** will run, partly on the processor or with little room to spare. **Too large** needs more memory than you have.
3. Press **Download**. If the connection drops, the download goes on later from where it stopped. Kalamu checks each file against its published fingerprint before using it.

Larger language models are under **Choose a larger language model**, by the memory they need. Remove a model in the same place when you no longer want it.

In **New job**, offline models stand beside the online ones, and those not on your computer are marked *(not downloaded)*. Tesseract does not guess the language: choose the ones in your documents and download their data. If something is missing,
Kalamu says what, with **Download in Settings** to fetch it.

## Quick decisions on this computer

Three models answer the questions of a [quick decision](quick-decision.md) without sending anything.

| Model | Reads | Keep in mind |
| --- | --- | --- |
| **d1-2B** | Texts of about 4,000 words at most, pictures, PDF pages | A good first choice on most computers |
| **d1-Omni-2B** | The same, and recordings | Sure of sounds and of the language spoken, much less of what a long passage says |
| **Nemotron 3.5 Decision 8B** | Texts only, of about 4,000 words at most | Surer, but needs 16 GB of memory. Extract the text of your scans first |

**d1-2B** and **d1-Omni-2B** are not under a free licence. Anyone may use them for research, teaching and other non-commercial work. Commercial use is only for people and organisations whose revenue, affiliates included, is under 10 million US
dollars a year. **Read the licence**, above **Download**, opens the full text. It is for you to check that your use is allowed.

## How fast?

It depends on your computer, and above all on its graphics processor.

- **On a Mac with Apple Silicon**, the models use the graphics processor and are at their best.
- **On Windows and Linux**, Whisper, the OCR models and the language models use a graphics card if there is a usable one. Without it they run on the processor, sometimes very slowly. On Linux, the card's Vulkan driver must be installed: Mesa's for
  Intel and AMD, NVIDIA's own for its cards.
- **Everywhere**, Tesseract, Cohere Transcribe 2, GigaAM, Omnilingual ASR and Speaker labelling run on the processor. Tesseract is fast on any computer, and Cohere Transcribe 2 Nano is usually faster than Whisper there.

Try one recording or three pages first. Then leave the long job running: it can [go on in the background](around.md#let-a-long-job-run), and be paused. **Pause** lets the page in progress finish, which can take a minute or two on a slow computer.
**Stop now** ends it at once, and that page is read again when you resume.

### Choose the graphics processor

On Windows and Linux, once Kalamu has found a graphics processor it can use, **Settings › Offline models** names it at the top. Untick the box to keep it free for other work. If there are several, choose one under **Graphics processor to use**. When a page fails on the
card, Kalamu reads it again on the processor, and stays there until it restarts.

## When to prefer the cloud

Handwriting, damaged documents, many speakers, and any analysis that calls for judgement come out markedly better with the large online models. If your sources allow it, read offline what is easy (clean print, clear recordings) and keep the online models for the rest.
If they do not, stay offline and check more pages.

If your computer, or another in your office, has the memory for larger models, Kalamu can use them through Ollama, or through a service that your university runs: see [Ollama and other servers](other-servers.md). On your own computer, your files still stay on it.

Whichever you use, the export's `provenance.json` says which model read the text.
