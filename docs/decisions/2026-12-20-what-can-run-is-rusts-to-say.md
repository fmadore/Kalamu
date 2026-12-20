# Whether a model can run is Rust's to say

**Date:** 20 December 2026

## Context

[#498](https://github.com/fmadore/Kalamu/issues/498) moved the choice of models out of the
interface: which models a task and its files are offered, the first choice, each provider's
default and the request a set-up sends are answered by `task_choices` and `resolve_setups`. The
[release checkpoint](2026-12-18-release-checkpoint.md) left the rest for a change of its own.

What stayed in TypeScript was whether a model can run now. `readiness.ts` worked it out again
from the key list and the offline status (`canRun`, `isInstalled`, `needsLocalDiarisation`),
`newJobModels.ts` kept a second `readsInput` and `canonicalId`, and `keptHere.ts` a second
`on_this_computer`. Ten forms used them: New job, the comparison from finished work, the
interview's analysis, the screening, the dictionary's proposals, the themes' synthesis and brief,
and the three requests of the review and the search. The engine refused whatever they let
through, so nothing unsafe followed, but the two could drift: the interface never knew of an
engine this copy was built without, or of a processor that cannot run Whisper, and enabled Start
on both.

## Decision

- **Rust says of each model offered whether it can run, and why not.** `TaskChoices` carries
  `cannot_run` (provider, model, reason) for every model offered and every model offered to
  combine a table of contents. The reasons are `key_missing`, `not_downloaded` and `unavailable`
  (a provider this engine does not have, an offline engine this copy lacks, a processor that
  cannot run it).
- **Rust says of the set-ups chosen whether they can start.** `ResolvedSetups` carries `ready`
  and `blockers`, each with its set-up's place, whether it is about the combining model, and its
  reason: the three above, `no_model`, `cannot_read` (a format among the files) and
  `speakers_not_downloaded`. It also writes each model under the id the catalogue writes now.
- **One implementation, in `catalog`.** `Catalog::choices` and `Catalog::resolved`
  (`choice/ready.rs`) answer the two questions from the catalogue and a `Readiness` the shell
  hands in. The engine's is two small functions over its providers and keys (`Engine::why_not`,
  which `can_choose` now reads, and the speakers asked through `check_ready_with_options`). The
  two questions' types moved from `engine` to `catalog` with them; `engine` exports them as
  before.
- **The interface reads, and asks again.** `taskChoices.svelte.ts` reads the answer (`whyNot`,
  `runsNow`, `toDownload`). Every form asks again when the app's keys, offline status or
  catalogue change, which the shell's events refresh (`onReadinessChange` for the forms that
  asked once). New job keeps Start off while a changed choice waits for its answer: an answer is
  held to what it was asked of (the task, the files' kinds, the models, speakers labelled or
  not), so a name being typed changes nothing and an earlier answer never starts a job.
- **The sample data is held to Rust's answers.** `cargo test` writes them to
  `src/lib/dev/choiceAnswers.json`; `mockChoices.test.ts` asks the same of `mockChoices.ts`.

## What stayed in TypeScript, and why

- `hasKey`, `readyToWork`, `canWorkOffline`, `missingLanguageData`, `secondsPerPage`,
  `onGraphics` (`readiness.ts`): each shows a status the shell sent (a key saved, something
  installed, a page's pace). None decides whether a job may start. `canWorkOffline` could become
  a field of `OfflineStatus`; that status is built in the shell, outside this change.
- `findModel`, `modelInfo` and the capability readers (`acceptsPrompt`, `labelsSpeakers`…): they
  choose which fields a set-up's card shows from a catalogue entry.
- `sameAsBefore` (`compareWith.ts`) still tells an alias from its model, to word a hint; the
  engine refuses the same set-up either way.
- `mockChoices.ts` still answers the two questions itself. Its answers cannot be replayed from a
  file: a spec saves a key, adds a server with models of its own, types a label or a question,
  and each changes the answer. It is checked against over two hundred of Rust's answers instead, and what it
  knows of its stand-in computer (`readinessOf`) is the sample data's own.

## Consequences

- A model nothing here can run now keeps Start off and says so (*This model cannot run on this
  computer.*), where the job used to be refused once started.
- Speaker labelling's missing models are reported once the transcription model itself is
  downloaded: the provider answers for the model first.
- `readiness.ts` lost `canRun`, `isInstalled`, `isDiarisationInstalled` and
  `needsLocalDiarisation`; `newJobModels.ts` lost `readsInput` and `canonicalId`; `keptHere.ts`
  lost `onThisComputer` and `catalogFor`. Their tests moved to Rust
  (`crates/catalog/src/choice/tests.rs`).
