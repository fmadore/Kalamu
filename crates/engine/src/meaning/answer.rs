//! An answer written from a project's passages (#323): the question just searched by meaning,
//! sent with the passages that search listed (the closest first, at most
//! [`MOST_PASSAGES`](kalamu_core::project_answer::MOST_PASSAGES) and
//! [`MOST_CHARS`](kalamu_core::project_answer::MOST_CHARS) characters) to a model the researcher
//! chooses, through the engine: refused for a project kept on this computer when the model is
//! not on it, refused once the month's ceiling is reached, retried as a piece is, its answer's
//! quotations looked for in the passages before it is kept ([`kalamu_core::project_answer`]),
//! kept in the result cache under a key of its own so the same question over the same passages
//! is answered once, and written to the spending ledger with the project.
//!
//! The passages are those the engine's last search of the project chose, kept in memory, never
//! text the interface sends. No job is made: the answer belongs to the project, and nothing
//! is recorded before the call; one stopped by a quit is sent again when asked again, as the
//! search's own question is.

use std::sync::Arc;
use std::time::Instant;

use kalamu_core::project_answer::{
    self as asked, AnswerOutcome, CheckedAnswer, MOST_CHARS, MOST_PASSAGES, Passages,
};
use kalamu_core::{
    ApiKey, CacheKey, DocumentId, LanguageChoice, PieceRef, PreparedInput, ProcessOutput,
    ProcessRequest, ProjectId, PromptSnapshot, Provider, ProviderError, ProviderId, Reach,
    RequestSetting, Setup, SetupId, SetupOptions, SpendingKind, StopSignal, StoredResult, Task,
    Timestamp, Usage,
};
use kalamu_search::{FoundPassage, Hit, MeaningPassage};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Meaning, MeaningError};
use crate::asked::{Waiting, stopped};
use crate::control::lock;
use crate::gate::Told;
use crate::retry::{Retry, wait_unless_stopped};

/// An answer the researcher asks for: the question searched, and the model that writes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AnswerAsk {
    /// Chosen by the interface, to stop waiting for it.
    pub id: String,
    /// The question, as it was searched.
    pub query: String,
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

/// What a project's last search by meaning chose to send, kept until the next.
pub(super) struct Searched {
    pub(super) query: String,
    pub(super) passages: Vec<FoundPassage>,
}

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
    found: Vec<FoundPassage>,
    passages: Passages,
}

/// How the call ended.
enum Called {
    /// The answer, with the settings its request carried, as provenance records them.
    Answer(ProcessOutput, Vec<RequestSetting>),
    Stopped,
    Failed(ProviderError),
    /// The month's ceiling reached before an attempt after the first.
    Ceiling,
}

/// About how many tokens an answer of a few sentences with their quotations writes.
const ANSWER_TOKENS: f64 = 800.0;

impl Meaning {
    /// The question's passages and the request that sends them, or why it cannot be made: no
    /// search of this question kept, or a model that does not analyse text.
    fn plan(&self, project: ProjectId, ask: &AnswerAsk) -> Result<Plan, MeaningError> {
        let query = ask.query.trim();
        let found = lock(&self.searched)
            .get(&project)
            .filter(|s| s.query == query && !s.passages.is_empty())
            .map(|s| s.passages.clone())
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
                user_prompt: asked::request(query),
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
                bytes: numbered.into_bytes(),
                file_name: "passages.txt".into(),
            },
            key,
            found,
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

