# 2026-12-15 · Settings rearranged

## Context

Settings had six tabs: *API keys*, *Offline models*, *Other servers*, *General*, *Spending* and
*About*. Two of them had grown far past the others. Measured from the sample data
(`npm run dev`, then `/?mock&idle&view=settings`) at 1280 pixels wide:

- *General* was about 3,000 pixels tall and 800 words. Most of it was not preferences but the
  data folder: *Storage* (what each part takes, and moving the folder), *Stored answers* (with
  *Clear unused results*) and *Safety copies*, a different concern from how jobs run and look.
  *Text size* was a heading of its own beside *Appearance and language*, though both say how the
  window looks.
- *Offline models* had grown to about 4,560 pixels and 1,650 words: each engine's long
  description, the graphics processor's choice inside the OCR models' section, and the models not
  downloaded mixed with those that are.

And the tab *Other servers* did not tell a researcher that this is where Ollama is added, which
is what most who open it are looking for.

## Decision

### Storage, General and the servers

- **A tab *Storage* (« Stockage »), after *General*.** It holds, in this order, the data folder
  and what each part takes with *Move…* (*Storage*, as before), *Stored answers* with *Clear
  unused results*, and *Safety copies* with the second place. The tab takes the name its first
  section already had, as *API keys* does. *Stored answers* moved out of `SettingsView.svelte`
  into `StoredAnswers.svelte`, as *Storage* and *Safety copies* already had their own components,
  so the view did not grow with a seventh tab.
- ***General* keeps *Processing*, *Models* and *Appearance and language*.** The two sizes, of the
  interface and of the text being read, with their sample line, follow the theme and the
  language under the one heading *Appearance and language*; the heading *Text size* is gone.
  Every control keeps its label, behaviour and accessible name. General went from about 2,800
  pixels and 770 words to about 1,000 pixels and 220 words; Storage is about 1,760 pixels and
  550 words.
- **The servers' tab is *Ollama and other servers*** (« Ollama et autres serveurs »), and so is
  the heading of its section and the button that opens it from a job's page (*Open Ollama and
  other servers*). Every message, hint and page of the guide that sent the researcher to
  *Settings › Other servers* now names the new label. The heading *Other servers* over a
  server's models in New job is unchanged: it names a group of models, not the tab.
- **Seven tabs wrap.** The row already wrapped rather than scrolled; with seven tabs and a longer
  label it takes two rows from about 900 pixels wide and three at the smallest window at 150%
  (640 × 560), in English and in French, never past the window. The arrow keys, Home and End
  reach the new tab as the others. `e2e/settings-tabs.spec.ts` checks the three sections'
  places, the keys and the row's width.
- **Links land on their tab.** No link in the interface opened *General* to reach the data
  folder; the paths written in messages (a full disk, a job paused for it) and in the guide now
  say *Settings › Storage*. The browser preview gains `view=settings-storage`.

### Offline models

<!-- offline models: orchestrator completes -->

### Deferred

Regrouping the offline engines by task (transcribe, read pages, analyse, search) rather than by
engine. It would suit a researcher who knows what they want done rather than which engine does
it, but it changes the guide's structure most, so it waits for its own change.

## Consequences

- Labels and paths that changed: the tab *Other servers* is *Ollama and other servers*
  (« Autres serveurs » is « Ollama et autres serveurs »), in the interface, the guide, the
  specification, the privacy policy's sentences that quote it, the store listing, the test pass
  and the end-to-end specs; *Settings › General › Storage* and *Settings › General › Safety
  copies* are *Settings › Storage* and *Settings › Storage › Safety copies*; *Settings › General
  › Text size* is *Settings › General › Appearance and language*. The guide page keeps its file
  name, `other-servers.md`, so links to it hold; its title follows the tab. Decision entries and
  release notes keep the labels of their day.
- Screenshots to retake at the next screenshot session: any of Settings that shows the tab row,
  and *Offline models* (`10-offline.png` in the store's screenshots, which the guide's *Working
  offline* page shows). The guide has no screenshot of *General*, *Storage* or the servers' tab.
- Nothing changes in what Kalamu does, sends or keeps: no setting, command or stored value moved,
  and the privacy policy's effective date stays.
