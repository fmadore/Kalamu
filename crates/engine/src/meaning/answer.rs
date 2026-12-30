//! An answer written from a project's passages (#323): the question just searched by meaning,
//! sent with the passages that search listed (the closest first, at most
//! [`MOST_PASSAGES`](kalamu_core::project_answer::MOST_PASSAGES) and
//! [`MOST_CHARS`](kalamu_core::project_answer::MOST_CHARS) characters) to a model the researcher
//! chooses, through the engine: refused for a project kept on this computer when the model is
//! not on it, refused once the month's ceiling is reached, retried as a piece is, its answer's
//! quotations looked for in the passages before it is kept ([`kalamu_core::project_answer`]),
//! kept in the result cache under a key of its own so the same question over the same passages
//! is answered once, and written to the spending ledger with the project. Every check and the
//! call itself are the engine's one path for a project's calls ([`crate::project_call`]).
//!
//! The passages are those of the search the answer names, kept in memory for the project's last
//! few, never text the interface sends: a later search of the same question, with other filters,
//! changes nothing of what is sent for this one (#633). No job is made: the answer belongs to
//! the project, and nothing is recorded before the call; one stopped by a quit is sent again when
//! asked again, as the search's own question is.

use std::sync::Arc;

use kalamu_core::project_answer::{
    self as asked, AnswerOutcome, CheckedAnswer, MOST_CHARS, MOST_PASSAGES, Passages,
};
use kalamu_core::{
    CacheKey, DocumentId, LanguageChoice, PieceRef, PreparedInput, ProcessOutput, ProjectId,
    PromptSnapshot, Provider, ProviderError, ProviderId, Reach, SearchId, Setup, SetupId,
    SetupOptions, SpendingKind, Task,
};
use kalamu_search::{FoundPassage, Hit, MeaningPassage};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Meaning, MeaningError};
use crate::asked::Waiting;
use crate::control::lock;
use crate::project_call::{ProjectCall, ProjectCallError};
use crate::{EngineError, ReadFrom};

/// An answer the researcher asks for: the search whose question and passages it is written from,
/// and the model that writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerAsk {
    /// Chosen by the interface, to stop waiting for it.
    pub id: String,
    /// The search, as its view names it.
    pub search: SearchId,
    pub provider: ProviderId,
    pub model: String,
}

/// What asking would send and cost, before it is asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerEstimate {
    /// The passages sent, and the documents they come from.
    pub passages: u32,
    pub documents: u32,
    /// The characters of the passages sent.
    pub chars: u32,
    /// About what the call costs at the model's prices; none for a model without one, for
    /// nothing to pay on this computer (an engine inside Kalamu, a server of the researcher's own
    /// there given no price), or when the answer is stored already.
    pub usd: Option<f64>,
    /// Nothing leaves this computer.
    pub offline: bool,
    /// The same question over the same passages was answered by this model before: the answer
    /// kept is shown again, at no cost.
    pub cached: bool,
}

/// A passage sent, as the answer shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerPassage {
    /// Its number as sent, from 1.
    pub number: u32,
    pub document_id: DocumentId,
    pub title: String,
    /// As the search listed it, opening the review where it begins.
    pub passage: MeaningPassage,
    /// Its words, as sent.
    pub text: String,
}

/// A quotation found in a passage, opening the review on its words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerQuote {
    /// The passage it stands in, numbered from 1.
    pub passage: u32,
    pub quote: String,
    pub hit: Hit,
}

/// A sentence of the answer with its quotations, each found in a passage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerSentence {
    pub text: String,
    pub quotes: Vec<AnswerQuote>,
}

/// An answer written from the passages, as the researcher reads it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectAnswer {
    pub query: String,
    pub provider: ProviderId,
    pub model: String,
    /// The passages sent, in their order.
    pub passages: Vec<AnswerPassage>,
    /// What the answer came to: shown, the model's own no, or none of it checked.
    pub outcome: AnswerOutcome,
    /// The model said the passages answer the question, even in part.
    pub answered: bool,
    /// The sentences with one quotation found at least.
    pub sentences: Vec<AnswerSentence>,
    /// The sentences none of whose quotations could be found: never shown as the answer.
    pub unchecked: Vec<String>,
    /// Quotations found in no passage, left out.
    pub left_out: u32,
    /// What the call cost; none for a model without a price, or when taken from the cache.
    pub cost_usd: Option<f64>,
    pub cached: bool,
}

/// What a search by meaning chose to send, kept for an answer written from it.
#[derive(Clone)]
pub(super) struct Searched {
    pub(super) id: SearchId,
    pub(super) query: String,
    pub(super) passages: Vec<FoundPassage>,
}

/// How many of a project's searches keep their passages, the last to end: the one shown is among
/// them when several were asked at once and end in another order.
const SEARCHES_KEPT: usize = 8;

