---
layout: guide
title: Getting started
nav: Getting started
order: 1
lede: Kalamu is a free desktop app for Windows, macOS and Linux. It reads scanned and handwritten documents and transcribes recordings, then corrects, translates and analyses the text, with the AI provider you choose or offline, and lets you check every result against its source.
description: Install Kalamu, add an API key or an offline model, and find your way around the app.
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

## Install

**Windows.** Install Kalamu from the
[Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H), which signs it and keeps it up
to date. From a terminal, `winget install 9MXT5555BZ1H -s msstore` installs the same copy.

If your computer cannot use the Store, download the installer from the
[releases page](https://github.com/fmadore/Kalamu/releases): `Kalamu_<version>_x64-setup.exe`
for Intel and AMD PCs, `Kalamu_<version>_arm64-setup.exe` for Snapdragon laptops. These two are
not signed yet, so check the file first, as the release's notes explain under *Checking a
download*: its SHA-256 must match its line in `SHA256SUMS`. Windows SmartScreen then warns the
first time: choose **More info**, then **Run anyway**.

**macOS.** Download `Kalamu_<version>_aarch64.dmg` from the
[releases page](https://github.com/fmadore/Kalamu/releases), open it and drag Kalamu to
Applications. The app is signed and notarised by Apple, so macOS opens it after its usual
question about an app from the internet.

With [Homebrew](https://brew.sh), one command installs the same disk image, puts `kalamu-cli`
on your `PATH`, and `brew upgrade` follows each release:

```sh
brew install --cask fmadore/tap/kalamu
```

**Linux.** On Ubuntu 24.04 or later, Debian 13 or a system built on them, download
`Kalamu_<version>_amd64.deb` from the [releases page](https://github.com/fmadore/Kalamu/releases),
check it against `SHA256SUMS`, and install it with `sudo apt install ./Kalamu_<version>_amd64.deb`
(or by opening it in your software centre). On another distribution recent enough (a C library of
version 2.39 or later, such as Fedora 41), download `Kalamu_<version>_amd64.AppImage`, make it
executable and open it. Kalamu runs on x86-64 computers only. Its tray icon shows where the desktop
shows one; on GNOME, Ubuntu's AppIndicator extension provides it. Closing the window quits Kalamu,
after asking whether to keep a running job going.

## The first launch

The first time Kalamu opens, with no key saved and nothing installed on the computer, it opens
on **Settings** with **Welcome to Kalamu**. Choose **Recording**, **Scan or photo**,
**Existing text** or **YouTube link** to see where your material goes and what it
costs. Exploring these choices sends nothing and starts no download. For a public
YouTube link, only the online option applies. Adding the link in **New job** asks
YouTube for the title. Google bills by duration when you run the job.

**Go straight to settings** skips the introduction. **Show setup choices** brings
it back while you have no key or installed model. For files on your computer you
can choose either route.

- **Use a model on this computer**: free, with no account, and nothing leaves your computer.
  The model is downloaded once and is slower than an online one. See
  [Working offline](offline.md).
- **Add a key from an online provider**: faster and often more accurate. You open an account
  with the provider, which charges for what you use, and your files are sent to it. See below.

Once either is in place, Kalamu no longer opens on Settings. **Read the guide**, in the welcome,
the **Glossary** and **Settings › About**, opens this guide in the language of the interface.

## Find a setting

Open **Settings** and type in **Find a setting**. Try *backup* for your safety copies or
*monthly budget* for your spending limit. Choose a result to go there. The search runs on
this computer, costs nothing and changes no settings. In a narrow window, choose a section
from the list. **General** starts with the theme, language and both text sizes.

In **Storage**, check the latest safety copy before opening a copy. In **Spending**, the
figure beside the monthly limit stays on this month even when you view an earlier year.

## Add an API key

1. Open **Settings** (<kbd>Ctrl</kbd> <kbd>,</kbd> on Windows and Linux, <kbd>⌘</kbd> <kbd>,</kbd>
   on a Mac), then **API keys**.
2. Beside the provider you want, **Get a key** opens the provider's own page, where you create
   the key. Copy it. (The Mac App Store version omits this button; open the provider's website in
   your browser to create and copy the key.)
3. Paste the key and choose **Save**. Kalamu tests the key and reports how many models it can
   use. For a saved key, **Test** asks the provider again without sending your documents.
   Choose **Change** to enter a replacement. **Cancel** keeps the saved key.

The key is kept in Windows Credential Manager, the macOS Keychain or, on Linux, your desktop's
keyring (GNOME Keyring or KWallet, through the Secret Service), never in a file of Kalamu's, and is sent only to its provider. On Linux a keyring must be open: if none is, as after a
login without a password, Kalamu says so and saves nothing until you create or unlock one. Your files go straight from your computer to that
provider; they never pass through a server of Kalamu's, because there is none.

**Remove**, beside a saved key, asks first: the key is deleted from Windows Credential Manager,
the macOS Keychain or your desktop's keyring, and using that provider again means pasting a key again. **Cancel** keeps it.

> **Which provider?** Any of them reads print and handwriting well. If you have no preference,
> start with the one your institution already has an agreement with, or with Gemini, whose
> smaller models are cheap enough to try freely. You can add several keys and
> [compare models](review.md#compare-models) on your own documents, which tells you more than
> any ranking.

## Find your way around

The sidebar on the left holds everything:

| Where | What it is for |
| --- | --- |
| **New job** | Choose files, a model and a prompt, see the estimated cost, and start. |
| **Projects** | Your documents grouped by research project, with every reading made of them, a search, a dictionary of names and a list of what still needs checking. |
| **Workflows** | Several steps run one after another: read the text, check it, then analyse it. |
| **All jobs** | Every job you ran, to search, sort, rename or delete. |
| **Prompts** | The instructions models are given: the ones Kalamu ships and your own. Its **Question sets** tab holds the questions of a [quick decision](quick-decision.md). |
| **Settings** | API keys, offline models, other servers, spending, storage, language, theme and text size. |
| **Glossary** | Plain explanations of the words these tools use, from OCR to hallucination. |

**All jobs** and its count stay above the list as you scroll. A paused or interrupted
job shown under **To resume** appears only once in the sidebar. Select its name to see
where it stopped, or choose **Resume** to continue with the same provider. Opening the
job sends nothing and costs nothing. Resuming can send the remaining work to the
provider and incur charges.

In **All jobs**, check two rows and choose a project under **Add to a project…**.
When the toolbar closes, the keyboard returns to the first selected row. To rename
one job, open its actions menu and choose **Rename**. Press <kbd>Enter</kbd> to save
or <kbd>Escape</kbd> to cancel. Both return to the row’s menu button. If the new
name no longer matches your search, focus returns to the search field.

In **Workflows**, look under **Runs** above the examples for a step waiting for you.
A job can be done while the next step waits for your review. If several steps use a
model with a suggested replacement, one notice lists the steps. You decide separately
for each step whether to switch.

Choose **Keyboard** in the **Glossary**, in a term’s help bubble or in **Settings › About**
to go straight to the shortcuts for your system.

From the keyboard, the first press of <kbd>Tab</kbd> shows **Skip to main content**: press
<kbd>Enter</kbd> to go past the sidebar straight to the screen's own controls. On a Mac,
<kbd>Tab</kbd> stops at text fields only unless *Keyboard navigation* is turned on in System
Settings › Keyboard; <kbd>Option</kbd>+<kbd>Tab</kbd> stops at every control.

## Three things to know before you start

- **AI output can be fluent and wrong.** A model can skip a line, modernise a spelling or write
  a name that is not on the page, and it will look just as confident. Kalamu is built around
  checking: always compare a sample with the source before you rely on a result.
- **What the model wrote is never overwritten.** Your corrections are kept beside it, and every
  export records which model, prompt and settings produced the text.
- **You never pay twice for the same work.** Results are saved page by page. A job that stops
  resumes where it was, and asking the same thing again with the same settings costs nothing.
