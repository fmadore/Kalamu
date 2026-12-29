//! Adding files, estimating, and running jobs.

use std::path::Path;

use kalamu_core::{
    InputKind, Job, JobId, JobSources, JobSummary, ProjectId, ProviderId, SourceFile, SourceId,
    Task,
};
use kalamu_engine::{Estimate, EstimateRequest, NewJob};
use kalamu_providers::youtube::{self, VideoRefused};
use tauri::State;

use super::{AppState, InspectedFile, JobOutputs, off_thread};
use crate::errors::{AppError, CmdResult, id};

/// Files and folders dropped or chosen, expanded to the supported files for a task, sorted so
/// numbered scans keep their order, with the files and folders that gave nothing the task can
/// read, so New job can say so rather than drop them unseen. Each is kept for later launches
/// where a sandbox requires it, while the app may still reach it.
///
/// Walking folders can take a while on a network share, so it runs off the window's thread.
#[tauri::command]
pub async fn expand_paths(
    state: State<'_, AppState>,
    paths: Vec<String>,
    task: Option<Task>,
) -> CmdResult<kalamu_media::Expanded> {
    state.grants.keep(&paths);
    off_thread(move || Ok(kalamu_media::expand(paths, task))).await
}

/// The folders results would be written to beside these files that the app may not write to
/// yet: in the Mac App Store's build, a file picked or dropped is granted, not its folder.
/// Always empty elsewhere.
#[tauri::command]
pub fn folders_to_ask(state: State<'_, AppState>, paths: Vec<String>) -> Vec<String> {
    state
        .grants
        .folders_to_ask(&paths)
        .into_iter()
        .map(|p| p.display().to_string())
        .collect()
}

/// Folders the researcher has just granted, kept for later launches.
#[tauri::command]
pub async fn keep_access(state: State<'_, AppState>, paths: Vec<String>) -> CmdResult<()> {
    let grants = state.grants.clone();
    off_thread(move || {
        grants.keep(&paths);
        Ok(())
    })
    .await
}

/// Freezes the corrected text of a job's sources under one set-up, as sources a new analysis
/// reads without reading the originals again.
#[tauri::command]
pub async fn snapshot_job(
    state: State<'_, AppState>,
    id: JobId,
    setup: kalamu_core::SetupId,
    source: Option<kalamu_core::SourceId>,
) -> CmdResult<Vec<SourceFile>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.snapshot_sources(id, setup, source)?)).await
}

/// For a job that read frozen text, whether each text has been corrected since.
#[tauri::command]
pub async fn derived_state(
    app: tauri::AppHandle,
    id: JobId,
) -> CmdResult<Vec<kalamu_engine::DerivedState>> {
    super::with_state(app, move |state| Ok(state.engine.derived_states(id)?)).await
}

/// The text files a finished job wrote, to summarise them in a new job. Files left out of date
/// by corrections are written first, off the window's thread.
#[tauri::command]
pub async fn job_text_outputs(state: State<'_, AppState>, id: JobId) -> CmdResult<Vec<String>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.text_outputs(id)?)).await
}

/// Every file a job wrote that is still on disk, for its page's "Written" list, and the formats
/// it has none of for some of its set-ups or files. Files left out of date by corrections are
/// written first, off the window's thread.
#[tauri::command]
pub async fn job_outputs(state: State<'_, AppState>, id: JobId) -> CmdResult<JobOutputs> {
    let engine = state.engine.clone();
    off_thread(move || {
        Ok(JobOutputs {
            files: engine.outputs(id)?,
            unplaced: engine.unplaced(&engine.job(id)?),
        })
    })
    .await
}

/// Opens a file the job wrote in the app the system has for it; JSON opens in the plain text
/// editor every computer has (`platform`), as there is often no app for it. Only the job's own
/// files, so the interface cannot open anything else on the computer.
#[tauri::command]
pub async fn open_output(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: JobId,
    path: String,
) -> CmdResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let engine = state.engine.clone();
    if !off_thread(move || Ok(engine.outputs(id)?))
        .await?
        .contains(&path)
    {
        return Err(AppError::new(id::OPEN, &path));
    }
    let with = path
        .to_ascii_lowercase()
        .ends_with(".json")
        .then_some(crate::platform::JSON_APP)
        .flatten();
    app.opener()
        .open_path(&path, with)
        .map_err(|e| AppError::new(id::OPEN, e))
}

