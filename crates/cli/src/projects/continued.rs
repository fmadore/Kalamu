//! `projects continue` and `projects continued`: a saved pipeline run on the documents of a
//! project that were kept, or on those named, as the app's *Continue with the reviewed selection*
//! runs it (`kalamu_shell::handoff`), and what went on before (#671).
//!
//! Without `--approve` the selection is shown as it stands, with the code that approves exactly
//! that; nothing is made and nothing is sent. With it the selection is worked out again, made
//! into a job, recorded and run; when something changed since, it is shown again and nothing is
//! made.

mod said;

use std::path::PathBuf;

use clap::Args;
use kalamu_core::{HandoffQuestion, HandoffReads, HandoffSummary, Task};
use kalamu_engine::{EngineError, NewJob};
use kalamu_shell::handoff::{
    self, HandoffAgreed, HandoffApproval, HandoffAsk, HandoffBlocker, NotApproved, QuestionPicked,
};
use serde_json::json;

use super::files::not_read;
use super::find::{self, refused};
use super::{Ctx, search::wait};
use crate::commands::{Begin, Unreachable};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};

/// What a pipeline is given of each document.
#[derive(Clone, Copy, clap::ValueEnum)]
pub(super) enum Read {
    /// Its text as it was read and corrected; a document nothing was read of only when it is a
    /// text file.
    Texts,
    /// The file itself: the scan, the recording, the text file.
    Files,
}

/// What `projects continue` takes.
#[derive(Args)]
pub struct ContinueArgs {
    /// The project, by name (any case) or the first characters of its id.
    project: String,
    /// The saved pipeline to run on the documents kept, by name (any case) or id.
    #[arg(long, short)]
    pipeline: String,
    /// Only this collection's documents.
    #[arg(long)]
    collection: Option<String>,
    /// Only this document, by title or file name (any case) or the first characters of its id;
    /// repeated for several. One you decided nothing of is read too; one you set aside is not.
    #[arg(long = "document", value_name = "DOCUMENT", conflicts_with = "lacking")]
    documents: Vec<String>,
    /// Only the documents that `projects matrix` says the pipeline's analysis lacks: those it has
    /// not read, could not read, or read in a text or a file that has changed since.
    #[arg(long)]
    lacking: bool,
    /// With --lacking, those read under an earlier version of its prompt too.
    #[arg(long, requires = "lacking")]
    outdated: bool,
    /// The question shown beside the decisions: its words, or the name or the id of the job that
    /// asked it; `none` for none. The one the decisions rest on otherwise.
    #[arg(long, value_name = "QUESTION")]
    question: Option<String>,
    /// What the pipeline is given of each document; the texts otherwise, where it reads texts.
    #[arg(long, value_name = "WHAT")]
    read: Option<Read>,
    /// Give again the documents an earlier selection already gave this pipeline, unchanged since.
    #[arg(long)]
    again: bool,
    /// Go on without the documents kept that cannot be read, or whose reading is not chosen.
    #[arg(long)]
    leave_behind: bool,
    /// Go on with the selection shown under this code; without it nothing is made and nothing is
    /// sent.
    #[arg(long, value_name = "CODE")]
    approve: Option<String>,
    /// The job's name; the pipeline's otherwise.
    #[arg(long)]
    name: Option<String>,
    /// Write the results into this folder, rather than where the pipeline says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
}

