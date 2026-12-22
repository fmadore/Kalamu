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

- **`npm run screenshots:store`** takes the ten scenes on Windows, in English and French, from
  the test build driven as the CI flows drive it, on a copy of a demo data folder kept by the
  maintainer outside the repository. No model is asked: the providers are the stand-in.
- **This replaces the rule that the pictures come from the installed Store package.** The test
  build of the same commit has the same interface, embedded the same way, in the same WebView2;
  the differences (its data folder, its keys, its dialogs) are not in the pictures. The package
  itself cannot be driven without opening a debugging port in what researchers install.
- **The scenes are one list** (`e2e-store/scenes.ts`), its labels read from the catalogs, and CI
  runs it on the sample data in both languages.
- **The window is captured by Windows**, title bar included (`PrintWindow`, through PowerShell):
  no new dependency.
- **Drafts are not the listing.** They go to a folder git ignores, and `--keep` copies them once
  a person has read them. The command refuses what it can recognise (a personal folder, a key, a
  missing file); it cannot read a scan, which is what 1.4.0 was refused for.
- **The search by meaning is prepared with EmbeddingGemma 2**, since a question is embedded when
  it is asked and the stand-in embeds nothing.
- **The Mac is not done here.** App Review asks for the sandboxed build, and WKWebView has no
  driver: its scenes wait on what the *Mac App Store* workflow's runner shows of the app's
  controls through the accessibility tree.
  That workflow's run of 22 December 2026
  ([50997408710](https://github.com/fmadore/Kalamu/actions/runs/50997408710)) showed that macOS
  does expose them: 244 elements on New job, buttons and headings by the names the catalogs give
  them, *Settings* then *Offline models* pressed by name, and a window of 1440 × 900 without
  transparency. So the Mac's scenes can be reached by name too, slowly (up to a minute to read a
  long page's tree). What they still lack is a demo data folder in the sandboxed app's container
  and, for scene 8, providers that hold a key.

## Consequences

- A label or a screen that changes and breaks a scene fails in CI, not on the day of a release.
- The demo data folder must be made once more with EmbeddingGemma 2 if it was prepared with
  Gemini Embedding 2, and kept safe: losing it means paying for the runs again.
- The size of the type follows the display's scaling, which the command reports and does not set.
