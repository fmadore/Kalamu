//! What both shells do around a project's calls, beyond the call itself: the provenance of the
//! results already written made to name their documents as they now stand, the originals a
//! project file copied in counted and removed, a project file saved or opened once the disk has
//! room, a project's missing originals looked for in a folder, a job made from an earlier one
//! joined to the earlier one's projects. The app runs each away from the
//! window's thread; the command line runs it in turn.

use std::path::Path;

use kalamu_core::disk::{TooLittleRoom, room_to_take_in, room_to_write};
use kalamu_core::originals::set_against;
use kalamu_core::{
    ArchivePlaces, Job, JobId, LookProgress, OriginalsSearch, ProjectArchive, ProjectError,
    ProjectFileError, ProjectFileOpened, ProjectFileProgress, ProjectFileSaved, ProjectId,
    SourceDocuments, SourceId, StopSignal,
};
use kalamu_engine::Engine;

/// The frozen texts' folder (the engine's, set up beside the job database), the folder the
/// originals a file carries are written to, and the one an older file is brought up to date
/// in, emptied at the app's launch (#274).
pub fn places(data: &Path) -> ArchivePlaces {
    ArchivePlaces {
        snapshots: data.join("snapshots"),
        originals: data.join("originals"),
        working: data.join("project-file-scratch"),
        app_version: env!("CARGO_PKG_VERSION").into(),
    }
}

/// Every source of a job, as [`rewrite_provenance`] takes them; none when the job is gone.
pub fn sources_of_job(engine: &Engine, job: JobId) -> Vec<(JobId, SourceId)> {
    match engine.job(job) {
        Ok(job) => job.sources.iter().map(|s| (job.id, s.id)).collect(),
        Err(_) => Vec::new(),
    }
}

/// Writes again the provenance of these job sources' results, so that it names their
/// documents as they now stand (their titles, descriptions, projects, ties, whether their
/// project is kept on this computer). Only files already written are; a failure is logged, the
/// change it follows kept.
pub fn rewrite_provenance(engine: &Engine, sources: &[(JobId, SourceId)]) {
    for (job, source) in sources {
        if let Err(e) = engine.rewrite_provenance(*job, *source) {
            tracing::warn!(job = %job, error = %e, "provenance not written again");
        }
    }
}

/// Links `made` to every project its files are documents of in the job `from` it was made from
/// (the rest of a sample, a comparison), as a job started from the project is: its files are the
/// same documents. A link that fails leaves the job as it is, to be added from its menu.
pub fn join_projects(projects: &kalamu_projects::Projects, from: &Job, made: &Job) {
    let mut joined = Vec::new();
    for source in &made.sources {
        let Ok(documents) = projects.documents(from.id, source.id) else {
            continue;
        };
        for document in documents {
            if !joined.contains(&document.project_id) {
                joined.push(document.project_id);
            }
        }
    }
    for project in joined {
        if let Err(e) = projects.link_job(project, made.id, None) {
            tracing::warn!(job = %made.id, error = %e, "the job made from an earlier one joined no project");
        }
    }
}

/// How many original files deleting the project would remove (#274); 0, logged, when they
/// cannot be counted.
pub fn copied_originals(
    archive: &dyn ProjectArchive,
    id: ProjectId,
    places: &ArchivePlaces,
) -> u32 {
    archive.copied_originals(id, places).unwrap_or_else(|e| {
        tracing::warn!(project = %id, error = %e, "copied-in originals not counted");
        0
    })
}

/// Removes, once the project is deleted, the original files Kalamu copied into its data folder
/// when it was opened from a file (#274): only its own folder there, never a file kept
/// elsewhere. A file that cannot be removed is logged and tried again at the app's next launch;
/// the project stays deleted. Returns how many could not be removed.
pub fn remove_copied_originals(
    archive: &dyn ProjectArchive,
    id: ProjectId,
    places: &ArchivePlaces,
) -> u32 {
    match archive.remove_copied_originals(id, places) {
        Ok(done) if done.failed > 0 => {
            tracing::warn!(
                project = %id,
                failed = done.failed,
                "copied-in originals not all removed: tried again at the next launch"
            );
            done.failed
        }
        Ok(_) => 0,
        Err(e) => {
            tracing::warn!(
                project = %id,
                error = %e,
                "copied-in originals not removed: tried again at the next launch"
            );
            1
        }
    }
}

