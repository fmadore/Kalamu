//! A publication's bibliography read as the works it cites (#664): a records analysis whose
//! columns hold the parts of a reference ([`kalamu_core::bibliography`]), known by those columns
//! and never by its prompt's name.
//!
//! - Its pages are read one after another, each with the last entry of the page before
//!   ([`crate::page_before`]), and so are a text's pages or passages, which any other analysis
//!   reads whole.
//! - The pages to read can be chosen in each document ([`Engine::check_chosen_pages`]), and
//!   those of its bibliography looked for in the text it has, which asks no model
//!   ([`Engine::bibliography_pages`]).
//! - What its pages hold is gathered into the document's references as the researcher left them
//!   ([`Engine::references`]), and changed one reference at a time ([`Engine::edit_reference`]).

use kalamu_core::bibliography::edit::edit;
use kalamu_core::bibliography::{
    DocumentReferences, PageRows, PrintedAt, ReferenceAt, ReferenceCounts, ReferenceEdit,
    ReferenceEditError, UnreadPage, gathered, is_bibliography, printed_at,
};
use kalamu_core::{
    Correction, FieldAnswer, InputKind, Job, JobId, PieceState, PieceStatus, PromptSnapshot, Setup,
    SetupId, SetupRequest, SourceFile, SourceId, StopSignal, StoreError, StoredResult, Task,
    Timestamp,
};
use kalamu_media::OpenSource;

use crate::document::Rows;
use crate::{Engine, EngineError, NewJob};

/// Whether a set-up with this frozen prompt reads bibliographies.
pub(crate) fn of_bibliography(prompt: &PromptSnapshot) -> bool {
    prompt.schema.as_ref().is_some_and(is_bibliography)
}

/// Whether one of a job's set-ups does. Every set-up then reads a text page by page, or passage
/// by passage, so their results line up.
pub(crate) fn reads_bibliography(job: &Job) -> bool {
    job.task == Task::Analysis && job.setups.iter().any(|s| of_bibliography(&s.prompt))
}

/// Whether a job of `task` reads `source` page by page, or passage by passage, so that some of
/// them can be chosen: `by_page` for an analysis one row per entry, `references` for one that
/// reads bibliographies. A recording, a video, and a text an analysis reads whole have none to
/// choose.
fn has_pages(task: Task, source: &SourceFile, by_page: bool, references: bool) -> bool {
    match source.kind {
        InputKind::Pdf | InputKind::Image => task != Task::Analysis || by_page,
        InputKind::Text => {
            references || (task.rewrites_text() && !crate::batched::reads_timed_lines(task, source))
        }
        InputKind::Audio | InputKind::Video | InputKind::YouTube | InputKind::Captions => false,
    }
}

/// A page as its document's references are gathered from it, with its own answers.
pub(crate) struct ReadPage<'a> {
    state: &'a PieceState,
    answers: Option<Vec<FieldAnswer>>,
    read_at: Option<Timestamp>,
    reviewed: bool,
    cut_off: bool,
}

impl<'a> ReadPage<'a> {
    /// A page with what the model read there and what the researcher made of it.
    pub(crate) fn of(
        state: &'a PieceState,
        result: Option<&StoredResult>,
        correction: Option<&Correction>,
    ) -> Self {
        let left = correction.and_then(|c| c.fields.as_ref());
        ReadPage {
            state,
            read_at: result.map(|r| r.created_at),
            cut_off: result.is_some_and(|r| r.output.truncated),
            reviewed: correction.is_some_and(|c| c.reviewed),
            answers: result.map(|r| left.unwrap_or(&r.output.fields).clone()),
        }
    }

    pub(crate) fn rows(&self) -> PageRows<'_> {
        PageRows {
            index: self.state.index,
            piece: &self.state.piece,
            answers: self.answers.as_deref(),
            read_at: self.read_at,
            reviewed: self.reviewed,
            cut_off: self.cut_off,
        }
    }
}

impl Engine {
    /// Whether one of these set-ups reads bibliographies, as the prompt it names has it now. One
    /// whose prompt is gone reads none.
    pub(crate) fn reads_references(&self, task: Task, setups: &[SetupRequest]) -> bool {
        let reads = |request: &SetupRequest| {
            let preset = match request.preset_id.as_deref() {
                Some(id) => self.with_prompts(|p| p.get(id)).ok(),
                None => Some(self.with_prompts(|p| p.default_for(task))),
            };
            let schema = preset.and_then(|p| p.schema);
            schema.is_some_and(|schema| is_bibliography(&schema))
        };
        task == Task::Analysis && setups.iter().any(reads)
    }

    /// Refuses pages chosen in a file the job would read whole: they are never left aside in
    /// silence, the whole file sent and paid for. The command line asks it before consent and
    /// for a trial run; [`Engine::create_job_for`] asks it again.
    pub fn check_chosen_pages(&self, new: &NewJob) -> Result<(), EngineError> {
        let chosen = |s: &&SourceFile| !s.chosen_pages.is_empty();
        if !new.sources.iter().any(|s| chosen(&s)) {
            return Ok(());
        }
        let by_page = self.reads_by_page(new)?;
        let references = self.reads_references(new.task, &new.setups);
        let mut chosen = new.sources.iter().filter(chosen);
        match chosen.find(|s| !has_pages(new.task, s, by_page, references)) {
            Some(source) => Err(EngineError::ReadWhole(source.file_name.clone())),
            None => Ok(()),
        }
    }

