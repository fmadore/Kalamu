//! One call a project makes of a model, outside any job (#460): an answer written from the
//! passages a search by meaning found ([`crate::meaning`]), a theme synthesised across
//! interviews or the next interview's brief ([`crate::cross_interview`]). Each says what it
//! sends, under which cache key, and what is done to the answer before it is kept; what every
//! such call goes through is here, once, on top of what every call outside a job shares
//! ([`crate::single`]):
//!
//! - refused for a project kept on this computer when the model is not on it, and for a text
//!   read from a document such a project has too ([`Engine::check_kept_text`]);
//! - refused without the researcher's consent to send to the model's provider
//!   ([`Engine::check_consent`]);
//! - taken from the result cache for nothing when the same was asked before;
//! - refused once the month's ceiling is reached. This and the two refusals above are asked
//!   again before each attempt, once the provider's gate lets it through: the wait may have been
//!   long;
//! - sent with the provider's key, once the provider is ready for the model;
//! - paced by the provider's gate and tried again as a piece is ([`crate::retry`]), an answer
//!   billed and not kept written to the ledger as refused;
//! - kept in the result cache with the settings its request carried and where it was read, and
//!   written to the spending ledger with the project.
//!
//! A stop ends the wait: a call already sent runs to its end and its answer is kept and paid for,
//! so asking again costs nothing; one not sent yet is not sent. No job is made and nothing is
//! recorded before the call.

use std::sync::Arc;
use std::time::Instant;

use kalamu_core::{
    AnalysisSchema, ApiKey, CacheKey, LanguageChoice, ModelIdentity, PreparedInput, ProcessOutput,
    ProcessRequest, ProjectId, Provider, ProviderError, Reach, RequestSetting, Setup, SpendingKind,
    StopSignal, StoreError, StoredResult, Task, Tuning, Usage,
};

use crate::asked::stopped;
use crate::piece::Answer;
use crate::retry::{Call, Next, Retry, Tried, usual};
use crate::served::AskedOf;
use crate::single::AskEstimate;
use crate::{Engine, EngineError, ReadFrom};

/// What is done to an answer before it is kept: its quotations placed, its text rendered.
pub(crate) type Finish = Box<dyn FnOnce(&mut ProcessOutput) + Send + Sync>;

/// Why an answer is refused, for one that says nothing its reader could use: billed, not kept,
/// and asked again as any broken answer is.
pub(crate) type Refuse = fn(&ProcessOutput) -> Option<&'static str>;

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
    /// Looks at a new answer, and at one the cache holds, which is then not served.
    pub refuse: Option<Refuse>,
    /// Applied to a new answer before it is stored; a cached one is returned as stored.
    pub finish: Option<Finish>,
    /// What the logs call it.
    pub label: &'static str,
}

impl ProjectCall {
    fn asked_of(&self) -> AskedOf<'_> {
        AskedOf::setup(Task::Analysis, &self.setup).refusing(self.refuse)
    }

    /// A new answer, unless the call refuses it.
    fn passed(&self, output: ProcessOutput) -> Result<ProcessOutput, ProviderError> {
        match self.refuse.and_then(|refuse| refuse(&output)) {
            Some(reason) => Err(ProviderError::InvalidAnswer {
                reason: reason.to_string(),
                usage: output.usage,
            }),
            None => Ok(output),
        }
    }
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

const INTERRUPTED: ProjectCallError = ProjectCallError::Provider(ProviderError::Interrupted);

impl Engine {
    /// What `call` would cost with an answer of about `tokens`; its provider is asked nothing.
    pub(crate) fn project_call_costs(
        &self,
        call: &ProjectCall,
        tokens: f64,
    ) -> Result<AskEstimate, EngineError> {
        let setup = &call.setup;
        let cached = self.would_serve(call.asked_of(), &call.key)?;
        self.asking_costs(&setup.provider, cached, |catalog| {
            let pricing = &catalog.model(&setup.provider, &setup.model)?.pricing;
            let (input, output) = (pricing.input_per_mtok?, pricing.output_per_mtok?);
            let prompt = &setup.prompt;
            let read = prompt.text.len() + prompt.user_prompt.len() + call.input.bytes.len();
            Some((read as f64 / 4.0 * input + tokens * output) / 1_000_000.0)
        })
    }

    /// Runs `call` through every check and keeps its answer; returns early with
    /// [`ProviderError::Interrupted`] when `stop` is raised meanwhile, the call left to finish
    /// and its answer kept. A `stop` never raised waits to the end.
    pub(crate) async fn run_project_call(
        &self,
        call: ProjectCall,
        stop: &StopSignal,
    ) -> Result<ProjectCallDone, ProjectCallError> {
        // The engine itself, for the task that outlives a stopped wait; gone only while the
        // engine is dropped, when nothing more is sent.
        let me = self.me.upgrade().ok_or(INTERRUPTED)?;
        // The call's own signal: a pause once the researcher stops waiting, which leaves what
        // was sent to finish, and a stop at once when Kalamu quits.
        let sending = StopSignal::default();
        let task = {
            let (under_way, stop) = (self.under_way(&sending), sending.clone());
            tokio::spawn(async move {
                let _under_way = under_way;
                // The same answer asked while a call for it runs waits for that call, which
                // holds this to its end even when no one waits for it any more.
                let _alone = me.one_at_a_time(&call.key).lock_owned().await;
                me.answer_call(call, &stop).await
            })
        };
        tokio::select! {
            joined = task => joined
                .map_err(|e| ProjectCallError::Provider(ProviderError::Other(e.to_string())))?,
            () = stopped(stop) => {
                sending.finish_in_flight();
                Err(INTERRUPTED)
            }
        }
    }

