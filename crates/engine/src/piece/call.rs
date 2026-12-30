//! A piece's call with its retries ([`Engine::call`]): sent at its provider's pace, its answer
//! checked, a passing failure tried again, and an answer left empty asked again with more
//! thinking.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use kalamu_core::{
    ApiKey, Job, JobHold, PieceState, PieceStatus, PreparedInput, ProcessOutput, ProcessRequest,
    ProgressEvent, Provider, ProviderError, RequestSetting, SetupOptions, Step, StopSignal, Tuning,
};

use super::{Answer, Called, MOST_THOUGHT_ASKED_AGAIN};
use crate::check::AnswerCheck;
use crate::retry::{Call, Next, Retry, Tried};
use crate::{Engine, EngineError};

/// Calls to a provider that could not connect, in a row and across all its calls, after which
/// a job pauses until a request passes again: a network that dropped or a computer just woken
/// fails them all, where one alone may be a hiccup.
pub(crate) const UNREACHABLE_IN_A_ROW: u32 = 3;

impl Engine {
    /// One call with its retries, at the provider's pace ([`crate::gate`]): a refusal for the
    /// rate is waited out with every other call to the provider, without counting as an
    /// attempt, for up to a quarter of an hour; a connection that could not be made is tried
    /// again without counting either, and several in a row across the provider's calls pause
    /// the job ([`crate::held`]); another passing failure is tried again after a growing delay;
    /// a pause or cancel ends any wait. Answers billed but
    /// refused are charged to `state`'s piece, whose attempts are counted. An answer the
    /// caller's `check` refuses (a passage of timed lines that does not give back every line
    /// once) is refused and asked again like any broken answer; one it passes is kept as the
    /// check gives it back.
    ///
    /// An analysis's answer that left every field empty for a long text
    /// ([`crate::check::refuse_empty`]) is asked again with more thinking: the next level the
    /// model has, up to [`MOST_THOUGHT_ASKED_AGAIN`] (GPT-6.2 Sol answered a 5,557-word issue
    /// with nothing four times at `low` and fully at `medium`, in 1.10.0-rc2's test pass). The
    /// answer kept records the level it was sent with, and the piece's failure names the levels
    /// tried.
    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn call(
        &self,
        job: &Job,
        step: Step<'_>,
        provider: &Arc<dyn Provider>,
        api_key: &ApiKey,
        state: &mut PieceState,
        input: &PreparedInput,
        user_prompt: &str,
        options: &SetupOptions,
        spent: &Arc<Mutex<f64>>,
        stop: &StopSignal,
        check: Option<&dyn AnswerCheck>,
    ) -> Result<Called, EngineError> {
        // A model its provider no longer serves is never sent anything: a comparison copies it
        // for the answers the cache keeps, and a piece whose answer is no longer there fails,
        // saying why, rather than ask a model that is gone.
        if let Some(gone) = self.retired(step.provider, step.model) {
            return Ok(Called::Failed(Some(gone)));
        }
        // Sent nothing its start did not ask about: paused instead.
        if !self.agreed_to_send(job.id, step.provider, stop)? {
            return Ok(Called::Interrupted);
        }
        // The check's fields, when it asks for its own, replace the set-up's.
        let check_schema = check.and_then(|c| c.schema());
        let analysis = check_schema.as_ref().or(step.prompt.schema.as_ref());
        let check_request;
        let user_prompt = match check.and_then(|c| c.request()) {
            Some(added) => {
                check_request = format!("{user_prompt}\n\n{added}");
                check_request.as_str()
            }
            None => user_prompt,
        };
        // The provider's pace, shared with every other call to it.
        let gate = self.gate(step.provider);
        // A refusal for the rate and a connection that could not be made do not count as
        // attempts, being waited out rather than tried again.
        let retry = Retry::new(&self.config).patient().spread(state.index);
        let started = Instant::now();
        let mut call = PieceCall {
            engine: self,
            job,
            step,
            provider,
            api_key,
            state,
            input,
            user_prompt,
            options,
            spent,
            stop,
            check,
            analysis,
            tuning: self.tuning_of(job.task, step.provider, step.model, options),
            more: Vec::new(),
            empty: false,
        };
        let mut last_error = match crate::retry::send(&mut call, &gate, retry, stop).await {
            Tried::Answer((output, sent)) => {
                return Ok(Called::Answer(Box::new(Answer {
                    output,
                    sent,
                    duration_ms: started.elapsed().as_millis() as u64,
                })));
            }
            Tried::Stopped => return Ok(Called::Interrupted),
            Tried::Ended(early) => return early,
            Tried::Failed(last) => last,
        };
        // Whether the last answer left every field empty, and the levels asked again at.
        let (last_empty, more) = (call.empty, call.more);
        // Left empty even with more thinking: the failure says which levels were tried.
        if last_empty
            && !more.is_empty()
            && let Some(ProviderError::InvalidAnswer { usage, .. }) = &last_error
        {
            let words = crate::check::words_of(input).unwrap_or_default();
            last_error = Some(ProviderError::InvalidAnswer {
                reason: kalamu_core::structured::empty_reason(words, &more),
                usage: usage.clone(),
            });
        }
        Ok(Called::Failed(last_error))
    }

