# 2026-11-28 · A diagnostics file, a bug form for both systems, and a crash's names

## Context

*Report a problem* opened GitHub's forms and left the rest to the researcher: find the logs
folder, know which file to send, and judge what in it is safe to make public. The bug form
asked for "Windows version and PC", with no word for a Mac and no request for logs. Release
builds were stripped (`strip = true`), so `panic.log`'s backtrace named no function on a Mac
and, on Windows, where names live only in a PDB the linker no longer wrote, none either; the
[shell's decision](2026-11-10-shell.md) left that open until the Mac build's size was known.
`panic.log` had no limit (#288). The logs hold paths, and a home path holds a user name.
[The interface's net](2026-11-25-interface-net.md) already cuts an interface error down before
it is logged; the same care is needed for everything that leaves the computer in a report (#289).

## Decision

- **Save a diagnostics file…**, beside *Report a problem* in Settings › About, writes one zip
  where the researcher chooses. A dialog lists each file it holds, in the interface's words with
  its name and size, and what it never holds, before anything is saved. Kalamu sends nothing.
  It is offered in every build, the Mac App Store's too: unlike the support link, which that
  build hides (App Review Guideline 3.1.1), it involves no payment, and the save panel grants
  the one file chosen, which is written straight, not through a temporary file beside it.
- **What it holds**: `README.txt` (in English, for whoever reads it, not interface text);
  `about.json` (the app's version and build, the system's name and version, where the copy came
  from, the webview's version, FFmpeg's, llama.cpp's and Tesseract's, the offline models
  installed, where each runs, the graphics processor found, and for each server of the
  researcher's own only its kind, whether it is on this computer, whether a key is saved and how
  many models it has); `settings.json` (the settings, every folder chosen replaced by
  `(a folder chosen)`); the seven newest daily logs, the last 2 MB of each; `panic.log` and
  `panic.log.old`.
- **Every text cut down, line by line, in a new crate**, `crates/diagnostics`, which decides
  what goes in, cuts it and lays out the zip, with no I/O beyond the writer it is handed. The
  shell gathers (files, versions, the servers, the user name) and writes. The rules: a web
  address keeps its host and path, and loses what follows `?` or `#` and any name and password;
  a host on this computer or the local network (an IP address, `localhost`, a name without a
  dot, `.local`, `.lan`, `.home`, `.internal`) or one of the researcher's servers becomes
  `(a server's address)`. A path keeps its last two parts, and the part after `Users` or `home`
  becomes `(user)`. What follows `Bearer`, `key=`, `token=`, `x-api-key:` and the like becomes
  `(a key)`, and so does a word shaped like a key (`sk-…`, `AIza…`, or 32 characters or more
  mixing capitals, small letters and digits, providers' ids such as `msgbatch_…` excepted). A
  log field named for text (`text=`, `answer=`, `prompt=`, `body=`…) and a quoted passage of
  more than 40 characters or five words (a shortened path excepted) become `(text left out)`.
  The user name, from the system and the home folder, and the servers' names and addresses
  become `(private)` wherever they are left. A line keeps 1,000 characters.
- **Why a crate.** The shell owns logs and settings, but it does not compile where much of the
  work is done, and what must not be wrong here (that the file holds no key and no document
  text) has to be tested on every pull request. No crate below had this job: `export` turns
  results into formats, `core` holds no I/O. `diagnostics` depends on no internal crate; the
  app depends on it. The architecture table and `crates/core/tests/architecture.rs` say so.
- **The paths keep two parts, not one.** The folder above a file says which of Kalamu's places
  failed (`…\Kalamu Data\kalamu.sqlite`, `…\snapshots\…`); a researcher's folder name above a
  file of theirs is kept too. The user name never is, and the researcher sees the list and can
  open the zip before attaching it.
- **The bug form** asks for the system from a list (Windows x64, Windows ARM64, macOS (Apple
  Silicon)), where the copy came from (Microsoft Store, the installer, the Mac App Store, the
  disk image, or not sure), the system's version as an optional field with where each system
  shows it, and the diagnostics file, with where it is saved from.
- **A crash's names.** `strip = "debuginfo"` replaces `strip = true`: the Mac's executable keeps
  its symbol table, so `panic.log` names each function with no file to ship or keep. Release
  builds carry no debug information either way, so no file or line. On Windows the names are in
  a PDB, never in the executable, and a strip makes the linker write none: the Windows build sets
  `CARGO_PROFILE_RELEASE_STRIP=none` (`.github/actions/windows-packages`), the linker writes
  `kalamu.pdb`, and the release attaches it zipped
  (`Kalamu_<version>_<arch>-symbols.zip`), checksummed and attested as the other assets. It is
  not shipped: the installers would grow by its size for a file few will need. A release asset
  rather than a workflow artifact, since artifacts expire within 90 days and a copy stays in
  use far longer.
- **`panic.log` writes the backtrace in full** (`{:#}`): every frame with its address, and a
  line with the version, the build and the address `record_panics` was loaded at, its anchor.
  On Windows, without the PDB beside the executable, the frames are addresses; the anchor's
  address less `record_panics`' address in that release's PDB is where the program was loaded,
  and each frame's address less that is its offset in the PDB. With the PDB unzipped beside
  `Kalamu.exe`, the next crash names its frames.
- **`panic.log` is bounded** (#288, done here since it is next to this code): past 512 KB it is
  renamed `panic.log.old`, replacing the earlier one, before the next crash is written, and
  one crash's record keeps 64 KB.
- **A crash on request.** Started with `KALAMU_PANIC_TEST` set, the app panics once logging has
  started, so a packaged build's `panic.log` can be checked. Nothing else reads the variable;
  it is in every build, since the packaged build is the one to check.

## Consequences

- `docs/privacy.md` says what the file holds and how it is cut down, and what `panic.log`
  holds, effective 28 November 2026. The guide's Help page, in English and French, says where
  the button is, what the file holds and that nothing is sent or paid.
- Two commands, `diagnostics_contents` and `save_diagnostics`, in their four places and the
  development mock (`mockDiagnostics.ts`). `crates/media` gains `Ffmpeg::version`, and
  `LlamaHost::version` is public. Each platform file gains `copy_source` and `system_version`
  (`ver` on Windows, `SystemVersion.plist` on macOS, read by functions of the new crate).
- The zip's crate is the version and features `rust_xlsxwriter` already builds (zip 9.8.1,
  `deflate`); 9.9.0 is out, and Dependabot moves both.
- The release grows two assets of a few megabytes each, not required by `publish`.
- The cutting is by shape, not by meaning: a document's sentence that a provider's error quoted
  without quotation marks, outside a text field, would stay; a key of only small letters and
  digits would too. The logs' rule (no document text, no keys) is what keeps them out; this is
  the second net.

## Not tried

- The shell does not compile in the container this was written in: the commands, the platform
  functions, the panic hook's changes and the Windows action's PDB step are checked by CI first.
- The Mac's size with the symbol table, and whether `panic.log` then names its frames
  ([mac-test-day.md](../mac-test-day.md), D4 and D5); if the size is too much, `strip = true`
  comes back for macOS through `CARGO_PROFILE_RELEASE_STRIP` in its job, as Windows does the
  reverse.
- That the linker writes `kalamu.pdb` with `strip = "none"` on both Windows runners, that the
  MSIX and the installer do not pick it up, and that a crash names its frames with the PDB
  beside the executable ([windows-test-pass.md](../windows-test-pass.md), G15).
  1.13.0-rc2's PDB named Rust's own frames but none of Kalamu's: with no debug information it
  held only public symbols, which Kalamu's functions are not, so each frame took the nearest
  public name. The Windows build now also sets `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`,
  whose names, files and lines go to the PDB alone; the executable is unchanged but for the
  PDB's id. Not yet seen in a release candidate.
- The diagnostics file from the Microsoft Store's copy and the Mac App Store's, where the logs
  and the file chosen live in each store's container.
