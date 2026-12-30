//! One call a project makes of a model, outside any job (#460): an answer written from the
//! passages a search by meaning found ([`crate::meaning`]), a theme synthesised across
//! interviews or the next interview's brief ([`crate::cross_interview`]). Each says what it
//! sends, under which cache key, and what is done to the answer before it is kept; what every
//! such call goes through is here, once:
//!
//! - refused for a project kept on this computer when the model is not on it, and for a text
//!   read from a document such a project has too ([`Engine::check_kept_text`]);
//! - refused without the researcher's consent to send to the model's provider
//!   ([`Engine::check_consent`]);
//! - taken from the result cache for nothing when the same was asked before;
//! - refused once the month's ceiling is reached. This and the two refusals above are asked
//!   before the first attempt and before each attempt after it;
//! - sent with the provider's key, once the provider is ready for the model;
//! - one call at a time per cache key: the same asked while a call for it runs (twice at once,
//!   or again after a stop) waits for that call and takes its answer from the cache, rather
//!   than paying for a second call;
//! - paced by the provider's gate and tried again as a piece is ([`crate::retry`]), an answer
//!   billed and not kept written to the ledger as refused;
//! - kept in the result cache with the settings its request carried, and written to the
//!   spending ledger with the project.
//!
//! A stop ends the wait only: the call, once sent, runs to its end and its answer is kept and
//! paid for, so asking again costs nothing. No job is made and nothing is recorded before the
//! call; one stopped by a quit is sent again when asked again.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};
use std::time::Instant;

use kalamu_core::{
    AnalysisSchema, ApiKey, CacheKey, LanguageChoice, PreparedInput, ProcessOutput, ProcessRequest,
    ProjectId, Provider, ProviderError, Reach, RequestSetting, Setup, SpendingKind, StopSignal,
    StoreError, StoredResult, Task, Tuning, Usage,
};

use crate::asked::stopped;
use crate::control::lock;
use crate::retry::{Call, Next, Retry, Tried, usual};
use crate::{Engine, EngineError, ReadFrom};

/// The call under way for each cache key, held by every ask of it until the last lets go.
pub(crate) type InFlightCalls = Mutex<HashMap<String, Weak<tokio::sync::Mutex<()>>>>;

/// What is done to an answer before it is kept: its quotations placed, its text rendered.
pub(crate) type Finish = Box<dyn FnOnce(&mut ProcessOutput) + Send + Sync>;

/// One call a project makes: what it sends and where its answer is kept.
pub(crate) struct ProjectCall {
    pub project: ProjectId,
    /// What the text sent was read from.
    pub read_from: ReadFrom,
    pub provider: Arc<dyn Provider>,
    /// The model, prompt and options sent; its provider and model are the call's.
    pub setup: Setup,
    pub schema: AnalysisSchema,
    pub input: PreparedInput,
    pub languages: LanguageChoice,
    pub key: CacheKey,
    /// The ledger's line for the answer kept.
    pub kind: SpendingKind,
    /// Applied to a new answer before it is stored; a cached one is returned as stored.
    pub finish: Option<Finish>,
    /// What the logs call it.
    pub label: &'static str,
}

/// The answer kept under the call's key.
pub(crate) struct ProjectCallDone {
    pub stored: StoredResult,
    /// What the call cost as the researcher reads it: none from the cache, for a model without
    /// a price, or for nothing to pay on this computer.
    pub cost_usd: Option<f64>,
    pub cached: bool,
}

/// Why a project's call gave no answer; each caller says it in its own error.
#[derive(Debug)]
pub(crate) enum ProjectCallError {
    /// Refused for a project kept on this computer or for want of consent, or another refusal
    /// before anything is sent (an unknown provider).
    Refused(EngineError),
    Store(StoreError),
    MonthCeiling,
    MissingKey(String),
    /// The provider is not ready for the model.
    NotReady(ProviderError),
    /// The call failed after its retries, or the wait for it was stopped
    /// ([`ProviderError::Interrupted`]).
    Provider(ProviderError),
}

impl From<StoreError> for ProjectCallError {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}

impl From<ProjectCallError> for EngineError {
    fn from(e: ProjectCallError) -> Self {
        match e {
            ProjectCallError::Refused(e) => e,
            ProjectCallError::Store(e) => EngineError::Store(e),
            ProjectCallError::MonthCeiling => EngineError::MonthCeiling,
            ProjectCallError::MissingKey(p) => EngineError::MissingKey(p),
            ProjectCallError::NotReady(e) | ProjectCallError::Provider(e) => {
                EngineError::NotReady(e)
            }
        }
    }
}

/// How the call ended.
enum Called {
    /// The answer, with the settings its request carried, as provenance records them.
    Answer(Box<ProcessOutput>, Vec<RequestSetting>),
    Stopped,
    Failed(ProviderError),
    /// Not sent again: refused before an attempt after the first.
    Refused(ProjectCallError),
}

