# A8 · Can researchers finish their work?

This is the release checklist for [direction A](ui-evolution.md#a8--validation-and-release).
The browser checks use the app’s synthetic data, simulated commands and no real keys.
They establish which controls work. Only a participant can tell us whether the words,
order and visual cues let them find those controls unaided.

## Local record · 2026-12-20

The candidate combined cleanly with main at `7d8e341b`. On Windows, 18 selected
browser cases passed in both Chromium and WebKit across the validation runs,
including reruns after the keyboard fixes. The unit suite passed 665 tests.
The [five new cases](../../e2e/return-paths.spec.ts) cover the keyboard sequence,
a job disappearing from search, both sidebar lists, the interview summary and
French settings search. Run them with
`npm run test:chromium -- return-paths.spec` and
`npm run test:webkit -- return-paths.spec`.

Before the fix, filing, pressing Escape and committing the name left focus on
the document body. After filing, check the first selected checkbox. After
renaming, follow the job by name, even if a tie on date moves it in the list.
If the search excludes it, focus belongs in the search field. In a separate
Chromium check, moving focus to search during a save kept it there.

## What to repeat

Run these checks against the candidate combined with main. Start each task afresh.
Keep the same files, window, text sizes and input method for both versions. Alternate
which version participants see first. Give them only the prompt in the second column.
Stop before any live transfer, charge, deletion or replacement of a real database.

| Task | Prompt for the participant | Browser evidence | Still to observe |
| --- | --- | --- | --- |
| Interview | “This interview is confidential. Prepare a transcript without sending it away. Tell me where it goes and what you expect to pay. Show me how you would listen again.” | [Local interview](../../e2e/return-paths.spec.ts) checks Whisper with a 42-minute recording at 640 × 560. [Audio review](../../e2e/review-panes.spec.ts) checks the same player survives a pane change. | Can a first-time user explain the destination and price unprompted? Try actual playback and seeking on each platform. WebKit on Windows may lack a WAV decoder. |
| Scan | “Check a few pages of this long bulletin before committing to the rest. Resolve one disagreement and give me the corrected result.” | [Sample](../../e2e/sample-first.spec.ts) checks three spread pages and two models. [Keyboard](../../e2e/keyboard.spec.ts) checks choosing a reading and marking it reviewed. [Copy](../../e2e/copy-text.spec.ts) checks the corrected text. | Follow one file all the way through. Open the exported file outside Kalamu and check the changed words. Copying is only a partial check. |
| Returning researcher | “Use your saved setup for a private project. Continue the interrupted batch. Work out what is stopping it.” | [Saved pipeline](../../e2e/kept-choices.spec.ts) checks local choices. [Resume](../../e2e/resume.spec.ts) covers successful restart, refusal and clearing an obsolete error. | Compare actions from the same starting point. Resolve a missing credential in a disposable profile and finish the same batch. |
| Keyboard | “Without a mouse, file two jobs in the project. Give one a clearer name. Start deleting it, change your mind, then keep working.” | [Return paths](../../e2e/return-paths.spec.ts) checks focus, renamed text, cancellation and retention. [Row menus](../../e2e/job-menu.spec.ts) distinguish a single target from a selection. | Verify native select and confirmation controls with a screen reader. Browser automation selects a project programmatically. Check that the participant can name the target before confirming. |
| French, small window | « Retrouvez la langue, la taille du texte relu, les modèles OCR, le plafond mensuel et une copie de sécurité. Vérifiez ensuite un passage. » | [Five searches](../../e2e/return-paths.spec.ts) checks focus and visibility in dark French at 640 × 560. [Passage](../../e2e/passage.spec.ts) covers correction and undo separately in English. | Observe the full French journey at enlarged reading and interface sizes, including the participant’s own search terms. |

These are separate browser fixtures. Do not report timings from the test runner as
participant times, or a simulated provider response as a completed transcription.

## Observation sheet

Use one row per attempt. Keep anonymous codes and counts only. Keep the filled
sheet outside version control. Do not capture documents, account details or keys.

| Code | Task | Version and order | OS, language, size, input | Outcome | Seconds | Actions | Wrong turns | Hints | Stopping point |
| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | --- |
| | | | | | | | | | |

- Start when the task is understood. Stop at success, abandonment or a safety stop.
  Record independent, assisted, incomplete or stopped. Separate waiting for a model.
- Count a click, a shortcut, a menu choice or one continuous text entry as one action.
  Count a wrong turn when a participant backs out of an unrelated control or screen.
  Note each hint separately and give no hints before the participant asks.
- Compare outcomes first, then wrong turns and actions within each pair. A faster
  run that hides cost or causes a mistake fails. Leave the command palette undecided
  until the same navigation detour recurs in independent sessions.

## Release decision

Hold release for any ambiguous destructive target, hidden destination or cost, lost
draft, unreachable control or unreadable review pane. Record the fixture and smallest
reproduction, fix it, then repeat both the failing task and its neighbouring controls.

- [ ] Observe the five tasks with participants and record remaining blockers.
- [ ] Check Windows x64 and ARM64, macOS Apple Silicon and Linux x86-64 builds.
- [ ] Exercise the tray or menu bar, file pickers, key storage, offline playback,
      keyboard navigation and assistive technology on native builds.
- [ ] Refresh the guide screenshots listed in the [progress log](ui-evolution.md#progress-log)
      and check both languages against the candidate.
- [ ] Review CI and update the decision after the checks above.