/// Whether `path` may be handed to the system to open: a file the job read, so the interface
/// cannot open anything else on the computer, and of a kind Kalamu reads, since what a job
/// opened with someone's project file says it read is that file's word.
fn may_open(sources: &[SourceFile], path: &str) -> CmdResult<()> {
    if !sources.iter().any(|s| s.files().contains(&path)) {
        return Err(AppError::new(id::OPEN, path));
    }
    if InputKind::from_path(Path::new(path)).is_none() {
        return Err(AppError::new(id::OTHER_KIND, path));
    }
    Ok(())
}

/// Opens the original file of a page of one of the job's sources, in the app the system has
/// for it, from the review.
#[tauri::command]
pub async fn open_original(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: JobId,
    path: String,
) -> CmdResult<()> {
    use tauri_plugin_opener::OpenerExt;
    let engine = state.engine.clone();
    let path = off_thread(move || {
        may_open(&engine.job(id)?.sources, &path)?;
        if !Path::new(&path).is_file() {
            return Err(AppError::new(id::FILE_MISSING, &path));
        }
        Ok(path)
    })
    .await?;
    app.opener()
        .open_path(&path, None::<&str>)
        .map_err(|e| AppError::new(id::OPEN, e))
}

/// Image files already inspected, made one document whose pages they are: in the natural order
/// of their names, with what their numbers say and every page's checks. Nothing is read again
/// but the images' sizes, for the checks.
#[tauri::command]
pub async fn image_document(
    state: State<'_, AppState>,
    name: String,
    sources: Vec<SourceFile>,
) -> CmdResult<kalamu_engine::ImageDocument> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.image_document(&name, &sources)?)).await
}

#[tauri::command]
pub async fn inspect_files(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> CmdResult<Vec<InspectedFile>> {
    state.grants.keep(&paths);
    let engine = state.engine.clone();
    off_thread(move || {
        Ok(engine
            .inspect(&paths)
            .into_iter()
            .zip(paths)
            .map(|(result, path)| match result {
                Ok((source, warnings)) => InspectedFile {
                    path,
                    pieces: kalamu_engine::Engine::recording_pieces(&source),
                    source: Some(source),
                    warnings,
                    error: None,
                },
                Err(e) => InspectedFile {
                    path,
                    source: None,
                    warnings: Vec::new(),
                    error: Some(e.into()),
                    pieces: None,
                },
            })
            .collect())
    })
    .await
}

/// New job's photographs checked against each other, in the order given (the files', or the
/// document's pages'): the same page photographed twice, a blurred photograph; and, seen on the
/// way, one that lies on its side. Local only. A newer call, or `stop_photo_checks`, stops one
/// still running, which then gives `None`.
#[tauri::command]
pub async fn check_photos(
    state: State<'_, AppState>,
    sources: Vec<SourceFile>,
) -> CmdResult<Option<super::PhotoChecks>> {
    use base64::Engine as _;
    let stop = in_place_of(&state.photo_check);
    let engine = state.engine.clone();
    let report = off_thread(move || Ok(engine.check_photos(&sources, &stop))).await?;
    let report = match report {
        Ok(report) => report,
        Err(kalamu_engine::EngineError::Media(kalamu_media::MediaError::Stopped)) => {
            return Ok(None);
        }
        Err(e) => return Err(e.into()),
    };
    let encode = |bytes: &[u8]| base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(Some(super::PhotoChecks {
        warnings: report.warnings,
        views: report
            .views
            .iter()
            .map(|v| super::PhotoView {
                source_id: v.source_id,
                page: encode(&v.page),
                detail: encode(&v.detail),
            })
            .collect(),
    }))
}

/// New job's other files looked at for pages lying on their side (#607): the pages of PDFs and
/// of images of several pages, or some spread through them when they are many. Local only. A
/// newer call, or `stop_photo_checks`, stops one still running, which then gives `None`.
#[tauri::command]
pub async fn check_sides(
    state: State<'_, AppState>,
    sources: Vec<SourceFile>,
) -> CmdResult<Option<Vec<kalamu_core::InputWarning>>> {
    let stop = in_place_of(&state.side_check);
    let engine = state.engine.clone();
    match off_thread(move || Ok(engine.check_sides(&sources, &stop))).await? {
        Ok(warnings) => Ok(Some(warnings)),
        Err(kalamu_engine::EngineError::Media(kalamu_media::MediaError::Stopped)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// The stop of a check about to run, the one still running stopped.
fn in_place_of(running: &std::sync::Mutex<kalamu_core::StopSignal>) -> kalamu_core::StopSignal {
    let stop = kalamu_core::StopSignal::default();
    std::mem::replace(&mut *crate::lock(running), stop.clone()).stop();
    stop
}

/// Page `page` of an image or a document of images as photographed, for New job's *Turn or
/// crop…* (#53), with the preparation kept for it. Local only.
#[tauri::command]
pub async fn page_to_prepare(
    state: State<'_, AppState>,
    source: SourceFile,
    page: u32,
) -> CmdResult<super::PhotoToPrepare> {
    use base64::Engine as _;
    let engine = state.engine.clone();
    let view = off_thread(move || Ok(engine.page_to_prepare(&source, page)?)).await?;
    Ok(super::PhotoToPrepare {
        page: view.page,
        preview: super::PagePreview {
            mime: view.mime,
            data: base64::engine::general_purpose::STANDARD.encode(view.bytes),
        },
    })
}

/// Keeps each page's preparation for the next job, or forgets it when it does nothing: the
/// pages changed one by one and those given the same preparation at once (#53). Gives back the
/// source's preparations as now kept and what each page had before, for *Undo*. Every change
/// is checked before any is kept. The photograph is never changed, and nothing is sent.
#[tauri::command]
pub async fn save_preparations(
    state: State<'_, AppState>,
    source: SourceFile,
    changes: Vec<kalamu_engine::PageChange>,
) -> CmdResult<kalamu_engine::PreparationsSaved> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.save_preparations(&source, &changes)?)).await
}

/// The input checks of a source already inspected, made again on its pages as prepared now
/// (#53): after *Turn or crop…* keeps or puts back a preparation, so a warning follows it. The
/// preparations are read from the database, not taken from the interface; nothing is hashed or
/// decoded, only the images' sizes read.
#[tauri::command]
pub async fn source_warnings(
    state: State<'_, AppState>,
    source: SourceFile,
) -> CmdResult<Vec<kalamu_core::InputWarning>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.source_warnings(source)?)).await
}

