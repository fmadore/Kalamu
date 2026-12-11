# 2026-12-11 · A first Linux build

## Context

[#87](https://github.com/fmadore/Kalamu/issues/87) proposes Linux x86-64 packages (`.deb` and
AppImage). Before planning it in full, this spike checked how far the platform layers already
carry a third system: a minimal `platform/linux.rs`, the interface's words for Linux, and
`tauri.linux.conf.json`, built and run on an Ubuntu 24.04 virtual machine (GNOME on X11,
WebKitGTK 2.52, no graphics processor).

## Findings

- **It builds and runs unchanged below the shell.** `npx tauri build --bundles deb` built every
  crate on the first try (27 minutes on four cores), Tesseract and Whisper from source included,
  and made a 26 MB `.deb`. Installed with apt and opened from the app grid, the app showed New
  job, Settings and About without a warning in its log; Ubuntu's AppIndicator extension showed
  the tray icon.
- **Folders.** Data in `$XDG_DATA_HOME/kalamu` (`~/.local/share/kalamu`), logs in
  `$XDG_STATE_HOME/kalamu`. WebKitGTK writes its own data into the data folder (`CacheStorage`,
  `WebKitCache`, `localstorage`, `storage`, `mediakeys`, `hsts-storage.sqlite`), so these are
  the window's data a moved data folder leaves behind (`WEBVIEW_DATA`), as `EBWebView` is on
  Windows.
- **The keyring.** `keyring`'s Secret Service store failed with *result not returned from SS
  API* on a session with no login keyring (automatic login, no password): GNOME's daemon ran
  but held no collection, and `keyring` does not ask for one to be made. The interface showed
  the error and kept nothing; no key was written in plain text. Not yet tried: a session with
  an unlocked login keyring, KDE's KWallet, a locked keyring. Since then the platform layer
  tells this case apart (`keychain_missing`: on Linux the Secret Service's `NoStorageAccess`
  and `PlatformFailure`), and the interface says to create or unlock a keyring in the
  desktop's password manager (`keys.no_keychain`) rather than that the keychain refused.
- **Room on the disk.** A release build takes 2.8 GB of `target/`; a debug build of the
  workspace with its tests passed 10 GB before the VM's disk filled. CI's Ubuntu lane removes
  the image's Android SDK, .NET and Haskell toolchains first.
- **The AppImage** needs `patchelf` on the build machine: with `bundleMediaFramework`,
  linuxdeploy's GStreamer plugin patches the libraries it copies, and stops without it. With
  it, the AppImage is 167 MB (WebKitGTK and GStreamer inside) and opens on Ubuntu 24.04 without
  `libfuse2`, which that release no longer installs: its runtime does not need it.
- **What the shell needed.** Windows and macOS shared nothing for ending the programs the app
  starts; macOS's process-id list now lives in `platform/unix.rs` for both macOS and Linux. The
  start-up failure's message names WebKitGTK and its package. `rfd` takes its GTK backend.
  Keeping the computer awake holds a systemd inhibitor through `systemd-inhibit` running
  `tail --pid`, so the lock ends with the app however it ends.
- **The interface.** `platform.ts` tells Linux from the user agent; `forSystem` and `osNames`
  take a third choice (*Show in File Manager*, the desktop's keyring, the tray "if your desktop
  shows one"). Shortcuts are written as on Windows.

- **The bundled programs.** FFmpeg (audio only, LGPL, libopus inside) and llama.cpp's three
  programs build natively on Ubuntu 24.04 with the configurations the other systems use
  (`ffmpeg.yml`'s `build-linux`, `llama.yml`'s Linux entry). FFmpeg links only the C library;
  llama.cpp's programs the C and C++ runtimes. Built on the VM and packed into a `.deb`, they
  were found by the installed app, which logged none of the *not found* warnings earlier
  launches did.

## Decisions

- Closing the window quits when no job runs, as on Windows (`CLOSE_HIDES_WINDOW = false`): a
  desktop without a tray (GNOME without its extension) would otherwise keep a window no one can
  bring back. Opening Kalamu again shows a window hidden while jobs ran (single instance).
- **The bundled programs live in Kalamu's own folder on Linux**, `/usr/lib/Kalamu/bin` (and
  the same place in the AppImage), shipped as resources (`tauri.ffmpeg.linux.conf.json`), not
  as Tauri's sidecars: those go to `/usr/bin` beside the app, where the distribution's
  `ffmpeg` package, or Debian's `llama.cpp`, would clash with them. Where the app looks is a
  platform item (`PROGRAM_FOLDERS`, relative to the executable).
- **Ubuntu 24.04 is the oldest system the packages run on** (its C library, 2.39, is the one
  they ask for): GitHub retires its Ubuntu 22.04 runners in April 2027, so building there would
  not last. Debian 13 and Fedora 41 or later have a C library at least as new.
- **Releases carry Linux packages only while the repository variable `LINUX_PACKAGES` is
  `true`.** Until then `release.yml` skips its `linux` job and `publish` neither waits for the
  packages nor asks for them, so a release is what it was.
- The player uses WebKit's profile for now, its copies FLAC and WAV, which GStreamer's *good*
  plugins play; the `.deb` depends on them and recommends `gstreamer1.0-libav`.

## Still to do before #87 can close

The archives of the Linux FFmpeg and llama.cpp pinned in `scripts/ffmpeg.json` and
`scripts/llama.json` (their workflows run, then their SHA-256 filled); audio playback, offline
OCR and offline Whisper tried in the packaged app; the AppImage tried on a clean machine; the
licences of the libraries the AppImage carries (WebKitGTK, GStreamer and their own) in its
notices; Wayland; the guide, README, privacy policy and store listing. The Whisper helper is
Windows-only, as on macOS: Whisper runs inside the app.
