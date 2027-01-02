//! A quick decision's results on its job's page: the table of answers, every number read by the
//! engine (`Engine::decision_table`, which `kalamu-cli` prints too), and the job's results
//! written again in one format into a folder chosen, as `kalamu-cli export` writes them. Its
//! files sorted at a threshold and the decisions given to the project's documents, by
//! `crates/shell/src/decided.rs` as `kalamu-cli decide` gives them; and Keep or Set aside given by hand
//! to documents, from a file to check or a screening's table. Nothing here sends anything.

use kalamu_core::decision::{CalibrationAsked, SampleAgreement, SortAsked};
use kalamu_core::{DocumentId, ExportFormat, JobId, ProjectId, SetupId};
use kalamu_engine::{Calibration, DecisionTable};
use kalamu_projects::{Decide, Decided, SortApplied};
use tauri::State;

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::decided::{self, ApplyChoices, DecisionView, NotDecided, SampleCompareError};

/// A refusal to sort or decide, for the interface to word.
fn not_decided(e: NotDecided) -> AppError {
    match e {
        NotDecided::Engine(e) => e.into(),
        NotDecided::Project(e) => e.into(),
        NotDecided::NoProject => AppError::with(id::DECISIONS_NO_PROJECT, []),
    }
}

/// The job's files sorted by one question at two thresholds, each with the documents it is
/// and their decision; `language` is the interface's, the words decisions are read in.
#[tauri::command]
pub async fn decision_sort(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: Option<SetupId>,
    asked: SortAsked,
    language: String,
) -> CmdResult<DecisionView> {
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    super::off_thread(move || {
        decided::view(
            &engine,
            &projects,
            job_id,
            setup_id,
            &asked,
            &decided::words(&language),
        )
        .map_err(not_decided)
    })
    .await
}

/// The sort's thresholds checked on a sample of its files: which to decide by hand, how many of
/// those decided each threshold gets right, and the thresholds suggested (for one question or
/// several together).
#[tauri::command]
pub async fn decision_calibration(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: Option<SetupId>,
    asked: SortAsked,
    calibrate: CalibrationAsked,
    language: String,
) -> CmdResult<Calibration> {
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    super::off_thread(move || {
        decided::view(
            &engine,
            &projects,
            job_id,
            setup_id,
            &asked,
            &decided::words(&language),
        )
        .map(|view| decided::calibration(&view, &calibrate))
        .map_err(not_decided)
    })
    .await
}

/// Writes the calibration sample as a blind CSV (`file,decision,source_id`, no probabilities)
/// to `path`, either blank (`include_decisions = false`) or with your hand decisions
/// (`include_decisions = true`). Returns the number of rows written.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn export_decision_sample(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: Option<SetupId>,
    asked: SortAsked,
    sample: u32,
    include_decisions: bool,
    path: String,
    language: String,
) -> CmdResult<u32> {
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    super::off_thread(move || {
        let view = decided::view(
            &engine,
            &projects,
            job_id,
            setup_id,
            &asked,
            &decided::words(&language),
        )
        .map_err(not_decided)?;
        if view.projects.is_empty() {
            return Err(AppError::with(id::DECISIONS_NO_PROJECT, []));
        }
        decided::export_sample_sheet(
            &view,
            sample,
            include_decisions,
            std::path::Path::new(&path),
        )
        .map_err(|e| AppError::new(id::FILE, e))
    })
    .await
}

/// Compares your hand decisions on the calibration sample against a colleague's CSV or TSV file
/// at `path`, returning exact agreement, Cohen's kappa and disagreements.
#[tauri::command]
pub async fn compare_decision_sample(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: Option<SetupId>,
    asked: SortAsked,
    sample: u32,
    path: String,
    language: String,
) -> CmdResult<SampleAgreement> {
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    super::off_thread(move || {
        let view = decided::view(
            &engine,
            &projects,
            job_id,
            setup_id,
            &asked,
            &decided::words(&language),
        )
        .map_err(not_decided)?;
        if view.projects.is_empty() {
            return Err(AppError::with(id::DECISIONS_NO_PROJECT, []));
        }
        decided::compare_sample_file(&view, sample, std::path::Path::new(&path)).map_err(
            |e| match e {
                SampleCompareError::Sheet(sheet) => {
                    AppError::new(id::DECISIONS_SAMPLE_SHEET, sheet)
                }
                SampleCompareError::Io(io) => AppError::new(id::FILE, io),
            },
        )
    })
    .await
}

/// Keep and Set aside given to the job's files at the thresholds asked, in every project they
/// are documents of, each recording how; refused when none is.
#[tauri::command]
pub async fn apply_decisions(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: Option<SetupId>,
    asked: SortAsked,
    choices: ApplyChoices,
    language: String,
) -> CmdResult<Vec<SortApplied>> {
    let engine = state.engine.clone();
    let projects = state.projects.clone();
    super::off_thread(move || {
        decided::apply(
            &engine,
            &projects,
            job_id,
            setup_id,
            &asked,
            choices,
            &decided::words(&language),
        )
        .map_err(not_decided)
    })
    .await
}

/// Keep, Set aside or neither given by hand to documents, in the interface's `language`: one
/// decision tag left on each, whatever language the others were given in.
#[tauri::command]
pub async fn decide_documents(
    state: State<'_, AppState>,
    project: ProjectId,
    ids: Vec<DocumentId>,
    decision: Decide,
    language: String,
) -> CmdResult<Decided> {
    let projects = state.projects.clone();
    super::off_thread(move || {
        Ok(projects.decide(project, &ids, decision, &decided::words(&language))?)
    })
    .await
}

/// The job's answers, file by file and piece by piece, as far as it has read; no set-up for a
/// job of another task.
#[tauri::command]
pub async fn decision_table(state: State<'_, AppState>, job_id: JobId) -> CmdResult<DecisionTable> {
    let engine = state.engine.clone();
    super::off_thread(move || Ok(engine.decision_table(job_id)?)).await
}

/// What [`export_job_to`] did, the files by their paths.
#[derive(Debug, serde::Serialize, ts_rs::TS)]
#[ts(export)]
pub struct JobCopies {
    /// Those written.
    pub files: Vec<String>,
    /// Those already in the folder under the names the copies would take: when there are any,
    /// nothing was written, for the researcher to be asked first.
    pub there: Vec<String>,
}

/// The job's results written again in `format` into `folder`, from what is stored: nothing is
/// sent. Files already there under the same names are replaced only when `replace` says so.
#[tauri::command]
pub async fn export_job_to(
    state: State<'_, AppState>,
    job_id: JobId,
    format: ExportFormat,
    folder: String,
    replace: bool,
) -> CmdResult<JobCopies> {
    let engine = state.engine.clone();
    super::off_thread(move || {
        let folder = std::path::Path::new(&folder);
        let exported = engine.export_to(job_id, format, folder, None, replace)?;
        // A file that could not be made from its results: the others are written.
        if let Some(problem) = exported.problems.first() {
            return Err(AppError::new(id::FILE, problem));
        }
        let paths = |files: Vec<std::path::PathBuf>| -> Vec<String> {
            files.iter().map(|p| p.display().to_string()).collect()
        };
        Ok(JobCopies {
            files: paths(exported.files),
            there: paths(exported.there),
        })
    })
    .await
}