/// The passages an answer sends: the closest first, at most [`MOST_PASSAGES`], until the next
/// would pass [`MOST_CHARS`] in all.
pub(super) fn chosen(found: Vec<FoundPassage>) -> Vec<FoundPassage> {
    let mut chars = 0;
    let mut out = Vec::new();
    for passage in found {
        let n = passage.text.chars().count();
        if out.len() == MOST_PASSAGES || chars + n > MOST_CHARS {
            break;
        }
        chars += n;
        out.push(passage);
    }
    out
}

/// The request, made and checked before anything is sent.
struct Plan {
    provider: Arc<dyn Provider>,
    setup: Setup,
    input: PreparedInput,
    key: CacheKey,
    query: String,
    found: Vec<FoundPassage>,
    /// The results the passages were read from.
    read_from: ReadFrom,
    passages: Passages,
}

/// About how many tokens an answer of a few sentences with their quotations writes.
const ANSWER_TOKENS: f64 = 800.0;

impl Meaning {
    /// Keeps what a search of the project chose to send, forgetting the oldest one kept once
    /// there are [`SEARCHES_KEPT`].
    pub(super) fn keep_passages(&self, project: ProjectId, searched: Searched) {
        let mut projects = lock(&self.searched);
        let kept = projects.entry(project).or_default();
        kept.push_back(searched);
        if kept.len() > SEARCHES_KEPT {
            kept.pop_front();
        }
    }

    /// The search's question and passages and the request that sends them, or why it cannot be
    /// made: a search no longer kept, a model that does not analyse text, or one off this
    /// computer for passages of a document kept on it.
    fn plan(&self, project: ProjectId, ask: &AnswerAsk) -> Result<Plan, MeaningError> {
        let Searched {
            query,
            passages: found,
            ..
        } = lock(&self.searched)
            .get(&project)
            .and_then(|kept| kept.iter().find(|s| s.id == ask.search))
            .filter(|s| !s.passages.is_empty())
            .cloned()
            .ok_or(MeaningError::SearchFirst)?;
        let catalog = self.engine.current_catalog();
        let cannot = || MeaningError::CannotAnswer(ask.model.clone());
        let model = catalog
            .model(&ask.provider, &ask.model)
            .filter(|m| !m.retired && m.does(Task::Analysis))
            .ok_or_else(cannot)?;
        let provider = self.engine.provider(&ask.provider).map_err(|_| cannot())?;
        let takes_text =
            crate::piece::accepted_inputs(provider.as_ref(), Some(model), Task::Analysis)
                .contains(&"text/plain");
        if !takes_text {
            return Err(cannot());
        }
        let read = |f: &FoundPassage| (f.passage.job_id, f.passage.source_id);
        let read_from = ReadFrom::Results(found.iter().map(read).collect());
        self.engine
            .check_kept_text(project, &ask.provider, &read_from)
            .map_err(refused)?;
        let texts: Vec<String> = found.iter().map(|f| f.text.clone()).collect();
        let passages = Passages::new(&texts);
        let numbered = passages.numbered();
        let setup = Setup {
            id: SetupId::new(),
            label: model.name.clone(),
            provider: ask.provider.clone(),
            model: ask.model.clone(),
            prompt: PromptSnapshot {
                preset_id: None,
                preset_name: "Answer from the passages found".into(),
                template: asked::INSTRUCTIONS.into(),
                text: asked::INSTRUCTIONS.into(),
                user_prompt: asked::request(&query),
                schema: Some(asked::schema()),
            },
            options: SetupOptions {
                reasoning: model.tuning(Task::Analysis, None).reasoning,
                ..SetupOptions::default()
            },
            merge: None,
            pages_cap: None,
            windows: None,
        };
        let key = CacheKey::project_answer(&setup, &numbered);
        Ok(Plan {
            provider,
            setup,
            input: PreparedInput {
                piece: PieceRef::Whole,
                mime: "text/plain".into(),
                bytes: numbered.into_bytes().into(),
                file_name: "passages.txt".into(),
            },
            key,
            query,
            found,
            read_from,
            passages,
        })
    }

    /// What asking for an answer would send and cost; refused as asking would be.
    pub fn answer_estimate(
        &self,
        project: ProjectId,
        ask: &AnswerAsk,
    ) -> Result<AnswerEstimate, MeaningError> {
        let plan = self.plan(project, ask)?;
        let offline = plan.provider.reach() == Reach::ThisComputer;
        let cached = self.engine.store.cached_result(&plan.key)?.is_some();
        let mut documents: Vec<DocumentId> = plan.found.iter().map(|f| f.document_id).collect();
        documents.sort();
        documents.dedup();
        let chars: usize = plan.found.iter().map(|f| f.text.chars().count()).sum();
        let usd = (!cached)
            .then(|| {
                let catalog = self.engine.current_catalog();
                let m = catalog.model(&ask.provider, &ask.model)?;
                let (input, output) = (m.pricing.input_per_mtok?, m.pricing.output_per_mtok?);
                let read = (plan.setup.prompt.text.len()
                    + plan.setup.prompt.user_prompt.len()
                    + plan.input.bytes.len()) as f64
                    / 4.0;
                Some((read * input + ANSWER_TOKENS * output) / 1_000_000.0)
            })
            .flatten()
            // Nothing to pay on this computer: an engine inside Kalamu, or a server of the
            // researcher's own given no price (#412). A price typed for one is kept.
            .filter(|usd| !(offline && *usd == 0.0));
        Ok(AnswerEstimate {
            passages: plan.found.len() as u32,
            documents: documents.len() as u32,
            chars: chars as u32,
            usd,
            offline,
            cached,
        })
    }

