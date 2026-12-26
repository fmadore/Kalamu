# 2026-12-09 · Compare with another model, from finished work

## Context

Item 5 of the roadmap, *Benchmarking across the app*
([#361](https://github.com/fmadore/Kalamu/issues/361)), begins with its first increment: a
finished job compared with another model, or with the same model asked otherwise, and the
text tasks scored at once against the corrections already made. Until now only a sample's page
offered *Compare with another model* (`Engine::compare_sample`,
[decision](2026-11-20-sample-first.md)), the comparison read every page of the sample, and a
comparison's scores could only be measured against corrections made inside it.

A researcher who read 40 letters and corrected 12 months ago wants a newer model, or the same
model with more thinking, on those 12, scored against what they corrected, and paying for the
new model alone. This is the first time one job's researcher layer is read by another, so
`AGENTS.md` asks for an architecture checkpoint, below.

The reference projects are not in this container. The error rates are those of
`zmo-ai-pipelines`' `zmo_evaluate.py`, ported in October
([decision](2026-10-29-error-rates-after-review.md)), and their method is unchanged here.

## Decisions

### One way to make a comparison

- **`Engine::compare_job` makes a comparison from any job that read something.** The earlier
  job's set-ups are copied as they were frozen, with new ids. The cache key leaves out the job
  and the set-up's id, so the same provider, model, prompt and options are served from the
  cache at no cost. One set-up is added: another model, or the same model with another prompt
  or other options. Absent, the prompt is the earlier one and the options are the earlier
  first set-up's, the reasoning level left to the new model, as `compare_sample` did.
- **On every document, or some.** The request may name the earlier job's documents to compare
  on; they keep the job's order. A document not in the job is refused as not found, an empty
  list as an empty job. `Engine::reviewed_sources` lists the documents with a reference (pages
  corrected, pages marked reviewed, of how many), so the interface can offer "only the
  documents you corrected or reviewed" as the default.
- **The new set-up alone is checked, and alone is priced.** It goes through `check_new` and
  `check_length` exactly as New job's would. The copied ones do not: they ran as they are.
  `Engine::compare_estimate` prices the new set-up over the documents chosen, and says how many
  of the earlier pieces the cache holds and how many it does not.
- **A set-up identical to a copied one is refused** (`job.same_setup`): the same canonical
  model, provider, prompt fingerprint, options and merge step. It would compare a model with
  itself and be served from the cache.
- **`compare_sample` is `compare_job` on every document of the sample.** The duplicated code
  in `rest.rs` (the set-ups copied, the checks, the labels made distinct) is gone. The
  `compare_sample` command keeps its arguments, so the sample's page is unchanged.
- **A project kept on this computer** is asked about the new provider alone, through
  `refuse_leaving`, before anything is made. The shell asks consent for it and joins the
  comparison to the projects the earlier job's documents are in.

### A model its provider no longer serves

A comparison made months later may copy a set-up whose model has been retired. Refusing the
comparison for that would defeat its purpose, since that set-up's pages are in the cache.

- **The copied set-ups are exempt from the catalogue's checks**; the new one is not.
- **A retired model is never called.** If its piece is not in the cache (cleared, or never
  read), the piece fails with `provider.retired`: the model "is no longer served by its
  provider, and its earlier answer for this part is no longer kept, so it cannot be read
  again". The check is in `Engine::call` and in a batch's `gather`, the two places that send a
  piece, and so holds for every job, not only comparisons. Before, a job naming a retired model
  could only be resumed if the provider still answered.
- `CompareEstimate::retired` names such models, so the interface can say so before.

### The earlier corrections frozen as the reference

- **The reference is frozen when the comparison is made.** For each chosen document, a piece
  is a reference when the researcher corrected it (its correction) or marked it reviewed (its
  text as it stands), in any set-up of the earlier job, a correction first; speakers renamed as
  scoring renames them. This is the rule `compare.rs` already used within one job. Pieces with
  neither are not in the reference.
- **Stored as #47's snapshots.** A `Snapshot` already holds parts with their `reviewed` and
  `corrected` flags, spans into a text, a SHA-256, the job, set-up and source it was taken
  from, and the pieces missing from it; it already travels in a project file. Each document
  gives one snapshot per earlier set-up whose pieces it uses, since a snapshot has one origin
  set-up. A new table, `frozen_references`, links the comparison and the document to those
  snapshots, with the text itself (the snapshot files of #47 live in the data folder, which a
  project file does not carry by default). The text is the snapshot's text, its SHA-256 the
  snapshot's.
- **It does not depend on the earlier job.** Deleting the earlier job keeps the reference and
  its scores; the scores then say the job was deleted. Deleting the comparison deletes the link
  and the snapshots no other comparison carries.
- **A comparison made from a comparison carries its reference on**, unchanged, rather than
  reading the copied set-up's raw text, which is not what the researcher corrected.
- **It travels in a project file.** `frozen_references` joins the tables a project file holds,
  saved with the comparison's documents, and its snapshots with it. Opened again, every
  identifier is remapped, the snapshot's origin job included when that job is in the file.

### Scoring against it

- **A page's reference is the frozen one first.** The comparison's own corrections serve only
  pages the frozen reference does not cover. In the comparison the copied set-up shows the
  model's raw text, so a page marked reviewed there must not silently replace what the
  researcher corrected months ago. Showing the frozen reference as a read-only witness in the
  review is the second increment.
- **Pieces are matched by `PieceRef`.** Where a set-up cut a document otherwise (a recording
  split at other times, pages read together), its pieces do not line up with the reference's.
  It is then scored over the whole document, its pieces joined and the reference's joined, but
  only when every piece of the document is in the reference; otherwise the document is counted
  as not scored for that set-up (`SetupScore::unscored_pages`). A whole document counts in
  `SetupScore::whole_documents`. *Since 26 December 2026* a recording's parts are matched by the
  minutes they hold, whatever their number ([decision](2026-12-26-eleven-more-faults-and-large-projects.md)).
- **The scores say what they are measured against.** `JobScores::against` and
  `ComparisonReport::against` (`MeasuredAgainst`) give the earlier job's id and name, or none
  once deleted, when the reference was frozen, its pages, corrected pages and documents. All
  three fields are absent for any other job, so ordinary jobs are scored as before. *Since
  26 December 2026* `from` names every job a reference comes from, a comparison's own included.
- **Only text is scored**, as before (`Task::yields_text`). A comparison of analyses can be
  made as `compare_sample` could, with agreement between models as today.
- **`provenance.json` names the reference.** A comparison's records gain `reference`: for each
  snapshot, its id, origin job, set-up and source, when it was frozen, its SHA-256, and its
  pieces, corrected and missing.

## Architecture checkpoint

- **Dependencies still point inwards**, and `crates/core/tests/architecture.rs` passes.
  `FrozenReference` is a domain type in `core` beside `Snapshot`, `JobStore` gains
  `put_reference` and `references`, the table is in `store`, and the engine reads it through
  the trait. No crate gained a dependency.
- **One job per crate.** The engine makes and scores comparisons; the store keeps the link;
  `projects` still never changes a result, and the shell joins the comparison to projects as
  it did for a sample's.
- **Files.** `compare.rs` was at 523 lines; it now holds the diff and the error rates alone
  (258). Scores went to `scores.rs` (466), the reference read, frozen and measured to
  `reference.rs` (350), the comparison made and priced to `compare_with.rs` (323). `rest.rs`
  lost `compare_sample` (131). `piece.rs` (647) and `document.rs` (556) were already over 500
  lines and gained only the retired check and the provenance field; splitting them is left to
  their next change.
- **Duplication.** The set-up copying, checks and labels of `compare_sample` exist once.
- **Resuming, caching, progress and provenance.** A comparison is an ordinary job: its pieces
  are planned when it runs, served from the cache or called through the same piece loop and
  batch path, recorded before and after, and its progress and cost are the job's. The
  reference is written once, with the job, and a comparison whose reference cannot be written
  is deleted rather than kept without it. Provenance names it.
- **Schema.** One migration adds `frozen_references`. The next release adds its database to
  the fixtures CI migrates.

## Proved by

- `crates/projects/src/tests/screened.rs`: a selection compared from the one job that read it,
  in the job's order; refused with its reason when read by several jobs, read twice with none
  preferred, or not read; a document of another project refused.
- `src/lib/compareWith.test.ts` and `src/lib/scores.test.ts`: the request, the documents, what
  the dialog says, and the scores' reference in words. `e2e/compare-finished.spec.ts` drives the
  dialog from a finished job and a project's selection, the same set-up refused and asked
  otherwise, and the reference on the comparison's page; `e2e/kept-choices.spec.ts` a kept
  project's job and selection.

- `crates/engine/src/tests/compare_with.rs`: from a finished job (not a sample) with
  corrections in French and Arabic, the comparison calls only the new model, the earlier
  set-up's pieces are all `Cached`, and the scores equal the error rates computed by hand at
  once; a later correction in the earlier job changes nothing; a page marked reviewed in the
  comparison does not replace the frozen reference, but covers a page it lacks; provenance
  names the reference; the earlier job deleted, the scores stay and its name is gone. A subset
  of documents, another reasoning level and another prompt of the same model accepted; the
  same set-up, an unknown document and an empty list refused. A retired model copied is served
  from the cache and never called, and a page it never read fails with `provider.retired`,
  saying why.
- `crates/engine/src/tests/kept.rs`: a finished job of a kept project is compared with no
  cloud model.
- `crates/engine/src/scores.rs`: the reference rule and the whole-document fallback, with
  Arabic segments cut otherwise.
- `crates/store`: a database from before the migration opens with no reference; a project file
  carries the reference (French and Arabic), identifiers remapped; deleting the earlier job
  keeps it, deleting the comparison removes it.

## The interface

- **One dialog** (`CompareDialog.svelte`, generalised from the sample's) opens from a sample's
  banner, a finished job's page (any job with a finished piece but a sample, whose banner keeps
  its entry) and a project's selection. The sample's comparison now goes through
  `compare_job` too; the `compare_sample` command stays for now, unused by the interface.
- **A job's menu** (`JobMenu`, in the sidebar and *All jobs*, by right click, the menu key or
  its ⋯ button) offers it under the same condition as the job's page (`offersComparison`: not
  running, a piece finished), a sample included, for the job it opened on, whatever rows are
  chosen. A project's document rows have no menu, so the selection bar stays their way in.