/// The `count` labels after `start` (#52), for New job to number the pages after a page from
/// its label: folios (`f. 12v`, `f. 13r`…), numbers, Roman figures. `None` when `start` has
/// nothing to count on from.
#[tauri::command]
pub fn labels_after(start: String, count: u32) -> Option<Vec<String>> {
    kalamu_core::ordered::labels_after(&start, count.min(10_000) as usize)
}

/// Stops New job's checks of its photographs and of its other files' pages, when New job is
/// left or its files emptied.
#[tauri::command]
pub fn stop_photo_checks(state: State<'_, AppState>) {
    crate::lock(&state.photo_check).stop();
    crate::lock(&state.side_check).stop();
}

/// YouTube links pasted for a new job, each checked; `path` is the link as pasted. Each video's
/// title is asked of YouTube's public oEmbed endpoint, which needs no key and also says when a
/// video is private or gone. Without a connection the links are kept, untitled.
#[tauri::command]
pub async fn inspect_links(
    state: State<'_, AppState>,
    links: Vec<String>,
) -> CmdResult<Vec<InspectedFile>> {
    let checked = state.engine.inspect_links(&links);
    let mut lookups = tokio::task::JoinSet::new();
    for (index, result) in checked.iter().enumerate() {
        if let Ok(source) = result {
            let (http, url) = (state.http.clone(), source.path.clone());
            lookups.spawn(async move { (index, youtube::video_title(&http, &url).await) });
        }
    }
    let mut found = vec![Ok(None); checked.len()];
    while let Some(done) = lookups.join_next().await {
        let (index, title) = done.map_err(|e| AppError::new(id::INTERNAL, e))?;
        found[index] = title;
    }
    Ok(checked
        .into_iter()
        .zip(found)
        .zip(links)
        .map(|((result, title), link)| {
            let (source, error) = match (result, title) {
                (Ok(source), Ok(Some(title))) => (Some(source.with_title(&title)), None),
                (Ok(source), Ok(None)) => (Some(source), None),
                (Ok(_), Err(refused)) => (
                    None,
                    Some(AppError {
                        id: match refused {
                            VideoRefused::Private => id::SOURCE_PRIVATE,
                            VideoRefused::Missing => id::SOURCE_MISSING,
                        }
                        .into(),
                        detail: None,
                        step: None,
                        params: None,
                    }),
                ),
                (Err(e), _) => (None, Some(e.into())),
            };
            InspectedFile {
                path: link,
                source,
                warnings: Vec::new(),
                error,
                // Gemini reads a video whole.
                pieces: None,
            }
        })
        .collect())
}

