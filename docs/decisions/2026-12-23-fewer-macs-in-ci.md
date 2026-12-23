# Fewer Macs in CI

**Date:** 23 December 2026
**Issues:** [#559](https://github.com/fmadore/Kalamu/issues/559),
[#551](https://github.com/fmadore/Kalamu/issues/551)

## Context

From 19 to 22 December 2026, up to 43 jobs on `macos-latest` ended without having begun: GitHub
had no Mac to give, waited about 15 minutes, and cancelled them ("The job was not acquired by
Runner of type hosted even after multiple attempts"). The run then fails, though nothing in it
did. Release 2.2.0 waited on it: its Mac build was cancelled this way three times on
22 December. A run of CI asked for two Macs, the app driven for a third, and the weekly live
check for two more on Mondays.

Apart from that, the job that opens the interface in Chromium once reached its limit of
25 minutes. The suite had not hung: 16 of those minutes went to Ubuntu's mirror, slow that
morning, for fonts `playwright install --with-deps` adds.

## Decision

- **The WebKit suite runs on Linux.** Playwright's WebKit is the same engine there. What only a
  Mac shows is `e2e/webkit.spec.ts` (the ⌘ of the shortcuts, the formats macOS plays, and every
  main screen in English and French), which the macOS Rust lane now runs after its own tests. A
  run of CI asks for one Mac instead of two.
- **The live check runs on Linux**, both its build and its calls. It checks the providers'
  answers, which do not depend on the system. Its keys stay in the `live` environment, reached
  from `main` only, and the job that sees them still builds nothing.
- **A run that never got its machine is asked for again** (`rerun-unstarted.yml`,
  `scripts/rerun-unstarted.sh`), six attempts in all, for CI, the app driven, the release and the
  Mac App Store build. Only when every job that did not pass had begun no step and carries
  GitHub's own notice, or was skipped behind one. A test that failed is never run again by it,
  even beside a job that never began. A release run again still waits for the maintainer's
  approval before it publishes.
- **Chromium is installed without system packages.** The image has the libraries it needs.
  WebKit does need some: that step has four minutes, then a second try from another mirror.
- **What needs a Mac keeps one**: the Rust lane, the app started and ended, the disk image, the
  signing and the Store package.

## Consequences

- A page that looks wrong only in macOS's own build of WebKit, outside the main screens, is no
  longer caught by CI. Fonts differ too: on Linux a text can wrap elsewhere than on a Mac.
- The retry works from the version on `main`, so it starts once this is merged, and cannot help
  a run that began before.
- The app's start and screens are timed by a command, `npm run time:app`
  ([development.md](../development.md#the-app-timed)), on whichever computer it is run. Its
  figures for a Windows PC and a Mac are still to take.
