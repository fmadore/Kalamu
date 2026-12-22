# The stores' screenshots taken by a command

Date: 2026-12-22

## Context

The Microsoft Store's ten screenshots exist in two languages and were taken by hand, from an
installed package, over several sessions: they show different versions, sizes of type and a
sidebar open in some and folded in others. Retaking one meant finding the same page, zoom and
reading again. The runs they show cost money, and a project saved as a file does not hold all of
them: workflow runs and the search by meaning's vectors stay out of it.

The app is already driven in CI, on Windows, as a test build
([decision](2026-11-25-app-driven-in-ci.md)).

## Decision

- **`npm run screenshots:store`** takes the ten scenes, in English and French, from
  the test build driven as the CI flows drive it, on a copy of a demo data folder kept by the
  maintainer outside the repository. No model is asked: the providers are the stand-in.
- **This replaces the rule that the pictures come from the installed Store package.** The test
  build of the same commit has the same interface, embedded the same way, in the same WebView2;
  the differences (its data folder, its keys, its dialogs) are not in the pictures. The package
  itself cannot be driven without opening a debugging port in what researchers install.
- **The scenes are one list** (`e2e-store/scenes.ts`), its labels read from the catalogs, and CI
  runs it on the sample data in both languages.
- **On Windows, the window is captured by Windows**, title bar included (`PrintWindow`, through PowerShell):
  no new dependency.
- **Drafts are not the listing.** They go to a folder git ignores, and `--keep` copies them once
  a person has read them. The command refuses what it can recognise (a personal folder, a key, a
  missing file); it cannot read a scan, which is what 1.4.0 was refused for.
- **The search by meaning is prepared with EmbeddingGemma 2**, since a question is embedded when
  it is asked and the stand-in embeds nothing.
- **On a Mac the same command takes the Mac App Store's**, from the same scenes. App Review asks
  for the sandboxed build, so `scripts/app-driven/build-store-app.sh` signs the test build with the
  App Sandbox, ad hoc: it shows what the store's build shows (no *Buy me a coffee*, no *Get a
  key*). It has an identifier of its own, hence a container of its own, and leaves out
  `container-migration.plist`, with which macOS would move the maintainer's data folder there. Two
  temporary exceptions, in no other build, let it read the originals and write in the user's
  temporary folder, where the copy it opens is.
- **WKWebView has no driver, so the test build is one.** It evaluates in its page the scripts asked
  on its standard input and answers on its output (`src-tauri/src/test_overrides/stage.rs`): no
  port is opened, and only the process that started it can ask. `e2e-store/page.ts` gives the
  scenes, over that, the part of Playwright's page they use.
- **Not through the accessibility tree**, though the *Mac App Store* workflow's run of
  22 December 2026 ([50997408710](https://github.com/fmadore/Kalamu/actions/runs/50997408710))
  showed that macOS exposes the controls by name: reading a long page's tree takes up to a minute,
  scrolling a scan to a place or reading only the words on screen is out of its reach, it needs a
  second permission, and it would have been a second list of scenes.
- **macOS captures the window** (`screencapture`, through a Swift script), its rounded corners
  painted white, since the store takes no transparency.

## Consequences

- A label or a screen that changes and breaks a scene fails in CI, not on the day of a release.
- The demo data folder must be made once more with EmbeddingGemma 2 if it was prepared with
  Gemini Embedding 2, and kept safe: losing it means paying for the runs again.
- The size of the type follows the display's scaling, which the command reports and does not set.
- Each system needs a demo data folder of its own: its jobs name the originals by their full paths,
  which a folder made on the other system does not have.
- CI reaches the ten scenes through both drivers on the sample data, and *App driven* sizes and
  captures the built app's window on both systems.
