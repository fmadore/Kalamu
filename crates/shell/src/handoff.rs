//! *Continue with the reviewed selection* (#671), for both shells: the documents of a project
//! that were kept, set aside or left undecided, or those the researcher names (what a comparison
//! table lacks), with what a saved pipeline would read of those kept; shown as a preview, and,
//! once the researcher approves that very preview, made into a job and recorded.
//!
//! The project says what was decided and which reading each document has
//! (`kalamu_projects::Reviewed`), the engine what each gives now and what the pipeline takes
//! (`Engine::result_texts`, `Engine::own_file`, `Engine::taken`). This puts the two together
//! under one fingerprint ([`kalamu_core::handoff::digest`]). [`approve`] works all of it out
//! again and makes nothing when the fingerprint differs: a decision given, a text corrected or a
//! prompt edited in between is shown first.
//!
//! Nothing is sent and nothing starts here: the job made is started by the shell as any other,
//! where the engine asks again whether the project is kept on this computer and whether the
//! researcher agreed to each provider.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use kalamu_core::handoff::{Shown, compare, digest};
use kalamu_core::{
    AskedOf, CannotReadWhy, CollectionId, DecidedBy, Document, DocumentId, Handoff,
    HandoffCollection, HandoffCounts, HandoffDocument, HandoffId, HandoffPipeline, HandoffQuestion,
    HandoffReads, HandoffSort, InputKind, Job, JobId, Outcome, OutputDestination, ProjectId,
    SetupId, SinceEarlier, SourceId, TagDecision, Timestamp,
};
use kalamu_engine::{Engine, EngineError, Estimate, ModelMissing, NewJob, ResultText};
use kalamu_projects::{DecisionWords, Projects, Reviewed};
use kalamu_prompts::Pipeline;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::projects::NotRead;
use crate::settings::Settings;

mod given;

use given::{changed_since, given_of, leave_unread, said_of};

/// The question shown beside the decisions.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum QuestionPicked {
    /// The one the decisions most likely rest on (`Reviewed::suggested`).
    #[default]
    Suggested,
    /// None: the decisions rest on no question asked of a model.
    None,
    Named {
        job_id: JobId,
        setup_id: SetupId,
        key: String,
    },
}

/// A reviewed selection to go on with, and how.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffAsk {
    pub project: ProjectId,
    /// The documents of this collection alone.
    #[serde(default)]
    #[ts(optional)]
    pub collection: Option<CollectionId>,
    /// Of those, the ones the researcher names, whether they kept them or decided nothing of
    /// them; one they set aside is named in vain. Every document when absent.
    #[serde(default)]
    #[ts(optional)]
    pub documents: Option<Vec<DocumentId>>,
    /// What the pipeline is given of each; the first its task offers when absent.
    #[serde(default)]
    #[ts(optional)]
    pub reads: Option<HandoffReads>,
    #[serde(default)]
    pub question: QuestionPicked,
    /// Give again the documents an earlier selection already gave, unchanged, to this pipeline.
    #[serde(default)]
    pub again: bool,
    /// Where the results go, when not where the pipeline says.
    #[serde(default)]
    #[ts(optional)]
    pub folder: Option<String>,
}

/// What keeps a selection from going on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum HandoffBlocker {
    /// No document would be read: none is kept, none of those kept can be, or an earlier
    /// selection gave them all.
    Nothing,
    /// A model that cannot run now.
    Model(ModelMissing),
    /// The project is kept on this computer, and the pipeline would send its documents to
    /// `provider`.
    KeptHere { project: String, provider: String },
    /// Its results would go beside files that have no folder of their own.
    NoFolder,
}

