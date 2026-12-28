//! A document's second step: once its parts are read, their answers go to the set-up's merge
//! step in one call. A table of contents combines its pages' entries into one entry per article
//! or item; a long interview read in parts brings their answers together ([`crate::windows`]).
//!
//! The step is a piece like the others (`PieceRef::Whole`, after the parts), so it is cached,
//! retried, resumed and counted in the job's progress. Its key is made from the parts' own keys:
//! reading a part again, or choosing another merge model or prompt, makes it new.

use std::sync::{Arc, Mutex};

use kalamu_core::brought::is_brought;
use kalamu_core::identity::root_of;
use kalamu_core::{
    CacheKey, Job, PieceRef, PieceState, PieceStatus, PreparedInput, Setup, SourceFile, Step,
    StopSignal, StoredResult, Task,
};

use crate::failure::Failure;
use crate::piece::{Input, Outcome};
use crate::{Engine, EngineError};

/// What one kind of second step does with a document's parts.
pub(crate) trait SecondStep: Sync {
    /// The name its key is made under.
    fn kind(&self) -> &'static str;

    /// Whether a part that failed fails the step until it is read again, with the reason it
    /// fails with (a table of contents, which has nothing to write without every page); `None`
    /// when the step goes on with the parts read, naming the others (an interview).
    fn waits_for_failed(&self) -> Option<Failure>;

    /// The reason the step fails with when no part could be read.
    fn nothing_read(&self) -> Failure;

    /// The call's input, from the parts read (with their stored answers) and those that failed.
    fn input(
        &self,
        read: &[(PieceState, StoredResult)],
        failed: &[PieceState],
    ) -> Result<Input, Failure>;
}

/// The name a table of contents' step is keyed under.
const CONTENTS: &str = "contents_merge";

/// A table of contents' pages, combined into entries.
pub(crate) struct CombinePages<'a> {
    pub(crate) source: &'a SourceFile,
}

impl SecondStep for CombinePages<'_> {
    fn kind(&self) -> &'static str {
        CONTENTS
    }

    fn waits_for_failed(&self) -> Option<Failure> {
        Some(Failure::pages_unread())
    }

    fn nothing_read(&self) -> Failure {
        Failure::no_page_read()
    }

    fn input(
        &self,
        read: &[(PieceState, StoredResult)],
        _failed: &[PieceState],
    ) -> Result<Input, Failure> {
        let pages: Vec<(String, &[kalamu_core::FieldAnswer])> = read
            .iter()
            .map(|(page, result)| (page.piece.label(), result.output.fields.as_slice()))
            .collect();
        let stem = crate::source_stem(&self.source.file_name, "document");
        Ok(Input::Ready(PreparedInput {
            piece: PieceRef::Whole,
            mime: "text/plain".into(),
            bytes: kalamu_core::contents::merge_input(&pages)
                .into_bytes()
                .into(),
            file_name: format!("{stem}-pages.json"),
        }))
    }
}

/// The key of the second step a job makes over parts of `source` read under `keys`, those
/// `missing` left out of it.
fn step_key(
    job: &Job,
    source: &SourceFile,
    step: Step<'_>,
    kind: &str,
    keys: &[String],
    missing: &[String],
) -> CacheKey {
    let languages = &job.settings.languages;
    CacheKey::combined(kind, &source.sha256, keys, missing, step, languages)
}

/// Whether a step kept under `held` is the one made here under `key`: a part read again since
/// makes another.
fn asked_here(held: &str, key: &CacheKey) -> bool {
    !is_brought(held) && root_of(held) == key.as_str()
}

/// Whether what brought a document's parts together under `setup`, all of them read, was made
/// from the parts as they are now; a document read without a second step has nothing to make
/// again. A step that came in a project file is left to the run that looks for it.
pub(crate) fn step_stands(
    job: &Job,
    source: &SourceFile,
    setup: &Setup,
    pieces: &[&PieceState],
) -> bool {
    let whole = |p: &&&PieceState| p.piece == PieceRef::Whole;
    let (made, mut parts): (Vec<&PieceState>, Vec<_>) = pieces.iter().partition(whole);
    let (Some(step), Some(made), false) = (setup.merge_step(), made.first(), parts.is_empty())
    else {
        return true;
    };
    parts.sort_by_key(|p| p.index);
    let keys: Option<Vec<String>> = parts.iter().map(|p| p.cache_key.clone()).collect();
    let kind = match job.task {
        Task::Contents => CONTENTS,
        _ => crate::windows::PARTS,
    };
    keys.zip(made.cache_key.as_deref())
        .is_some_and(|(keys, held)| {
            asked_here(held, &step_key(job, source, step, kind, &keys, &[]))
        })
}