    /// The sources, by their place among `sources`, whose pages a job of these set-ups lets the
    /// researcher choose: those [`Engine::check_chosen_pages`] takes a choice in.
    pub(crate) fn paged(
        &self,
        task: Task,
        sources: &[SourceFile],
        setups: &[SetupRequest],
    ) -> Vec<usize> {
        let references = self.reads_references(task, setups);
        let by_page = self.rows_by_page(task, setups).unwrap_or(false);
        let sources = sources.iter().enumerate();
        sources
            .filter(|(_, source)| has_pages(task, source, by_page, references))
            .map(|(at, _)| at)
            .collect()
    }

    /// The pages a document prints its bibliography on, looked for in the text it has: a PDF's
    /// text layer, a text's pages or passages. Nothing is sent and no model asked; a scan
    /// without a text says so.
    pub fn bibliography_pages(&self, source: &SourceFile) -> Result<PrintedAt, EngineError> {
        if !matches!(source.kind, InputKind::Pdf | InputKind::Text) {
            return Ok(PrintedAt {
                without_text: true,
                ..PrintedAt::default()
            });
        }
        kalamu_media::check_unchanged(source)?;
        let ffmpeg = self.config.ffmpeg.as_ref();
        let opened =
            OpenSource::open_for_task(Task::Analysis, source, ffmpeg, &StopSignal::default())?;
        Ok(printed_at(&opened.page_texts()?))
    }

    /// The references of a job's document under one set-up, as the researcher left them, with the
    /// pages that could not be read or are not read yet.
    pub fn references(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
    ) -> Result<DocumentReferences, EngineError> {
        let job = self.store.job(job_id)?;
        let not_found = || EngineError::Store(StoreError::NotFound);
        let setup = job.setups.iter().find(|s| s.id == setup_id);
        let source = job.sources.iter().find(|s| s.id == source_id);
        let (setup, source) = setup.zip(source).ok_or_else(not_found)?;
        let rows = Rows::of(self.store.as_ref(), job_id, setup_id, source_id)?;
        self.references_from(&job, setup, source, &rows)?
            .ok_or(EngineError::Reference(ReferenceEditError::NotABibliography))
    }

    /// [`Engine::references`] from the document's `rows`; `None` for a set-up that reads no
    /// bibliography.
    pub(crate) fn references_from(
        &self,
        job: &Job,
        setup: &Setup,
        source: &SourceFile,
        rows: &Rows,
    ) -> Result<Option<DocumentReferences>, EngineError> {
        let schema = setup.prompt.schema.as_ref();
        let Some(schema) = schema.filter(|s| is_bibliography(s)) else {
            return Ok(None);
        };
        let read = self.pages_read(rows)?;
        let pages: Vec<PageRows> = read.iter().map(ReadPage::rows).collect();
        // Its number tells the keys of its references from those of the job's other documents.
        let place = job.sources.iter().position(|s| s.id == source.id);
        let document = place.filter(|_| job.sources.len() > 1);
        let references = gathered(schema, &pages, document.map(|at| at as u32 + 1));
        let unread = read
            .iter()
            .filter(|page| page.answers.is_none())
            .map(|page| UnreadPage {
                index: page.state.index,
                piece: page.state.piece.clone(),
                reason: (page.state.status == PieceStatus::Failed)
                    .then(|| page.state.error.clone().unwrap_or_default()),
            })
            .collect();
        let key = self
            .source_documents(job, source)
            .into_iter()
            .find_map(|document| document.citation_key);
        Ok(Some(DocumentReferences {
            source: source.clone(),
            key,
            counts: ReferenceCounts::of(schema, &pages, &references),
            references,
            unread,
        }))
    }

    /// Makes one change to a document's references, in the corrected answers of the page named:
    /// the model's stay as they are, and the page stays reviewed or not as it was. One that
    /// leaves the page as the model read it, with nothing said of its references, keeps none.
    pub fn edit_reference(
        &self,
        job_id: JobId,
        setup_id: SetupId,
        source_id: SourceId,
        at: ReferenceAt,
        change: &ReferenceEdit,
    ) -> Result<(), EngineError> {
        let refused = |e: ReferenceEditError| EngineError::Reference(e);
        let job = self.store.job(job_id)?;
        let setup = job.setups.iter().find(|s| s.id == setup_id);
        let schema = setup
            .and_then(|s| s.prompt.schema.as_ref())
            .ok_or(refused(ReferenceEditError::NotABibliography))?;
        let rows = Rows::of(self.store.as_ref(), job_id, setup_id, source_id)?;
        let page = rows.states.iter().find(|s| s.index == at.index);
        let page = page.ok_or(refused(ReferenceEditError::NoReference))?;
        let read = self.pages_read(&rows)?;
        let pages: Vec<PageRows> = read.iter().map(ReadPage::rows).collect();
        let model = self.store.finished_result(page)?;
        let model = model.map(|r| r.output.fields).unwrap_or_default();
        let now = Timestamp::now();
        let fields = edit(schema, &pages, &model, at, change, now).map_err(refused)?;
        let reviewed = rows.corrections.of(page).is_some_and(|c| c.reviewed);
        self.store.put_correction(&Correction {
            job_id,
            setup_id,
            source_id,
            index: at.index,
            text: None,
            fields,
            reviewed,
            updated_at: now,
        })?;
        self.write_later(job_id);
        Ok(())
    }

    /// A document's pages with their answers as the researcher left them.
    fn pages_read<'a>(&self, rows: &'a Rows) -> Result<Vec<ReadPage<'a>>, StoreError> {
        let page = |state: &'a PieceState| {
            let result = self.store.finished_result(state)?;
            Ok(ReadPage::of(
                state,
                result.as_ref(),
                rows.corrections.of(state),
            ))
        };
        rows.states.iter().map(page).collect()
    }
}