impl Engine {
    /// Runs `call` through every check and keeps its answer; returns early with
    /// [`ProviderError::Interrupted`] when `stop` is raised meanwhile, the call left to finish
    /// and its answer kept. A `stop` never raised waits to the end.
    pub(crate) async fn run_project_call(
        &self,
        call: ProjectCall,
        stop: &StopSignal,
    ) -> Result<ProjectCallDone, ProjectCallError> {
        self.may_send(&call)?;
        if let Some(stored) = self.store.cached_result(&call.key)? {
            return Ok(from_cache(stored));
        }
        if self.month_ceiling_blocks(&call.setup.provider, &call.setup.model) {
            return Err(ProjectCallError::MonthCeiling);
        }
        let api_key = if call.provider.needs_key() {
            self.keys
                .key(&call.setup.provider)
                .ok_or_else(|| ProjectCallError::MissingKey(call.setup.provider.to_string()))?
        } else {
            ApiKey::new("")
        };
        call.provider
            .check_ready(&call.setup.model, &call.languages)
            .map_err(ProjectCallError::NotReady)?;

        // The engine itself, for the task that outlives a stopped wait; gone only while the
        // engine is dropped, when nothing more is sent.
        let me = self
            .me
            .upgrade()
            .ok_or(ProjectCallError::Provider(ProviderError::Interrupted))?;
        let flight = self.project_call_flight(&call.key);
        let task = tokio::spawn(async move {
            // The same answer asked while a call for it runs waits for that call, which holds
            // this to its end even when no one waits for it any more.
            let _alone = flight.lock_owned().await;
            // The wait for another call may have been long.
            me.may_send(&call)?;
            if let Some(stored) = me.store.cached_result(&call.key)? {
                return Ok(from_cache(stored));
            }
            if me.month_ceiling_blocks(&call.setup.provider, &call.setup.model) {
                return Err(ProjectCallError::MonthCeiling);
            }
            me.call_and_keep(call, api_key).await
        });
        tokio::select! {
            joined = task => joined
                .map_err(|e| ProjectCallError::Provider(ProviderError::Other(e.to_string())))?,
            () = stopped(stop) => Err(ProjectCallError::Provider(ProviderError::Interrupted)),
        }
    }

    /// Refuses a call whose text is of a project kept on this computer, or was read from a
    /// document one has too, and one the researcher did not agree to send: an answer kept is
    /// not shown for it either.
    fn may_send(&self, call: &ProjectCall) -> Result<(), ProjectCallError> {
        let provider = &call.setup.provider;
        self.check_kept_text(call.project, provider, &call.read_from)
            .and_then(|()| self.check_consent(std::slice::from_ref(provider)))
            .map_err(|e| match e {
                EngineError::Store(e) => ProjectCallError::Store(e),
                e => ProjectCallError::Refused(e),
            })
    }

    /// What one call for the answer under `key` holds while it runs; the same for every ask of
    /// that answer until the last lets go of it.
    fn project_call_flight(&self, key: &CacheKey) -> Arc<tokio::sync::Mutex<()>> {
        let mut calls = lock(&self.project_calls);
        calls.retain(|_, call| call.strong_count() > 0);
        if let Some(call) = calls.get(key.as_str()).and_then(Weak::upgrade) {
            return call;
        }
        let call = Arc::new(tokio::sync::Mutex::new(()));
        calls.insert(key.as_str().to_string(), Arc::downgrade(&call));
        call
    }

    /// The call, then its answer finished, kept and paid for.
    async fn call_and_keep(
        &self,
        mut call: ProjectCall,
        api_key: ApiKey,
    ) -> Result<ProjectCallDone, ProjectCallError> {
        let started = Instant::now();
        let (mut output, sent) = match self.call_project_model(&call, &api_key).await {
            Called::Answer(output, sent) => (*output, sent),
            Called::Stopped => return Err(ProjectCallError::Provider(ProviderError::Interrupted)),
            Called::Failed(e) => return Err(ProjectCallError::Provider(e)),
            Called::Refused(e) => return Err(e),
        };
        if let Some(finish) = call.finish.take() {
            finish(&mut output);
        }
        let (provider, model) = (&call.setup.provider, &call.setup.model);
        // What the request carried, decided by the code that built it, as a job's piece
        // records it: never what the model's settings would have been.
        let stored = self.keep_answer(
            call.key.as_str(),
            (provider, model),
            output,
            sent,
            started.elapsed().as_millis() as u64,
            None,
        )?;
        let (usage, cost) = (&stored.output.usage, stored.cost_usd);
        self.record_project_spending(call.kind, call.project, provider, model, usage, cost)?;
        // Nothing to pay on this computer is not said as a price of nothing, as the estimate
        // says it (#412): an engine inside Kalamu, or a server of the researcher's own there
        // given no price (#418). A price typed for one is kept.
        let here = call.provider.reach() == Reach::ThisComputer;
        let cost_usd = cost
            .filter(|_| !self.inside_kalamu(provider))
            .filter(|usd| !(here && *usd == 0.0));
        Ok(ProjectCallDone {
            stored,
            cost_usd,
            cached: false,
        })
    }

