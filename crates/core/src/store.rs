use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{
    BatchRecord, CacheKey, Charge, Job, JobContent, JobId, JobProgress, JobSources, JobStatus,
    JobSummary, OutputSettings, PieceState, SetupId, SourceId, SpeakerNames, StoredResult,
    Timestamp,
};

/// A user's edit of one piece, stored on top of the AI output, which is never overwritten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Correction {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
    /// The corrected text, or `None` when the piece was only marked as reviewed.
    pub text: Option<String>,
    /// An analysis's corrected answers, replacing the model's when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub fields: Option<Vec<crate::FieldAnswer>>,
    pub reviewed: bool,
    pub updated_at: Timestamp,
}

impl Correction {
    /// The correction made to `piece`, among its job's corrections. For many pieces of one
    /// job, a [`CorrectionIndex`] answers the same without reading the list each time.
    pub fn of<'a>(corrections: &'a [Correction], piece: &PieceState) -> Option<&'a Correction> {
        corrections.iter().find(|c| {
            c.setup_id == piece.setup_id && c.source_id == piece.source_id && c.index == piece.index
        })
    }

    /// [`Correction::of`], or an empty one at `now` for a piece never corrected: what a change
    /// starts from, so that it is kept on the piece whose answer it changes.
    pub fn as_it_stands(
        corrections: &[Correction],
        piece: &PieceState,
        now: Timestamp,
    ) -> Correction {
        Self::of(corrections, piece).cloned().unwrap_or(Correction {
            job_id: piece.job_id,
            setup_id: piece.setup_id,
            source_id: piece.source_id,
            index: piece.index,
            text: None,
            fields: None,
            reviewed: false,
            updated_at: now,
        })
    }

    /// Whether it changes what the model answered: not a piece only marked as reviewed, nor a
    /// page of a bibliography whose references were only checked
    /// ([`crate::analysis::PageContext::only_checked`]). The store's counts say the same.
    pub fn changes(&self) -> bool {
        let only_checked = |answers: &[crate::FieldAnswer]| {
            let kept = answers.first().and_then(|a| a.context.as_ref());
            kept.is_some_and(|context| context.only_checked)
        };
        self.text.is_some() || self.fields.as_deref().is_some_and(|f| !only_checked(f))
    }

    /// The text the correction puts in place of the model's: an analysis's corrected answers
    /// set out again by its `schema`, else the corrected text; none for one that changes nothing
    /// ([`Correction::changes`]). What the exports and the job page's latest result read.
    pub fn text_left(&self, schema: Option<&crate::AnalysisSchema>) -> Option<String> {
        if !self.changes() {
            return None;
        }
        match (&self.fields, schema) {
            (Some(answers), Some(schema)) => Some(schema.render(answers)),
            _ => self.text.clone(),
        }
    }
}

/// A job's corrections by the piece each was made to, read once from the job's list: what a
/// loop over many pieces asks of, where [`Correction::of`] would read the whole list again for
/// each piece.
#[derive(Debug, Clone, Default)]
pub struct CorrectionIndex {
    by_piece: std::collections::HashMap<(SetupId, SourceId, u32), Correction>,
}

impl CorrectionIndex {
    /// One job's corrections, as [`JobStore::corrections`] gives them.
    pub fn new(corrections: Vec<Correction>) -> Self {
        let mut by_piece = std::collections::HashMap::with_capacity(corrections.len());
        for c in corrections {
            // The first of a piece, as `Correction::of` finds it.
            by_piece
                .entry((c.setup_id, c.source_id, c.index))
                .or_insert(c);
        }
        Self { by_piece }
    }

    /// The correction made to `piece`: what [`Correction::of`] answers.
    pub fn of(&self, piece: &PieceState) -> Option<&Correction> {
        self.by_piece
            .get(&(piece.setup_id, piece.source_id, piece.index))
    }
}

/// A source's files under one set-up that are older than what is stored: a correction or
/// speakers' names were saved since they were written. Kept in the store until they are written
/// again, so neither a crash nor a write that failed leaves them behind for good.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutdatedFiles {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// Raised by each save, so files written from what was stored before a later save never
    /// clear its mark.
    pub generation: i64,
}

