# Kalamu interface review and implementation plan

**Started 19 December 2026 · Baseline `6a838060` on main · Direction A, evolutionary redesign**

This is the working record for the [roadmap](../roadmap.md). Keep it current in each change.
[The specification](../specification.md) describes existing behavior. Proposed changes below
become requirements only when adopted. Use the existing [design system](../../DESIGN.md).

## Goal

A historian with a confidential interview should know how to obtain a local transcript and
check it against the recording. A researcher with hundreds of jobs should be able to repeat a
setup, file results and resolve exceptions without relearning the controls. Both use the same
interface. Keep the first decision clear, let a researcher reveal the details and keep the
fast paths available. Avoid a separate expert mode, a compulsory tutorial and new visual themes.

Protect the paper background, graphite actions, dark scan stage, serif reading text, monospaced
identifiers, yellow disagreements and blue corrections. Use spacing and headings before adding
boxes. Reserve the strongest action for the work in progress. Keep keyboard focus distinct
from selection. Keep the source, privacy decision, expected spend and review status visible
when simplifying. A collapsed control must never conceal a new recipient or paid action.

## Audit baseline

Two independent reviews covered visual design and interaction behavior. The follow-up used
the actual Svelte UI with mock IPC in Chromium and targeted WebKit checks on Windows.
This is expert inspection, without participant data or native desktop certification.
The automated design detector was unavailable. The reproducible states below are more useful
for tracking changes than a single score.

Run `npm run dev` and open `/?mock&idle&view=VIEW` in a fresh browser context for each case.
Unless noted, use English at 1280 × 800, default text sizes. Add `&lang=fr&theme=dark` at
900 × 640 and `&lang=fr` at 640 × 560. Keep sample data and note changes to fixtures.
Record viewport coordinates in CSS pixels, not device pixels. For scroll distances measure
from the top of the initial view. Treat measurements as comparisons, not fixed CSS limits.

| View and action | Finding at baseline | Outcome to check |
| --- | --- | --- |
| `all-jobs`, select two, right-click the first row | Two Delete commands with different scopes. An archived destination appears only in the menu. Escape from a plain cell can leave focus on the body. | Target identifiable before acting, same active destinations and a usable next Tab |
| `review`, French, 640 × 560 | WebKit reading pane begins around y=535. Workflow instructions and controls leave no readable passage initially. | Read several lines immediately or reach a full pane with one action |
| `project`, select the fourth document | Seven project controls, four intake actions, a warning and selection tools. First row near y=630, selected document out of view. | Selected document stays visible, with its actions nearby |
| `queue`, French, 640 × 560 | Project header and navigation occupy about 354 px before To check | First exception and recovery route easy to reach |
| `document` and `search` | Results near y=1610, six search selectors before a query | Direct route to checked text, scope and applied filters evident |
| `settings&keys=none&offline=none` | Local and online choices above an already open key form | A local user can begin without seeing a key form |
| `new`, two saved pipelines | Eight tasks and a diagram precede Files. Budget shown before input. | Add files or reuse a pipeline in the initial view |
| `settings-general`, `settings-storage` | Appearance near y=557, safety copies near y=1331 | Reach a named control directly, by keyboard too |
| `settings`, choose Offline models | About 4,679 px and 1,266 words. OCR models near y=2143, search by meaning near y=3981. | Jump by task and distinguish installed, paused and available |
| `jobs`, `workflows`, `glossary` | Done can coexist with a cut-off page and waiting workflow. Runs below examples. Keyboard near y=7247. | Find the next review action, active runs and shortcuts without scanning the entire page |

## Delivery and tracking

Use one reviewable change per row, splitting it further where behavior or tests warrant.
Update the table and append dated evidence below. Record the change or PR, fixture, before
and after observations, commands run, unresolved risks and screenshot retakes. Mark **verified**
only after applicable Windows x64, Windows ARM64, macOS and Linux checks pass. Keep the
baseline intact. If a change regresses a critical path, revert that increment independently.