impl Engine {
    /// Combines one document's pages under one set-up, when they are all read. Pages still to
    /// read leave the step waiting; a page that failed fails it, until the page is retried.
    pub(crate) async fn merge_pages(
        &self,
        job: &Job,
        source: &SourceFile,
        setup: &Setup,
        spent: &Arc<Mutex<f64>>,
        stop: &StopSignal,
    ) -> Result<Outcome, EngineError> {
        self.second_step(job, source, setup, spent, stop, &CombinePages { source })
            .await
    }

    /// Runs a document's second step under one set-up once its parts are settled: parts still
    /// to read leave it waiting, and parts that failed fail it or are named in its input, as
    /// the kind of step says. A step already answered under the same key is not run again.
    pub(crate) async fn second_step(
        &self,
        job: &Job,
        source: &SourceFile,
        setup: &Setup,
        spent: &Arc<Mutex<f64>>,
        stop: &StopSignal,
        how: &dyn SecondStep,
    ) -> Result<Outcome, EngineError> {
        let Some(step) = setup.merge_step() else {
            return Ok(Outcome::Finished);
        };
        let mut states: Vec<PieceState> = self.store.source_pieces(job.id, setup.id, source.id)?;
        let Some(position) = states.iter().position(|p| p.piece == PieceRef::Whole) else {
            return Ok(Outcome::Finished);
        };
        let mut merge = states.remove(position);
        let parts = states;
        let failed: Vec<PieceState> = parts
            .iter()
            .filter(|p| p.status == PieceStatus::Failed)
            .cloned()
            .collect();
        if let Some(reason) = how.waits_for_failed().filter(|_| !failed.is_empty()) {
            return self.fail_step(merge, &reason);
        }
        let settled = |p: &PieceState| p.status.is_finished() || p.status == PieceStatus::Failed;
        if parts.is_empty() || !parts.iter().all(settled) {
            return Ok(Outcome::Interrupted);
        }

        let mut keys = Vec::new();
        let mut read = Vec::new();
        for part in parts.iter().filter(|p| p.status.is_finished()) {
            let Some(key) = &part.cache_key else {
                return Ok(Outcome::Interrupted);
            };
            let Some(result) = self.store.cached_result(&CacheKey(key.clone()))? else {
                return Ok(Outcome::Interrupted);
            };
            keys.push(key.clone());
            read.push((part.clone(), result));
        }
        if read.is_empty() {
            return self.fail_step(merge, &how.nothing_read());
        }
        let missing: Vec<String> = failed.iter().map(|p| p.piece.descriptor()).collect();
        let made = |keys: &[String]| step_key(job, source, step, how.kind(), keys, &missing);
        let key = made(&keys);
        let held = merge.cache_key.as_deref();
        // The step that came in a project file with these parts, for the job it came with and
        // one made from it ([`crate::brought`]).
        let brought = self.step_held(job.id, setup.id, held, &keys, made);
        if merge.status.is_finished()
            && (held.is_some_and(|held| asked_here(held, &key))
                || brought.as_ref().is_some_and(|b| held == Some(b.as_str())))
        {
            return Ok(Outcome::Finished);
        }
        if let Some(brought) = brought {
            let (found, answer) = self.served(
                job.task,
                step.provider,
                step.model,
                setup.options.reasoning.as_deref(),
                &brought,
                self.digest_of(job.id, step.provider, step.model).as_deref(),
            )?;
            if let Some(answer) = answer.filter(|_| found == brought) {
                merge.cache_key = Some(brought.0);
                return self.take_cached(merge, &answer);
            }
        }
        let input = match how.input(&read, &failed) {
            Ok(input) => input,
            Err(reason) => return self.fail_step(merge, &reason),
        };
        merge.cache_key = Some(key.0.clone());
        merge.status = PieceStatus::Pending;
        merge.clear_error();
        self.save_merge(&merge)?;
        self.process_piece(job, source, step, merge, key, input, spent.clone(), stop)
            .await
    }

    /// Fails the second step with a reason, unless it already failed with it (and its id: a
    /// step that failed before ids were kept gains its own).
    fn fail_step(&self, mut merge: PieceState, failure: &Failure) -> Result<Outcome, EngineError> {
        if merge.status != PieceStatus::Failed
            || merge.error.as_deref() != Some(failure.sentence.as_str())
            || merge.reason.as_ref() != Some(&failure.reason)
        {
            failure.mark(&mut merge);
            self.save_merge(&merge)?;
        }
        Ok(Outcome::Failed)
    }

    /// Saved as any piece, so a failed second step reaches the log too.
    fn save_merge(&self, state: &PieceState) -> Result<(), EngineError> {
        self.save(&mut state.clone(), None)
    }
}
