# OCR models for one script

**Date:** 2026-12-23
**Context:** a review of some forty specialist models proposed OCR models made for one script or
one kind of page. The likeliest were run in Kalamu's bundled llama.cpp and Tesseract, on published
pages with checked transcriptions, beside what Kalamu already offers.

## What was measured

Characters wrong, unless said otherwise. A few pages each, on the processor.

| Pages | New | What Kalamu had |
| --- | --- | --- |
| Swiss Federal Council minutes, handwritten (2) | Historic German Handwriting 1B: 16.2 and 31.3% | LightOnOCR-3 1B: 32.9 and 44.5%; Soma-1X Lite: 35.2 and 43.6% |
| Printed Arabic, clean (1), harder (3) | Nuqta 0.8B: 0.4%; 3.8 to 16.4% | Tesseract: 2.8%; 31.8 to 76.6% |
| Arabic manuscripts (5) | Nuqta 0.8B: 16 to 49%; Nuqta 4B: 12 and 23% on two of them | Soma-1X Lite: 51% on one |
| Urdu newspaper cuttings (6) | Urdu Nastaliq 2B: 3.3 to 8.6% | Tesseract: 35.2% on average |
| Rabbinic books 1794 to 1935, square type (15), words right | HeOCR R8b: 79 to 88% | Tesseract's Hebrew: 62 to 78% |
| Recent Hebrew print, scans and photographs (51), words right | HeOCR R8b: 88 to 92% | Tesseract's Hebrew: 90 to 94% |

## Decision

- **Four additions**: Historic German Handwriting 1B, Nuqta OCR 0.8B and Urdu Nastaliq OCR 2B among
  the OCR models, and HeOCR R8b for Tesseract. Each says what it is for, and what it is not for,
  before it is downloaded.
- **Left out**: Nuqta 4B (no better on print, twice as slow, and still poor on manuscripts); Stockmark for Japanese (about GLM-OCR's readings); Hy-MT3 for translation
  (about Gemma 4 E4B's); TranslatePsy (to and from English only); CHURRO (a licence for research
  only).
- **HeOCR is a language beside Hebrew**, `he-x-oldprint`, since it reads recent scans a little worse
  than Tesseract's own data. The catalogue marks it `named_only`: only a model whose list names it
  offers it, so a cloud model is never told that a document is in *Hebrew (older print)*.
  Provenance names its data and revision, not `tessdata_best`'s.
- **What shapes a page is in the model's recipe** (`vision/models.rs`), as for the others: the size
  the picture is sent at (`PageSize`), a penalty against repeated words where the author asks for
  one, and no instruction at all for the German model, which was trained on the page alone.
- **The German model's signs stay as it writes them** (`⟦…⟧` struck out, `⟨…⟩` inserted, and so on),
  explained in the guide. Turning them into TEI's `<del>` and `<add>` is left for later.
- **A licence is part of a model's catalogue entry** (`licence`: its name and its publisher's page).
  Settings, `kalamu-cli models` and the third-party notices read it there, in place of three lists
  written by hand, and the lists' checks hold its link to the hosts the bundled list names.

## Consequences

- CC BY-SA 4.0 (the German model) binds who distributes or adapts the model. Kalamu does neither:
  it downloads the file at the researcher's request and names its author and licence.
- The three models return text alone: no ALTO, PAGE XML or searchable PDF.
- None was tried on a graphics card, nor on a Mac. They are offered Vulkan because their
  architectures run there: the German model is LightOnOCR-3 1B's, Nuqta's is Soma-1X Lite's; the
  Urdu model's (Qwen3-VL) is new to Kalamu and is the one to try first.
- An installed copy older than this lists the three models as unable to run, and *Hebrew (older
  print)* among every model's languages.