/// Runs `kalamu-cli projects continue`.
pub fn go_on(ctx: &Ctx, asked: ContinueArgs, out: Out) -> Result<Code, CliError> {
    let shell = ctx.shell;
    let ceiling = crate::checked_ceiling(asked.ceiling)?;
    let pipeline = crate::pipelines::find(shell, &asked.pipeline)?;
    let view = find::view(ctx, &asked.project)?;
    let project = view.project.id;
    let collection = asked
        .collection
        .as_deref()
        .map(|c| find::collection(&view, c))
        .transpose()?;
    let documents = match (asked.lacking, asked.documents.is_empty()) {
        (true, _) => {
            let of = (project, collection);
            let lacking = super::matrix::lacking(ctx, of, &pipeline, asked.outdated)?;
            if lacking.is_empty() {
                out.note(format!(
                    "“{}” lacks none of these documents: there is nothing to read.",
                    pipeline.name
                ));
                return Ok(Code::Done);
            }
            Some(lacking)
        }
        (false, false) => Some(find::documents(&view, &asked.documents)?),
        (false, true) => None,
    };
    let ask = HandoffAsk {
        project,
        collection,
        documents,
        reads: asked
            .read
            .map(|read| reads(read, pipeline.task))
            .transpose()?,
        question: match asked.question.as_deref() {
            None => QuestionPicked::Suggested,
            Some(q) if q.trim().eq_ignore_ascii_case("none") => QuestionPicked::None,
            Some(q) => {
                let reviewed = ctx
                    .projects
                    .reviewed(project, collection)
                    .map_err(refused)?;
                let all: Vec<HandoffQuestion> = reviewed
                    .questions()
                    .into_iter()
                    .map(|q| q.question)
                    .collect();
                picked(&all, q)?
            }
        },
        again: asked.again,
        folder: asked.out.as_deref().map(crate::kept_path).transpose()?,
    };
    let words = kalamu_shell::decided::words_for_setting(&shell.settings.language);
    let Some(code) = asked.approve else {
        let shown = handoff::preview(
            &shell.engine,
            &ctx.projects,
            &shell.settings,
            &words,
            &pipeline,
            &ask,
        )
        .map_err(not_read)?;
        said::preview(shell, &shown, out);
        out.note(format!(
            "Nothing made, nothing sent. To go on with exactly this selection, the same command \
             with --approve {}",
            &shown.digest[..handoff::DIGEST_SHOWN]
        ));
        return Ok(Code::Done);
    };

    // A project kept on this computer first, then consent, as for any other start.
    let providers = NewJob::providers_of(&pipeline.setups);
    let planned = NewJob::from_pipeline(&pipeline, Vec::new());
    shell.engine.check_kept_new(&planned, Some(project))?;
    crate::commands::agree(shell, providers, asked.allow_send, out)?;
    let agreed = HandoffAgreed {
        digest: code.trim().to_ascii_lowercase(),
        leave_behind: asked.leave_behind,
        name: asked.name,
    };
    let approved = handoff::approve(
        &shell.engine,
        &ctx.projects,
        &shell.settings,
        &words,
        &pipeline,
        &ask,
        &agreed,
    )
    .map_err(|e| not_approved(ctx, e))?;
    let (job, estimate, selection) = match approved {
        HandoffApproval::Made {
            job,
            total_usd,
            handoff,
        } => (job, total_usd, handoff),
        HandoffApproval::Changed { preview } => {
            said::preview(shell, &preview, out);
            out.note(format!(
                "This is not the selection {} named: something changed since, and this is how it \
                 stands now. Nothing made, nothing sent. To go on with it, --approve {}",
                agreed.digest,
                &preview.digest[..handoff::DIGEST_SHOWN]
            ));
            return Ok(Code::Waiting);
        }
    };
    if ceiling.is_some() {
        shell.engine.set_job_ceiling(job.id, ceiling)?;
    }
    out.say(
        format!(
            "Job {} “{}”: {} document(s) kept, with “{}”, estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            pipeline.name,
            usd(estimate)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "project": project,
            "pipeline": pipeline.id,
            "selection": selection,
            "files": job.sources.len(),
            "estimate_usd": estimate,
        }),
    );
    wait(crate::commands::follow(
        shell,
        &job,
        Begin::Start,
        Unreachable::Ends,
        out,
    ))
}

/// Runs `kalamu-cli projects continued`: every selection that went on, the last one first, or
/// one of them with each of its documents.
pub fn went_on(
    ctx: &Ctx,
    project: &str,
    selection: Option<&str>,
    out: Out,
) -> Result<Code, CliError> {
    let project = find::project(ctx, project)?;
    let all = ctx.projects.handoffs(project.id).map_err(refused)?;
    if let Some(asked) = selection {
        let record = ctx
            .projects
            .handoff(one_of(&all, asked, &project.name)?.id)
            .map_err(refused)?;
        said::record(&record, out);
        return Ok(Code::Done);
    }
    for summary in &all {
        said::summary(summary, out);
    }
    if all.is_empty() {
        out.note(format!(
            "No reviewed selection of “{0}” went on yet: `kalamu-cli projects continue \"{0}\" \
             --pipeline <NAME>` shows what one would hold.",
            project.name
        ));
    }
    Ok(Code::Done)
}