    /// The answer kept, when it would be served by the model as it is now; else the model's,
    /// asked once every check has passed.
    async fn answer_call(
        &self,
        call: ProjectCall,
        stop: &StopSignal,
    ) -> Result<ProjectCallDone, ProjectCallError> {
        // Stopped while another call for the same answer ran: nothing is sent.
        if stop.is_stopped() {
            return Err(INTERRUPTED);
        }
        self.may_send(&call)?;
        let setup = &call.setup;
        let identity = self.identity_now(&setup.provider, &setup.model).await;
        let digest = identity.as_ref().and_then(|i| i.digest.as_deref());
        let (key, kept) = self.served(call.asked_of(), &call.key, digest)?;
        if let Some(stored) = kept {
            return Ok(ProjectCallDone {
                stored,
                cost_usd: None,
                cached: true,
            });
        }
        if self.month_ceiling_blocks(&setup.provider, &setup.model) {
            return Err(ProjectCallError::MonthCeiling);
        }
        let api_key = self.key_for(&setup.provider).map_err(|e| match e {
            EngineError::MissingKey(provider) => ProjectCallError::MissingKey(provider),
            e => ProjectCallError::Refused(e),
        })?;
        call.provider
            .check_ready(&setup.model, &call.languages)
            .map_err(ProjectCallError::NotReady)?;
        self.call_and_keep(call, &key, identity, &api_key, stop)
            .await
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

    /// The call, then its answer finished, kept under `key` and paid for.
    async fn call_and_keep(
        &self,
        mut call: ProjectCall,
        key: &CacheKey,
        identity: Option<ModelIdentity>,
        api_key: &ApiKey,
        stop: &StopSignal,
    ) -> Result<ProjectCallDone, ProjectCallError> {
        let started = Instant::now();
        let (mut output, sent) = self.call_project_model(&call, api_key, stop).await?;
        if let Some(finish) = call.finish.take() {
            finish(&mut output);
        }
        let (provider, model) = (&call.setup.provider, &call.setup.model);
        let answer = Answer {
            output,
            sent,
            duration_ms: started.elapsed().as_millis() as u64,
        };
        let read_on = self.read_now(&call.setup, identity);
        let stored = self.keep_answer(key.as_str(), (provider, model), answer, read_on)?;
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
    /// its fields, as the engine tries a piece again ([`crate::retry`]): the answer, with the
    /// settings its request carried, decided by the code that built it.
    async fn call_project_model(
        &self,
        call: &ProjectCall,
        api_key: &ApiKey,
        stop: &StopSignal,
    ) -> Result<(ProcessOutput, Vec<RequestSetting>), ProjectCallError> {
        let setup = &call.setup;
        let tuning = self.tuning(
            Task::Analysis,
            &setup.provider,
            &setup.model,
            setup.options.reasoning.as_deref(),
        );
        let gate = self.gate(&setup.provider);
        // A call the researcher waits on counts a refusal for the rate as an attempt
        // ([`crate::retry`]).
        let retry = Retry::new(&self.config);
        let mut sending = Sending {
            engine: self,
            call,
            api_key,
            tuning: &tuning,
            stop: &stop.in_flight(),
        };
        match crate::retry::send(&mut sending, &gate, retry, stop).await {
            Tried::Answer(answer) => Ok(answer),
            Tried::Stopped => Err(INTERRUPTED),
            Tried::Failed(last) => {
                Err(ProjectCallError::Provider(last.unwrap_or_else(|| {
                    ProviderError::Other("no attempt".into())
                })))
            }
            Tried::Ended(refused) => Err(refused),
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
    /// Raised only by a stop at once.
    stop: &'a StopSignal,
}

impl Call for Sending<'_> {
    type Answer = (ProcessOutput, Vec<RequestSetting>);
    type Early = ProjectCallError;

    /// Asked of each attempt, the first one too: since the call was checked, the project may be
    /// kept on this computer, consent withdrawn, or the month's ceiling reached, by a refused
    /// answer of this very call among others.
    async fn attempt(&mut self) -> Result<Result<Self::Answer, ProviderError>, Self::Early> {
        let call = self.call;
        let setup = &call.setup;
        self.engine.may_send(call)?;
        if self
            .engine
            .month_ceiling_blocks(&setup.provider, &setup.model)
        {
            return Err(ProjectCallError::MonthCeiling);
        }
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
        Ok(answer
            .and_then(|output| call.passed(output))
            .map(|output| (output, sent)))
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
