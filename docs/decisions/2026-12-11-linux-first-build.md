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
- **The packaged app, built as a release is.** With both archives pinned and fetched from
  their releases, `tauri build --bundles deb,appimage` with `tauri.ffmpeg.linux.conf.json` made
  a 48 MB `.deb` and a 194 MB AppImage. Installed on the VM (four processor cores, no graphics
  processor, no sound card), the `.deb`'s app: read a recording's length through `ffprobe`;
  transcribed the sample interview offline with Whisper Small on the processor in under a
  minute; played it in the review through GStreamer to PipeWire (a stand-in output), the
  transcript following the sound; read the French sample page with Tesseract once its language
  was downloaded; and read it with LightOnOCR-3 1B through `/usr/lib/Kalamu/bin/llama-mtmd-cli`
  in 341 seconds on the processor. While each job ran a systemd inhibitor lock named Kalamu
  blocked sleep, and it was gone when the job ended.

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
- **The player plays only what GStreamer's base and good plugins decode** (`Playback::WEBKITGTK`:
  MP3, WAV, FLAC, Ogg Vorbis and Opus); AAC, in `.m4a`, `.aac` and `.mp4`, is converted to FLAC
  by Kalamu's own FFmpeg first, as Ogg is on macOS. The `.deb` depends on those two plugin sets,
  which every desktop distribution installs, and no longer recommends `gstreamer1.0-libav`.
- **The AppImage carries 23 chosen GStreamer plugins, not the build machine's whole set.** By
  default Tauri's AppImage step copies every plugin installed, which on Ubuntu holds the *bad*
  and *ugly* sets and gst-libav, with Ubuntu's FFmpeg and its GPL encoders (x264, x265, Xvid):
  447 programs and libraries in the first AppImage. Kalamu ships an LGPL-only FFmpeg on purpose,
  so `scripts/appimage-gstreamer.sh` gathers only what the player needs, all from GStreamer's
  core, base and good sets (LGPL 2.1 or later), and the build points `GSTREAMER_PLUGINS_DIR` at
  them. The dry run fails if the AppImage carries any other.
- **The AppImage lists every library it carries, with its licence and where to get its
  source**: `scripts/appimage-notices.sh`, run after the build, traces each file to the Ubuntu
  package it was copied from and writes `usr/lib/Kalamu/licenses/APPIMAGE-LIBRARIES.txt` (each
  package, its version, its source package with Ubuntu's address for it, then each copyright
  file), then packs the image again behind the same runtime. A file it cannot trace stops the
  build.
- **The Linux packaging is one action, `.github/actions/linux-packages`**, which `release.yml`
  runs on a tag and `packaging.yml` on pull requests that touch the packaging, in a debug build,
  as Windows has `windows-packages`.
- **The AppImage tried on Fedora 45** (glibc 2.44), in a container on the Ubuntu VM drawing on
  its screen and sound server, with only the libraries a Fedora desktop always has: the window
  opened, Whisper Small transcribed an AAC `.m4a` correctly through the bundled FFmpeg, and the
  review played it through a FLAC copy, its stream running in PipeWire. The AppImage leaves out,
  as AppImages do, what every desktop installs: on a minimal Fedora it asked for `fribidi`,
  `alsa-lib`, `libglvnd-gles` (WebKit stops without `libGLESv2`), `shared-mime-info` and an icon
  theme (GTK stops without them), each part of Fedora Workstation. Where no session bus answers,
  the keyring could not even be opened (`NoDefaultStore`); that now counts as no keyring, like
  the Secret Service's other refusals, so Settings says so rather than showing an error.
- **`libmp3lame` stays in the AppImage**: `libsndfile`, which PulseAudio's client library
  needs, links to it. LAME's library is LGPL, as GStreamer is, and the notice lists it.

## Still to do before #87 can close

Wayland; the offline models on a real graphics card (Vulkan), which no test machine has had;
the first release with `LINUX_PACKAGES` set (it is, since 11 December 2026). Done since this note
was first written: llama.cpp's Vulkan programs and Whisper's Vulkan helper, built for Linux as for
Windows and shipped in both packages, the `.deb` depending on the Vulkan loader (`libvulkan1`) and
recommending Mesa's drivers; the app already looked for them beside itself and fell back to the
processor without matching on the system, so only the builds and packaging changed; the Linux FFmpeg and llama.cpp archives built and pinned, the packaged app's
engines tried (above), the README, guide, privacy policy and website, the AppImage's own
libraries and their licences, and the AppImage on Fedora.
