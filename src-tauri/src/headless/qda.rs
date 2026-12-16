//! A project for qualitative analysis software (REFI-QDA, `.qdpx`, which NVivo, MAXQDA and
//! ATLAS.ti import), as both shells write it: one analysis of a job that quotes the text, or a
//! whole project with its reconciled themes, variables, cases, memos and sets. Made by the engine
//! from what is stored and written whole where the researcher chose, once the disk has room for
//! it; nothing is sent.

use std::path::Path;

use kalamu_core::qda::QdaProject;
use kalamu_core::{Job, JobId, ProjectId, Setup, SetupId, Task};
use kalamu_engine::{Engine, EngineError};

use super::projects::NotRead;

/// The dictionary's namespaces whose labels a whole-project export writes its codes under.
const LABELLED: &[&str] = &["themes", "local_terms_and_idioms"];

/// Who made the file, as it says: Kalamu and its version.
pub fn origin() -> String {
    format!("Kalamu {}", env!("CARGO_PKG_VERSION"))
}

/// Whether a job's set-up can be written as a REFI-QDA project: an analysis whose fields quote
/// the text. The app offers its button only for these.
pub fn quotes(job: &Job, setup: &Setup) -> bool {
    job.task == Task::Analysis
        && setup
            .prompt
            .schema
            .as_ref()
            .is_some_and(|s| kalamu_core::analysis::cited::has_cited(&s.fields))
}

/// The analysis `setup` of the job `job` as a REFI-QDA project.
pub fn job(engine: &Engine, job: JobId, setup: SetupId) -> Result<QdaProject, EngineError> {
    engine.qda_project(job, setup, &origin())
}

/// The whole project `project` as a REFI-QDA project: its documents with the analysis each one's
/// Case × Theme column chose, or else its text, their themes under the dictionary's labels.
pub fn project(
    projects: &kalamu_projects::Projects,
    dictionary: &kalamu_dictionary::Dictionary,
    engine: &Engine,
    project: ProjectId,
) -> Result<QdaProject, NotRead> {
    let labels = dictionary.labels_by_namespace(project, LABELLED)?;
    let input = projects.qda_input(project, labels)?;
    Ok(engine.project_qda(input, &origin())?)
}

/// Why a REFI-QDA file was not written.
#[derive(Debug)]
pub enum QdaNotWritten {
    /// The exchange could not be made: the exporter's message.
    Made(String),
    /// The disk has too little room for it.
    Room(kalamu_core::disk::TooLittleRoom),
    /// The file could not be written.
    File(std::io::Error),
}

/// Writes `project` at `path` as a `.qdpx` file, whole, refused before anything is written when
/// the disk has too little room.
pub fn write(path: &Path, project: &QdaProject) -> Result<(), QdaNotWritten> {
    let bytes = kalamu_export::qdpx(project).map_err(|e| QdaNotWritten::Made(e.to_string()))?;
    super::disk::room_at(path, kalamu_core::disk::room_to_write(bytes.len() as u64))
        .map_err(QdaNotWritten::Room)?;
    super::exports::write_whole(path, &bytes).map_err(QdaNotWritten::File)
}
