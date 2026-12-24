---
title: Getting started
lede: Kalamu is a free desktop app for Windows, macOS and Linux. It reads scanned and handwritten documents and transcribes recordings, then corrects, translates and analyses the text, with the AI provider you choose or offline, and lets you check every result against its source.
description: "The guide to Kalamu, the free desktop app that reads scans and handwriting, transcribes interviews and analyses texts: what you need and where to begin."
---

[Français](fr/index.md)

This guide takes you from installing Kalamu to exporting results you have checked. Each chapter
stands on its own; if you are new, read this one, then [Your first job](first-job.md).

![A page of a document beside the text two models read from it, their differences highlighted](../store/screenshots/windows/en/01-comparison.png)
*The review: the source on the left, the text beside it, and what two models read differently in yellow.*

## What you need

- **A computer**: Windows 11 (Intel, AMD or Snapdragon), a Mac with Apple Silicon and macOS 14
  or later, or an x86-64 Linux PC (Ubuntu 24.04 or later, Debian 13, or another recent
  distribution).
- **One of two things to do the reading**:
  - an **API key** from Google (Gemini), OpenAI, Anthropic (Claude) or Mistral. You pay the
    provider for what you use, usually a few cents for a first job. Kalamu itself is free and
    takes nothing; or
  - an **offline model**, downloaded once inside the app: Whisper for recordings, Tesseract for
    clean print, small vision and language models for harder pages and for analyses. Nothing is
    sent and nothing is billed, but they are slower and weaker than the cloud models. See
    [Working offline](offline.md).

If your university runs models for its members, or a computer in your office runs Ollama,
Kalamu can use those too: see [Ollama and other servers](other-servers.md).

You do not need Python, the command line, or a Kalamu account.

## Three things to know before you start

- **AI output can be fluent and wrong.** A model can skip a line, modernise a spelling or write
  a name that is not on the page, and it will look just as confident. Kalamu is built around
  checking: always compare a sample with the source before you rely on a result.
- **What the model wrote is never overwritten.** Your corrections are kept beside it, and every
  export records which model, prompt and settings produced the text.
- **You never pay twice for the same work.** Results are saved page by page. A job that stops
  resumes where it was, and asking the same thing again with the same settings costs nothing.
