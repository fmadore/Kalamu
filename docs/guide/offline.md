---
title: Working offline
lede: Some sources cannot be sent to a company's servers, and some budgets are zero. Kalamu can read, transcribe and analyse on your own computer, with models you download once.
description: "Transcribe, read scans and analyse texts on your own computer with Whisper, Cohere Transcribe, Tesseract, LightOnOCR and Gemma: free, with nothing sent."
---

[Français](fr/offline.md)

![Settings: the offline models, each with its size and a download button](../store/screenshots/windows/en/10-offline.png)
*Settings › Offline models: download what you need, remove what you do not.*

In **Settings › Offline models**, use **By task** to find a model. Check its size and
limits before downloading. Use **Installed**, **Available** or **Interrupted** to narrow
the list. **Show** takes you to the download controls. Browsing the list is free and sends
no documents. Downloading uses your internet connection and disk space.

## What runs offline

| For | Model | What to expect |
| --- | --- | --- |
| Recordings | **Whisper**, in several sizes | Good transcription in many languages. The larger sizes are more accurate and slower. |
| Recordings (14 languages) | **Cohere Transcribe 2** (Nano and 2B) | Runs on the processor; often faster and more accurate than Whisper on its 14 languages (English, French, German, Spanish, Italian, Portuguese, Dutch, Polish, Greek, Arabic, Chinese, Japanese, Korean, Vietnamese). No vocabulary list or translation. A job in another language is refused when it starts: choose Whisper or a cloud model for it. |
| Recordings (Central Asia, the Caucasus, Russian) | **GigaAM Multilingual v2** (828 MB) | Runs on the processor. Reads Kazakh, Kyrgyz, Uzbek, Tajik and Turkmen, which Whisper hardly reads, with Azerbaijani, Tatar, Bashkir, Armenian, Georgian, Belarusian, Russian, English, French, German, Spanish, Italian, Dutch, Polish, Portuguese and Romanian. No vocabulary list or translation, and a job in another language is refused, as with Cohere Transcribe 2. |
| Speaker labels (offline) | **Speaker labelling** (`pyannote-segmentation-3.0` + `WeSpeaker ResNet34-LM`, 33 MB) | Labels speakers on this computer alongside Whisper, Cohere Transcribe 2 or GigaAM, with **Label speakers** ticked in **New job**. Runs on the processor. |
| Clean print | **Tesseract** | Fast, free, each word with its place on the page. Language data is downloaded per language, Kazakh, Kyrgyz, Uzbek (Latin or Cyrillic), Tajik, Uyghur, Mongolian and Pashto among them, and **Hebrew (older print)** beside Hebrew. Not for handwriting. |
| Degraded print, columns, tables, African languages & archives | **LightOnOCR-3** (1B & 4B), **GLM-OCR**, **Soma-1X Lite** | Vision models kept warm in memory across pages. Much better than Tesseract on hard pages, much slower on a processor. **LightOnOCR-3 1B** (1.1 GB), **LightOnOCR-3 4B** (4.8 GB, recommended for 16 GB+, strongest on archival print and handwriting) and **Soma-1X Lite** (2.7 GB, trained for ten African languages, handwriting and archival scans) place each block on the page (ALTO, PAGE XML, searchable PDF); **GLM-OCR** (1.4 GB) excels on CJK, tables and formulas without layout boxes. Like any language model, they can write text that is not on the page. |
| Handwritten German, printed Arabic, printed Urdu | **Historic German Handwriting 1B**, **Nuqta OCR 0.8B**, **Urdu Nastaliq OCR 2B** | One model for each, better on its own material than the models above and not meant for anything else: see [below](#models-for-one-script). They return the text alone, without its place on the page. |
| Search by meaning | **EmbeddingGemma 2** (+ optional multimodal projector, 555 MB) | A small model (310 MB) that prepares a project's text for the [search by meaning and the map](search.md#search-by-meaning-and-the-map), with an optional vision and audio projector for embedding images, audio and video frames locally into the same vector space. |
| Analyses, tables of contents, correction, translation | **Gemma 4** (E2B, E4B, 12B, 26B-A4B, 31B), **Qwen 4** (35B-A3B), and **Mistral 5 Nano** (95B-A7B preview) | Curated language models across memory tiers (8 GB to 96 GB+), kept warm in memory during a job. Gemma 4 and Qwen 4 are under Apache 2.0; Mistral 5 Nano (55.2 GB, 96 GB+) is under the non-free *Mistral 5 Ecosystem Open-Weight License* (commercial licence required for Model-as-a-Service or >$1B annual revenue). Stronger at larger sizes, though still weaker than top cloud models: check a sample. |
| Quick decisions | **d1-2B** (2.0 GB) & **d1-Omni-2B** (2.2 GB, Liquid AI), **Nemotron 3.5 Decision 8B** (5.8 GB, NVIDIA) | Answer a [quick decision](quick-decision.md)'s closed questions with probabilities: **d1-2B** for texts, pictures and PDF pages; **d1-Omni-2B** adds audio recordings (strong on sound events and spoken-language ID, weaker on long spoken passages); **Nemotron 3.5 Decision 8B** (16 GB+, permissive OpenMDW-1.1 licence) is four times larger for text-only corpora. Liquid AI's models are not under a free licence: see [below](#quick-decisions-on-this-computer). |

Nothing is sent anywhere and nothing is billed. The price is time, and for the language models,
quality.

## Models for one script

Four downloads are made for one kind of page. Each reads it better than the general models, and
nothing else. Try a few pages of your own first, beside the model you use now: **New job** can run
both over the same pages ([Comparing models](review.md#compare-models)).

| For | Download | What Kalamu's own tests showed |
| --- | --- | --- |
| Handwriting in German, mostly of the 19th century, in Kurrent or Latin script | **Historic German Handwriting 1B**, 1.5 GB (Bernd Straub, CC BY-SA 4.0) | Two pages of Swiss minutes: 16% and 31% of the characters wrong, against 33% and 45% with LightOnOCR-3 1B. Readable, to be corrected against the page. |
| Printed Arabic, with or without vowel marks | **Nuqta OCR 0.8B**, 1.1 GB (Apache 2.0) | 0.4% of the characters wrong on a clean page, against 3% with Tesseract, and 4 to 16% on three harder ones, against 32 to 77%. On manuscripts it skipped lines and invented text: use a cloud model for them. |
| Modern printed Urdu in Nastaliq | **Urdu Nastaliq OCR 2B**, 2.7 GB (Apache 2.0) | 3 to 9% of the characters wrong on newspaper cuttings, against 35% with Tesseract. Slow on a processor. Old books were not measured. |
| Older Hebrew print, in square type | **Hebrew (older print)**, 3.6 MB, a language of Tesseract (HeOCR R8b, Apache 2.0) | 79 to 88% of the words right in rabbinic books of 1794 to 1935, against 62 to 78% with **Hebrew**. For scans and photographs of recent pages, keep **Hebrew**. No vowel points, and no Latin letters: add **English** when the page has some. |

These are small samples, a few pages each. The first three write text alone, without its place on
the page, so they give no ALTO, PAGE XML or searchable PDF; **Hebrew (older print)** does, as every
language of Tesseract. Like any language model, the first three can write text that is not on the
page.

**Historic German Handwriting 1B** keeps the spelling and the lines of the page, and marks what the
writer did with signs that Kalamu leaves as they are:

| Sign | Meaning |
| --- | --- |
| `⟦…⟧` | struck out |
| `⟨…⟩` | inserted |
| `〔…〕` | underlined |
| `⌈…⌉` and `⌊…⌋` | raised, lowered |
| `⌈+⌉` | the writer's own sign for an insertion |
| `▨` | a spot it could not read |

## Download a model

Open **Settings**, then **Offline models**. Each model shows its size; **Download** fetches it
once, and an interrupted download continues where it stopped. Kalamu checks every file against
its published fingerprint before using it. Remove a model there when you no longer need it.

The page opens on what every model there shares (nothing is sent, no key or account is needed,
and once downloaded it works without an internet connection), what is already on your computer
(*On this computer: 5 models and 2 languages for Tesseract, 8.4 GB*, or *Nothing downloaded yet.*),
and the memory and graphics hardware detected on your machine (*This computer: 16 GB memory · …*).
Each model starts with a line, **Good for:**, that says what material it suits, and ends with its
**Licence:**, a link to its publisher's page.
Each model carries a colour-coded usability badge based on your computer's memory and graphics
processor: **Comfortable** (green — fits cleanly in unified or graphics memory), **Slow or tight**
(yellow — fits in system memory, but runs partly or wholly on the processor, or leaves little
headroom), or **Too large** (red — exceeds this computer's memory; Kalamu asks you to confirm
before downloading). Under **Analyses with language models**, the default laptop models (**Gemma 4
E4B** and **Gemma 4 E2B**) and any downloaded models appear as rows, while larger curated models
(**Gemma 4 12B**, **Gemma 4 26B-A4B**, **Gemma 4 31B**, **Qwen 4 35B-A3B**, and **Mistral 5 Nano**) sit in **Choose a larger language
model**, grouped by recommended memory (16 GB, 32 GB, 64 GB, 96 GB). Within each engine the models
downloaded, or stopped part-way, come first; a model whose download you start stays where it is
until the download ends.

Offline models appear in **New job** beside the cloud ones; one not on your computer yet is
marked *(not downloaded)* after its name. **New job** offers a model you have downloaded first, and comes
back to the offline model (and Tesseract's languages) of your last job of the same kind. If you
choose a model that is not downloaded, **Start** stays off and says so, with **Download in Settings** to
fetch it. If a job's model has since been removed, the job waits: its page says *Paused by Kalamu*
and names the model it needs; download the model, then press **Resume**.

When a language you choose for Tesseract in **New job** is not downloaded yet, **Download in
Settings** opens this list with that language already in it and its **Download** button ready.
Tesseract does not detect the language: until the languages of the documents are chosen and
downloaded, **Start** stays off and says why under it.

From a terminal, `kalamu-cli offline download` fetches the same files from the same sources, and
`kalamu-cli models` says what each is good for and its licence: see
[Offline models](command-line-settings.md#offline-models-offline).

## Quick decisions on this computer

Under **Quick decisions**, Kalamu offers three offline decision models that answer a [quick decision](quick-decision.md)'s questions without sending anything:

- **d1-2B** (about 2.0 GB, Liquid AI, 8 GB+ computers): reads texts of up to about 4,000 words at
  once, pictures, and PDF pages as pictures.
- **d1-Omni-2B** (about 2.2 GB, Liquid AI, 8 GB+ computers): adds audio recordings (cut at pauses
  into pieces of up to 4 minutes). Strong on sound events and spoken-language identification, but
  far less sure on long spoken passages (and most of all outside Latin-script languages) — prefer
  **d1-2B** for texts and pictures alone, and **Gemini Decision 2** for spoken content, video files
  or YouTube links.
- **Nemotron 3.5 Decision 8B** (about 5.8 GB, NVIDIA, 16 GB+ computers, **OpenMDW-1.1** permissive
  open licence): four times the size of **d1-2B**, answering text-only closed questions with
  calibrated probabilities on up to about 4,000 words per document (needs about 7.5 GB of free
  memory). It does not read pictures, PDF pages or audio: extract the text of scans first, or
  choose **d1-2B** / **d1-Omni-2B** for images and audio.

Kalamu runs all three in llama.cpp's server, which it starts on this computer when a job begins,
reachable from this computer only, keeps while the job runs so the model is loaded once, and stops
three minutes after the last file, when you remove the model, or when you quit.

**Liquid AI's licence (`d1-2B` and `d1-Omni-2B`) is not a free one**, unlike every other model on
this page (including NVIDIA's **Nemotron 3.5 Decision 8B**, which is under the permissive
*OpenMDW-1.1* licence). Liquid AI publishes **d1-2B** and **d1-Omni-2B** under the *LFM Open License
v1.0*, which the section says above **Download**, with **Read the licence**:

- anyone may use them for research, teaching or other non-commercial work;
- commercial use is allowed only to people and organisations, counted with their affiliates,
  whose annual revenue is under 10 million US dollars;
- a registered non-profit's non-commercial or research use has no such limit.

Kalamu does not distribute the models: **Download** fetches them from their pinned repositories on
Hugging Face, under their respective licences, and it is for you to check that your use is allowed.

## How fast?

It depends on your computer, and above all on its graphics processor.

- **On a Mac with Apple Silicon**, the offline models use the graphics processor (Metal), and
  are at their best.
- **On Windows and Linux**, Whisper and the vision and language models use a graphics card
  through Vulkan when the computer has a usable one; otherwise they run on the processor, which
  is slower, sometimes much slower for the vision and language models. On Linux, the card's
  Vulkan driver must be installed: Mesa's for Intel and AMD, which most distributions install,
  or NVIDIA's own for its cards.
- Tesseract, Cohere Transcribe 2, GigaAM and Speaker labelling always run on the processor; Tesseract is fast everywhere, Cohere Transcribe 2 Nano is typically faster than Whisper Large v3 Turbo on a processor, and Speaker labelling adds a few seconds per minute of recording (speaker numbers stay consistent within each 20-minute piece of a split recording, but may swap at a 20-minute boundary, as with cloud models).
- When a model cannot run on this computer at all (a processor without the instructions Whisper needs, for example), **New job** says so under the model, *This model cannot run on this computer.*, and **Start** stays off until you choose another model.

On Windows and Linux, **Settings** › **Offline models** has, near the top under **Graphics
processor** and before the first engine, a checkbox that names the graphics processor in use:
**Run Whisper, the OCR and the language models on the graphics processor** followed by its name.
It appears once Whisper or the OCR and language models' engine has found a graphics processor
it can use. Untick it to keep these models on the processor and leave the graphics processor
free for other work. Only the OCR models known to read correctly on that graphics processor use
it; the others read on the processor. The language models put as much of the model there as its
memory holds and run the rest on the processor, so a card with little memory of its own still
helps.

When the computer has more than one graphics processor Kalamu can use, for instance a card that
drives the screens and a second one for heavy work, a choice appears under the checkbox:
**Graphics processor to use**. Its first option, **Chosen by Kalamu**, names the one Kalamu
takes on its own: a graphics card before integrated graphics and, among cards, the one with the
most memory. Choose another to keep that one free, or when the other is faster for you. The
choice applies from the next page, recording or request, without restarting Kalamu. If the card
chosen is no longer there (a removed external card, a changed driver), Kalamu goes back to its
own choice. If a page or a recording fails on a card, Kalamu does it again on the processor and
keeps to the processor until it restarts; choosing another card tries the graphics processor
again. Graphics processors Kalamu never uses, such as those with less than 2 GB of memory, are
not offered. A Mac has a single graphics processor, so there is nothing to choose there.

Try one recording or a few pages first to see what your computer manages, then leave a long job
running: it can be paused, and it resumes where it stopped. **Pause** lets the page or the part
of a recording being read finish, and keeps it, which on a slow computer can take a minute or
two: meanwhile the job says *Pausing: the pages in progress finish first, and are kept*, and
the button reads **Stop now**, which ends that work at once; it is then done again from its
start when you **Resume**. **Cancel**, and quitting Kalamu, also stop it at once.

## When to prefer the cloud

Handwriting, damaged documents, many speakers, and any analysis that needs judgement are
markedly better with the large cloud models. If your sources allow it, a sensible pattern is
to do the first reading offline where it is good enough (clean print, clear recordings) and
keep the cloud for what needs it. If your sources do not allow it, stay offline and review
more.

The offline models are small so that they run on most computers. If yours, or another in your
office, has the memory for larger ones, Kalamu can use them through Ollama, or through a
service your university runs: see [Ollama and other servers](other-servers.md). The end of **Offline
models** points there too: under **More models with Ollama**, **Add Ollama as a server** opens
the tab where Ollama is added ([Add Ollama on this computer](other-servers.md#add-ollama-on-this-computer)).
The models Kalamu offers in **Offline models** were chosen and measured for it; a model run
through Ollama is only tried by Kalamu, with three small requests, before it is offered, so how
well it reads your material is for you to judge. When Ollama runs on this computer, your files
still stay on it.

Whichever you use, Kalamu records it: an export's `provenance.json` says which model read the
text, cloud or offline.
