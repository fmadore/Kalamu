---
title: Install Kalamu
lede: "Install the app on Windows, macOS or Linux, then choose who does the reading: a model on your computer or an online provider."
description: Install Kalamu on Windows 11, macOS or Linux, then download an offline model or add an API key from Google, OpenAI, Anthropic or Mistral.
---

[Français](fr/install.md)

## Windows

Install Kalamu from the [Microsoft Store](https://apps.microsoft.com/detail/9MXT5555BZ1H), which signs it and keeps it up to date. From a terminal, this installs the same copy:

```sh
winget install 9MXT5555BZ1H -s msstore
```

If your computer cannot use the Store, take the installer from the [releases page](https://github.com/fmadore/Kalamu/releases): `Kalamu_<version>_x64-setup.exe` for Intel and AMD PCs,
`Kalamu_<version>_arm64-setup.exe` for Snapdragon laptops. These two are not signed yet:

1. Check the file first, as the release's notes explain under *Checking a download*. Its SHA-256 must match its line in `SHA256SUMS`.
2. Windows SmartScreen warns the first time. Choose **More info**, then **Run anyway**.

## macOS

Download `Kalamu_<version>_aarch64.dmg` from the [releases page](https://github.com/fmadore/Kalamu/releases), open it and drag Kalamu to Applications. Apple has checked and notarised it, so macOS opens it after its usual
question about an app from the internet.

With [Homebrew](https://brew.sh), one command installs the same app and puts `kalamu-cli` on your `PATH`. After that, `brew upgrade` follows each release:

```sh
brew install --cask fmadore/tap/kalamu
```

## Linux

Kalamu runs on x86-64 computers. Take the file for your system from the [releases page](https://github.com/fmadore/Kalamu/releases) and check it against `SHA256SUMS`.

- **Ubuntu 24.04 or later, Debian 13, or a system built on them**: `Kalamu_<version>_amd64.deb`. Open it in your software centre, or type this in a terminal opened in the folder that holds it:

  ```sh
  sudo apt install ./Kalamu_*_amd64.deb
  ```

- **Another recent distribution**, such as Fedora 41: `Kalamu_<version>_amd64.AppImage`. Make it executable and open it. It needs a C library of version 2.39 or later.

On GNOME, Ubuntu's AppIndicator extension shows Kalamu's icon in the top bar.

## Update Kalamu

The Microsoft Store updates Kalamu by itself. Any other copy says when a version is available, at the foot of the sidebar and in **Settings › About**, where **What's new, and the download** opens its page. Install it over the one you have, or run `brew upgrade` if it came from Homebrew. Your jobs, corrections, settings and keys stay.

## The first launch

With no key saved and no model installed, Kalamu opens on **Settings** with **Welcome to Kalamu**. Choose **Recording**, **Scan or photo**, **Existing text** or **YouTube link** to see where your material would go and what it would cost.
Looking sends nothing and downloads nothing. **Go straight to settings** skips it.

There are two ways to go on:

- **Use a model on this computer.** It is free, needs no account, and nothing leaves your computer. The model is downloaded once and is slower than an online one. See [Working offline](offline.md).
- **Add a key from an online provider.** It is faster and often more accurate. You open an account with the provider, which charges for what you use, and your files are sent to it.

You can have both, and choose for each job. A YouTube video needs an online model. Once one or the other is in place, Kalamu no longer opens on Settings.

## Add an API key

1. Open **Settings** (<kbd>Ctrl</kbd> <kbd>,</kbd> on Windows and Linux, <kbd>⌘</kbd> <kbd>,</kbd> on a Mac), then **API keys**.
2. Beside the provider you want, **Get a key** opens the page where the provider creates it. Copy it. (The Mac App Store version has no such button: go to the provider's website in your browser.)
3. Paste the key and choose **Save**. Kalamu tests it and says how many models it can use.

> **Which provider?** Any of them reads print and handwriting well. If you have no preference, take the one your institution already has an agreement with, or Gemini, whose smaller models are cheap enough to try freely. You can add several
> keys and [compare models](review.md#compare-models) on your own documents, which tells you more than any ranking.

### Where the key is kept

The key is kept by your system: in Windows Credential Manager, in the macOS Keychain or, on Linux, in your desktop's keyring (GNOME Keyring or KWallet). It is never written in a file of Kalamu's, and is sent only to its provider. Your files go
straight from your computer to that provider too: there is no Kalamu server in between.

- **Test** asks the provider again, without sending any document.
- **Change** replaces the key, and **Remove** deletes it from your system after asking.
- On Linux, a keyring must be open. If none is, as after a login without a password, Kalamu says so and saves nothing until you create or unlock one.