| ID | Increment | Depends on | Status |
| --- | --- | --- | --- |
| A1 | Job menu scope, destinations and focus | — | Locally tested, native checks pending |
| A2 | Small-window review and workflow controls | — | Locally tested, native checks pending |
| A3 | Project header, documents and selection | A1 | Locally tested, native checks pending |
| A4 | Document results, search and review queue | A3 | Implemented, native checks pending |
| A5 | Settings navigation and offline model discovery | — | Locally tested, native checks pending |
| A6 | First launch and New job | A5 | Locally tested, native checks pending |
| A7 | Sidebar, job status, workflows and shortcuts | A1, A2 | Locally tested, native checks pending |
| A8 | Usability validation and release review | A1–A7 | [Browser checks and observation sheet](validation-a8.md) · participant and native checks pending |

### A1 · Job menus

- Keep the specification’s single-row menu in All jobs and the sidebar. Name that job visibly
  using the same localized label as the accessible name. The selection toolbar alone acts on
  checked jobs. Right-clicking inside or outside the selection must not change its membership.
  This choice supersedes the audit’s suggestion of implicit bulk right-click actions. It avoids
  expanding Delete to multiple jobs and keeps Rename and Compare predictable.
- Share the active-project list between the menu and toolbar. Handle long names, no active
  projects and failed loading honestly. Avoid a separate lookup that can disagree with the
  sidebar. Keep the existing confirmation and running-job restrictions.
- Return focus to the row action after a plain-cell right-click. Preserve focus on the original
  control for keyboard activation and let dialogs take focus. Preserve native editing menus.
  Exercise arrows, Home, End, Escape, Shift+F10 where supported, scrolling and viewport edges.
- Follow-up for larger libraries. Test 50 similarly named projects, consider a searchable chooser
  if full names and keyboard navigation alone are insufficient. Keep the same destinations.
- Start in `AllJobs.svelte`, `JobMenu.svelte`, `SidebarJobs.svelte` and shared state. Reuse
  `ContextMenu.svelte` and existing link and delete commands. Cover both engines with Playwright.

### A2 · Give review priority over controls

- In the review shell, reduce the workflow banner to step, next action and expandable detail.
  Separate marking one page from continuing a workflow. Never advance on layout change.
- Collapse navigation before squeezing two panes. When space runs out, offer Source, Text
  and Split with a one-action switch. Preserve page, scroll anchor, correction draft,
  selected difference, zoom and audio position. Keep zoom off the passage being checked.
- Check scans, transcript, records, table of contents, correction, comparison and interview
  quotations. At minimum size a reader can reach both panes without scrolling through
  multiple headers. At desktop width keep simultaneous source and result. Test enlarged type,
  keyboard-only correction and returning to the same place after a resize.

### A3 · Project workspace

- In `ProjectWorkspace.svelte`, keep the name, explicit local-only state and Add files visible.
  Group folder, IIIF and existing job under Add. Group metadata, Zotero and file operations
  under Project. Separate Archive and Delete, preserving confirmations and restore.
- Keep the search field, active filters and sort easy to reach. Compact the missing-file
  notice while retaining Find the files. Put selection count, New job, Run workflow,
  Organize and More near the rows. Avoid moving the active row offscreen on first selection.
- Reuse the menu behavior from A1 for document actions. Provide a visible button and keyboard
  access. Distinguish removing a document from deleting original material. Test empty,
  missing, archived and kept-here projects, multi-selection, filtering and very long titles.

### A4 · Results and exceptions

- Link from the document heading to its preferred or reviewed result and identify which
  reading opens. Keep metadata editing direct for cataloguers. Never silently change preference.
- In Search lead with Words or Meaning, query and scope. Disclose less-used filters, summarize
  active ones and provide a reset. Keep consent, preparation cost and destination before sending.
- Lead To check with reasons and recovery, separating failed, cut off, disagreement and
  unreviewed. Preserve return position from a result. Verify keyboard back, corrected text,
  no matches, mixed Arabic and French, missing originals and local-only restrictions.

### A5 · Find settings by intent

- Retain the seven sections and deep links. Put appearance, language and both text sizes
  together first in General. Add localized search that opens the section and focuses the
  control. Index synonyms such as backup, safety copy, sauvegarde, budget and plafond.
  On narrow windows test a single section picker against wrapping tabs.
