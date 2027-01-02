//! A job store that stands between a test and the one it wraps: each call is told by name
//! before it goes through, so a test counts the calls it cares about or has one fail, as a full
//! or damaged disk would, without writing out every method of [`JobStore`].

use std::sync::Arc;

use crate::{
    AcceptedDoubt, AnswerTiming, AttachedCheckSet, BatchRecord, CacheKey, Charge, Correction,
    DocumentUnit, DrawnRegion, FindingDecision, FrozenReference, Job, JobContent, JobHold, JobId,
    JobLimits, JobProgress, JobSources, JobStatus, JobStore, JobSummary, OutdatedFiles,
    OutputSettings, PassageProposal, PieceState, PreparedPage, ProviderId, PrunedResults,
    ReadingEffect, RegionReading, RunId, SetupId, Snapshot, SourceFile, SourceId, SpeakerNames,
    SpendingLine, StepProgress, StoreError, StoredResult, Task, UnitId, UnreadableJob, WorkflowRun,
};

/// Told each call's method before it is made; an error is the call's answer, and the store
/// wrapped is not asked.
type Before = dyn Fn(&'static str) -> Result<(), StoreError> + Send + Sync;

/// A job store that tells each call before passing it on.
///
/// What [`JobStore`] works out from its plain reads (a job's counts, its cost, a list of jobs
/// cut down to their heads) is not passed on but worked out again here, so a test can hold a
/// store's own quicker way against the plain one.
pub struct WatchedStore {
    inner: Arc<dyn JobStore>,
    before: Box<Before>,
}

impl WatchedStore {
    pub fn new(
        inner: Arc<dyn JobStore>,
        before: impl Fn(&'static str) -> Result<(), StoreError> + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner,
            before: Box::new(before),
        }
    }
}

/// Each method listed, told and passed on.
macro_rules! passed_on {
    ($(fn $name:ident($($arg:ident: $of:ty),*) -> $answer:ty;)*) => {
        impl JobStore for WatchedStore {
            $(fn $name(&self, $($arg: $of),*) -> Result<$answer, StoreError> {
                (self.before)(stringify!($name))?;
                self.inner.$name($($arg),*)
            })*
        }
    };
}

passed_on! {
    fn create_job(job: &Job) -> ();
    fn job(id: JobId) -> Job;
    fn list_jobs() -> Vec<JobSummary>;
    fn unreadable_jobs() -> Vec<UnreadableJob>;
    fn job_sources() -> Vec<JobSources>;
    fn job_contents() -> Vec<JobContent>;
    fn set_job_status(id: JobId, status: JobStatus) -> ();
    fn rename_job(id: JobId, name: &str) -> ();
    fn set_job_output(id: JobId, output: &OutputSettings) -> ();
    fn create_finished_job(job: &Job, pieces: &[PieceState], results: &[StoredResult]) -> ();
    fn set_recording(job: JobId, source: SourceId, recording: Option<&SourceFile>) -> ();
    fn set_scan(job: JobId, source: SourceId, scan: Option<&SourceFile>) -> ();
    fn delete_job(id: JobId) -> ();
    fn delete_jobs(ids: &[JobId]) -> ();
    fn mark_running_as_interrupted() -> Vec<JobId>;
    fn upsert_piece(piece: &PieceState) -> ();
    fn upsert_pieces(pieces: &[PieceState]) -> ();
    fn pieces(job: JobId) -> Vec<PieceState>;
    fn job_progress(job: JobId, sources: &[SourceId]) -> JobProgress;
    fn set_unwritten(job: JobId, setup: SetupId, source: SourceId, error: Option<&str>) -> ();
    fn source_pieces(job: JobId, setup: SetupId, source: SourceId) -> Vec<PieceState>;
    fn cached_result(key: &CacheKey) -> Option<StoredResult>;
    fn answer_timings(provider: &ProviderId, model: &str, task: Task, most: usize) -> Vec<AnswerTiming>;
    fn spent(job: JobId) -> f64;
    fn add_spending(line: &SpendingLine) -> ();
    fn spent_this_month(apart: &[ProviderId]) -> f64;
    fn job_limits(job: JobId) -> Option<JobLimits>;
    fn put_job_limits(limits: &JobLimits) -> ();
    fn kept_holds() -> Vec<(JobId, JobHold)>;
    fn add_charge(charge: &Charge) -> ();
    fn charges(job: JobId) -> Vec<Charge>;
    fn source_charges(job: JobId, setup: SetupId, source: SourceId) -> Vec<Charge>;
    fn prune_results() -> PrunedResults;
    fn put_result(result: &StoredResult) -> ();
    fn put_correction(correction: &Correction) -> ();
    fn put_corrections(corrections: &[Correction]) -> ();
    fn corrections(job: JobId) -> Vec<Correction>;
    fn source_corrections(job: JobId, setup: SetupId, source: SourceId) -> Vec<Correction>;
    fn put_speaker_names(job: JobId, names: &SpeakerNames) -> ();
    fn speaker_names(job: JobId) -> Vec<SpeakerNames>;
    fn source_speaker_names(job: JobId, setup: SetupId, source: SourceId) -> Vec<SpeakerNames>;
    fn outdated_files(job: Option<JobId>) -> Vec<OutdatedFiles>;
    fn clear_outdated(files: &OutdatedFiles) -> ();
    fn put_passage(proposal: &PassageProposal, correction: Option<&Correction>) -> ();
    fn passage(id: &str) -> PassageProposal;
    fn source_passages(job: JobId, setup: SetupId, source: SourceId) -> Vec<PassageProposal>;
    fn put_region_reading(reading: &RegionReading, effect: Option<&ReadingEffect>) -> ();
    fn region_reading(id: &str) -> RegionReading;
    fn source_region_readings(job: JobId, source: SourceId) -> Vec<RegionReading>;
    fn set_doubt_accepted(doubt: &AcceptedDoubt, accepted: bool) -> ();
    fn accepted_doubts(job: JobId) -> Vec<AcceptedDoubt>;
    fn attached_check_set(job: JobId, setup: SetupId) -> Option<AttachedCheckSet>;
    fn attached_check_sets(job: JobId) -> Vec<AttachedCheckSet>;
    fn put_attached_check_set(attached: &AttachedCheckSet) -> ();
    fn remove_attached_check_set(job: JobId, setup: SetupId) -> ();
    fn put_register_check_decision(decision: &FindingDecision) -> ();
    fn delete_register_check_decision(job: JobId, setup: SetupId, finding_key: &str) -> ();
    fn register_check_decisions(job: JobId, setup: Option<SetupId>) -> Vec<FindingDecision>;
    fn put_region(region: &DrawnRegion) -> ();
    fn remove_region(id: &str) -> DrawnRegion;
    fn region(id: &str) -> DrawnRegion;
    fn source_regions(job: JobId, source: SourceId) -> Vec<DrawnRegion>;
    fn page_preparations(pages: &[(String, u32)]) -> Vec<PreparedPage>;
    fn put_page_preparation(page: &PreparedPage) -> ();
    fn put_batch(batch: &BatchRecord) -> ();
    fn batches(job: JobId) -> Vec<BatchRecord>;
    fn batch_leftovers() -> Vec<BatchRecord>;
    fn put_batch_leftover(batch: &BatchRecord) -> ();
    fn put_snapshot(snapshot: &Snapshot) -> ();
    fn snapshot(id: &str) -> Snapshot;
    fn put_reference(reference: &FrozenReference) -> ();
    fn references(job: JobId) -> Vec<FrozenReference>;
    fn put_unit(unit: &DocumentUnit) -> ();
    fn unit(id: UnitId) -> DocumentUnit;
    fn units(job: JobId) -> Vec<DocumentUnit>;
    fn delete_unit(id: UnitId) -> ();
    fn replace_units(put: &[DocumentUnit], delete: &[UnitId]) -> ();
    fn create_run(run: &WorkflowRun) -> ();
    fn run(id: RunId) -> WorkflowRun;
    fn runs() -> Vec<WorkflowRun>;
    fn set_step_progress(run: RunId, index: u32, progress: &StepProgress) -> ();
    fn create_step_job(job: &Job, run: RunId, index: u32, progress: &StepProgress) -> ();
    fn cancel_run(id: RunId) -> ();
    fn delete_run(id: RunId) -> ();
    fn run_of_job(job: JobId) -> Option<(RunId, u32)>;
}