    /// Writes an answer from the passages the search it names listed, with the model chosen:
    /// taken from the cache when the same question was asked over them before; otherwise
    /// sent once the checks pass, its quotations looked for in the passages, kept and paid for
    /// through the engine's one path for a project's calls. Ends early, with the call left to
    /// finish and its answer kept, when [`Meaning::cancel_answer`] is called meanwhile.
    pub async fn answer(
        self: &Arc<Self>,
        project: ProjectId,
        ask: AnswerAsk,
    ) -> Result<ProjectAnswer, MeaningError> {
        let plan = self.plan(project, &ask)?;
        let Plan {
            provider,
            setup,
            input,
            key,
            query,
            found,
            read_from,
            passages,
        } = plan;
        let placed = passages.clone();
        let call = ProjectCall {
            project,
            read_from,
            provider,
            setup,
            schema: asked::schema(),
            input,
            languages: LanguageChoice::default(),
            key,
            kind: SpendingKind::Answer,
            finish: Some(Box::new(move |output: &mut ProcessOutput| {
                asked::place_all(&mut output.fields, &placed);
                output.text = asked::schema().render(&output.fields);
            })),
            label: "answer from passages",
        };
        let waiting = Waiting::new(&self.answers, &ask.id);
        let done = self
            .engine
            .run_project_call(call, &waiting.stop)
            .await
            .map_err(meaning_error)?;
        let checked = asked::read(&done.stored.output.fields, &passages);
        Ok(shown(
            query,
            &ask,
            &found,
            checked,
            done.cost_usd,
            done.cached,
        ))
    }

    /// Stops waiting for an answer; nothing when it is not waiting. The call goes on, and an
    /// answer that comes is kept, so asking again costs nothing: asked again before it comes,
    /// the same answer waits for that call rather than making another.
    pub fn cancel_answer(&self, id: &str) {
        Waiting::cancel(&self.answers, id);
    }
}

/// A refusal of the engine's before anything is sent, as the search by meaning says it.
pub(super) fn refused(e: EngineError) -> MeaningError {
    match e {
        EngineError::KeptHere {
            project,
            provider,
            document,
        } => MeaningError::KeptHere {
            project,
            provider,
            document,
        },
        EngineError::Consent { provider, name } => MeaningError::Consent { provider, name },
        EngineError::Store(e) => MeaningError::Store(e),
        e => MeaningError::Provider(ProviderError::Other(e.to_string())),
    }
}

/// Why an answer was not written, as the search by meaning says it.
fn meaning_error(e: ProjectCallError) -> MeaningError {
    match e {
        ProjectCallError::Refused(e) => refused(e),
        ProjectCallError::Store(e) => MeaningError::Store(e),
        ProjectCallError::MonthCeiling => MeaningError::MonthCeiling,
        ProjectCallError::MissingKey(p) => MeaningError::MissingKey(p),
        ProjectCallError::NotReady(e) => MeaningError::NotReady(e),
        ProjectCallError::Provider(e) => MeaningError::Provider(e),
    }
}

/// The answer as the researcher reads it: each quotation opening the review on its words.
fn shown(
    query: String,
    ask: &AnswerAsk,
    found: &[FoundPassage],
    checked: CheckedAnswer,
    cost_usd: Option<f64>,
    cached: bool,
) -> ProjectAnswer {
    let sentences = checked
        .sentences
        .into_iter()
        .map(|s| AnswerSentence {
            text: s.text,
            quotes: s
                .quotes
                .into_iter()
                .filter_map(|q| {
                    let passage = found.get(q.passage.checked_sub(1)? as usize)?;
                    Some(AnswerQuote {
                        passage: q.passage,
                        hit: passage.hit_at(q.start, q.end),
                        quote: q.quote,
                    })
                })
                .collect(),
        })
        .collect();
    ProjectAnswer {
        query,
        provider: ask.provider.clone(),
        model: ask.model.clone(),
        passages: found
            .iter()
            .enumerate()
            .map(|(i, f)| AnswerPassage {
                number: i as u32 + 1,
                document_id: f.document_id,
                title: f.title.clone(),
                passage: f.passage.clone(),
                text: f.text.clone(),
            })
            .collect(),
        outcome: checked.outcome,
        answered: checked.answered,
        sentences,
        unchecked: checked.unchecked,
        left_out: checked.left_out,
        cost_usd,
        cached,
    }
}

#[cfg(test)]
pub(crate) mod tests;