/// What a job would cost, as New job shows it: off the window's thread, as a text may have to be
/// read to be measured.
#[tauri::command]
pub async fn estimate_cost(
    state: State<'_, AppState>,
    request: EstimateRequest,
) -> CmdResult<Estimate> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.estimate(&request))).await
}

/// Creates a job, `project` naming the project New job was opened from: refused, before
/// consent is looked at, when a set-up would send the files of a project kept on this computer
/// elsewhere, whether the project is named or its documents are among the files.
#[tauri::command]
pub async fn create_job(
    state: State<'_, AppState>,
    job: NewJob,
    project: Option<ProjectId>,
) -> CmdResult<Job> {
    let engine = state.engine.clone();
    let job = off_thread(move || {
        engine.check_kept_new(&job, project)?;
        Ok(job)
    })
    .await?;
    let engine = state.engine.clone();
    let grants = state.grants.clone();
    off_thread(move || {
        grants.keep(super::settings::destination_folder(&job.output.destination));
        Ok(engine.create_job_for(job, project)?)
    })
    .await
}

/// The fingerprint of the prompt each set-up of a job would freeze, nothing created or sent: a
/// question asked again compares it with the one it was first asked with.
#[tauri::command]
pub async fn prompt_fingerprints(app: tauri::AppHandle, job: NewJob) -> CmdResult<Vec<String>> {
    super::with_state(app, move |state| {
        Ok(state.engine.prompt_fingerprints(&job)?)
    })
    .await
}

/// The job *Analyse this interview* makes of what the researcher chose, nothing created or
/// sent: the engine decides its set-up, settings, formats and name (`crates/shell/src/starts.rs`), as
/// `kalamu-cli interview` does.
#[tauri::command]
pub async fn interview_job(
    app: tauri::AppHandle,
    ask: kalamu_engine::InterviewAsk,
) -> CmdResult<NewJob> {
    super::with_state(app, move |state| {
        Ok({
            let settings = crate::lock(&state.settings).clone();
            kalamu_shell::starts::interview_job(&state.engine, &settings, &ask)
        })
    })
    .await
}

/// The job *Which of these speak of my question?* makes of what the researcher chose, nothing
/// created or sent, as `kalamu-cli projects screen` makes it.
#[tauri::command]
pub async fn screening_job(
    app: tauri::AppHandle,
    ask: kalamu_engine::ScreeningAsk,
) -> CmdResult<NewJob> {
    super::with_state(app, move |state| {
        Ok({
            let settings = crate::lock(&state.settings).clone();
            kalamu_shell::starts::screening_job(&state.engine, &settings, &ask)
        })
    })
    .await
}

/// Everything a form needs to pick models for a task and its files (#498): offered providers
/// and models, provider defaults, first choice (honouring the remembered offline model), and
/// table-of-contents merge models.
#[tauri::command]
pub async fn task_choices(
    app: tauri::AppHandle,
    ask: kalamu_engine::TaskChoicesAsk,
) -> CmdResult<kalamu_catalog::TaskChoices> {
    super::with_state(app, move |state| Ok({ state.engine.task_choices(&ask) })).await
}

/// Brings chosen set-ups within the allowed catalogue and input requirements, turns them into
/// requests ready to send, and lists the export formats they can write (#498).
#[tauri::command]
pub async fn resolve_setups(
    app: tauri::AppHandle,
    ask: kalamu_engine::ResolvedSetupsAsk,
) -> CmdResult<kalamu_engine::ResolvedSetups> {
    super::with_state(app, move |state| Ok({ state.engine.resolve_setups(&ask) })).await
}