    /// Writes an answer from the passages the project's last search of this question listed,
    /// with the model chosen: taken from the cache when the same was asked before; otherwise
    /// sent once the checks pass, its quotations looked for in the passages, kept and paid for.
    /// Ends early, with the call left to finish and its answer kept, when
    /// [`Meaning::cancel_answer`] is called meanwhile.
    pub async fn answer(
        self: &Arc<Self>,
        project: ProjectId,
        ask: AnswerAsk,
    ) -> Result<ProjectAnswer, MeaningError> {
        let plan = self.plan(project, &ask)?;
        // A project kept on this computer sends none of its passages elsewhere.
        if plan.provider.reach() != Reach::ThisComputer
            && let Some(kept) = self.engine.kept_project(project)?
        {
            let catalog = self.engine.current_catalog();
            return Err(MeaningError::KeptHere {
                project: kept.name,
                provider: catalog
                    .provider(&ask.provider)
                    .map_or_else(|| ask.provider.to_string(), |p| p.name.clone()),
            });
        }
        if let Some(stored) = self.engine.store.cached_result(&plan.key)? {
            let checked = asked::read(&stored.output.fields, &plan.passages);
            return Ok(shown(&ask, &plan.found, checked, None, true));
        }
        if self.engine.month_ceiling_blocks(&ask.provider, &ask.model) {
            return Err(MeaningError::MonthCeiling);
        }
        let api_key = if plan.provider.needs_key() {
            self.engine
                .keys
                .key(&ask.provider)
                .ok_or_else(|| MeaningError::MissingKey(ask.provider.to_string()))?
        } else {
            ApiKey::new("")
        };
        plan.provider
            .check_ready(&ask.model, &LanguageChoice::default())
            .map_err(MeaningError::NotReady)?;

        let waiting = Waiting::new(&self.answers, &ask.id);
        let me = self.clone();
        let flight = self.answer_call(&plan.key);
        let call = {
            let ask = ask.clone();
            tokio::spawn(async move {
                // The same answer asked while a call for it runs waits for that call, which
                // holds this to its end even when no one waits for it any more.
                let _alone = flight.lock_owned().await;
                if let Some(stored) = me.engine.store.cached_result(&plan.key)? {
                    let checked = asked::read(&stored.output.fields, &plan.passages);
                    return Ok(shown(&ask, &plan.found, checked, None, true));
                }
                if me.engine.month_ceiling_blocks(&ask.provider, &ask.model) {
                    return Err(MeaningError::MonthCeiling);
                }
                me.call_and_keep(project, &ask, plan, api_key).await
            })
        };
        tokio::select! {
            joined = call => joined
                .map_err(|e| MeaningError::Provider(ProviderError::Other(e.to_string())))?,
            () = stopped(&waiting.stop) => Err(MeaningError::Provider(ProviderError::Interrupted)),
        }
    }

    /// Stops waiting for an answer; nothing when it is not waiting. The call goes on, and an
    /// answer that comes is kept, so asking again costs nothing: asked again before it comes,
    /// the same answer waits for that call rather than making another.
    pub fn cancel_answer(&self, id: &str) {
        Waiting::cancel(&self.answers, id);
    }

    /// What one call for the answer under `key` holds while it runs; the same for every ask of
    /// that answer until the last lets go of it.
    fn answer_call(&self, key: &CacheKey) -> Arc<tokio::sync::Mutex<()>> {
        let mut calls = lock(&self.answer_calls);
        calls.retain(|_, call| call.strong_count() > 0);
        if let Some(call) = calls.get(&key.0).and_then(std::sync::Weak::upgrade) {
            return call;
        }
        let call = Arc::new(tokio::sync::Mutex::new(()));
        calls.insert(key.0.clone(), Arc::downgrade(&call));
        call
    }

    /// The call, then its answer checked, kept and paid for.
    async fn call_and_keep(
        &self,
        project: ProjectId,
        ask: &AnswerAsk,
        plan: Plan,
        api_key: ApiKey,
    ) -> Result<ProjectAnswer, MeaningError> {
        let started = Instant::now();
        let (mut output, sent) = match self.call_answer(project, &plan, &api_key).await {
            Called::Answer(output, sent) => (output, sent),
            Called::Stopped => return Err(MeaningError::Provider(ProviderError::Interrupted)),
            Called::Failed(e) => return Err(MeaningError::Provider(e)),
            Called::Ceiling => return Err(MeaningError::MonthCeiling),
        };
        asked::place_all(&mut output.fields, &plan.passages);
        let schema = asked::schema();
        output.text = schema.render(&output.fields);
        let checked = asked::read(&output.fields, &plan.passages);
        let catalog = self.engine.current_catalog();
        let cost = catalog
            .model(&ask.provider, &ask.model)
            .and_then(|m| catalog.actual_cost(m, &output.usage));
        let usage = output.usage.clone();
        self.engine.store.put_result(&StoredResult {
            cache_key: plan.key.0.clone(),
            provider: ask.provider.clone(),
            model: ask.model.clone(),
            output,
            // What the request carried, decided by the code that built it, as a job's piece
            // records it: never what the model's settings would have been.
            request: sent,
            cost_usd: cost,
            duration_ms: started.elapsed().as_millis() as u64,
            created_at: Timestamp::now(),
            read_on: None,
        })?;
        self.engine.record_project_spending(
            SpendingKind::Answer,
            project,
            &ask.provider,
            &ask.model,
            &usage,
            cost,
        )?;
        // Nothing to pay on this computer is not said as a price of nothing, as the estimate
        // says it (#412): an engine inside Kalamu, or a server of the researcher's own there
        // given no price (#418). A price typed for one is kept.
        let here = plan.provider.reach() == Reach::ThisComputer;
        let cost = cost
            .filter(|_| !self.engine.inside_kalamu(&ask.provider))
            .filter(|usd| !(here && *usd == 0.0));
        Ok(shown(ask, &plan.found, checked, cost, false))
    }