- Give Offline models a task index, installed and available filters, and a visible summary
  of in-progress downloads. Present a suggested model per task with disk size, speed and
  limits. Keep interrupted downloads, removal, hardware details and Ollama discoverable.
- Show a provider’s saved status and Test or Change before revealing key entry. Keep removal
  deliberate. Surface the latest safety copy and monthly spend beside their related controls.
  Test offline-only, no keys, unreachable server, incomplete download and keyboard deep links.

### A6 · First successful job

- Start from recording, scan, existing text or a supported link. Offer compatible local
  and online paths with size, data destination and cost. Expose the key form on request.
  Let experienced researchers go straight to settings or reuse a pipeline.
- Move adding files and the drop hint above the long task descriptions. Suggest compatible
  tasks without hiding the full catalogue. Keep prompt, language, output and sample size
  editable. Disclose batching and comparisons. Preserve the existing setup when editing a
  pipeline. Reuse shared task eligibility and model defaults, including the work tracked in #498.
- At Start summarize count, actual destination, cost, limit and output. Explain missing
  requirements inline. Separate available offline models from the current job’s destination.
  Test mixed files, no usable model, local-only project, paid route, sample and saved pipeline.
  No external request from a suggestion, preview or layout change.

### A7 · Returning researchers

- Keep All jobs reachable independently of scrolling. Reduce duplicate paused entries while
  retaining global Resume and its keyboard recovery. Distinguish completion, review and
  workflow waiting. Place active runs before examples. Explain prompts, pipelines and
  workflows with one shared example. Consolidate repeated model notices without hiding changes.
- Link directly to Keyboard from help and the glossary. Keep platform-specific shortcut
  labels. Consider a command palette only after measuring repeated navigation. Derive actions
  from existing commands, with the same eligibility, focus, confirmations and consent.
- Check tray and macOS menu behavior natively. Keep global actions distinct from row actions.
  Test paused, interrupted and waiting work, failed retries and a long history.

### A8 · Validation and release

Compare the same fixture before and after each increment. Record completion, wrong turns,
assistance, time and actions per participant, without collecting research files or keys.
Use synthetic examples. No user testing has been conducted yet.

| Participant task | Success criterion |
| --- | --- |
| New researcher, confidential interview | Chooses local transcription, explains destination and cost before Start, finds playback |
| First scan | Runs a sample, corrects a disagreement, marks it reviewed and exports the corrected reading |
| Returning researcher | Reuses a pipeline without extra mandatory steps, resumes a batch and resolves one exception |
| Keyboard user | Files two jobs, renames one, cancels deletion and returns to the expected control |
| French interface, narrow window | Finds language, reading size, OCR, monthly ceiling and a safety copy, then checks a passage |

Block release for ambiguous destructive scope, concealed transmission or cost, loss of a draft,
unreachable controls or an inaccessible reading pane. Compare task time and error patterns
before deciding which optional shortcuts to add.

## Engineering checklist for each increment

- [ ] Record before and after evidence and cover affected paths in Chromium and WebKit.
- [ ] Check light and dark, English and French, enlarged UI and reading sizes, long names,
      focus order, pointer and keyboard parity, reduced motion and empty/loading/error states.
- [ ] Keep changes in the presentation layer unless a shared rule changes. Preserve engine,
      provenance, cache, consent and immutable outputs. Check CLI parity for new capabilities.
- [ ] Update both guides, exact catalogue wording, specification, decisions and relevant
      roadmap sections. Identify outdated screenshots. Review privacy and store text if applicable.
- [ ] Run repository formatting, lint, type, unit and relevant app checks. Record native
      systems still awaiting CI or hands-on testing. Review architecture at each milestone.

## Progress log

- **2026-12-19 · Baseline.** Recorded the review, selected direction A and defined A1–A8.
  The initial audit found job scope and focus problems in Chromium and confirmed focus loss
  and the narrow review layout in WebKit. No product changes in this planning step.
