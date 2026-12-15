# 2026-12-15 · The command line in the app

## Context

`kalamu-cli` ([decision](2026-12-12-a-command-line-beside-the-app.md)) was built and tested on
every system but carried by no installer: a researcher had to build it from the source code. The
plan for [#345](https://github.com/fmadore/Kalamu/issues/345) (comment of 13 December) puts it
next in the direct installers, beside the app as llama.cpp's programs are, then gives it a
*Command line* section in Settings that says where it is and makes it reachable from a terminal.
A program inside an app bundle or an installation folder is not on the `PATH` by itself, and
putting it there changes something outside Kalamu's own folders. The issue asks for that to be
decided first: what the app may change outside its folders, and how it is undone.

## Decision

### Where each package puts it

- **Windows installers (x64, ARM64):** `cli\kalamu-cli.exe` in the installation folder
  (`%LOCALAPPDATA%\Kalamu\cli`), a folder of its own, so that the folder put on the `PATH` holds
  the command line alone and not FFmpeg, ffprobe or llama.cpp's programs, which would then shadow
  or be shadowed by the researcher's own. The command line finds those programs in the folder
  above it (`headless/folders/windows.rs` looks in `.` then `..`). Shipped as a resource of the
  installer (`tauri.cli.windows.conf.json`, merged after the architecture's own configuration,
  for the installer only), removed by the uninstaller with the rest. Not signed, as the
  installer is not.
- **macOS disk image:** `Kalamu.app/Contents/MacOS/kalamu-cli`, a sidecar like FFmpeg's, so the
  bundler signs it with the Developer ID and the hardened runtime and Apple notarises it with the
  app. Its own configuration (`tauri.cli.macos.conf.json`) lists every sidecar again, because a
  configuration merged later replaces a list rather than adding to it; the Mac App Store's build
  keeps `tauri.ffmpeg.conf.json` alone. `headless/folders/macos.rs` resolves the program's own
  path through a symbolic link before looking beside it, since macOS reports the link's path.
- **Linux `.deb`:** `/usr/bin/kalamu-cli`, beside `/usr/bin/kalamu`, a file of the package that
  `dpkg` installs and removes: on the `PATH` from the installation, with nothing for Kalamu to
  change or undo. It finds the bundled programs in `/usr/lib/Kalamu/bin`, as the app does.
- **Not carried:** the AppImage, the Microsoft Store's package and the Mac App Store's build.
  An AppImage is one file mounted while it runs, at a new place each time: a program inside it
  cannot be called from a terminal, and carrying it would only make every download larger.
  The stores' packages each need work of their own (below). Settings says so in each, and the
  guide's page points to the installer, the disk image or the `.deb`.

### What the app may change outside its own folders

One thing per system, only when the researcher presses the button in Settings › General ›
*Command line*, and undone by the same section:

- **Windows: the user's `PATH`.** The command line's folder is added at the end of the `Path`
  value in `HKEY_CURRENT_USER\Environment`, the researcher's own, never the machine's: no
  administrator, no elevation prompt. At the end, so nothing the researcher already has is
  shadowed. The value keeps its kind (`REG_EXPAND_SZ`, so entries such as `%USERPROFILE%\bin`
  still expand), every other entry is left as it was, character for character, and an entry
  already there is not added twice. Windows is then told the environment changed
  (`WM_SETTINGCHANGE`), so terminals opened afterwards find `kalamu-cli`; a terminal already open
  keeps its old `PATH` and the section says so. *Remove from the PATH* takes out exactly that
  entry, compared without regard to case or a final backslash, and nothing else.
- **macOS: one symbolic link, `/usr/local/bin/kalamu-cli`,** to the program inside the app.
  `/usr/local/bin` is on the `PATH` of every shell on every Mac (`/etc/paths`), so nothing else
  is needed. Weighed: `~/.local/bin` needs no password, but it is not on a Mac's `PATH` unless a
  shell's profile adds it, and editing a researcher's `~/.zprofile` is a larger change, harder to
  undo, than one link; `/opt/homebrew/bin` is Homebrew's. On most Apple Silicon Macs
  `/usr/local/bin` belongs to the system, so macOS asks for an administrator's name and password
  in its own dialog, and the section says so before; where the folder is the researcher's to
  write (a Mac that had Homebrew on Intel), nothing is asked. Kalamu never writes the password
  and never keeps it. A researcher who is not an administrator copies the program's path
  instead, which the section offers on every system. A link already there that is not Kalamu's
  (another program named `kalamu-cli`, a file) is never replaced or removed: the section says
  it is taken. A link is Kalamu's when it leads to a `kalamu-cli` in an app bundle's
  `Contents/MacOS`; moving `Kalamu.app` leaves it leading nowhere, which the section shows,
  offering to make it again.
- **Linux:** nothing. The `.deb` puts the program on the `PATH` itself; the section says where.
- **Never:** a shell's profile file, the machine's `PATH`, another program's file, or a change
  made at installation or launch without the researcher asking (the one exception is below).

Nothing about it is kept in Kalamu's settings: the section reads the `PATH` or the link each
time it opens, so what it shows cannot drift from what the system has, and a change made by
hand (the entry removed in Windows' own dialog, the link deleted in a terminal) is simply seen.

### How it is undone when Kalamu goes

- **Windows:** the uninstaller removes the `PATH` entry if it is there (an installer hook,
  `src-tauri/nsis/command-line.nsh`). The installer of a new version runs the old uninstaller
  when the researcher chooses to uninstall first, so the uninstaller notes in Kalamu's own
  registry key (`HKCU\Software\Frédérick Madore\Kalamu`, which Tauri's installer already keeps)
  that it removed the entry, and the next installation puts it back and clears the note: an
  update keeps what the researcher chose. *Delete the app data* in the uninstaller removes that
  key, note included. A `PATH` longer than the installer can read whole (1,023 characters) is
  left alone rather than shortened, and the entry then stays, leading to a removed folder,
  which Windows ignores.
- **macOS:** a Mac app has no uninstaller. Dragging Kalamu to the Bin leaves the link leading
  nowhere: harmless (`kalamu-cli` then reports no such file), and removed by *Remove the link*
  before, or by `sudo rm /usr/local/bin/kalamu-cli` after; the guide says both.
- **Linux:** removing the `.deb` removes `/usr/bin/kalamu-cli` with it.

### Where the section does not apply

Store builds (Microsoft Store, Mac App Store), the AppImage, and a development build with no
program beside it each say so, rather than offering a button that fails. The Microsoft Store's
package would need an execution alias (`uap5:AppExecutionAlias`) in its manifest: the alias puts
`kalamu-cli` on the `PATH` with the package's identity, so it would read the same redirected
data folder as the app, and the package would carry the program as the installer does. The Mac
App Store's build would need the program sandboxed with its own entitlements and an app group
shared with the app, since its data folder is inside the app's container, which a program
outside the sandbox cannot reach (the guide's `--data-dir` note). Both stay for later, as the
plan has them.

## Consequences

- Packaging: `scripts/build-kalamu-cli.mjs` builds the program for a target and puts it where
  each configuration looks (`src-tauri/binaries/`); the Windows and Linux packaging actions and
  the macOS release job build it, the Windows installer and the `.deb` carry it, and their checks
  look for it. The third-party notices cover the crates the command line adds (`clap`).
- The shell: `src-tauri/src/platform/command_line/`, one file per system with the same items,
  what the section shows and the change itself; three commands (`command_line`,
  `put_command_line_on_path`, `take_command_line_off_path`). On Windows, `windows-sys` gains the
  registry and window-message features, no new crate. On macOS, the password is asked through
  `osascript`'s `with administrator privileges`, the path handed as an argument, never written
  into the script.
- What Kalamu sends or keeps does not change: the section reads and changes the system's own
  settings on this computer, sends nothing and stores nothing. `docs/privacy.md` is unchanged.
- Still open: the stores' packages (above), and the command line handing its work to the app
  when the app is open on the same folder (the plan's next step after real batches).