/// A selection as it stands, before anything is approved.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct HandoffPreview {
    /// The fingerprint approving it names ([`approve`]).
    pub digest: String,
    pub project_id: ProjectId,
    pub project_name: String,
    #[ts(optional)]
    pub collection: Option<HandoffCollection>,
    pub reads: HandoffReads,
    /// What the pipeline's task can be given of a document.
    pub offered: Vec<HandoffReads>,
    /// Every question the project's documents were asked, the last one first.
    pub questions: Vec<HandoffQuestion>,
    #[ts(optional)]
    pub question: Option<HandoffQuestion>,
    /// The quick decisions applied that gave some of the decisions, the oldest first.
    pub sorts: Vec<HandoffSort>,
    pub pipeline: HandoffPipeline,
    pub counts: HandoffCounts,
    /// Every document of the selection, in the project's order.
    pub documents: Vec<HandoffDocument>,
    /// Compared with the last selection that went on to this pipeline, if one did.
    #[ts(optional)]
    pub since: Option<SinceEarlier>,
    /// What the job would cost; absent when it would read nothing.
    #[ts(optional)]
    pub estimate: Option<Estimate>,
    /// The estimate's price at the pipeline's pace.
    pub total_usd: Option<f64>,
    /// How many of the documents going on no earlier job of the project sent off this
    /// computer, and this one would.
    pub sent_first: u32,
    /// One file of each folder its results go into beside what it reads, for the folder to be
    /// asked for where the system wants it; none when they go to a folder of their own.
    pub beside: Vec<String>,
    pub blockers: Vec<HandoffBlocker>,
}

/// What approving a selection did.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum HandoffApproval {
    /// The job made, not started, what it was estimated at, and the record of what it was made
    /// of.
    Made {
        job: Box<Job>,
        total_usd: Option<f64>,
        handoff: HandoffId,
    },
    /// Something changed since it was shown: nothing was made, and this is how it stands now.
    Changed { preview: Box<HandoffPreview> },
}

/// Why a selection approved was not made into a job.
#[derive(Debug)]
pub enum NotApproved {
    NotRead(NotRead),
    /// Something keeps it from going on, as its preview says.
    Blocked(Vec<HandoffBlocker>),
    /// So many documents were kept and would be left behind, and the researcher did not say to
    /// go on without them.
    LeftBehind(u32),
}

impl<E: Into<NotRead>> From<E> for NotApproved {
    fn from(e: E) -> Self {
        Self::NotRead(e.into())
    }
}

/// How much of a preview's fingerprint names it: what the command line writes and takes back.
pub const DIGEST_SHOWN: usize = 12;

/// What approving says besides the selection itself.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandoffAgreed {
    /// The fingerprint of the preview approved, or its first [`DIGEST_SHOWN`] characters.
    pub digest: String,
    /// Go on without the documents kept that cannot be read or whose reading is not chosen.
    #[serde(default)]
    pub leave_behind: bool,
    /// The job's name; the pipeline's when absent.
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
}

/// A selection worked out: what is shown, and the job and texts it would be made of.
struct Gathered {
    preview: HandoffPreview,
    new: NewJob,
    texts: Vec<ResultText>,
}

/// The selection as it stands now, and what `pipeline` would make of it. Nothing is made,
/// recorded or sent.
pub fn preview(
    engine: &Engine,
    projects: &Projects,
    settings: &Settings,
    words: &DecisionWords,
    pipeline: &Pipeline,
    ask: &HandoffAsk,
) -> Result<HandoffPreview, NotRead> {
    Ok(gather(engine, projects, settings, words, pipeline, ask)?.preview)
}

/// Makes the job of a selection the researcher approved, and records what went into it. The
/// selection is worked out again first: when it is no longer the one shown, nothing is made and
/// it is given back as it stands. The job is left for the shell to start.
pub fn approve(
    engine: &Engine,
    projects: &Projects,
    settings: &Settings,
    words: &DecisionWords,
    pipeline: &Pipeline,
    ask: &HandoffAsk,
    agreed: &HandoffAgreed,
) -> Result<HandoffApproval, NotApproved> {
    let Gathered {
        preview,
        mut new,
        texts,
    } = gather(engine, projects, settings, words, pipeline, ask)?;
    let named = agreed.digest.len() >= DIGEST_SHOWN && preview.digest.starts_with(&agreed.digest);
    if !named {
        return Ok(HandoffApproval::Changed {
            preview: Box::new(preview),
        });
    }
    if !preview.blockers.is_empty() {
        return Err(NotApproved::Blocked(preview.blockers));
    }
    let left = preview.counts.left_behind();
    if left > 0 && !agreed.leave_behind {
        return Err(NotApproved::LeftBehind(left));
    }
    if let Some(name) = agreed.name.as_deref().filter(|n| !n.trim().is_empty()) {
        new.name = name.trim().to_string();
    }
    let reading: HashSet<SourceId> = new.sources.iter().map(|s| s.id).collect();
    engine.keep_texts(texts.iter().filter(|t| reading.contains(&t.source.id)))?;
    let job = engine.create_job_for(new, Some(ask.project))?;
    let record = Handoff {
        id: HandoffId::new(),
        project_id: ask.project,
        approved_at: Timestamp::now(),
        job_id: job.id,
        job_name: job.name.clone(),
        collection: preview.collection,
        reads: preview.reads,
        question: preview.question,
        sorts: preview.sorts,
        pipeline: preview.pipeline,
        earlier: preview.since.map(|s| s.handoff_id),
        named: ask.documents.is_some(),
        documents: preview.documents,
    };
    if let Err(e) = projects.put_handoff(&record) {
        // A job nobody could trace back to its selection is not kept: it never started.
        if let Err(kept) = engine.delete_job(job.id) {
            tracing::warn!(job = %job.id, error = %kept, "the job of a selection not recorded stays");
        }
        return Err(NotRead::from(e).into());
    }
    Ok(HandoffApproval::Made {
        job: Box::new(job),
        total_usd: preview.total_usd,
        handoff: record.id,
    })
}