- **2026-12-19 · A1.** [Decision and scope](../decisions/2026-12-19-job-menu-scope.md).
  In the baseline two-row example the menu now identifies An-Nasr, issue 12, shows the
  full active project name and excludes the archived destination. The confirmation names
  the job. The selection stays intact after cancelling. Checked visually in light English
  at 1280 × 800 and dark French at 640 × 560. No guide screenshot shows this open menu.
  The new `e2e/job-menu.spec.ts` reproduced a second WebKit issue when moving between rows.
  Window blur now clears the held pointer only when the window itself loses focus.
  Full frontend lint, Svelte checks, changed-file Prettier and all 686 Vitest tests passed.
  All 20 menu-related Playwright cases passed across Chromium and WebKit on Windows
  (`job-menu`, `compare-finished`, `keyboard`, `webkit`, filtered by
  `menu|comparison for the job`). The stock warm-up timed out. A temporary runner warmed
  Vite in Chromium and ran the unmodified tests against the same sample UI. The analysis
  name-menu test emitted a Svelte `derived_inert` warning to investigate separately.
  Remaining checks include native dialogs and menus on all supported systems, a failed
  initial project read, a large project library, enlarged type and the full app suite.
  A2 is next. Keep the workflow step and the page review action distinct.
- **2026-12-19 · A2.** [Decision and breakpoints](../decisions/2026-12-19-review-in-a-narrow-window.md).
  The first pass left the opening lines below the fold in the French 640 × 560 fixture.
  The revised layout starts on the result, with four lines visible and the source one click
  away. At 900 × 640 the two panes fit next to each other. At 1280 × 800 the desktop layout
  retains both panes and thumbnails. Update screenshots showing a waiting workflow banner
  or a compact review when the guide images are next captured.
  The maintainer spotted the Projects icon sitting low in the original screenshots.
  Restricting the negative margin to the expanded list raised the icon by 6 px. All ten
  centers now sit at y=26 at widths 427 and 640. At 900 the rail centers differ by at
  most half a pixel. The new browser test allows one pixel for rounding.

  On Windows, 48 Chromium and WebKit checks passed across `review-panes` and
  `review-header`, plus 12 scan-space checks in `text-size`. The temporary runner warmed
  the sample UI and allowed more time for WebKit. Chromium reported one deferred resize
  notification during the draft test, which retained the text, scroll and zoom. This is
  the notice handled by `src/lib/unexpected.ts`. The sample audio now marks a converted
  copy correctly to avoid repeated retries. Chromium preserved playback position.
  Windows WebKit could only verify player identity because it could not decode the WAV.
  Check playback with native decoders and repeat the resize checks on each platform.
  Formatting, lint, Svelte diagnostics and all 686 unit tests passed. Next is A3,
  starting with the project header and selection actions.
- **2026-12-19 · A3, first pass.** Seven project commands now share **Project**.
  Archive or Restore and Delete project each have a separate section. The local-only
  badge stays beside the project name. **Add files** remains visible, with folder,
  IIIF and existing jobs under **Add**. These menus call the existing actions and
  change neither CLI behavior nor what leaves the computer.

  In the French 640 × 560 sample, the project header ends at y=143 instead of 227.
  The review queue now shows its document and page counts without scrolling. All ten
  top navigation icons have centers at y=26. The original report is a dated baseline,
  including the old Projects icon offset. Retake the empty project and project
  workspace images for the guide. Next, compact missing-file notices and work through
  filters, selection actions and document menus.

  On Windows all 26 targeted Chromium and WebKit cases passed across two runs.
  The first run had one timeout during a live reload. The ten cases repeated after
  the last copy and alignment edits included that Zotero import, both languages
  of the empty project and the narrow keyboard menu test. All passed, along with
  686 unit tests and Svelte diagnostics. Native platform checks are still pending.
