//! A piece's call with its retries ([`Engine::call`]): sent at its provider's pace, its answer
//! checked, a passing failure tried again, and an answer left empty asked again with more
//! thinking.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use kalamu_core::{
    ApiKey, Job, JobHold, PieceState, PieceStatus, PreparedInput, ProcessRequest, ProgressEvent,
    Provider, ProviderError, SetupOptions, Step, StopSignal,
};

use super::{Called, MOST_THOUGHT_ASKED_AGAIN};
use crate::check::AnswerCheck;
use crate::gate::Told;
use crate::retry::{Retry, wait_unless_stopped};
use crate::{Engine, EngineError};

/// Calls to a provider that could not connect, in a row and across all its calls, after which
/// a job pauses until a request passes again: a network that dropped or a computer just woken
/// fails them all, where one alone may be a hiccup.
const UNREACHABLE_IN_A_ROW: u32 = 3;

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
        let mut tuning = self.tuning_of(job.task, step.provider, step.model, options);
        // The higher levels asked again at, in order, after answers left every field empty.
        let mut more: Vec<String> = Vec::new();
        let mut last_empty = false;
        let started = Instant::now();
        let mut last_error: Option<ProviderError> = None;
        // The provider's pace, shared with every other call to it.
        let gate = self.gate(step.provider);
        // A refusal for the rate and a connection that could not be made do not count as
        // attempts, being waited out rather than tried again.
        let mut retry = Retry::new(&self.config).patient().spread(state.index);
        let mut first_attempt = true;
        while retry.may_send() {
            // Paused or cancelled while it waited its turn: nothing sent.
            if gate.ready(stop).await {
                return Ok(Called::Interrupted);
            }
            // Before a retry, check whether what the failed attempt billed reached a spending
            // ceiling so retries cannot spend past it.
            if !std::mem::take(&mut first_attempt) {
                if let Ok(Some(limits)) = self.store.job_limits(job.id)
                    && self.hold_if_over(job.id, &limits, spent, stop)
                {
                    return Ok(Called::Interrupted);
                }
                if self.month_ceiling_blocks(step.provider, step.model) {
                    return Ok(Called::OverCeiling);
                }
            }
            state.attempts += 1;
            let request = ProcessRequest {
                task: job.task,
                model: step.model,
                prompt: &step.prompt.text,
                user_prompt,
                input,
                languages: &job.settings.languages,
                options,
                tuning: &tuning,
                analysis,
                questions: crate::check::questions_of(job.task, options),
                stop,
            };
            let mut sent = provider.sent_settings(&request, false);
            sent.extend(check.map(|c| c.settings()).unwrap_or_default());
            let mut empty = false;
            let on_preview = {
                let events = self.events.clone();
                let job_id = state.job_id;
                let setup_id = state.setup_id;
                let source_id = state.source_id;
                let index = state.index;
                let piece = state.piece.clone();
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
            let answer = provider
                .process_with_progress(api_key, request, Some(on_preview))
                .await
                .and_then(|output| {
                    // Before the caller's check too: a cited analysis's check passes an answer
                    // with no quotations at all, which is exactly the empty answer refused here.
                    let kept = crate::check::refuse_empty(job.task, analysis, Some(input), output);
                    empty = kept.is_err();
                    // A quick decision's answer is kept only when it answers its questions.
                    let kept = kept
                        .and_then(|output| crate::check::fits_questions(job.task, options, output));
                    match check {
                        Some(check) => kept.and_then(|output| crate::check::checked(check, output)),
                        None => kept,
                    }
                });
            last_empty = empty;
            if let Err(err) = &answer {
                self.charge(state, step.provider, step.model, err, spent)?;
            }
            let in_a_row = gate.tell(match &answer {
                Ok(_) => Told::Passed,
                Err(err) => Told::Failed(err),
            });
            match answer {
                Ok(output) => {
                    return Ok(Called::Answer {
                        output: Box::new(output),
                        sent,
                        duration_ms: started.elapsed().as_millis() as u64,
                    });
                }
                Err(ProviderError::Interrupted) => return Ok(Called::Interrupted),
                Err(err) if err.is_fatal_for_job() => return Ok(Called::Fatal(err)),
                // The request never left. Several in a row, across every call to the provider,
                // and the job pauses until one passes again; the piece waits pending, its
                // attempts untouched.
                Err(err @ ProviderError::Unreachable(_)) => {
                    if in_a_row >= UNREACHABLE_IN_A_ROW {
                        let hold = JobHold::Unreachable {
                            provider: step.provider.clone(),
                        };
                        if self.hold_job(job.id, hold, stop) {
                            return Ok(Called::Interrupted);
                        }
                        // Not a job's run (a passage asked from the review): it fails, saying
                        // why.
                        last_error = Some(err);
                        break;
                    }
                    // Past the connections a piece waits out, counted as any passing failure.
                    let Some(delay) = retry.not_connected().or_else(|| retry.after(&err)) else {
                        last_error = Some(err);
                        break;
                    };
                    tracing::info!(piece = state.index, ?delay, error = %err, "not connected");
                    last_error = Some(err);
                    if wait_unless_stopped(delay, stop).await {
                        return Ok(Called::Interrupted);
                    }
                }
                // A refusal for the rate is waited out at the gate, which holds every call to
                // the provider, for as long as the provider asks, up to a quarter of an hour in
                // all for this piece; another passing failure after a growing delay.
                Err(err) => {
                    let Some(delay) = retry.after(&err) else {
                        last_error = Some(err);
                        break;
                    };
                    tracing::info!(piece = state.index, ?delay, error = %err, "retrying");
                    // The same request would leave every field empty again: more thinking.
                    if empty
                        && let Some(level) = self.more_thought(step, tuning.reasoning.as_deref())
                    {
                        tracing::info!(piece = state.index, %level, "asking again with more thinking");
                        tuning.reasoning = Some(level.clone());
                        more.push(level);
                    }
                    last_error = Some(err);
                    // Paused or cancelled meanwhile: no further attempt, which would be paid
                    // for; the piece waits for the job to resume.
                    if wait_unless_stopped(delay, stop).await {
                        return Ok(Called::Interrupted);
                    }
                }
            }
        }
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
