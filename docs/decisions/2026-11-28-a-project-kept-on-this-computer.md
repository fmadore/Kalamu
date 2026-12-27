# 2026-11-28 · A project kept on this computer: an offline-only lock for sensitive material

## Context

Consent to send files is asked once per provider ([4 November](2026-11-04-ai-consent.md)), and
once per server on the network ([26 November](2026-11-26-a-server-of-the-researchers-own.md)).
After that, nothing separates a project of published newspapers from one of interviews promised
confidentiality: one wrong choice in New job sends a recording to a cloud model. An ethics board
asks for more than care ([#282](https://github.com/fmadore/Kalamu/issues/282), from the review
of 25 November). Pseudonymisation (#214) answers part of it; a lock answers the rest and is far
smaller.

What the code held on 28 November:

- Whether work leaves the computer is one question, `Provider::reach()`: an engine inside
  Kalamu and a server at an address on this computer answer `ThisComputer`; a company's service
  `Cloud`; a server elsewhere `Network`. The shell asks it before consent (`unconsented`).
- A job belongs to a project only through links (`DocumentLink`: a document, a job, a source),
  made after the job: New job creates the job, then links it (`link_job`); a job made outside a
  project can be linked later; a workflow run names its project; the dictionary's proposals and
  the search by meaning are a project's by name.
- Texts frozen from a result (`derived_from`) carry the job and source they were read from, as
  screening, workflow steps and *Use this text* make them.
- The engine already reads the projects through one trait, `SourceDocuments`, set by the shell
  at launch, for provenance.

## Decision

### What the researcher sees

On the project's page, **Keep on this computer**, beside *Archive*. It takes effect at once:
a notice under the title says since when, what the project's documents are read by, and that
New job, workflows, the dictionary's proposals, the review and the search by meaning offer
nothing else and Kalamu refuses any other. The project's card in the list of projects carries
**On this computer only**. **Lift the lock** asks first, saying that the documents could then
be sent to a company's service or a server on the network, by the researcher or anyone using
this computer, once a model there is chosen, and that what was read on this computer stays as
it was. Keeping it again keeps the day it was first kept only if it was never lifted: lifting
forgets the day.

Offering only engines on this computer is done where the project is known: New job opened from
the project, the screening dialog, the dictionary's proposals, the search by meaning's choice
of model. Where work is asked of a job rather than of the project (a passage or region asked
again from the review, a sample's rest and its comparison), the interface asks the engine which
kept project the job's documents belong to (`job_kept_here`, below) and offers the same; a
saved workflow started from a kept project whose steps leave the computer cannot be started
there. Elsewhere (a saved pipeline applied in New job, a workflow started outside the project)
the choices are as before, and the refusal below says why one is not accepted.

*Added 30 November, for 1.12.0.* `Engine::job_kept_here(job, source)` answers with the kept
project (`KeptProject`, now exported to the interface) that work asked of a job would touch, by
the same reading as the refusals: a source linked to a kept project's document, holding the
same bytes, or frozen from a result of either, followed back; one source alone when a review's
request names it, so a job of several documents narrows only for the kept one's. The shell's
`job_kept_here` command carries it. The passage and region dialogs (through `ModelChoice`),
the sample's banner and its comparison dialog then offer only engines on this computer, say
why in one line (*The project “…” is kept on this computer: only engines on this computer are
offered.*), and say when none can do the work instead of showing an empty choice; the rest of
the sample is offered only with a set-up that stays. A workflow's set-ups are fixed, so
*Run this workflow* from a kept project says which project and why, and Start waits, when a
step would send elsewhere. The engine's refusals are unchanged: this only stops offering what
they would refuse.

### Enforced where work is made and started

The engine refuses (`EngineError::KeptHere`, `project.kept_here`, naming the project and the
provider) any work whose provider's `reach()` is not `ThisComputer` when that work touches a
kept project. Work touches a kept project when:

1. it is made for the project by name: New job opened from it (`create_job`'s new `project`
   argument, `Engine::create_job_for`), a workflow run started from it (`StartRun.project`, and
   the run's project for its later steps), its dictionary's proposals, its search by meaning;
2. one of its sources is linked to a kept project's document;
3. one of its sources holds the same bytes as a kept project's document (the same `sha256`,
   wherever the file lies and however the job was made: New job opened outside the project, a
   copy under another name), or shares a picture with one, a document made of several pictures
   being each of them (added on [27 December](2026-12-27-four-faults-a-third-audit-found.md)); or
4. one of its sources is a text frozen from a result whose source is, by 2 or 3, followed back
   through every freezing (a workflow's steps, screening, a correction's text analysed).

A job of several projects' documents is refused when any is kept. Nothing is read of the
projects when every provider of the work stays on this computer, so the check costs nothing to
the offline jobs it allows.

Where it is asked, in the engine (`crates/engine/src/kept.rs`), each tested
(`crates/engine/src/tests/kept.rs`, `meaning/tests.rs`):

- `create_job_for` (New job, screening, the interview analysis, the dictionary's proposals);
- `start` and `retry_failed`: a job started, resumed or retried, whatever made it, and a
  workflow's step started when the one before ends. A retry refused puts no piece back;
- `start_run` and `approve_step`, for every step the run may still start;
- `ask_passage` and `ask_region_reading`, before the cache is looked at;
- `rest_of_sample` and `compare_sample`;
- the search by meaning's `ready`, used by a preparation and by each question (`Embedder`
  gains `reach()`, following `needs_key()` by default, as `Provider` does);
- the shell asks the same checks before consent (`create_job`, `start_job`, `retry_failed`,
  `start_run`, `approve_step`, `dictionary_propose`, `ask_passage`, `ask_region_reading`), so
  a refused job is refused with its own reason rather than after a consent dialog. The engine
  asks again, so no path skips it.

The projects are read through `SourceDocuments::kept_here` (default: none kept), implemented by
`kalamu_projects::Projects` from the kept projects' documents and links only. `KeptHere`, in
`core`, holds them and answers by link, by content and by project.

### A server on this computer, a server on the network

A server of the researcher's own at an address on this computer (`localhost`, `127.0.0.0/8`,
`::1`) sends nothing out: a kept project may use it, as the decision of 26 November said. Any
other server, a university's service included, is refused in this increment: it is a machine
someone runs, under their rules. Allowing one named server for a kept project is the issue's
*later*, with the institutional servers it needs; it would be a list on the project, not a
change of `reach()`.

### A job made first and linked afterwards

Linking a job to a kept project sends nothing and is allowed, as organising always is. What it
changes is that the job can no longer send: starting, resuming or retrying it is refused once
linked, and so is a later step of its workflow. A job already finished in the cloud keeps its
results; the lock says what Kalamu does from now, not what was done before it. A job made
outside the project of a document's file is refused at creation already, by content.

### Recorded

- **The job database**: `projects.kept_here`, since when in milliseconds, null when not
  (migration 27, `projects::KEPT_HERE`). `Project.kept_here: Option<Timestamp>`.
- **`provenance.json`**: each document of a kept project carries `kept_here`, since when, so a
  result shows that its project was kept when the file was written. Keeping or lifting writes
  the provenance of the project's results again, as a rename does.
- **A saved project file** holds the column, copied by name with the project's row, so a kept
  project opens kept on another computer. A Kalamu older than this one refuses the file, its
  schema being newer, so no older copy opens it unlocked.

### YouTube links and the model list

- A **YouTube link** in a kept project cannot be read: only Gemini reads one, and Gemini is a
  company's service. Its title is still looked up from YouTube when the link is added (only the
  public address is sent, nothing of the researcher's), and the link is kept as a document.
- **The model list's refresh** downloads a list and sends nothing of a project: unchanged.
- Neither is the **check for a newer release**, nor the **downloads of offline models**, which
  bring files in.

## Kalamu differs deliberately

The reference projects (`iwac-ai-pipelines`, `zmo-ai-pipelines`, `Live-translation`) have no
projects nor any notion of material that must stay: nothing to port. The lock is a rule of the
engine, not of the interface, for the same reason consent is enforced in the shell.

## Consequences

- The specification (*Projects*, *Privacy*), the guide in both languages (*Projects*), the
  privacy policy (new effective date), and `AGENTS.md`'s table (`core` holds `KeptHere`,
  `projects` sets the lock).
- A store migration: a fixture of the next release's database is owed to CI when it is tagged
  (`crates/store/fixtures/make.sh`). Three store tests that undo the last migration by hand now
  drop the new column too.
- `create_job` takes an optional `project`; the interface passes it from New job, the screening
  dialog and the interview analysis.
- Each refusal names the provider by the catalogue's name (a server by the researcher's name).

