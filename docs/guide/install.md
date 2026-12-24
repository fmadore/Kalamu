---
title: Install Kalamu
lede: "Install the app on Windows, macOS or Linux, then choose who does the reading: a model on your computer or an online provider."
description: Install Kalamu on Windows 11, macOS or Linux, then download an offline model or add an API key from Google, OpenAI, Anthropic or Mistral.
---

[Français](fr/install.md)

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