    fn tuning(&self, plan: &Plan) -> kalamu_core::Tuning {
        self.engine.tuning(
            Task::Analysis,
            &plan.setup.provider,
            &plan.setup.model,
            plan.setup.options.reasoning.as_deref(),
        )
    }

    /// One call, tried again after a rate limit, a passing failure or an answer that breaks
    /// its fields, as the engine tries a piece again ([`crate::retry`]); an answer billed and not kept is written
    /// to the ledger as refused, and an attempt after the first is not sent once that spending
    /// reached the month's ceiling.
    async fn call_answer(&self, project: ProjectId, plan: &Plan, api_key: &ApiKey) -> Called {
        let tuning = self.tuning(plan);
        let schema = asked::schema();
        let languages = LanguageChoice::default();
        // Never raised: the call runs to its end once sent, so its answer is kept.
        let stop = StopSignal::default();
        let gate = self.engine.gate(&plan.setup.provider);
        let mut last = ProviderError::Other("no attempt".into());
        let mut retry = Retry::new(&self.engine.config);
        let mut first = true;
        while retry.may_send() {
            if gate.ready(&stop).await {
                return Called::Stopped;
            }
            // What a refused answer cost counts at once: past the ceiling, nothing more is sent.
            if !std::mem::take(&mut first)
                && self
                    .engine
                    .month_ceiling_blocks(&plan.setup.provider, &plan.setup.model)
            {
                return Called::Ceiling;
            }
            let request = ProcessRequest {
                task: Task::Analysis,
                model: &plan.setup.model,
                prompt: &plan.setup.prompt.text,
                user_prompt: &plan.setup.prompt.user_prompt,
                input: &plan.input,
                languages: &languages,
                options: &plan.setup.options,
                tuning: &tuning,
                analysis: Some(&schema),
                stop: &stop,
            };
            let sent = plan.provider.sent_settings(&request, false);
            let answer = plan.provider.process(api_key, request).await;
            gate.tell(match &answer {
                Ok(_) => Told::Passed,
                Err(e) => Told::Failed(e),
            });
            match answer {
                Ok(output) => return Called::Answer(output, sent),
                Err(ProviderError::Interrupted) => return Called::Stopped,
                Err(e) => {
                    if let Some(usage) = e.billed() {
                        self.refused(project, plan, usage);
                    }
                    let Some(delay) = retry.after(&e) else {
                        return Called::Failed(e);
                    };
                    tracing::info!(?delay, error = %e, "answer from passages retried");
                    last = e;
                    if wait_unless_stopped(delay, &stop).await {
                        return Called::Stopped;
                    }
                }
            }
        }
        Called::Failed(last)
    }

    /// Writes an answer the provider billed and that could not be kept to the ledger.
    fn refused(&self, project: ProjectId, plan: &Plan, usage: &Usage) {
        let catalog = self.engine.current_catalog();
        let cost = catalog
            .model(&plan.setup.provider, &plan.setup.model)
            .and_then(|m| catalog.actual_cost(m, usage));
        if let Err(e) = self.engine.record_project_spending(
            SpendingKind::Refused,
            project,
            &plan.setup.provider,
            &plan.setup.model,
            usage,
            cost,
        ) {
            tracing::warn!(error = %e, "a refused answer could not be written to the ledger");
        }
    }
}

/// The answer as the researcher reads it: each quotation opening the review on its words.
fn shown(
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
        query: ask.query.trim().to_string(),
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