## Untried

- The shell's checks were written against the crates but not compiled here (no WebKitGTK in the
  container); CI compiles them on Windows and macOS.
- The button, notice, card mark and the lift's dialog have not been seen in the packaged app on
  either system, nor the choices offered in New job from a kept project.
- Later: a lock per collection or document; one named server allowed for a kept project; a
  saved pipeline applied in New job, and a workflow started outside a kept project, offering
  only engines on this computer (the engine refuses them). The review's requests, a sample's
  next steps and a workflow started from a kept project were done on 30 November (above); their
  dialogs have not been seen in the packaged app.

## Added 30 November, rc2

The test pass of 1.12.0-rc1 (H2) found New job opened from a kept project offering every cloud
engine, in its **Provider** field and in its list by tier, under its own notice that only engines
on this computer were offered; a cloud model chosen there left Start off, saying nothing. New
job's choices had narrowed the catalogue (`catalogFor`), but its set-up cards (`SetupList`,
`SetupCard`) read the whole one from the app's state. The narrowed catalogue is now handed down to
them. A set-up carried in from the form last left or from a saved pipeline that names an engine
off this computer is moved to one on it as New job opens or the pipeline is applied
(`withinCatalog`: the model `newDraft` would pick, the prompt and the set-up's name kept, and a
table of contents' combining model likewise), which settles "a saved pipeline applied in New job"
listed as later above. Should a set-up off this computer still be chosen, Start says why
(*This project is kept on this computer: choose an engine on this computer to start.*). The
engine's refusal is unchanged. Tests: `keptHere.test.ts` (the move) and
`e2e/kept-choices.spec.ts` (New job from the project, by provider and by tier, and a pipeline
naming Gemini applied there).

A refusal said under a job's **Resume** at the sidebar's foot stayed after the lock was lifted
(H5): it now lasts only while what it depended on holds (the job as listed, and which projects
are kept), and goes when either changes (`e2e/resume.spec.ts`).

Untried in the packaged app: both, on Windows and on a Mac (H2, H3 and H5 on rc2).

## Added 1 December: files chosen from anywhere

1.12.0's known limitations kept one case: a kept project's documents chosen outside the project
(added to New job from their folder, or given to a workflow started elsewhere) were offered
every engine, and refused only at Start. `Engine::sources_kept_here(sources)` now answers, by
the same reading as the refusals (the same bytes as a kept project's document, or a text frozen
from a result followed back to what was read), which kept project files chosen for new work
belong to. A new command, `sources_kept_here`, gives it to the interface, which asks it each
time the files change while a project is kept (the answer to the last asking wins): New job
then offers only engines on this computer and says why, naming the project; *Start a run* of a
workflow given such files says the run cannot start while a step sends elsewhere. With no
project kept nothing is asked. The engine's refusals are unchanged.

Tests: `crates/engine/src/tests/kept.rs` (by bytes, by a frozen text, none once lifted) and
`e2e/kept-choices.spec.ts` (New job given the kept project's file, and the same without the
lock). The shell's command is first compiled by CI; untried in the packaged app.

## Added 24 December: what is running when a project is kept

The refusals were asked when work was made or started, so a job already running went on sending the
documents of a project kept meanwhile, to its last page, and a preparation for the search by meaning
to its last batch.

- **A running job that Start would refuse now pauses** (`Engine::pause_kept_jobs`), its calls in
  flight kept, as on any pause; Resume then says why it is refused. Both shells call it once a
  project is kept, a job is tied to one, a file is added to one, or a project file that opens kept
  is opened. A command run in a terminal while the app is open reaches the app's own jobs.
- **A job in economy mode asks again after each wait for its batches**, which may take a day.
- **A preparation for the search by meaning asks before each batch**; what it embedded is kept.
- What had gone before is not recalled: no provider offers it for a call, and a batch out is
  collected, since it is paid for.

Tests: `engine` (`tests/kept.rs`, `tests/batch/ceiling.rs`, `meaning/tests.rs`) and `cli`
(`tests/ipc.rs`, a command handed to the app).
