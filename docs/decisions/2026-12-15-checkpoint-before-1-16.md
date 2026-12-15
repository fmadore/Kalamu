# 2026-12-15 · Checkpoint before 1.16

## Context

Since 1.15.0 the `offline` crate took a second speech engine (Cohere Transcribe 2, beside
Whisper), offline speaker diarisation and the choice of a graphics processor. Two of the triggers
this repository names for an architecture checkpoint had fired: the second implementation of
something was written by copying the first, and five files of the crate had passed the ~500-line
mark (`whisper/mod.rs` at 1412 lines, `device.rs` at 900, `speech_helper.rs` at 846,
`cohere/mod.rs` at 794, `diarize/mod.rs` at 728). Reading the command line for the same review
found a third thing: `kalamu-cli export` wrote a job's files with its own copy of the engine's
loop, and the copy had drifted. The checkpoint was done before the release candidate, so the test
pass covers it.

## Decision

**What the two speech engines share is written once, in `offline/src/transcription/`.** Cohere
Transcribe 2 had copied Whisper's idle sweep, its release as the app exits and its release of a
deleted model, differing by a log line, and it reached into `whisper/` for the windows, the
voice-activity model, the text clean-up, the sample rate and the processor check. Those now live
in `transcription/`: `slot.rs` (one transcription at a time, the model kept loaded between
pieces, swept when idle, released when its file is deleted and as the app exits), `audio.rs`,
`vad.rs`, `text.rs`, `window.rs` (the speech found in a window, padded, its lines placed back in
the recording, the preview's note) and the checks, speaker labelling and output of a piece.
Neither engine imports from the other; `diarize/` reads the sample rate there too.

**What differs stays with each engine.** How a model is loaded (Whisper in the app or in the
Vulkan helper, with its placement and its giving up on a graphics processor; Cohere in its helper
with its own timeouts), the language asked for, the loop over a recording's windows (Whisper's
language detection and prompt sit between the shared steps) and the mapping of a failure to an
error are each engine's own. A shared loop would have needed callbacks for every difference; the
shared steps are plain functions instead.

**Long files split, as moves.** `whisper/mod.rs` gave up `graphics.rs`, `transcribe.rs`,
`provider.rs`, `prompt.rs` and its tests; `cohere/mod.rs` its model table and its tests;
`device.rs` became `device/` (`rank.rs`, `graphics.rs`, `speeds.rs`), `speech_helper.rs` became
`speech_helper/` (`worker.rs`, `cause.rs`), and `diarize/mod.rs` gave up `models.rs` and
`pipeline.rs`. The two files the helper programs include by path (`speech_protocol.rs`,
`whisper/engine.rs`) did not move. In the command line, `jobs`, `status`, `export` and
`find_job` moved to `jobs.rs`.

**The command line's export goes through the engine.** `Engine::export_to` writes one format of a
job's stored results into a chosen folder through the pieces the job's own writes use: the layout
rule (`has_layout`), the names (`OutputNames`, worked out as if the job wrote into that folder),
never the source itself, and `write_atomic`, the per-format body now one function
(`write_format`). `kalamu-cli export` calls it and its own naming helpers are gone.

**What a speech engine cannot do is refused before the job starts.** A translation into English
asked of Whisper's turbo model or of Cohere Transcribe 2 passed readiness and failed at the first
piece; both now refuse it in `check_ready_with_options`. Cohere Transcribe 2 given languages none
of which is among its fourteen left the choice to the model, which wrote one of the fourteen for
a recording in another; readiness and the piece now refuse it, naming the languages.

## What changes for a researcher

- `kalamu-cli export` names its files as the app does: `letter.corrected.txt`,
  `letter.analysis.csv`, `letter.contents.md`, `letter.translated.<language>.docx`, where it wrote
  `letter.<extension>` for all of them; a set-up's label is in the name whenever the job's own
  files carry it. It writes ALTO, PAGE XML and a searchable PDF for a correction made from a
  placed extraction (#262), which it skipped. Its lines show absolute paths. It still writes no
  `provenance.json`.
- A voice-activity model deleted in Settings while it sat loaded is no longer used by Whisper for
  the pieces that follow: the record said `vad: false` while the piece was decoded with it.
  Cohere Transcribe 2 already stopped using it.
- The two refusals above come when the job starts, not at its first piece.

## Where Kalamu deliberately differs from what the review found

- **Cohere Transcribe 2 reports no detected language.** The model gives none
  ([decision](2026-12-14-cohere-transcribe-2.md)); with no language chosen, or several with one
  it reads among them, the choice is still the model's.
- **`engine/src/output.rs` is at 719 lines** after taking `export_to`, and `document.rs`,
  `piece.rs` and `offline/src/download.rs` stay past the mark: none grew by a second job, and
  splitting them is left to a checkpoint with less in flight.
- **Two rules for a file name both systems accept remain in `core`** (`ordered::file_name_of`,
  which writes `-`, and `project_file::portable_name`, which writes `_`): names already on
  researchers' disks depend on each.
- **The command line still works out a pipeline's default formats and its task itself**
  (`pipelines.rs`), as New job does in the interface; neither is in the engine yet.
- **The slot's dropping of a deleted voice-activity model has no test**: loading that model needs
  its real file.

## Consequences

- `transcribe-helper` does not build on the maintainer's ARM64 PC (`transcribe-cpp-sys`'s CMake
  refuses `clang-cl`), nor `whisper-vulkan` without the Vulkan SDK: Clippy ran without both
  there, and CI is what checks that the two files they include by path still compile alone.
- The refusals are English sentences, as the engines' other refusals are.
- A third speech engine takes a `Slot`, the window's steps and the piece's checks from
  `transcription/` and writes only how its model is loaded and decoded.
