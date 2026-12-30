//! `kalamu-cli projects meaning`: a project's search by meaning, as the *Search* tab's *By
//! meaning* offers it, by the same code (the engine's `Meaning`, over the search and vectors
//! `crates/shell/src/search.rs` opens as the app does): the model chosen, the text prepared (followed to
//! its end, Ctrl+C pausing it), a question asked, a document's neighbours, an answer written
//! from the passages found, the vectors of a model removed. The map is a screen.
//!
//! Consent to send a project's text is recorded by the app, per project; the command line never
//! records it ([decision](../../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//! `--allow-send` (or a yes at a terminal) agrees for this run only, through
//! [`Shell::agree_to_meaning_for_now`], which the engine's own checks read beside the recorded
//! consent until the command ends: nothing here sends without one of them, and a project kept on
//! this computer is refused whatever was agreed.

use std::sync::Arc;

use clap::Subcommand;
use kalamu_core::result::short_clock;
use kalamu_core::{EmbeddingRunState, EmbeddingSpace, ProjectId, ProviderId};
use kalamu_engine::{AnswerAsk, EngineError, Meaning, MeaningError};
use kalamu_search::MeaningRequest;
use serde_json::json;
use tokio::sync::broadcast::error::RecvError;

use super::answered::{wait_for_answer, written_by};
use super::search::{Filters, open as open_search, wait};
use super::themes::agree_to_send;
use super::{Ctx, find};
use crate::choose;
use crate::commands::confirmed;
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