    /// The level an answer left empty is asked again at: the next one the model has above
    /// `level`, up to [`MOST_THOUGHT_ASKED_AGAIN`]; none for a model that does not reason, one
    /// the catalogue lacks, or one already there.
    fn more_thought(&self, step: Step<'_>, level: Option<&str>) -> Option<String> {
        let catalog = self.current_catalog();
        catalog
            .model(step.provider, step.model)?
            .reasoning
            .as_ref()?
            .above(level?, MOST_THOUGHT_ASKED_AGAIN)
            .map(str::to_string)
    }
}

/// A piece's call, as [`crate::retry::send`] makes it.
struct PieceCall<'a> {
    engine: &'a Engine,
    job: &'a Job,
    step: Step<'a>,
    provider: &'a Arc<dyn Provider>,
    api_key: &'a ApiKey,
    /// The piece, whose attempts are counted and which answers billed but refused are charged
    /// to.
    state: &'a mut PieceState,
    input: &'a PreparedInput,
    user_prompt: &'a str,
    options: &'a SetupOptions,
    spent: &'a Arc<Mutex<f64>>,
    stop: &'a StopSignal,
    check: Option<&'a dyn AnswerCheck>,
    /// The fields asked for: the check's, when it asks for its own, else the set-up's.
    analysis: Option<&'a kalamu_core::AnalysisSchema>,
    /// What shapes the request, its level of thinking raised after an answer left empty.
    tuning: Tuning,
    /// The higher levels asked again at, in order, after answers left every field empty.
    more: Vec<String>,
    /// Whether the last attempt's answer left every field empty.
    empty: bool,
}

