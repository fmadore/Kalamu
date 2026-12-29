---
title: Getting started
lede: This guide goes with you from installing Kalamu to exporting a text you have checked.
description: "The guide to Kalamu, the free desktop app that reads scans and handwriting, transcribes interviews and analyses texts: what you need and where to begin."
---

[Français](fr/index.md)

Kalamu is a free desktop app for Windows, macOS and Linux. It reads scans and handwriting and transcribes recordings, then corrects, translates and analyses the text. The
work is done by an online provider you choose, or by a model on your own computer. You check every result beside its source.

![A page of a document beside the text two models read from it, their differences highlighted](../store/screenshots/windows/en/01-comparison.png)
*The review: the source on the left, the text beside it, and what two models read differently in yellow.*

## Where to begin

[Install Kalamu](install.md), then run [your first job](first-job.md) on two or three pages. After that, go to what you have:

| You have | Read |
| --- | --- |
| Photographs of an archive | [Prepare your files](prepare-files.md), then [Extract text](extract-text.md) |
| Interviews | [Transcribe audio](transcribe.md), then [An interview](analyse.md#an-interview) |
| Newspapers, a register, a file of many papers | [Detailed table of contents](contents.md), or [one row per entry](analyse.md#a-register-or-a-directory-as-a-table) |
| Articles and books to sort | [Which of these speak of my question?](projects.md#which-of-these-speak-of-my-question) |
| A bibliography to take into Zotero | [Extract bibliographic references](references.md) |
| Texts that are ready | [Analyse texts](analyse.md), or [translate them](correct.md#translate-a-text) |

## What you need

- **A computer.** Windows 11 (Intel, AMD or Snapdragon), a Mac with Apple Silicon and macOS 14 or later, or an x86-64 Linux PC with a recent distribution, such as Ubuntu 24.04 or
  Debian 13.
- **Something to do the reading**, which is one of these:
  - an **API key** from Google (Gemini), OpenAI, Anthropic (Claude) or Mistral. It is a password the provider gives you, so that Kalamu can use its models on your account. You pay the provider for
    what you use, usually a few cents for a first job. Kalamu itself is free, and takes nothing;
  - an **offline model**, downloaded once from inside the app. Nothing is sent and nothing is paid, but it is slower and makes more mistakes than the best online ones. See
    [Working offline](offline.md);
  - a **server you have access to**, if your university runs models for its members or a computer in your office runs Ollama. See [Ollama and other servers](other-servers.md).

You need no Python, no command line and no Kalamu account.

## Three things to know before you start

- **A model can be fluent and wrong.** It can skip a line, modernise a spelling or write a name that is not on the page, and look just as sure of itself. Always compare a sample with the source before
  you rely on a result.
- **What the model wrote is never overwritten.** Your corrections are kept beside it, and every export says which model, prompt and settings produced the text.
- **You never pay twice for the same work.** Results are saved page by page. A job that stops goes on where it was, and asking the same thing again with the same settings costs nothing.