/// What pruning the result cache freed ([`JobStore::prune_results`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PrunedResults {
    /// Results deleted.
    #[ts(type = "number")]
    pub results: u64,
    /// The database's size before less its size after, in bytes.
    #[ts(type = "number")]
    pub bytes: u64,
}

/// What clearing the result cache would remove ([`JobStore::prune_results`]), counted before
/// the researcher is asked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct UnusedResults {
    /// Results no job uses any more.
    #[ts(type = "number")]
    pub results: u64,
    /// What their rows hold, in bytes: about the space clearing them gives back.
    #[ts(type = "number")]
    pub bytes: u64,
}

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("Job not found")]
    NotFound,
    #[error("Job database error: {0}")]
    Database(String),
    #[error("Stored data could not be read: {0}")]
    Corrupt(String),
    /// The database was written by a newer version of Kalamu, whose changes this one does not
    /// know: running on it could lose them, so it is not opened.
    #[error(
        "The job database was written by a newer version of Kalamu (schema {found}; this \
         version knows {known})"
    )]
    Newer { found: u64, known: u64 },
    /// The disk holding the database is full: nothing more can be written until space is
    /// freed. Told by SQLite's own code, never by its words ([`crate::disk`]).
    #[error("The disk is full: free some space, then try again")]
    Full,
}

impl StoreError {
    /// Whether the write failed for want of space on the disk.
    pub fn is_disk_full(&self) -> bool {
        matches!(self, Self::Full)
    }
}

/// Persistence used by the engine. Implemented by SQLite in production and in memory in tests.
pub trait JobStore: Send + Sync {
    fn create_job(&self, job: &Job) -> Result<(), StoreError>;
    fn job(&self, id: JobId) -> Result<Job, StoreError>;
    /// Every job this version can read; one whose record it cannot is left out, so one bad row
    /// costs that row alone ([`JobStore::unreadable_jobs`] names it).
    fn list_jobs(&self) -> Result<Vec<JobSummary>, StoreError>;
    /// One job as [`JobStore::list_jobs`] lists it, counted for that job alone: what a list
    /// already shown patches when one job changed. [`StoreError::NotFound`] for a job that is
    /// not there, and for one whose record this version cannot read, which the list leaves out.
    fn job_summary(&self, id: JobId) -> Result<JobSummary, StoreError> {
        self.list_jobs()?
            .into_iter()
            .find(|j| j.id == id)
            .ok_or(StoreError::NotFound)
    }
    /// The jobs [`JobStore::list_jobs`] lists, in its order, each with its name, task, status
    /// and dates alone ([`crate::JobHead`]): no piece is counted and no cost added up, so a
    /// caller that needs which jobs there are (a name already taken, the jobs running, the
    /// one to name) does not pay for the list.
    fn job_heads(&self) -> Result<Vec<crate::JobHead>, StoreError> {
        Ok(self.list_jobs()?.iter().map(crate::JobHead::of).collect())
    }
    /// The jobs [`JobStore::list_jobs`] left out because their record could not be read.
    fn unreadable_jobs(&self) -> Result<Vec<crate::UnreadableJob>, StoreError> {
        Ok(Vec::new())
    }
    /// The names of every job's sources, newest job first; a job without sources is left out.
    fn job_sources(&self) -> Result<Vec<JobSources>, StoreError>;
    /// Every file every job was given, by what it holds ([`JobContent`]), in no order.
    fn job_contents(&self) -> Result<Vec<JobContent>, StoreError>;
    fn set_job_status(&self, id: JobId, status: JobStatus) -> Result<(), StoreError>;
    /// Gives a job a new name; nothing else about it changes.
    fn rename_job(&self, id: JobId, name: &str) -> Result<(), StoreError>;
    /// Says where a job writes its files and under what names; nothing else about it changes.
    fn set_job_output(&self, id: JobId, output: &OutputSettings) -> Result<(), StoreError>;
    /// Records a job that is finished as it is made, with its pieces and their results, all or
    /// none: a transcript imported from a file (#674), which no run would fill in.
    fn create_finished_job(
        &self,
        job: &Job,
        pieces: &[PieceState],
        results: &[StoredResult],
    ) -> Result<(), StoreError>;
    /// Pairs a recording with one of a job's subtitle files, or, with `None`, no longer: in the
    /// job, and in the project documents tied to that file, all or none. Not found when the job
    /// has no such subtitle file.
    fn set_recording(
        &self,
        job: JobId,
        source: SourceId,
        recording: Option<&crate::SourceFile>,
    ) -> Result<(), StoreError>;
    /// Pairs a scan, PDF or ordered image document with one of a job's imported PAGE/ALTO XML
    /// files, or, with `None`, no longer: in the job and in the project documents tied to that
    /// file, all or none. Not found when the job has no such imported XML source.
    fn set_scan(
        &self,
        job: JobId,
        source: SourceId,
        scan: Option<&crate::SourceFile>,
    ) -> Result<(), StoreError>;
    fn delete_job(&self, id: JobId) -> Result<(), StoreError>;
    /// Deletes several jobs at once, all or none: a selection is never left deleted in part.
    fn delete_jobs(&self, ids: &[JobId]) -> Result<(), StoreError>;