#[derive(Subcommand)]
pub enum MeaningAction {
    /// Make a model the project's: nothing is sent.
    Choose {
        /// The model, as `projects meaning <project>` lists them: its id, or provider/id.
        model: String,
    },
    /// Prepare the project's text (or, with --media, its images, audio and video) with its
    /// model, followed to the end; Ctrl+C pauses it after the item in flight (again: cancels it),
    /// and what was embedded is kept.
    Prepare {
        /// Prepare images, PDF pages, audio windows and video frames instead of text (#475).
        #[arg(long)]
        media: bool,
        /// Agree, for this run only, to send to providers you have not agreed to in the app. It
        /// sends the project's text to the provider of the project's model.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// Search the project by meaning; with --answer-with, an answer written from the passages
    /// found.
    Ask {
        /// The question or description, in your words.
        #[arg(required = true, value_name = "QUESTION")]
        question: Vec<String>,
        #[command(flatten)]
        filters: Filters,
        /// Also search prepared images, PDF pages, audio windows and video frames (#475).
        #[arg(long)]
        media: bool,
        /// Write an answer from the passages found with this model, as `models
        /// --task analysis` lists it.
        #[arg(long, value_name = "MODEL")]
        answer_with: Option<String>,
        /// Only say what the answer would send and cost (the question is still searched).
        #[arg(long, requires = "answer_with")]
        estimate: bool,
        /// Agree, for this run only, to send to providers you have not agreed to in the app. It
        /// sends the question to the provider of the project's model and, with --answer-with,
        /// the passages to the answer model's provider.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// The documents most like one of the project's.
    Neighbours {
        /// The document, by title or file name (any case) or the first characters of its id.
        document: String,
    },
    /// Remove the vectors one model made of the project's documents.
    Remove {
        /// The model, as `projects meaning <project>` lists what the index holds.
        model: String,
        /// The length of vector, when the index holds the model at several.
        #[arg(long)]
        dimensions: Option<u32>,
        /// Do not ask for confirmation first.
        #[arg(long, short = 'y')]
        yes: bool,
    },
}

/// The search by meaning made as the app makes it at launch, runs left running by a crash
/// marked interrupted first.
fn open(shell: &Shell) -> Result<Arc<Meaning>, CliError> {
    if let Some(meaning) = &shell.meaning {
        return Ok(meaning.clone());
    }
    let opened = open_search(shell)?;
    let models = shell.engine.catalog().embedding_models().to_vec();
    let meaning = Meaning::new(
        shell.engine.clone(),
        opened.search,
        opened.vectors,
        shell.store.clone(),
        shell.embedders.clone(),
        models,
    );
    meaning.recover().map_err(refused)?;
    Ok(meaning)
}

/// The search by meaning's refusal as the command line says it.
fn refused(e: MeaningError) -> CliError {
    match e {
        MeaningError::KeptHere {
            project,
            provider,
            document,
        } => CliError::Engine(EngineError::KeptHere {
            project,
            provider,
            document,
        }),
        MeaningError::Consent { provider, name } => {
            CliError::Engine(EngineError::Consent { provider, name })
        }
        MeaningError::MonthCeiling | MeaningError::PreparationAtCeiling => {
            CliError::Engine(EngineError::MonthCeiling)
        }
        MeaningError::NoConsent(provider) => CliError::SendRefused(format!(
            "this sends the project's text to {provider}, which you have not agreed to in \
             Kalamu: run again with --allow-send to agree for this run"
        )),
        MeaningError::Search(e) => super::search::refused(e),
        MeaningError::Store(kalamu_core::StoreError::NotFound) => CliError::NotFound(e.to_string()),
        MeaningError::NoModel
        | MeaningError::UnknownModel(_)
        | MeaningError::EmptyQuery
        | MeaningError::SearchFirst
        | MeaningError::CannotAnswer(_)
        | MeaningError::AlreadyRunning => CliError::Usage(e.to_string()),
        _ => CliError::Other(e.to_string()),
    }
}

/// `attempt` once; refused for want of consent, tried again once the researcher agreed for
/// this run (`--allow-send` given at first, or a yes at a terminal). Consent given this way is
/// held by the shell until the command ends, and never recorded.
fn consented<T>(
    shell: &Shell,
    meaning: &Arc<Meaning>,
    project: ProjectId,
    allow_send: bool,
    out: Out,
    mut attempt: impl FnMut() -> Result<T, MeaningError>,
) -> Result<T, CliError> {
    match attempt() {
        Err(MeaningError::NoConsent(provider)) => {
            let agreed = allow_send
                || confirmed(
                    out,
                    &format!("This sends the project's text to {provider}. Send it? [y/N] "),
                );
            if !agreed {
                return Err(refused(MeaningError::NoConsent(provider)));
            }
            shell
                .agree_to_meaning_for_now(meaning, project)
                .map_err(refused)?;
            attempt().map_err(refused)
        }
        other => other.map_err(refused),
    }
}

/// Runs `kalamu-cli projects meaning <project> [action]`.
pub fn dispatch(
    ctx: &Ctx,
    project: &str,
    action: Option<MeaningAction>,
    out: Out,
) -> Result<Code, CliError> {
    let view = find::view(ctx, project)?;
    let project = view.project.id;
    let meaning = open(ctx.shell)?;
    match action {
        None => status(&meaning, project, out),
        Some(MeaningAction::Choose { model }) => choose(&meaning, project, &model, out),
        Some(MeaningAction::Prepare { media, allow_send }) => {
            prepare(ctx.shell, &meaning, project, media, allow_send, out)
        }
        Some(MeaningAction::Ask {
            question,
            filters,
            media,
            answer_with,
            estimate,
            allow_send,
        }) => {
            let filters = filters.read(&view)?;
            let request = MeaningRequest {
                query: question.join(" "),
                collection: filters.collection,
                tag: filters.tag,
                task: filters.task,
                review: filters.review,
                results: filters.results,
                include_media: media,
            };
            ask(
                ctx.shell,
                &meaning,
                project,
                request,
                answer_with.as_deref(),
                estimate,
                allow_send,
                out,
            )
        }
        Some(MeaningAction::Neighbours { document }) => {
            let document = find::document(&view, &document)?;
            let neighbours = meaning.neighbours(project, document).map_err(refused)?;
            if neighbours.is_empty() {
                out.note(
                    "No neighbours: prepare the project's text first, or it holds one document",
                );
            }
            for n in &neighbours {
                out.say(
                    format!(
                        "{:.3}  {} ({})",
                        n.similarity,
                        n.title,
                        short(n.document_id)
                    ),
                    json!({ "event": "neighbour", "neighbour": n }),
                );
            }
            Ok(Code::Done)
        }
        Some(MeaningAction::Remove {
            model,
            dimensions,
            yes,
        }) => remove(&meaning, project, &model, dimensions, yes, out),
    }
}

fn space_words(space: &EmbeddingSpace) -> String {
    format!(
        "{}/{} at {}",
        space.provider.as_str(),
        space.model,
        space.dimensions
    )
}

/// The model, what preparing would embed and cost, the runs and what the index holds.
fn status(meaning: &Meaning, project: ProjectId, out: Out) -> Result<Code, CliError> {
    let status = meaning.status(project).map_err(refused)?;
    out.note("Models offered:");
    for m in &status.models {
        let place = if m.local {
            "on this computer"
        } else {
            "sent to its provider"
        };
        out.note(format!(
            "  {}/{} ({}, {place})",
            m.provider.as_str(),
            m.id,
            m.name
        ));
    }
    match (&status.choice, &status.model) {
        (Some(choice), model) => {
            let name = model
                .as_ref()
                .map_or("no longer offered", |m| m.name.as_str());
            let consent = if model.as_ref().is_some_and(|m| m.local) {
                "nothing leaves this computer"
            } else if choice.consented_at.is_some() {
                "sending agreed in Kalamu"
            } else {
                "sending not agreed: --allow-send agrees for one run"
            };
            out.note(format!(
                "Model: {} ({name}); {consent}",
                space_words(&choice.space)
            ));
        }
        (None, _) => out.note("No model chosen: `projects meaning <project> choose <model>`"),
    }
    if let Some(blocked) = &status.blocked {
        out.note(format!("Cannot run now: {blocked}"));
    }
    if let Some(c) = &status.counts {
        out.note(format!(
            "To prepare: {} chunk(s) ({} characters) from {} piece(s), {} already prepared; \
             about {}",
            c.chunks,
            c.chars,
            c.missing + c.changed,
            c.prepared,
            usd(status.estimated_cost_usd)
        ));
    }
    if let Some(m) = &status.media
        && m.supported
    {
        let readiness = if m.ready {
            "ready"
        } else {
            "download the optional images, audio & video projector in Settings › Offline models"
        };
        out.note(format!(
            "Images, audio & video: {} prepared of {} item(s) ({} to prepare); {readiness}",
            m.prepared, m.items, m.missing
        ));
    }
    for space in &status.spaces {
        out.note(format!(
            "Index holds {}: {} chunk(s)",
            space_words(&space.space),
            space.chunks
        ));
    }
    out.say(
        format!(
            "Spent on this project's search by meaning: {}",
            usd(status.spent_usd)
        ),
        json!({ "event": "meaning_status", "status": status }),
    );
    Ok(Code::Done)
}

fn choose(meaning: &Meaning, project: ProjectId, asked: &str, out: Out) -> Result<Code, CliError> {
    let models = meaning.models();
    let wanted = asked.trim().to_lowercase();
    let found: Vec<_> = models
        .iter()
        .filter(|m| {
            let full = format!("{}/{}", m.provider.as_str(), m.id).to_lowercase();
            full == wanted || m.id.to_lowercase() == wanted || m.name.to_lowercase() == wanted
        })
        .collect();
    let model = match found.as_slice() {
        [one] => *one,
        [] => {
            return Err(CliError::NotFound(format!(
                "no model “{asked}” for the search by meaning: `kalamu-cli projects meaning \
                 <project>` lists them"
            )));
        }
        _ => {
            return Err(CliError::Usage(format!(
                "several models answer to “{asked}”: name its provider as well (provider/id)"
            )));
        }
    };
    let choice = meaning
        .choose(project, &model.provider, &model.id)
        .map_err(refused)?;
    out.say(
        format!("{} is the project's model; nothing was sent", model.name),
        json!({ "event": "meaning_model_chosen", "choice": choice }),
    );
    Ok(Code::Done)
}

fn prepare(
    shell: &Shell,
    meaning: &Arc<Meaning>,
    project: ProjectId,
    media: bool,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    if media {
        let ready = meaning.check_media(project).map_err(refused)?;
        wait(follow(meaning, project, ready, true, out))
    } else {
        let ready = consented(shell, meaning, project, allow_send, out, || {
            meaning.check(project)
        })?;
        wait(follow(meaning, project, ready, false, out))
    }
}

/// The preparation, its progress told after each batch until it ends.
async fn follow(
    meaning: &Arc<Meaning>,
    project: ProjectId,
    ready: kalamu_engine::Ready,
    media: bool,
    out: Out,
) -> Result<Code, CliError> {
    let mut events = meaning.subscribe();
    let mut running = if media {
        tokio::spawn(meaning.clone().run_media(ready))
    } else {
        tokio::spawn(meaning.clone().run(ready))
    };
    let unit = if media { "items" } else { "chunks" };
    let mut stops = 0;
    let mut cancel = crate::session::cancel_handle();
    let mut cancel_open = true;
    let ended = loop {
        tokio::select! {
            ended = &mut running => break ended,
            got = cancel.next(), if cancel_open => {
                if !got {
                    cancel_open = false;
                    continue;
                }
                stops += 1;
                if stops == 1 {
                    out.note("Pausing after the batch in flight; what was embedded is kept. \
                              Ctrl+C again cancels…");
                    meaning.pause(project);
                } else {
                    meaning.cancel(project);
                }
            }
            event = events.recv() => match event {
                Ok(p) if p.project_id == project => {
                    if out.json {
                        out.say("", json!({ "event": "meaning_progress", "progress": p }));
                    } else if p.run.state == EmbeddingRunState::Running && p.total > 0 {
                        out.note(format!("[{}/{}] {unit} embedded", p.done, p.total));
                    }
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => {}
            },
        }
    };
    let run = ended
        .map_err(|e| CliError::Other(format!("the preparation stopped: {e}")))?
        .map_err(refused)?;
    out.say(
        format!(
            "Preparation {}: {} chunk(s) embedded, cost {}",
            match run.state {
                EmbeddingRunState::Done => "done",
                EmbeddingRunState::Paused => "paused",
                EmbeddingRunState::Cancelled => "cancelled",
                _ => "stopped",
            },
            run.chunks,
            usd(run.cost_usd)
        ),
        json!({ "event": "meaning_prepared", "run": run }),
    );
    Ok(match run.state {
        EmbeddingRunState::Done => Code::Done,
        EmbeddingRunState::Paused | EmbeddingRunState::Cancelled if stops > 0 => Code::Interrupted,
        _ => Code::Unfinished,
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "each is one of the command's options"
)]
fn ask(
    shell: &Shell,
    meaning: &Arc<Meaning>,
    project: ProjectId,
    request: MeaningRequest,
    answer_with: Option<&str>,
    estimate_only: bool,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    let found = consented(shell, meaning, project, allow_send, out, || {
        wait(meaning.search(project, request.clone()))
    })?;
    for document in &found.documents {
        out.note(format!(
            "{:.3}  {} ({})",
            document.similarity,
            document.title,
            short(document.document_id)
        ));
        for passage in &document.passages {
            let file = super::file_told_apart(
                &passage.file_name,
                (passage.job_id, passage.setup_id, passage.source_id),
                document
                    .passages
                    .iter()
                    .map(|p| (p.job_id, p.setup_id, p.source_id)),
            );
            out.note(format!(
                "    {} › {}{file}: {}…",
                passage.job_name, passage.setup_label, passage.hit.words
            ));
        }
        for hit in &document.media {
            let place = match (hit.page, hit.start_ms, hit.end_ms) {
                (Some(p), _, _) => format!("page {p}"),
                (_, Some(s), Some(e)) => format!("{}–{}", short_clock(s), short_clock(e)),
                _ => format!("part {}", hit.part + 1),
            };
            out.note(format!(
                "    [{}, {}]  {:.3}",
                hit.kind.as_str(),
                place,
                hit.similarity
            ));
        }
        out.say(
            "",
            json!({ "event": "meaning_document", "document": document }),
        );
    }
    let cov = &found.coverage;
    out.say(
        format!(
            "{} closest document(s) of {} compared; {} document(s) not prepared for this model",
            found.documents.len(),
            found.compared,
            cov.not_prepared
        ),
        json!({
            "event": "meaning_done",
            "space": found.space,
            "compared": found.compared,
            "coverage": found.coverage,
        }),
    );
    let Some(model) = answer_with else {
        return Ok(Code::Done);
    };
    let catalog = shell.engine.catalog();
    let model = choose::model(&catalog, model)?;
    let ask = AnswerAsk {
        id: "kalamu-cli".into(),
        search: found.id,
        provider: model.provider.clone(),
        model: model.id.clone(),
    };
    let estimate = meaning.answer_estimate(project, &ask).map_err(refused)?;
    let cost = if estimate.cached {
        "already written: shown again at no cost".to_string()
    } else if estimate.offline {
        "on this computer, nothing sent".to_string()
    } else {
        format!("about {}", usd(estimate.usd))
    };
    out.say(
        format!(
            "An answer sends {} passage(s) from {} document(s) ({} characters): {cost}",
            estimate.passages, estimate.documents, estimate.chars
        ),
        json!({ "event": "answer_estimate", "estimate": estimate }),
    );
    if estimate_only {
        return Ok(Code::Done);
    }
    answer(shell, meaning, project, ask, allow_send, out)
}

fn answer(
    shell: &Shell,
    meaning: &Arc<Meaning>,
    project: ProjectId,
    ask: AnswerAsk,
    allow_send: bool,
    out: Out,
) -> Result<Code, CliError> {
    // A project kept on this computer was refused with the estimate.
    let provider: ProviderId = ask.provider.clone();
    agree_to_send(shell, &provider, "the passages found", allow_send, out)?;
    let id = ask.id.clone();
    let answer = wait_for_answer(
        shell,
        meaning.answer(project, ask),
        || meaning.cancel_answer(&id),
        out,
    )?
    .map_err(refused)?;
    for sentence in &answer.sentences {
        let sources: Vec<String> = sentence
            .quotes
            .iter()
            .map(|q| format!("[{}]", q.passage))
            .collect();
        out.note(format!("{} {}", sentence.text, sources.join("")));
    }
    for passage in &answer.passages {
        out.note(format!("  [{}] {}", passage.number, passage.title));
    }
    out.note(written_by(shell, &answer.written_by));
    out.say(
        format!(
            "Answer: {} sentence(s) checked, {} left out, cost {}{}",
            answer.sentences.len(),
            answer.unchecked.len(),
            usd(answer.cost_usd),
            if answer.cached {
                " (already written)"
            } else {
                ""
            }
        ),
        json!({ "event": "answer", "answer": answer }),
    );
    Ok(Code::Done)
}

fn remove(
    meaning: &Meaning,
    project: ProjectId,
    asked: &str,
    dimensions: Option<u32>,
    yes: bool,
    out: Out,
) -> Result<Code, CliError> {
    let status = meaning.status(project).map_err(refused)?;
    let wanted = asked.trim().to_lowercase();
    let found: Vec<&EmbeddingSpace> = status
        .spaces
        .iter()
        .map(|s| &s.space)
        .filter(|s| {
            let full = format!("{}/{}", s.provider.as_str(), s.model).to_lowercase();
            (full == wanted
                || s.model.to_lowercase() == wanted
                || s.model_id().to_lowercase() == wanted)
                && dimensions.is_none_or(|d| d == s.dimensions)
        })
        .collect();
    let space = match found.as_slice() {
        [one] => (*one).clone(),
        [] => {
            return Err(CliError::NotFound(format!(
                "the index holds no vectors of “{asked}” for this project: `kalamu-cli projects \
                 meaning <project>` lists what it holds"
            )));
        }
        _ => {
            return Err(CliError::Usage(format!(
                "the index holds “{asked}” at several lengths: name one with --dimensions"
            )));
        }
    };
    let question = format!(
        "Remove the vectors {} made of this project's documents? Preparing again sends the text \
         again.",
        space_words(&space)
    );
    if !yes && !confirmed(out, &format!("{question} [y/N] ")) {
        return Err(CliError::Usage(format!(
            "{question} Run again with --yes to remove them."
        )));
    }
    meaning.remove_space(project, &space).map_err(refused)?;
    out.say(
        format!("Removed the vectors {}", space_words(&space)),
        json!({ "event": "meaning_space_removed", "space": space }),
    );
    Ok(Code::Done)
}