- **The model first**, as New job picks a second one; the prompt (New job's `PromptChoice`) and
  the thinking level (`ThinkingField`, taken out of New job's set-up card) behind *Other
  settings*. The request names a prompt only when another was chosen, and options only when a
  thinking level was, so the engine's defaults hold otherwise. The same model asked the same is
  said before *Start* and refused by the engine with `job.same_setup`.
- **The documents.** With several, *Only the documents you corrected or reviewed (N)* first when
  N > 0, from `reviewed_sources`, or *Every document (M)*; from a selection, the documents
  selected. What is scored against, or that nothing was corrected and there will be no error
  rates, is said for tasks that are scored.
- **Before Start**: the new model's price (at the job's pace), that the earlier models' results
  cost nothing, a model no longer served, and the earlier pages the cache no longer holds,
  which `compare_estimate` counts but does not price: they are said to be paid on top of the
  price shown. Consent and a kept project are asked as a sample's comparison asks them.
- **A selection** is compared when `selection_comparison` (in `kalamu-projects`, beside
  `document_texts`, which it reads) finds one job behind every document's text; otherwise the
  button stays, `aria-disabled`, its reason in its title, read to screen readers and shown in a
  toast when pressed.
- **The scores' reference** (`MeasuredAgainst`) is said under the job's error rates, the earlier
  job's name a link while it is listed; what could not be scored and the documents scored whole
  under each set-up's sentence and each document's; in the review's foot, a short *against your
  earlier corrections* with the whole sentence as its tooltip and for screen readers.

## Left for later

- The reference shown in the review as a read-only witness; the benchmark kept with the
  project, reopened and extended (the next increments of #361).
- Speaker labels: a transcript is scored on its text, as before.
- Analyses, tables of contents, records, screening, translations and workflows scored against
  the researcher.