/// A project file not saved or not opened.
#[derive(Debug)]
pub enum FileRefused {
    /// The disk has too little room: nothing was written.
    Room(TooLittleRoom),
    File(ProjectFileError),
}

impl From<ProjectFileError> for FileRefused {
    fn from(e: ProjectFileError) -> Self {
        Self::File(e)
    }
}

/// Saves the project to `path`, its originals in it when asked; refused before anything is
/// written when the disk there has too little room for what the plan says the file takes.
pub fn save_project_file(
    archive: &dyn ProjectArchive,
    project: ProjectId,
    path: &Path,
    with_originals: bool,
    places: &ArchivePlaces,
    tell: &dyn Fn(ProjectFileProgress),
) -> Result<ProjectFileSaved, FileRefused> {
    // A plan that cannot be made leaves the save to say why.
    if let Ok(plan) = archive.plan_project_file(project, places) {
        let originals = if with_originals {
            plan.originals_bytes
        } else {
            0
        };
        let bytes = plan.results_bytes.saturating_add(originals);
        super::disk::room_at(path, room_to_write(bytes)).map_err(FileRefused::Room)?;
    }
    Ok(archive.save_project_file(project, path, with_originals, places, tell)?)
}

/// Opens the file at `path` as a new project; refused before anything is written when the
/// data folder's disk (`data`) would keep less than the room every job keeps once the file's
/// contents are in. The jobs it brings then take file names that neither another job kept here
/// nor a file of the researcher's has. A project that opens kept on this computer pauses a job
/// running now that would send one of its files elsewhere.
pub fn open_project_file(
    archive: &dyn ProjectArchive,
    engine: &Engine,
    path: &Path,
    data: &Path,
    places: &ArchivePlaces,
    tell: &dyn Fn(ProjectFileProgress),
) -> Result<ProjectFileOpened, FileRefused> {
    if let Ok(meta) = std::fs::metadata(path) {
        super::disk::room_at(data, room_to_take_in(meta.len())).map_err(FileRefused::Room)?;
    }
    let opened = archive.open_project_file(path, places, tell)?;
    engine
        .settle_opened(&opened.job_ids)
        .map_err(ProjectFileError::Store)?;
    engine.pause_kept_jobs();
    Ok(opened)
}

/// A project's originals not looked for.
#[derive(Debug)]
pub enum NotLookedFor {
    Project(ProjectError),
    /// The folder could not be read.
    Folder(kalamu_media::MediaError),
}

/// Looks through `folder` and its sub-folders for the project's missing originals, by their
/// fingerprints, until `stop` is raised; `tell` hears how far it has got. Nothing is changed:
/// what is found is only shown until the shell relinks it (`ProjectArchive::relink_originals`).
pub fn find_originals(
    projects: &kalamu_projects::Projects,
    project: ProjectId,
    folder: &str,
    stop: &StopSignal,
    tell: &mut dyn FnMut(LookProgress),
) -> Result<OriginalsSearch, NotLookedFor> {
    let missing = projects
        .missing_originals(project)
        .map_err(NotLookedFor::Project)?;
    if missing.is_empty() {
        return Ok(set_against(folder, missing, Default::default()));
    }
    let looked = kalamu_media::look_for(
        Path::new(folder),
        &missing,
        kalamu_media::Bounds::default(),
        stop,
        tell,
    )
    .map_err(NotLookedFor::Folder)?;
    tracing::info!(
        looked_at = looked.looked_at,
        stopped = looked.stopped,
        cut_short = looked.cut_short,
        "looked for a project's originals"
    );
    Ok(set_against(folder, missing, looked))
}

