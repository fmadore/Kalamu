# One list of offline engines

**Date:** 2026-12-23
**Context:** an architecture checkpoint before 2.3.0, called by
[GigaAM](2026-12-23-central-asian-languages.md): `AGENTS.md` says that adding an engine is local, and
adding that one changed about twenty source files, most of them to repeat its name.

## Found and changed

- **Nine engines were listed by hand in six places**: the shell's list, the app's state, the status it
  sends, the diagnostics file, the interface's list of downloads and Settings' page. Each had a field
  or a branch per engine. There is one list now, `kalamu_shell::offline::engines`, of an engine's name
  (`EngineName`), its files and whether it can run; the app sends it as it is
  (`OfflineStatus.engines`), and Settings, its search and the downloads loop over it. A model
  transcribe.cpp runs is a `Family` in `transcribe_cpp/models.rs`, which the shell makes a provider of.
- **The interface's words for an engine are a record keyed by its name**, so the type check fails until
  English and French both have them.
- **Decision models were counted as other files in Settings › Storage.** Their folder was missing from
  a list written by hand. Any folder named `…-models` counts as models now, and a test asks it of
  every engine.
- **The question before a model too large for the computer** was drawn for language and decision models
  only. Every engine's section draws it now.
- **Files over 500 lines.** The app's Settings keep their tabs, and *API keys* and *General* are
  components of their own (`KeySettings`, `GeneralSettings`). *Offline models* keeps the engines; a
  download's state is in `offlineDownloads.svelte.ts` and Tesseract's languages in `OfflineLanguages`.
  The OCR and language models' files and recipes are in a `models.rs` beside each engine, `media`'s
  opened source in `open_source.rs`, and Tesseract's tests in a file of their own.
- **A component cut out of another loses the styles scoped to it**, and no test sees it. Each screen
  touched here was drawn before and after, and every element's computed style and place compared.
- **`PipelineDiagram.svelte` is three components.** Earlier checkpoints kept it whole as one
  illustration; at 1,026 lines, a new task's step meant finding its place among the drawings, the
  tables and the styles of both. The frame and its words stay, the steps drawn as pictures are in
  `PipelineDrawing`, those laid out as tables and cards in `PipelineLayout`, and `isLaidOut`
  (`pipeline.ts`) says which draws a step.
- **An answer taken from the cache was recorded by two copies of the same lines**, one for a page sent
  alone and one for a page gathered into a batch. Both call `take_cached` now.

## Looked at and left

- **Every path asks both guards.** Each way of making or starting work in the engine (a job created,
  started, resumed or retried, a workflow's run and its steps, a passage, a region, a sample's rest, a
  comparison, a synthesis, a brief, an answer from the search) asks `kept.rs` and `consent.rs`, and
  each has a test in both. The search by meaning asks its own.
- **Every call to a provider is looked up in the cache first and kept after**: a page alone, in a
  group or in a batch, a combining step, a passage, a region, a synthesis, a brief and an answer from
  the search. What a stop leaves is read again on resume, and each has a test that nothing answered is
  sent twice. The search by meaning keeps its vectors in place of answers.
- **`prompts`' defaults** are data, and `store/vectors.rs` is one table's one implementation.
- **`ReviewView`, `ReviewQueue`, `DocumentTable`** (754, 719 and 712 lines) did not change in this
  release, and are next to split when one grows.

## Consequences

- A new offline engine is its own module, its `EngineName`, its line in the shell's list, its words in
  both languages and its catalogue entries.
- A diagnostics file names what is installed per engine (`engines.installed`), where it had a field for
  each.