/// Starts or resumes a job, refused as a new job is without consent for every provider it, or
/// a workflow step it may start, sends to: a server's consent is withdrawn when its address
/// changes, and a job made by an older version or brought in a project file was never asked.
// `async`, like every command that starts the engine: Tauri runs other commands on the main
// thread, outside the Tokio runtime the job is spawned on.
#[tauri::command]
pub async fn start_job(state: State<'_, AppState>, id: JobId) -> CmdResult<()> {
    // A project kept on this computer first: its refusal says more than the consent's.
    state.engine.check_kept_job(id)?;
    Ok(state.engine.start(id)?)
}

#[tauri::command]
pub async fn rename_job(app: tauri::AppHandle, id: JobId, name: String) -> CmdResult<()> {
    super::with_state(app, move |state| Ok(state.engine.rename_job(id, &name)?)).await
}

#[tauri::command]
pub async fn pause_job(app: tauri::AppHandle, id: JobId) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.engine.pause(id);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn cancel_job(app: tauri::AppHandle, id: JobId) -> CmdResult<()> {
    super::with_state(app, move |state| {
        state.engine.cancel(id);
        Ok(())
    })
    .await
}

/// The providers starting a job now would send to, those of the workflow steps it may start
/// included: what the interface asks consent for before it starts, resumes or retries the job.
#[tauri::command]
pub async fn providers_ahead(app: tauri::AppHandle, id: JobId) -> CmdResult<Vec<ProviderId>> {
    super::with_state(app, move |state| Ok(state.engine.providers_ahead(id)?)).await
}

/// Puts a job's failed pieces back and starts it, refused as [`start_job`] is before any piece
/// is touched.
#[tauri::command]
pub async fn retry_failed(state: State<'_, AppState>, id: JobId) -> CmdResult<()> {
    state.engine.check_kept_job(id)?;
    Ok(state.engine.retry_failed(id)?)
}

/// Deletes a job, as [`delete_jobs`] does several.
#[tauri::command]
pub async fn delete_job(state: State<'_, AppState>, id: JobId) -> CmdResult<()> {
    delete_jobs(state, vec![id]).await
}

/// Deletes the jobs chosen on the Jobs page, all or none, and their text from the search's
/// index, as `kalamu-cli delete` does. A job waiting for its batches asks the provider to stop
/// them first, so it is not billed for answers nobody will read.
#[tauri::command]
pub async fn delete_jobs(state: State<'_, AppState>, ids: Vec<JobId>) -> CmdResult<()> {
    state.engine.delete_jobs_and_batches(&ids).await?;
    kalamu_shell::search::forget(&state.search, &ids);
    Ok(())
}

#[tauri::command]
pub async fn list_jobs(state: State<'_, AppState>) -> CmdResult<Vec<JobSummary>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.jobs()?)).await
}

/// One job as [`list_jobs`] lists it, read alone: the row the job list patches while the job
/// runs, so progress does not count every other job's pieces again.
#[tauri::command]
pub async fn job_summary(state: State<'_, AppState>, id: JobId) -> CmdResult<JobSummary> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job_summary(id)?)).await
}

/// The names of every job's sources, for the Jobs page's search.
#[tauri::command]
pub async fn job_sources(state: State<'_, AppState>) -> CmdResult<Vec<JobSources>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job_sources()?)).await
}

#[tauri::command]
pub async fn get_job(state: State<'_, AppState>, id: JobId) -> CmdResult<Job> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job(id)?)).await
}

/// A job's progress for its page: the pieces held in batches, and each of `sources` counted
/// under every set-up. Read again as progress arrives, so it sends counts, not pieces.
#[tauri::command]
pub async fn job_progress(
    state: State<'_, AppState>,
    id: JobId,
    sources: Vec<SourceId>,
) -> CmdResult<kalamu_engine::JobProgress> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job_progress(id, &sources)?)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_file_the_job_read_of_a_kind_kalamu_reads_is_opened() {
        let source = |path: &str| SourceFile {
            path: path.into(),
            kind: InputKind::Pdf,
            ..SourceFile::image_document("issue", Vec::new())
        };
        let sources = [source("a/letter.PDF"), source("a/letter.hta")];
        let refused = |path: &str| may_open(&sources, path).err().map(|e| e.id);
        assert_eq!(refused("a/letter.PDF"), None);
        assert_eq!(refused("a/letter.hta"), Some(id::OTHER_KIND.into()));
        assert_eq!(refused("a/other.pdf"), Some(id::OPEN.into()));
    }
}