/// A review queue, a manifest, descriptions or a table of models not read.
#[derive(Debug)]
pub enum NotRead {
    Project(ProjectError),
    Engine(kalamu_engine::EngineError),
    Dictionary(kalamu_core::DictionaryError),
}

impl From<ProjectError> for NotRead {
    fn from(e: ProjectError) -> Self {
        Self::Project(e)
    }
}

impl From<kalamu_engine::EngineError> for NotRead {
    fn from(e: kalamu_engine::EngineError) -> Self {
        Self::Engine(e)
    }
}

impl From<kalamu_core::DictionaryError> for NotRead {
    fn from(e: kalamu_core::DictionaryError) -> Self {
        Self::Dictionary(e)
    }
}

/// The pages and answers that need the researcher over `selection`, read from what is stored:
/// no model is called. The project chooses the results, the engine says what each needs.
pub fn review_queue(
    projects: &kalamu_projects::Projects,
    engine: &Engine,
    project: ProjectId,
    selection: &kalamu_projects::QueueSelection,
) -> Result<(kalamu_projects::QueuePlan, kalamu_core::ReviewQueue), NotRead> {
    let plan = projects.queue_plan(project, selection)?;
    let queue = engine.review_queue(&plan.scope)?;
    Ok((plan, queue))
}

/// The review manifest of the queue over `selection`: every item, the sample included, with
/// its identities, reasons and the researcher's decisions, and the results set aside.
pub fn review_manifest(
    projects: &kalamu_projects::Projects,
    engine: &Engine,
    project: ProjectId,
    selection: &kalamu_projects::QueueSelection,
) -> Result<kalamu_projects::ReviewManifest, NotRead> {
    let (plan, queue) = review_queue(projects, engine, project, selection)?;
    Ok(projects.review_manifest(project, selection, &queue, &plan.choices)?)
}

/// Which model read the project's documents with the fewest errors, or those in `collection`,
/// with `tag`, or both: the project says which results are theirs, the engine what each came to
/// against the pages the researcher checked. No model is called.
pub fn model_scores(
    projects: &kalamu_projects::Projects,
    engine: &Engine,
    project: ProjectId,
    collection: Option<kalamu_core::CollectionId>,
    tag: Option<&str>,
) -> Result<kalamu_engine::ModelScores, NotRead> {
    let links = projects.links_in(project, collection, tag)?;
    Ok(engine.model_scores(&links)?)
}

/// The documents' descriptions as their export writes them: the JSON, and the table beside it.
/// Every part with where it came from, or the columns of a saved export profile.
pub fn descriptions(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    project: ProjectId,
    collection: Option<kalamu_core::CollectionId>,
    profile: Option<&kalamu_core::ExportProfile>,
) -> Result<(String, kalamu_core::Table), NotRead> {
    Ok(match profile {
        Some(profile) => profiled(projects, dictionary, project, collection, profile)?,
        None => (
            projects.export_descriptions_json(project, collection)?,
            projects.descriptions_table(project, collection)?,
        ),
    })
}

/// Documents through the columns of a saved export profile, those of a project or of its
/// collection, or those a comparison table shows with the readings that stand in it: the JSON,
/// and the table beside it. The dictionary is read only when a column writes through its labels.
pub fn profiled<'a>(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    project: ProjectId,
    of: impl Into<kalamu_projects::ProfiledOf<'a>>,
    profile: &kalamu_core::ExportProfile,
) -> Result<(String, kalamu_core::Table), NotRead> {
    let labels = if profile.columns.iter().any(|c| c.value.reads_labels()) {
        dictionary.labels(project)?
    } else {
        kalamu_core::Labels::default()
    };
    let of = of.into();
    Ok((
        projects.export_profiled_json(project, of, profile, &labels)?,
        projects.profiled_table(project, of, profile, &labels)?,
    ))
}