/// The selection `asked` names: by the first characters of its id or of its job's, or by its
/// job's name.
pub(super) fn one_of<'a>(
    all: &'a [HandoffSummary],
    asked: &str,
    project: &str,
) -> Result<&'a HandoffSummary, CliError> {
    let listed = format!("kalamu-cli projects continued \"{project}\"");
    let one = |by_job: bool| {
        find::one(
            all,
            asked,
            "selection",
            &listed,
            |h| vec![h.job_name.clone()],
            |h| {
                if by_job {
                    h.job_id.to_string()
                } else {
                    h.id.to_string()
                }
            },
        )
    };
    match one(false) {
        Err(CliError::NotFound(why)) => one(true).map_err(|e| match e {
            CliError::NotFound(_) => CliError::NotFound(why),
            e => e,
        }),
        found => found,
    }
}

fn reads(read: Read, task: Task) -> Result<HandoffReads, CliError> {
    let reads = match read {
        Read::Texts => HandoffReads::Texts,
        Read::Files => HandoffReads::Files,
    };
    if HandoffReads::offered(task).contains(&reads) {
        Ok(reads)
    } else {
        Err(CliError::Usage(format!(
            "a pipeline whose task is {} reads the documents' files, not their texts",
            task.as_str()
        )))
    }
}

/// The question `asked` names among `all`: its words or its key, the name or the first
/// characters of the id of the job that asked it, or words only one of them holds.
fn picked(all: &[HandoffQuestion], asked: &str) -> Result<QuestionPicked, CliError> {
    let wanted = asked.trim().to_lowercase();
    let holds = |q: &&HandoffQuestion| {
        [&q.text, &q.key, &q.job_name]
            .iter()
            .any(|n| n.to_lowercase() == wanted)
    };
    let mut found: Vec<&HandoffQuestion> = all.iter().filter(holds).collect();
    if found.is_empty() && !wanted.is_empty() {
        found = all
            .iter()
            .filter(|q| {
                q.job_id.to_string().starts_with(&wanted) || q.text.to_lowercase().contains(&wanted)
            })
            .collect();
    }
    let words = |some: &[&HandoffQuestion]| {
        some.iter()
            .map(|q| format!("“{}”", q.text))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match found.as_slice() {
        [one] => Ok(QuestionPicked::Named {
            job_id: one.job_id,
            setup_id: one.setup_id,
            key: one.key.clone(),
        }),
        [] if all.is_empty() => Err(CliError::NotFound(
            "no question was asked of these documents: leave out --question".into(),
        )),
        [] => Err(CliError::NotFound(format!(
            "no question “{asked}” was asked of these documents: {}",
            words(&all.iter().collect::<Vec<_>>())
        ))),
        several => Err(CliError::Usage(format!(
            "several questions answer to “{asked}”: give the words of one of {}",
            words(several)
        ))),
    }
}

/// Why a selection approved was not made into a job, as the command line ends with it.
fn not_approved(ctx: &Ctx, why: NotApproved) -> CliError {
    match why {
        NotApproved::NotRead(e) => not_read(e),
        NotApproved::LeftBehind(n) => CliError::Usage(format!(
            "{n} of the documents kept would be left behind: read them, or prefer one of their \
             readings (`projects prefer`), or go on without them with --leave-behind"
        )),
        NotApproved::Blocked(blockers) => match blockers.into_iter().next() {
            Some(HandoffBlocker::KeptHere { project, provider }) => {
                let document = None;
                EngineError::KeptHere {
                    project,
                    provider,
                    document,
                }
                .into()
            }
            Some(HandoffBlocker::Model(missing)) => {
                let catalog = ctx.shell.engine.catalog();
                let model = catalog.model_name(&missing.provider, &missing.model);
                CliError::cannot_run(&missing.provider, model.to_string(), missing.why)
            }
            Some(blocker) => CliError::Usage(said::blocker(ctx.shell, &blocker)),
            // Never: a selection is refused for something.
            None => CliError::Other("this selection cannot go on".into()),
        },
    }
}
