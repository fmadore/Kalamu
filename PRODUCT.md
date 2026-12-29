# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

(A Tauri 2 desktop app for Windows, x64 and ARM64, macOS on Apple Silicon, and Linux on x86-64;
the interface is a SvelteKit web front end in the system's webview (WebView2 on Windows, WebKit on
macOS and Linux), distributed through the Microsoft Store, and on GitHub as unsigned Windows
installers, a signed, notarised macOS disk image, and a Debian package and an AppImage for Linux.)

## Users

Researchers who are not technical: historians and social scientists, many uncomfortable
installing or configuring software, working on their own Windows laptops or Macs. Their material is
archival: scanned newspapers and reports, handwritten letters, Arabic and Ajami manuscripts,
and oral-history interviews, often in French, English, Arabic and West African languages. They
run long batches (a folder of interviews, a 400-page scan) over hours, then check the results
against the sources.

## Product Purpose

Kalamu turns recordings and scanned or handwritten documents into text (transcription,
OCR and HTR in one "extract text" task) and analyses texts with fields the researcher defines
(a summary, the people and places named, a tone), using the AI
provider the researcher chooses (Google Gemini, OpenAI, Anthropic Claude, Mistral), a server of
their own (Ollama or an OpenAI-style server), or offline: Whisper for recordings, Tesseract or
small OCR vision models for printed pages, Gemma 4 small language models for analyses, tables of
contents, corrections and translations, and EmbeddingGemma 2 for search by meaning. Success is
trustworthy text the researcher has checked against the source, produced without losing work or
paying twice.

## Positioning

- **Checking against the source.** Results are reviewed side by side with the page or the
  recording; corrections are kept apart from the AI output, which is never overwritten, and
  `provenance.json` records model, prompt, settings, and what was reviewed or corrected.
- **Your files, your provider.** A desktop app: files go straight from the computer to the
  provider the researcher picks, under their own key, with nothing sent to the author; offline
  Whisper, Tesseract and the OCR models keep sensitive recordings and scans on the computer.
- **Never lose or repay work.** Every piece is cached and resumable after a close, a crash or a
  lost connection; costs are estimated before starting; jobs can keep running from the
  notification area or the menu bar.

## Operating Context

- Long-running jobs watched intermittently; the window may be closed while work continues.
- The review view is where most attention goes: a scan or player on one side, text on the other,
  page by page, with comparison of two or more models on difficult material.
- Inputs: PDF, JPEG, PNG, TIFF, audio (MP3, M4A, WAV, …), video, plain text, Word, LibreOffice.
- Outputs written beside the sources: `.txt`, `.md`, `.docx`, `.json`, `.xlsx`, `.csv`, `.srt`,
  `.vtt`, searchable PDF, ALTO XML, PAGE XML (Tesseract, Mistral OCR or LightOnOCR-3) and
  REFI-QDA (`.qdpx`), each with `provenance.json`.

## Capabilities and Constraints

- Seven tasks: extract text (printed and handwritten), transcribe audio or video (and public
  YouTube links), analyse texts (including interview analysis, document screening and
  register/directory tables), build detailed tables of contents, correct existing text, translate
  a text and answer closed questions about each file (*Quick decision*).
  Comparison mode runs several models over the same sources. A job's settings can be saved as a
  pipeline or chained into multi-step workflows.
- Must stay friendly to researchers who are not technical: plain words, ready-made starting
  points, advanced choices folded away.
- Interface in English and French; every visible string lives in translation files, so German
  can follow without code changes.
- Front end talks to the Rust core only through typed commands and events; no business logic
  in the interface.
- Must work in light and dark themes and follow the system's theme by default.
- The name is Kalamu, Swahili for pen (from the Arabic *qalam*), reserved in Partner Center on
  28 October 2026. It replaced the working name Scriptorium, too close to eScriptorium, the
  HTR platform used by the same researchers.

## Brand Commitments

- An independent project by Frédérick Madore (University of Bayreuth). It is not associated
  with Live Translation or with ZMO, and must not borrow their identity; `zmo-ai-pipelines` is
  only one of its reference code bases.
- The identity is "warm graphite" (DESIGN.md): the app icon is two witnesses, a handwritten
  sheet behind its transcription with one line under the highlighter.

## Evidence on Hand

- Real sample material appears only in the development preview (`?mock`): a 1957 bulletin and
  an interview; no user testimonials, statistics or institutional endorsements exist and none
  may be invented.

## Product Principles

1. The source is the authority: every result can be checked against the page or recording it
   came from, and the AI's own output is never silently replaced.
2. Nothing is lost: interruptions, closures and failures cost at most the piece in progress.
3. The researcher stays in control of where files go and what it costs.
4. Plain words for non-specialists: warnings and tips explain what to do, not how it works.