- **2026-12-19 · A3, selection and filters.** The count covers checked documents
  matching the current filters. Clearing filters reveals the other checked documents
  again. Keep the two job actions visible. Group tags and collections under **Organise**
  and put comparison, review, screening and removal under **More**. Keep the reason
  for an unavailable comparison accessible by keyboard. Removal still asks first.
  The missing-file message is shorter and keeps **Find the files…** in place.

  At 640 × 560 in French, **Plus** initially wrapped onto a separate line and only
  the checkbox was visible after selecting the first row. The revised bar drops
  decorative icons at small widths and scrolls the complete row into view when it fits.
  The next pass covers document actions from the row, including a visible trigger,
  right-click and keyboard access. Keep the target document distinct from the selection.

  Windows ARM64 checks passed for the two increments. All 26 targeted selection,
  comparison, screening and missing-file cases passed across Chromium and WebKit
  after restoring the explicit enabled state for Compare and rerunning timeouts
  separately. Tests include cancelling removal with three other checked rows hidden.
  The frontend suite passed 686 tests. Rust formatting, Clippy and workspace tests
  passed with the Vulkan helper excluded because the SDK was unavailable. Native
  windows, macOS and Linux remain to be checked.
- **2026-12-19 · A3, document menus.** The visible **⋯** button, a right click and the
  keyboard open the [same set of actions](../decisions/2026-12-19-job-menu-scope.md)
  for the named document. The toolbar still acts on the visible selection. Missing
  originals disable job and workflow setup. Removing one row keeps the other ticks.
  Focus moves to the next or previous row, the filter field if no matches remain,
  or **Add files** when the project is empty.

  The first screenshots showed the ellipses moving with title length. At 1280, 640
  and 427 CSS pixels the revised buttons share a column within one pixel. French
  screenshots cover two checked documents with a third targeted and the compact menu.
  Retake project table images for the guide. The [row menu tests](../../e2e/document-menu.spec.ts)
  exercise long titles, native copy, keyboard focus, archive and restore, cancellation,
  removal, local-only setup and single-document workflow and review scope.

  On Windows, 33 of 36 targeted browser cases passed in the parallel run. Three WebKit
  checks timed out waiting for the table. All ten reruns passed sequentially, including
  those three and the last-document regression test in both engines. The latter also
  verifies that refreshing an empty project no longer reads a disposed Svelte value.
  Svelte diagnostics, formatting and 686 unit tests passed. Check native context menus
  and focus on each supported system before release. A4 starts with document results.
- **2026-12-20 · A4, from a project to the right reading.** The document heading
  identifies the task and model, with direct review or a choice when several readings
  qualify. Opening a result from the table or a search now leads with the selected
  set-up even when two models read the same file. Preference remains an explicit choice.
  The archive fields stay on the page. A missing original without a reading directs the
  researcher back to the project.

  Word search keeps the query and scope visible, folds secondary filters and text
  preparation away, and names active filters. Reset keeps the query and collection.
  Clearing the query discards stale results. Back returns focus to the match.
  **To check** leads with counted reasons, separates failures from answers, and links
  failures to their jobs without starting them. Empty filters offer a way back.
  The [reading tests](../../e2e/project-readings.spec.ts) and
  [keyboard tests](../../e2e/keyboard.spec.ts) cover these paths.

  Tested the combined tree with main at `7d8e341b` in a disposable checkout. A conflict
  between adjacent rows of the CLI parity table was resolved by moving the explanation
  of the review layout above it. The merged table retains main's `run --units` support.
  Refresh guide images of the document, word search and review queue. Check native
  keyboard and screen reader behavior on Windows, macOS and Linux before release.
- **2026-12-20 · A5, finding a setting.** Search opens and focuses a control in any
  of the seven sections. In French, “sauvegarde” finds safety copies and “plafond”
  finds the monthly limit. Narrow windows use one section picker. General starts
  with appearance, language and both text sizes. A saved key can be tested before
  opening the editor. Removal requires confirmation.

  Offline models groups suggestions by task, with size, limitations and measured
  speed where available. A stopped download stays reachable even when its model
  is filtered out. Storage identifies the latest usable copy. The monthly limit
  always shows the current month, even when viewing another year’s spending.

  The [settings tests](../../e2e/settings-intent.spec.ts) cover search and filtered
  downloads. All 52 targeted Chromium and WebKit cases passed with simulated data
  against main at `7d8e341b`. Type checking the combined tree caught a declaration
  order issue in the larger model picker. The filtered list now precedes the picker.
  Refresh Settings images including `10-offline.png` and check native keyboard,
  screen reader and keychain behavior on Windows, macOS and Linux before release.