    /// One call, tried again after a rate limit, a passing failure or an answer that breaks
    /// its fields, as the engine tries a piece again ([`crate::retry`]); an answer billed and
    /// not kept is written to the ledger as refused, and an attempt after the first is not
    /// sent once that spending reached the month's ceiling.
    async fn call_project_model(&self, call: &ProjectCall, api_key: &ApiKey) -> Called {
        let setup = &call.setup;
        let tuning = self.tuning(
            Task::Analysis,
            &setup.provider,
            &setup.model,
            setup.options.reasoning.as_deref(),
        );
        // Never raised: the call runs to its end once sent, so its answer is kept.
        let stop = StopSignal::default();
        let gate = self.gate(&setup.provider);
        // A call the researcher waits on counts a refusal for the rate as an attempt
        // ([`crate::retry`]).
        let retry = Retry::new(&self.config);
        let mut sending = Sending {
            engine: self,
            call,
            api_key,
            tuning: &tuning,
            stop: &stop,
        };
        match crate::retry::send(&mut sending, &gate, retry, &stop).await {
            Tried::Answer((output, sent)) => Called::Answer(Box::new(output), sent),
            Tried::Stopped => Called::Stopped,
            Tried::Failed(last) => {
                Called::Failed(last.unwrap_or_else(|| ProviderError::Other("no attempt".into())))
            }
            Tried::Ended(refused) => Called::Refused(refused),
        }
    }

    /// Writes an answer the provider billed and that could not be kept to the ledger.
    fn project_call_refused(&self, call: &ProjectCall, usage: &Usage) {
        let (provider, model) = (&call.setup.provider, &call.setup.model);
        let catalog = self.current_catalog();
        let cost = catalog
            .model(provider, model)
            .and_then(|m| catalog.actual_cost(m, usage));
        if let Err(e) = self.record_project_spending(
            SpendingKind::Refused,
            call.project,
            provider,
            model,
            usage,
            cost,
        ) {
            tracing::warn!(
                error = %e,
                call = call.label,
                "a refused answer could not be written to the ledger"
            );
        }
    }
}

/// A project's call, as [`crate::retry::send`] makes it.
struct Sending<'a> {
    engine: &'a Engine,
    call: &'a ProjectCall,
    api_key: &'a ApiKey,
    tuning: &'a Tuning,
    stop: &'a StopSignal,
}

impl Call for Sending<'_> {
    type Answer = (ProcessOutput, Vec<RequestSetting>);
    type Early = ProjectCallError;

    /// What a refused answer cost counts at once: past the ceiling, nothing more is sent. Nor
    /// once the project is kept on this computer, or consent withdrawn, during the wait.
    fn before_retry(&mut self) -> Option<ProjectCallError> {
        let setup = &self.call.setup;
        if self
            .engine
            .month_ceiling_blocks(&setup.provider, &setup.model)
        {
            return Some(ProjectCallError::MonthCeiling);
        }
        self.engine.may_send(self.call).err()
    }

    async fn attempt(&mut self) -> Result<Result<Self::Answer, ProviderError>, Self::Early> {
        let call = self.call;
        let setup = &call.setup;
        let request = ProcessRequest {
            task: Task::Analysis,
            model: &setup.model,
            prompt: &setup.prompt.text,
            user_prompt: &setup.prompt.user_prompt,
            input: &call.input,
            languages: &call.languages,
            options: &setup.options,
            tuning: self.tuning,
            analysis: Some(&call.schema),
            questions: None,
            stop: self.stop,
        };
        let sent = crate::sent::sent_settings(call.provider.as_ref(), &request);
        let answer = call.provider.process(self.api_key, request).await;
        Ok(answer.map(|output| (output, sent)))
    }

    fn failed(
        &mut self,
        err: ProviderError,
        _in_a_row: u32,
        retry: &mut Retry,
    ) -> Next<Self::Early> {
        if let Some(usage) = err.billed() {
            self.engine.project_call_refused(self.call, usage);
        }
        let next = usual(err, retry);
        if let Next::Wait(delay, e) = &next {
            tracing::info!(?delay, error = %e, call = self.call.label, "project call retried");
        }
        next
    }
}

fn from_cache(stored: StoredResult) -> ProjectCallDone {
    ProjectCallDone {
        stored,
        cost_usd: None,
        cached: true,
    }
}