impl Call for PieceCall<'_> {
    type Answer = (ProcessOutput, Vec<RequestSetting>);
    type Early = Result<Called, EngineError>;

    /// Before a retry, check whether what the failed attempt billed reached a spending ceiling
    /// so retries cannot spend past it.
    fn before_retry(&mut self) -> Option<Self::Early> {
        let (engine, job, step) = (self.engine, self.job, self.step);
        if let Ok(Some(limits)) = engine.store.job_limits(job.id)
            && engine.hold_if_over(job.id, &limits, self.spent, self.stop)
        {
            return Some(Ok(Called::Interrupted));
        }
        if engine.month_ceiling_blocks(step.provider, step.model) {
            return Some(Ok(Called::OverCeiling));
        }
        None
    }

    async fn attempt(&mut self) -> Result<Result<Self::Answer, ProviderError>, Self::Early> {
        let (engine, job, step, options, input, check, analysis) = (
            self.engine,
            self.job,
            self.step,
            self.options,
            self.input,
            self.check,
            self.analysis,
        );
        self.state.attempts += 1;
        let request = ProcessRequest {
            task: job.task,
            model: step.model,
            prompt: &step.prompt.text,
            user_prompt: self.user_prompt,
            input,
            languages: &job.settings.languages,
            options,
            tuning: &self.tuning,
            analysis,
            questions: crate::check::questions_of(job.task, options),
            stop: self.stop,
        };
        let mut empty = false;
        let on_preview = {
            let events = engine.events.clone();
            let job_id = self.state.job_id;
            let setup_id = self.state.setup_id;
            let source_id = self.state.source_id;
            let index = self.state.index;
            let piece = self.state.piece.clone();
            Arc::new(move |preview: String| {
                let _ = events.send(ProgressEvent::PieceUpdated {
                    job_id,
                    setup_id,
                    source_id,
                    index,
                    piece: piece.clone(),
                    status: PieceStatus::Running,
                    error: None,
                    preview: Some(preview),
                });
            })
        };
        let answer = self
            .provider
            .process_with_progress(self.api_key, request, Some(on_preview))
            .await
            .and_then(|output| {
                // Before the caller's check too: a cited analysis's check passes an answer
                // with no quotations at all, which is exactly the empty answer refused here.
                let kept = crate::check::refuse_empty(
                    job.task,
                    analysis,
                    Some(input),
                    || {
                        let source = job.sources.iter().find(|s| s.id == self.state.source_id);
                        engine.text_before(job, source).of(&self.state.piece)
                    },
                    output,
                );
                empty = kept.is_err();
                // A quick decision's answer is kept only when it answers its questions.
                let kept =
                    kept.and_then(|output| crate::check::fits_questions(job.task, options, output));
                match check {
                    Some(check) => kept.and_then(|output| crate::check::checked(check, output)),
                    None => kept,
                }
            });
        self.empty = empty;
        if let Err(err) = &answer
            && let Err(e) = engine.charge(self.state, step.provider, step.model, err, self.spent)
        {
            return Err(Err(e));
        }
        Ok(answer.map(|output| {
            let mut sent = crate::sent::sent_settings(self.provider.as_ref(), &request);
            sent.extend(check.map(|c| c.settings()).unwrap_or_default());
            (output, sent)
        }))
    }

    fn failed(
        &mut self,
        err: ProviderError,
        in_a_row: u32,
        retry: &mut Retry,
    ) -> Next<Self::Early> {
        let (engine, job, step) = (self.engine, self.job, self.step);
        if err.is_fatal_for_job() {
            return Next::End(Ok(Called::Fatal(err)));
        }
        // The request never left. Several in a row, across every call to the provider, and the
        // job pauses until one passes again; the piece waits pending, its attempts untouched.
        if matches!(err, ProviderError::Unreachable(_)) {
            if in_a_row >= UNREACHABLE_IN_A_ROW {
                let hold = JobHold::Unreachable {
                    provider: step.provider.clone(),
                };
                if engine.hold_job(job.id, hold, self.stop) {
                    return Next::End(Ok(Called::Interrupted));
                }
                // Not a job's run (a passage asked from the review): it fails, saying why.
                return Next::GiveUp(err);
            }
            // Past the connections a piece waits out, counted as any passing failure.
            let Some(delay) = retry.not_connected().or_else(|| retry.after(&err)) else {
                return Next::GiveUp(err);
            };
            tracing::info!(piece = self.state.index, ?delay, error = %err, "not connected");
            return Next::Wait(delay, err);
        }
        // A refusal for the rate is waited out at the gate, which holds every call to the
        // provider, for as long as the provider asks, up to a quarter of an hour in all for
        // this piece; another passing failure after a growing delay.
        let Some(delay) = retry.after(&err) else {
            return Next::GiveUp(err);
        };
        tracing::info!(piece = self.state.index, ?delay, error = %err, "retrying");
        // The same request would leave every field empty again: more thinking.
        if self.empty
            && let Some(level) = engine.more_thought(step, self.tuning.reasoning.as_deref())
        {
            tracing::info!(piece = self.state.index, %level, "asking again with more thinking");
            self.tuning.reasoning = Some(level.clone());
            self.more.push(level);
        }
        Next::Wait(delay, err)
    }
}