- **2026-12-20 · A6, first launch and New job.** A recording, scan, existing text
  or public YouTube link leads to the relevant setup options. Compare what leaves
  the computer, download size when known and billing before choosing. Settings
  search and direct links bypass the introduction. Key fields open on request.

  Saved pipelines remain at the top. Files and links precede the task list.
  The picker also offers all supported formats. Mixed inputs keep the current
  task and offer an explicit switch for files it cannot read. The task list
  highlights matching source kinds. Model eligibility is still checked separately.
  Comparison and batching expand in place. Start summarizes the selected providers,
  output and cost. At 640 × 560 the French example takes 93 pixels for the footer.

  [First launch](../../e2e/first-launch.spec.ts), [mixed input and destination](../../e2e/first-input.spec.ts)
  and [compact footer](../../e2e/start-panel.spec.ts) cover these paths. The combined
  tree retains main’s shared model selection and output rules from #498. The
  [decision](../decisions/2026-12-20-first-job.md) records the boundaries. Refresh
  welcome and New job guide images. Verify the native file picker, keyboard,
  assistive technology and real keychain on each supported system before release.

  On main at `7d8e341b`, Chromium exposed a 32 px layout shift during photo
  reordering. The delayed photo check now shares the drop hint’s space. The
  original pointer and keyboard test passed twice in each browser after the fix.
  The combined tree passed 665 unit tests. The targeted browser runs covered
  68 distinct cases across WebKit and Chromium, including retries and the
  six photo warning checks.

- **2026-12-20 · A7, returning to work.** All jobs and the total stay above the
  scrolling history. A stopped job appears once, including when To resume expands.
  Its name opens the job and its menu acts on that row. Resume still asks for
  consent, reports refusals and moves focus when the job starts. Short windows
  keep space for the history and allow longer lists of stopped jobs to scroll.

  A completed job can still be waiting for review. Workflows puts these runs
  before running jobs, saved workflows, examples and history. One example
  explains the difference between prompts, pipelines and workflows. Narrow
  example diagrams put each caption beside its icon. A replacement notice
  lists the steps that share it, with a separate choice on each step. Keyboard
  in the glossary, term help and About takes focus straight to the shortcuts.

  [Returning researchers](../../e2e/returning.spec.ts), [resume](../../e2e/resume.spec.ts),
  [menus](../../e2e/job-menu.spec.ts) and [navigation](../../e2e/review-panes.spec.ts)
  cover the main paths. Refresh guide images of the sidebar, workflows, job
  heading, glossary and About. No engine, command line, storage or billing
  changes. Check the tray and macOS menu on the native builds. Revisit a
  command palette after measuring repeated navigation in A8.

- **2026-12-20 · A8, returning to the right control.** The keyboard walkthrough
  reproduced focus returning to the document body after filing two jobs and
  after either accepting or cancelling a rename. The first demonstration job
  also lost its new name on refresh. Its mock now updates the same job the list
  reads. The [regression cases](../../e2e/return-paths.spec.ts) check the row
  checkbox, the menu buttons in all three lists, a rename that filters out the
  row, cancellation of deletion, local transcription and five French searches.
  These changes concern focus and development fixtures only. No commands,
  permissions, storage, billing or provider behaviour changed.

  The [validation sheet](validation-a8.md) separates simulated evidence from
  remaining participant and native checks. Keep release review open. No user
  sessions, live transfers or measurements of participant speed have taken place.

- **2026-12-21 · Consolidation after #552.** With `4549e818` as the base,
  the welcome screen asks the engine which providers can handle the current
  input. Switching from a recording to a YouTube link discards the previous
  answer. New job uses the engine’s readiness checks, including the model
  that combines pages. The [first-launch tests](../../e2e/first-launch.spec.ts)
  cover the switch. The [Windows flows](../../e2e-app/flows.spec.ts) now use
  the same menus and batching controls as the guide.

  On Windows ARM64, 687 front-end unit tests passed. The 17 targeted scenarios
  passed in Chromium and WebKit, with one WebKit retry for mixed inputs after
  a loading timeout. The Rust workspace checks passed with the Vulkan helper
  excluded from Clippy and tests. The release checks above remain open.
