//! A project's dictionary as both shells ask a model to propose merges among a field's rows:
//! the rows written as the texts a job reads, the same texts each time for the same rows, and
//! the job made for the project, kept with the rows each of its sources sent. Checking that the
//! project may send them, consent and starting the job stay with each shell, as for any job.

use std::path::Path;

use kalamu_core::{
    CollectionId, DictionaryError, Job, JobSettings, OutputDestination, OutputSettings, Pace,
    ProjectId, SetupRequest, SourceFile, Task, Timestamp,
};
use kalamu_dictionary::{Dictionary, Prepared};
use kalamu_engine::{Engine, EngineError, NewJob};
use serde::Serialize;
use ts_rs::TS;

/// What a request for proposals would send: the rows in one text, or in groups when they are
/// too many for one request to the model chosen, as the sources of a job, for its estimate.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct ProposalPlan {
    pub sources: Vec<SourceFile>,
    pub rows: u32,
}

/// Proposals not asked for.
#[derive(Debug)]
pub enum NotProposed {
    Dictionary(DictionaryError),
    Engine(EngineError),
    /// The job's own folder (for its provenance) could not be made.
    Folder(std::io::Error),
}

impl From<DictionaryError> for NotProposed {
    fn from(e: DictionaryError) -> Self {
        Self::Dictionary(e)
    }
}

impl From<EngineError> for NotProposed {
    fn from(e: EngineError) -> Self {
        Self::Engine(e)
    }
}

/// The groups of a field's rows written as texts the engine reads, the same texts each time
/// for the same rows and a model that reads as much at once as `setup`'s.
fn prepared(
    dictionary: &Dictionary,
    engine: &Engine,
    project: ProjectId,
    collection: Option<CollectionId>,
    namespace: &str,
    setup: &SetupRequest,
) -> Result<(Prepared, Vec<SourceFile>), NotProposed> {
    let catalog = engine.catalog();
    let model = catalog.model(&setup.provider, &setup.model);
    let reads = model.and_then(|m| m.limits.max_input_tokens);
    let prepared = dictionary.prepare_proposals(project, collection, namespace, reads)?;
    let texts: Vec<(String, String)> = prepared
        .groups
        .iter()
        .map(|g| (g.file_name.clone(), g.text.clone()))
        .collect();
    let sources = engine.text_sources(&texts)?;
    Ok((prepared, sources))
}

/// What asking `setup`'s model for proposals among `namespace`'s rows would send it, for its
/// estimate.
pub fn plan(
    dictionary: &Dictionary,
    engine: &Engine,
    project: ProjectId,
    collection: Option<CollectionId>,
    namespace: &str,
    setup: &SetupRequest,
) -> Result<ProposalPlan, NotProposed> {
    let (prepared, sources) = prepared(dictionary, engine, project, collection, namespace, setup)?;
    Ok(ProposalPlan {
        sources,
        rows: prepared.rows,
    })
}

/// The job that asks `setup`'s model to propose merges among `namespace`'s rows: an analysis
/// with the dictionary's own prompt, named `name`, made for the project (the engine refuses it
/// for a project kept on this computer whose rows would leave it), kept with the rows each of
/// its sources sent, and not started. It writes only its provenance, into a folder of its own
/// under `data`: the dictionary reads its answers from the store, and the rows' texts lie in
/// the snapshots folder, which never changes.
#[allow(clippy::too_many_arguments)] // the request's parts, each its own argument
pub fn proposal_job(
    dictionary: &Dictionary,
    engine: &Engine,
    data: &Path,
    project: ProjectId,
    collection: Option<CollectionId>,
    namespace: &str,
    name: String,
    setup: SetupRequest,
    pace: Pace,
) -> Result<Job, NotProposed> {
    let (prepared, sources) = prepared(dictionary, engine, project, collection, namespace, &setup)?;
    let sha256: Vec<String> = sources.iter().map(|s| s.sha256.clone()).collect();
    let folder = data
        .join("dictionary")
        .join(project.to_string())
        .join(Timestamp::now().0.to_string());
    std::fs::create_dir_all(&folder).map_err(NotProposed::Folder)?;
    let job = engine.create_job_for(
        NewJob {
            name,
            task: Task::Analysis,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                preset_id: Some(kalamu_prompts::DICTIONARY_MERGES.to_string()),
                ..setup
            }],
            settings: JobSettings {
                pace,
                ..JobSettings::default()
            },
            output: OutputSettings {
                formats: Vec::new(),
                destination: OutputDestination::Folder(folder.to_string_lossy().into_owned()),
                ..OutputSettings::default()
            },
        },
        Some(project),
    )?;
    // A job the dictionary does not know would be paid for and never read.
    if let Err(e) = dictionary.record_request(project, collection, &prepared, job.id, &sha256) {
        let _ = engine.delete_job(job.id);
        return Err(e.into());
    }
    Ok(job)
}

/// The name of a request's job in English, as the command line names it (the app names it in
/// the interface's language).
pub fn job_name(field: &str) -> String {
    format!("Dictionary: merges in {field}")
}