    /// Marks every running job as interrupted; called at startup after a crash or close.
    fn mark_running_as_interrupted(&self) -> Result<Vec<JobId>, StoreError>;

    fn upsert_piece(&self, piece: &PieceState) -> Result<(), StoreError>;
    /// Records several pieces at once, all or none: a source's plan is never left recorded in
    /// part, to be taken for the whole plan when the job resumes.
    fn upsert_pieces(&self, pieces: &[PieceState]) -> Result<(), StoreError>;
    fn pieces(&self, job: JobId) -> Result<Vec<PieceState>, StoreError>;
    /// The job's progress for its page, counted by the store: the pieces held in batches over
    /// the whole job, and each file in `sources` under each set-up that has pieces of it (how
    /// many are planned, done and failed, and the first [`crate::ERRORS_LISTED`] different
    /// reasons in the pieces' order). Only counts are read, never the pieces themselves.
    fn job_progress(&self, job: JobId, sources: &[SourceId]) -> Result<JobProgress, StoreError>;
    /// Records why a file's results under one set-up could not all be written, or, with
    /// `None`, that they now are; [`JobProgress::unwritten`] lists them. A store that keeps no
    /// such record does nothing.
    fn set_unwritten(
        &self,
        _job: JobId,
        _setup: SetupId,
        _source: SourceId,
        _error: Option<&str>,
    ) -> Result<(), StoreError> {
        Ok(())
    }
    /// One source's pieces under one set-up, in their order: what writing its files reads,
    /// without the rest of a job of thousands of sources.
    fn source_pieces(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<PieceState>, StoreError>;

    fn cached_result(&self, key: &CacheKey) -> Result<Option<StoredResult>, StoreError>;
    /// Where the time went in the newest answers `model` of `provider` gave for jobs of `task`,
    /// newest first, at most `most`: the timings kept with their results
    /// ([`crate::AnswerTiming`], #375), for how long a page takes on a server. Answers kept
    /// without one are passed over. None by default.
    fn answer_timings(
        &self,
        provider: &crate::ProviderId,
        model: &str,
        task: crate::Task,
        most: usize,
    ) -> Result<Vec<crate::AnswerTiming>, StoreError> {
        let _ = (provider, model, task, most);
        Ok(Vec::new())
    }
    /// The answer stored for a finished piece; none for one not finished.
    fn finished_result(&self, piece: &PieceState) -> Result<Option<StoredResult>, StoreError> {
        match &piece.cache_key {
            Some(key) if piece.status.is_finished() => self.cached_result(&CacheKey(key.clone())),
            _ => Ok(None),
        }
    }
    /// A finished analysis piece's answers as the researcher left them: the corrected ones,
    /// else the model's.
    fn answers(
        &self,
        piece: &PieceState,
        corrections: &[Correction],
    ) -> Result<Option<Vec<crate::FieldAnswer>>, StoreError> {
        if let Some(fields) = Correction::of(corrections, piece).and_then(|c| c.fields.clone()) {
            return Ok(Some(fields));
        }
        Ok(self.finished_result(piece)?.map(|r| r.output.fields))
    }
    /// A finished piece's text as the researcher left it: the corrected text, else the
    /// model's, with the speakers' names applied ([`crate::speakers::text_as_left`]). The
    /// model's answer is not read when a correction replaces it; none for a piece not finished
    /// and not corrected.
    fn text(
        &self,
        piece: &PieceState,
        corrections: &[Correction],
        speakers: &crate::SpeakerIndex,
    ) -> Result<Option<String>, StoreError> {
        let names = speakers.of(piece.setup_id, piece.source_id);
        let corrected = Correction::of(corrections, piece).and_then(|c| c.text.as_deref());
        if let Some(text) = corrected {
            return Ok(Some(crate::speakers::rename_text(text, names)));
        }
        Ok(self
            .finished_result(piece)?
            .map(|r| crate::speakers::rename_text(&r.output.text, names)))
    }
    /// Each result of a job, a set-up over a source, counted ([`crate::ResultCounts`]): its
    /// pieces without a long text's parts, those read and those failed, and its corrections
    /// that mark a piece reviewed or change it; those of one source alone when it is given. A
    /// result with no piece and no correction is left out. Only counts are read where the store
    /// can count: no piece, no corrected text.
    fn result_counts(
        &self,
        job: JobId,
        source: Option<SourceId>,
    ) -> Result<std::collections::HashMap<(SetupId, SourceId), crate::ResultCounts>, StoreError>
    {
        let mut counts = crate::JobReading::read(self, job)?.counts();
        counts.retain(|(_, s), _| source.is_none_or(|only| *s == only));
        Ok(counts)
    }
    /// What one result's own calls cost, as the job's cost counts them: the answers its pieces
    /// stored, not those taken from the cache; `None` when none of them is priced. Only costs
    /// are read where the store can, never the answers.
    fn result_cost(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Option<f64>, StoreError> {
        let mut total: Option<f64> = None;
        for piece in self.source_pieces(job, setup, source)? {
            let (crate::PieceStatus::Done, Some(key)) = (piece.status, piece.cache_key) else {
                continue;
            };
            if let Some(cost) = self.cached_result(&CacheKey(key))?.and_then(|r| r.cost_usd) {
                total = Some(total.unwrap_or(0.0) + cost);
            }
        }
        Ok(total)
    }
    /// What the answers of each result of a job were billed ([`crate::Priced`]), a set-up over a
    /// source; a result none of whose answers has a price is left out. Only costs are read where
    /// the store can, never the answers.
    fn result_prices(
        &self,
        job: JobId,
    ) -> Result<std::collections::HashMap<(SetupId, SourceId), crate::Priced>, StoreError> {
        let mut out = std::collections::HashMap::new();
        for state in self.pieces(job)? {
            let (true, Some(key)) = (state.status.is_finished(), state.cache_key) else {
                continue;
            };
            if let Some(cost) = self.cached_result(&CacheKey(key))?.and_then(|r| r.cost_usd) {
                let priced: &mut crate::Priced =
                    out.entry((state.setup_id, state.source_id)).or_default();
                priced.add(&state.piece, cost);
            }
        }
        Ok(out)
    }
    /// The answers of the analyses stored under `keys` ([`crate::ProcessOutput::fields`]), by
    /// key, read together; a key with nothing stored is left out. Where the store can, the
    /// answers alone are read, not the text, the request or where it was read.
    fn stored_fields(
        &self,
        keys: &[CacheKey],
    ) -> Result<std::collections::HashMap<String, Vec<crate::FieldAnswer>>, StoreError> {
        let mut out = std::collections::HashMap::with_capacity(keys.len());
        for key in keys {
            if let Some(result) = self.cached_result(key)? {
                out.insert(key.0.clone(), result.output.fields);
            }
        }
        Ok(out)
    }
    /// When the answers stored under `keys` were given, by key, read together; a key with
    /// nothing stored is left out.
    fn answered_at(
        &self,
        keys: &[CacheKey],
    ) -> Result<std::collections::HashMap<String, crate::Timestamp>, StoreError> {
        let mut out = std::collections::HashMap::with_capacity(keys.len());
        for key in keys {
            if let Some(result) = self.cached_result(key)? {
                out.insert(key.0.clone(), result.created_at);
            }
        }
        Ok(out)
    }
    /// What a job's own calls cost, in US dollars: the results its pieces stored, not those
    /// reused from the cache, the answers billed but refused ([`Charge`]), and the passages
    /// corrected from its review.
    fn spent(&self, job: JobId) -> Result<f64, StoreError>;
    /// Writes a line of the spending ledger ([`crate::SpendingLine`]), which outlives its job.
    /// A store that keeps no ledger writes nothing.
    fn add_spending(&self, _line: &crate::SpendingLine) -> Result<(), StoreError> {
        Ok(())
    }
    /// What the ledger holds for this month, in the computer's own time zone, in US dollars:
    /// every priced line, whatever job or project made it, calls to the providers `apart` (the
    /// engines inside Kalamu) left out. A store that keeps no ledger has spent nothing.
    fn spent_this_month(&self, _apart: &[crate::ProviderId]) -> Result<f64, StoreError> {
        Ok(0.0)
    }
    /// What a job may spend, once its terms are recorded; none before.
    fn job_limits(&self, _job: JobId) -> Result<Option<crate::JobLimits>, StoreError> {
        Ok(None)
    }
    /// Records what a job may spend, replacing what was recorded. A store that keeps no terms
    /// writes nothing, and its jobs have no ceiling.
    fn put_job_limits(&self, _limits: &crate::JobLimits) -> Result<(), StoreError> {
        Ok(())
    }
    /// The holds kept in the job database ([`crate::JobHold::is_kept`]), by job.
    fn kept_holds(&self) -> Result<Vec<(JobId, crate::JobHold)>, StoreError> {
        Ok(Vec::new())
    }
    /// Records a call billed without a result to keep.
    fn add_charge(&self, charge: &Charge) -> Result<(), StoreError>;
    fn charges(&self, job: JobId) -> Result<Vec<Charge>, StoreError>;
    /// The charges of one source's pieces under one set-up, in the order they were billed.
    fn source_charges(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Charge>, StoreError>;
    /// Deletes the stored results that no piece or passage of any job refers to (those of deleted jobs,
    /// and answers a piece read again under another key no longer uses), then gives the space
    /// back to the disk. A piece records its key before its answer is stored, so a result a
    /// job is waiting for or will read is never one of them; a result deleted is paid for
    /// again if the same work is asked for later.
    fn prune_results(&self) -> Result<PrunedResults, StoreError>;
    /// Stores a result unless one is already stored under its key. The first answer is kept,
    /// never replaced by a later one (two identical set-ups, a batch collected after a fast
    /// run), so the researcher's corrections stay over the text they corrected.
    fn put_result(&self, result: &StoredResult) -> Result<(), StoreError>;

    /// Stores a correction and marks its source's files under its set-up out of date, in one
    /// transaction.
    fn put_correction(&self, correction: &Correction) -> Result<(), StoreError>;
    /// Stores several corrections, each marking its files out of date, all or none: a change
    /// made across set-ups is never left made in some of them.
    fn put_corrections(&self, corrections: &[Correction]) -> Result<(), StoreError>;
    fn corrections(&self, job: JobId) -> Result<Vec<Correction>, StoreError>;
    /// The corrections of one source's pieces under one set-up.
    fn source_corrections(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<Correction>, StoreError>;

    /// Replaces the names given to one set-up's speakers in one recording and marks its files
    /// under that set-up out of date, in one transaction.
    fn put_speaker_names(&self, job: JobId, names: &SpeakerNames) -> Result<(), StoreError>;
    fn speaker_names(&self, job: JobId) -> Result<Vec<SpeakerNames>, StoreError>;
    /// The names given to one set-up's speakers in one recording: none, or one entry.
    fn source_speaker_names(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
    ) -> Result<Vec<SpeakerNames>, StoreError>;
    /// The names given to every recording's speakers in a job, ready to look up piece by piece.
    fn speakers(&self, job: JobId) -> Result<crate::SpeakerIndex, StoreError> {
        Ok(crate::SpeakerIndex::new(self.speaker_names(job)?))
    }

    /// The files marked out of date ([`OutdatedFiles`]), of one job or of every job.
    fn outdated_files(&self, job: Option<JobId>) -> Result<Vec<OutdatedFiles>, StoreError>;
    /// Clears a mark once its files are written, unless a save raised it since: those files
    /// may not hold what that save stored.
    fn clear_outdated(&self, files: &OutdatedFiles) -> Result<(), StoreError>;

    /// Records a passage asked about from the review, or what became of it, by its id:
    /// before the call, after it, and once the researcher decides; with `correction`, stores
    /// that correction (marking its files out of date) in the same transaction, so a passage
    /// accepted or undone is never recorded apart from the text it changed. Deleting its job
    /// deletes it. A store that keeps no passages refuses.
    fn put_passage(
        &self,
        _proposal: &crate::PassageProposal,
        _correction: Option<&Correction>,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database("this store keeps no passages".into()))
    }
    fn passage(&self, _id: &str) -> Result<crate::PassageProposal, StoreError> {
        Err(StoreError::NotFound)
    }
    /// The passages asked about in one source's pieces under one set-up, oldest first.
    fn source_passages(
        &self,
        _job: JobId,
        _setup: SetupId,
        _source: SourceId,
    ) -> Result<Vec<crate::PassageProposal>, StoreError> {
        Ok(Vec::new())
    }

    /// Records a region read again from the review, or what became of it, by its id: before
    /// the call, after it, and once the researcher decides; with `effect`, stores what accepting
    /// or undoing it writes (the page's correction, or the researcher's region, either marking
    /// its files out of date) in the same transaction, so a reading accepted or undone is never
    /// recorded apart from the text it changed. Deleting its job deletes it. A store that keeps
    /// no readings refuses.
    fn put_region_reading(
        &self,
        _reading: &crate::RegionReading,
        _effect: Option<&crate::ReadingEffect>,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no region readings".into(),
        ))
    }
    fn region_reading(&self, _id: &str) -> Result<crate::RegionReading, StoreError> {
        Err(StoreError::NotFound)
    }
    /// The regions read again on one source's pages, by page and then oldest first.
    fn source_region_readings(
        &self,
        _job: JobId,
        _source: SourceId,
    ) -> Result<Vec<crate::RegionReading>, StoreError> {
        Ok(Vec::new())
    }

    /// Keeps that the researcher found a translation right where it was to be looked at, or, with
    /// `false`, that they no longer do; deleting its job deletes it. A store that keeps none
    /// refuses.
    fn set_doubt_accepted(
        &self,
        _doubt: &crate::AcceptedDoubt,
        _accepted: bool,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no answers to doubts".into(),
        ))
    }
    /// What the researcher found right in a job's translations, by set-up, source and piece.
    fn accepted_doubts(&self, _job: JobId) -> Result<Vec<crate::AcceptedDoubt>, StoreError> {
        Ok(Vec::new())
    }

    /// The register check set attached (opt-in) to one set-up of a job (#678), if any.
    fn attached_check_set(
        &self,
        _job: JobId,
        _setup: SetupId,
    ) -> Result<Option<crate::AttachedCheckSet>, StoreError> {
        Ok(None)
    }
    /// Every register check set attached to a job, across its set-ups.
    fn attached_check_sets(&self, _job: JobId) -> Result<Vec<crate::AttachedCheckSet>, StoreError> {
        Ok(Vec::new())
    }
    /// Attaches or updates a register check set on one set-up of a job.
    fn put_attached_check_set(
        &self,
        _attached: &crate::AttachedCheckSet,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no register checks".into(),
        ))
    }
    /// Detaches any register check set from one set-up of a job (recorded decisions stay kept in
    /// case the set is attached again).
    fn remove_attached_check_set(&self, _job: JobId, _setup: SetupId) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no register checks".into(),
        ))
    }
    /// Records the researcher's decision (acknowledged with note, or deferred) on one register
    /// check finding, keyed by `(job_id, setup_id, finding_key)`.
    fn put_register_check_decision(
        &self,
        _decision: &crate::FindingDecision,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no register check decisions".into(),
        ))
    }
    /// Reopens a finding by removing any decision recorded for `finding_key`.
    fn delete_register_check_decision(
        &self,
        _job: JobId,
        _setup: SetupId,
        _finding_key: &str,
    ) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no register check decisions".into(),
        ))
    }
    /// Recorded register check decisions for a job (or one set-up when given).
    fn register_check_decisions(
        &self,
        _job: JobId,
        _setup: Option<SetupId>,
    ) -> Result<Vec<crate::FindingDecision>, StoreError> {
        Ok(Vec::new())
    }

    /// Stores a region the researcher drew or adjusted, or its change, by its id, and marks its
    /// source's files out of date under every set-up that read the source, in one transaction:
    /// `provenance.json` lists the region. Deleting its job deletes it. A store that keeps no
    /// regions refuses.
    fn put_region(&self, _region: &crate::DrawnRegion) -> Result<(), StoreError> {
        Err(StoreError::Database("this store keeps no regions".into()))
    }
    /// Deletes a region for good, marking its source's files out of date as saving one does,
    /// and gives it back as it was, so that *Undo* can put it back with
    /// [`JobStore::put_region`].
    fn remove_region(&self, _id: &str) -> Result<crate::DrawnRegion, StoreError> {
        Err(StoreError::NotFound)
    }
    fn region(&self, _id: &str) -> Result<crate::DrawnRegion, StoreError> {
        Err(StoreError::NotFound)
    }
    /// The regions drawn or adjusted on one source's pages, by page and then in the order they
    /// were made.
    fn source_regions(
        &self,
        _job: JobId,
        _source: SourceId,
    ) -> Result<Vec<crate::DrawnRegion>, StoreError> {
        Ok(Vec::new())
    }

    /// The preparations kept for these pages of photographs (#53), each page named by its
    /// file's SHA-256 and its frame; a page with none is left out. A store that keeps none
    /// has none.
    fn page_preparations(
        &self,
        _pages: &[(String, u32)],
    ) -> Result<Vec<crate::PreparedPage>, StoreError> {
        Ok(Vec::new())
    }
    /// Keeps a page's preparation for the next job, in place of the one it had; one that does
    /// nothing ([`crate::Preparation::is_as_photographed`]) forgets it. A store that keeps no
    /// preparations refuses.
    fn put_page_preparation(&self, _page: &crate::PreparedPage) -> Result<(), StoreError> {
        Err(StoreError::Database(
            "this store keeps no preparations".into(),
        ))
    }

    /// Inserts or replaces a batch, by its own id.
    fn put_batch(&self, batch: &BatchRecord) -> Result<(), StoreError>;
    fn batches(&self, job: JobId) -> Result<Vec<BatchRecord>, StoreError>;
    /// Batches of deleted jobs whose files are still to delete at the provider: deleting a job
    /// keeps the record of each such batch here, apart from the job, until its cleanup ends.
    fn batch_leftovers(&self) -> Result<Vec<BatchRecord>, StoreError>;
    /// Records how the cleanup of a deleted job's batch stands, by its id; one with nothing
    /// left to do ([`BatchRecord::cleanup_pending`] false) is forgotten.
    fn put_batch_leftover(&self, batch: &BatchRecord) -> Result<(), StoreError>;

    /// Keeps a snapshot of corrected text; one already kept under its id is left as it is.
    fn put_snapshot(&self, snapshot: &crate::Snapshot) -> Result<(), StoreError>;
    fn snapshot(&self, id: &str) -> Result<crate::Snapshot, StoreError>;
    /// The pages or parts each of these frozen texts lacks ([`crate::Snapshot::missing`]), by
    /// the text's id, read together; one that lacks none, or is no longer kept, is left out.
    /// Where the store can, the texts themselves are not read.
    fn snapshots_missing(
        &self,
        ids: &[&str],
    ) -> Result<std::collections::HashMap<String, Vec<u32>>, StoreError> {
        let mut out = std::collections::HashMap::new();
        for id in ids {
            match self.snapshot(id) {
                Ok(snapshot) if snapshot.missing.is_empty() => {}
                Ok(snapshot) => {
                    out.insert(snapshot.id, snapshot.missing);
                }
                Err(StoreError::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }
    /// Keeps one snapshot of a comparison's reference (#361) with its text, both or neither;
    /// deleting the comparison deletes the link and the text, deleting the job it was taken
    /// from deletes neither.
    fn put_reference(&self, reference: &crate::FrozenReference) -> Result<(), StoreError>;
    /// A comparison's reference, every document's snapshots in the order they were kept; empty
    /// for any other job.
    fn references(&self, job: JobId) -> Result<Vec<crate::FrozenReference>, StoreError>;

    /// Inserts or replaces a document unit, by its id; deleting its job deletes it.
    fn put_unit(&self, unit: &crate::DocumentUnit) -> Result<(), StoreError>;
    fn unit(&self, id: crate::UnitId) -> Result<crate::DocumentUnit, StoreError>;
    /// A job's units, in their order.
    fn units(&self, job: JobId) -> Result<Vec<crate::DocumentUnit>, StoreError>;
    fn delete_unit(&self, id: crate::UnitId) -> Result<(), StoreError>;
    /// Puts these units and deletes those at once, so a split or a join is never half made.
    fn replace_units(
        &self,
        put: &[crate::DocumentUnit],
        delete: &[crate::UnitId],
    ) -> Result<(), StoreError>;

    /// Keeps a workflow run as started: its frozen steps, sources and each step's progress.
    fn create_run(&self, run: &crate::WorkflowRun) -> Result<(), StoreError>;
    fn run(&self, id: crate::RunId) -> Result<crate::WorkflowRun, StoreError>;
    /// Every run, newest first.
    fn runs(&self) -> Result<Vec<crate::WorkflowRun>, StoreError>;
    /// Replaces what has happened to one step of a run.
    fn set_step_progress(
        &self,
        run: crate::RunId,
        index: u32,
        progress: &crate::StepProgress,
    ) -> Result<(), StoreError>;
    /// Records a step's job and the step's progress pointing at it together, so that a crash
    /// between the two never leaves a job its run does not know, made again at the next launch.
    fn create_step_job(
        &self,
        job: &Job,
        run: crate::RunId,
        index: u32,
        progress: &crate::StepProgress,
    ) -> Result<(), StoreError>;
    fn cancel_run(&self, id: crate::RunId) -> Result<(), StoreError>;
    /// Deletes the run's record; its jobs and their results stay.
    fn delete_run(&self, id: crate::RunId) -> Result<(), StoreError>;
    /// The run and step a job belongs to, if it was started by a workflow.
    fn run_of_job(&self, job: JobId) -> Result<Option<(crate::RunId, u32)>, StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PieceRef, PieceStatus};

    fn correction(setup: SetupId, source: SourceId, index: u32, text: &str) -> Correction {
        Correction {
            job_id: JobId::new(),
            setup_id: setup,
            source_id: source,
            index,
            text: Some(text.into()),
            fields: None,
            reviewed: false,
            updated_at: Timestamp(1),
        }
    }

    fn piece(setup: SetupId, source: SourceId, index: u32) -> PieceState {
        PieceState {
            job_id: JobId::new(),
            setup_id: setup,
            source_id: source,
            index,
            piece: PieceRef::page(index + 1),
            status: PieceStatus::Done,
            cache_key: None,
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp(1),
            alone: false,
        }
    }

    /// The index answers what the scan answers, for every piece: by set-up, source and
    /// position, the first when a list holds two of one piece, none where none was made.
    #[test]
    fn the_index_finds_what_the_scan_finds() {
        let (setup, other_setup) = (SetupId::new(), SetupId::new());
        let (source, other_source) = (SourceId::new(), SourceId::new());
        let list = vec![
            correction(setup, source, 0, "first"),
            correction(setup, source, 1, "second"),
            correction(other_setup, source, 0, "another set-up's"),
            correction(setup, other_source, 0, "another source's"),
            correction(setup, source, 0, "the same piece again"),
        ];
        let index = CorrectionIndex::new(list.clone());
        for s in [setup, other_setup] {
            for f in [source, other_source] {
                for i in 0..3 {
                    let p = piece(s, f, i);
                    assert_eq!(index.of(&p), Correction::of(&list, &p));
                }
            }
        }
        assert_eq!(
            index
                .of(&piece(setup, source, 0))
                .and_then(|c| c.text.as_deref()),
            Some("first")
        );
        assert!(index.of(&piece(other_setup, other_source, 0)).is_none());
    }
}