fn gather(
    engine: &Engine,
    projects: &Projects,
    settings: &Settings,
    words: &DecisionWords,
    pipeline: &Pipeline,
    ask: &HandoffAsk,
) -> Result<Gathered, NotRead> {
    let stands = engine.pipeline_as_it_stands(pipeline)?;
    let offered = HandoffReads::offered(pipeline.task);
    let reads = ask
        .reads
        .filter(|r| offered.contains(r))
        .unwrap_or(offered[0]);
    let reviewed = projects.reviewed(ask.project, ask.collection)?;
    let (decisions, sorts) = reviewed.decisions(words);
    let questions = reviewed.questions();
    let asked = match &ask.question {
        QuestionPicked::Suggested => reviewed.suggested(&questions, &sorts),
        QuestionPicked::None => None,
        QuestionPicked::Named {
            job_id,
            setup_id,
            key,
        } => questions
            .iter()
            .find(|q| q.question.key == *key && q.by.contains(&(*job_id, *setup_id))),
    };
    let answers = match asked {
        Some(asked) => reviewed.answers(asked, &said_of(engine, asked)?),
        None => HashMap::new(),
    };
    let changed = changed_since(engine, &answers)?;

    let named: Option<HashSet<DocumentId>> =
        (ask.documents.as_ref()).map(|named| named.iter().copied().collect());
    let chosen: Vec<&Document> = reviewed
        .documents()
        .iter()
        .filter(|d| named.as_ref().is_none_or(|named| named.contains(&d.id)))
        .collect();
    // Nothing decided of a document the researcher names: naming it gives it to the pipeline.
    let decided = |d: &Document| match decisions.get(&d.id) {
        Some((decision, by)) => (Some(*decision), *by),
        None => (None, named.is_some().then_some(DecidedBy::Named)),
    };
    let kept: Vec<DocumentId> = chosen
        .iter()
        .filter(|d| {
            matches!(
                decided(d),
                (Some(TagDecision::Keep), _) | (None, Some(DecidedBy::Named))
            )
        })
        .map(|d| d.id)
        .collect();
    let mut new = NewJob::from_pipeline(pipeline, Vec::new());
    new.output.options = settings.export_options.clone();
    if let Some(folder) = ask.folder.as_ref().filter(|f| !f.trim().is_empty()) {
        new.output.destination = OutputDestination::Folder(folder.clone());
    }
    let mut given = given_of(engine, &reviewed, pipeline.task, reads, &kept)?;
    leave_unread(engine, pipeline, reads, &mut new, &mut given)?;

    let mut documents: Vec<HandoffDocument> = chosen
        .iter()
        .map(|document| {
            let (decision, decided_by) = decided(document);
            let outcome = match (decision, decided_by) {
                (Some(TagDecision::Keep), _) | (None, Some(DecidedBy::Named)) => given
                    .outcomes
                    .remove(&document.id)
                    .unwrap_or(Outcome::CannotRead {
                        why: CannotReadWhy::NoText,
                    }),
                (Some(TagDecision::SetAside), _) => Outcome::SetAside,
                (Some(TagDecision::Both), _) | (None, _) => Outcome::Undecided,
            };
            HandoffDocument {
                document_id: document.id,
                title: document.title.clone(),
                file_name: document.source.file_name.clone(),
                sha256: document.source.sha256.clone(),
                decision,
                decided_by,
                asked: answers.get(&document.id).map(|a| a.of.clone()),
                changed: changed.contains(&document.id),
                outcome,
            }
        })
        .collect();
    let since = projects
        .handed_before(ask.project, ask.collection, &pipeline.id, reads)?
        .map(|earlier| {
            let earlier = match &named {
                Some(named) => earlier.only(named),
                None => earlier,
            };
            compare(
                &earlier,
                &stands.version,
                ask.again,
                |job, source| reviewed.earlier(job, source),
                &mut documents,
            )
        });

    let reading: HashSet<SourceId> = documents
        .iter()
        .filter_map(|d| match &d.outcome {
            Outcome::Reads { source_id, .. } => Some(*source_id),
            _ => None,
        })
        .collect();
    new.sources = given
        .sources
        .into_iter()
        .map(|(_, source)| source)
        .filter(|s| reading.contains(&s.id))
        .collect();
    let estimate = (!new.sources.is_empty()).then(|| engine.estimate_of(&new));
    let total_usd = estimate.as_ref().and_then(|e| e.at(new.settings.pace));
    let blockers = blockers(engine, pipeline, &new, ask.project)?;
    let sent_first = sent_first(engine, &reviewed, &stands, &documents);
    let beside = beside(&new);
    let question = asked.map(|q| q.question.clone());
    let digest = digest(&Shown {
        reads,
        question: question.as_ref(),
        sorts: &sorts,
        pipeline: &stands,
        total_usd,
        documents: &documents,
    });
    Ok(Gathered {
        preview: HandoffPreview {
            digest,
            project_id: reviewed.project().id,
            project_name: reviewed.project().name.clone(),
            collection: reviewed.collection().cloned(),
            reads,
            offered: offered.to_vec(),
            questions: questions.into_iter().map(|q| q.question).collect(),
            question,
            sorts,
            pipeline: stands,
            counts: HandoffCounts::of(&documents),
            documents,
            since,
            estimate,
            total_usd,
            sent_first,
            beside,
            blockers,
        },
        new,
        texts: given.texts,
    })
}

