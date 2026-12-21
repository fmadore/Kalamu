# 2026-12-21 · Mac App Store: hiding external API-key links and keeping screenshots clean

## Context

On 21 December 2026, the maintainer's companion Tauri 2 app, **Live Translation & Subtitles**
(`1.16.0`, build 9, same Apple Developer team), passed Mac App Store App Review despite
supporting bring-your-own cloud API keys (Google Gemini, OpenAI, Mistral, DeepL). Meanwhile,
Kalamu's `1.10.1` submission (submitted 24 November 2026) had still received no reply in App
Store Connect following the maintainer's response.

A side-by-side comparison of the two repositories (`Live-translation` `v1.16.0` vs. Kalamu
`v1.10.1` and current `main`) identified three concrete differences in how API keys, external
links, and screenshots are presented to App Review:

1. **External links to provider API-key and billing pages (Guideline 3.1.1).**
   - Live Translation's `ApiKeyPanel.svelte` renders `<a href={meta.keyUrl} target="_blank"
     rel="noopener noreferrer">`, but the app does not install `tauri-plugin-opener` and has no
     `on_new_window` handler (`src-tauri/src/lib.rs`). On macOS `WKWebView`, a bare
     `target="_blank"` link silently does nothing; clicking **Get a key** never opens Safari or
     sends the reviewer to an external account/billing portal.
   - Kalamu's `SettingsView.svelte` calls `openLink(p.key_url)` through `tauri-plugin-opener`,
     which opens Safari straight to Google AI Studio, OpenAI Platform, Claude Console, and
     Mistral Console — third-party portals where users add payment methods and buy API credits.
2. **First-launch surface.**
   - Live Translation launches into an offline-ready workspace (**Subtitles → On this computer**
     with Whisper, plus a built-in demo), so no API key input appears unless a reviewer switches
     to a cloud engine.
   - Kalamu `1.10.1` launched directly onto **Settings › API keys**, immediately showing four
     API key inputs and four working **Get a key** buttons. PR `#553` on `main` already replaced
     that with `FirstLaunch.svelte`, which starts from the researcher's material and puts
     **On this computer** first with key forms hidden until requested.
3. **Screenshots (Guidelines 2.3.3 and 3.1.1).**
   - Live Translation submitted six real sandboxed Mac screenshots (`docs/store-screenshots/mac/en/`)
     showing offline Whisper, the overlay, bilingual captions, and non-key Settings tabs — none
     showing an API key screen, **Get a key**, or **Buy me a coffee**.
   - Kalamu's CI screenshot script (`scripts/store-screenshots.sh`) captured `00-start` and
     `09-settings`, which on `1.10.1` both showed **Settings › API keys** with four **Get a key**
     buttons. Separately, the 1.13.0 Mac screenshots saved in `docs/store/screenshots/macos/` were
     captured from the notarised `.dmg` rather than the sandboxed TestFlight build, so they
     visibly display **Buy me a coffee** in the sidebar and must never be uploaded as-is to App
     Store Connect.

## Decision

- **Hide **Get a key** in the Mac App Store build.** Both **Get a key** buttons in
  `src/lib/components/SettingsView.svelte` (the collapsed provider row and the open key-entry
  form) are gated on `{#if !app.info?.app_store}`, matching how `SupportLink` (**Buy me a
  coffee**) is already hidden under App Review Guideline 3.1.1. Mac App Store users still paste,
  save, test, change, and remove keys normally; the store build simply contains no external links
  to third-party provider account or billing pages.
- **Keep runner screenshots off the API keys tab.** `scripts/store-screenshots.sh` is updated for
  `FirstLaunch.svelte`: it captures `00-start` (the material-first welcome screen) and then
  clicks **Use a model on this computer** to capture `10-offline` (**Settings › Offline models**),
  dropping the redundant `09-settings` API-keys capture.
- **Test the store gate in Playwright.** `src/lib/dev/mock.ts` recognises `?app-store`, and
  `e2e/settings-intent.spec.ts` checks that **Get a key** (both collapsed and expanded) and
  **Buy me a coffee** are absent in Mac App Store mode while **Get a key** remains present outside
  it.
- **Prepare a clean resubmission** rather than waiting indefinitely on the stalled reply, using
  the updated build, clean sandboxed screenshots (no API keys tab, no **Buy me a coffee**), and
  the updated App Review notes (including the `#547` loopback-only `network.server` entitlement).

## Consequences

- Direct downloads (Windows, macOS `.dmg`, Linux) and the Microsoft Store are unchanged:
  **Get a key** remains beside each cloud provider.
- The English and French user guides (`docs/guide/index.md`, `docs/guide/fr/index.md`),
  `docs/mac-app-store.md`, and `docs/store-listing.md` note that the Mac App Store build omits
  the **Get a key** button and explain how users create a key in their browser and paste it.
- The ten Mac screenshots in `docs/store/screenshots/macos/` still need to be retaken from a
  sandboxed TestFlight build (without **Buy me a coffee**) before they can replace the runner
  captures on App Store Connect.