/// What keeps `new` from being made or from running.
fn blockers(
    engine: &Engine,
    pipeline: &Pipeline,
    new: &NewJob,
    project: ProjectId,
) -> Result<Vec<HandoffBlocker>, EngineError> {
    let mut out = Vec::new();
    if new.sources.is_empty() {
        out.push(HandoffBlocker::Nothing);
    }
    match engine.check_kept_new(new, Some(project)) {
        Ok(()) => {}
        Err(EngineError::KeptHere { project, provider }) => {
            out.push(HandoffBlocker::KeptHere { project, provider });
        }
        Err(e) => return Err(e),
    }
    let missing = engine.models_missing(pipeline);
    out.extend(missing.into_iter().map(HandoffBlocker::Model));
    if new.needs_folder() {
        out.push(HandoffBlocker::NoFolder);
    }
    Ok(out)
}

/// One file of each folder the results of `new` go into beside what it reads.
fn beside(new: &NewJob) -> Vec<String> {
    if new.output.destination != OutputDestination::BesideSources {
        return Vec::new();
    }
    let mut folders = HashSet::new();
    let mut out = Vec::new();
    for source in new.sources.iter().filter(|s| s.kind != InputKind::YouTube) {
        let path = source.original_path();
        if folders.insert(Path::new(path).parent()) {
            out.push(path.to_string());
        }
    }
    out
}

/// How many documents the job would read that no job of the project sent off this computer
/// before, when it sends them off it.
fn sent_first(
    engine: &Engine,
    reviewed: &Reviewed,
    pipeline: &HandoffPipeline,
    documents: &[HandoffDocument],
) -> u32 {
    if !pipeline.setups.iter().any(|s| s.leaves) {
        return 0;
    }
    let first = |d: &&HandoffDocument| {
        matches!(d.outcome, Outcome::Reads { .. })
            && !reviewed
                .read_by(d.document_id)
                .iter()
                .any(|provider| engine.leaves(provider))
    };
    documents.iter().filter(first).count() as u32
}

/// Whether a document was answered, and not decided on: what a preview says of those undecided.
pub fn waits_for_a_decision(document: &HandoffDocument) -> bool {
    document.outcome == Outcome::Undecided && document.asked.as_ref().is_some_and(AskedOf::answered)
}
