//! One piece's call: taken from the cache, or prepared, sent to its provider with retries, and
//! stored; and what every path that stores an answer shares (the piece's new state, its cost).

use std::sync::{Arc, Mutex};
use std::time::Instant;

use kalamu_core::{
    ApiKey, CacheKey, Charge, FailureReason, Job, JobHold, JobId, PieceState, PieceStatus,
    PreparedInput, ProcessOutput, ProcessRequest, ProgressEvent, Provider, ProviderError,
    ProviderId, RequestSetting, SetupOptions, SourceFile, SpendingKind, Step, StopSignal,
    StoredResult, Task, Timestamp, Tuning, Usage,
};
use kalamu_media::{MediaError, OpenSource};

use crate::check::AnswerCheck;
use crate::control::lock;
use crate::gate::Told;
use crate::retry::{Retry, wait_unless_stopped};
use crate::spending::Paid;
use crate::{Engine, EngineError};

/// What a call reads: a piece still to cut from its source, or an input already made (a table
/// of contents' pages, gathered for its second step).
pub(crate) enum Input {
    Open(Arc<OpenSource>),
    Ready(PreparedInput),
    /// A passage of a transcript's timed lines, for a translation that keeps their times: its
    /// answer is read against the lines sent.
    Lines(crate::aligned::Passage),
    /// A text with its turns numbered, for an analysis whose fields cite it: its answer's
    /// quotations are looked for in the text.
    Cited(crate::cited::Cite),
    /// An input already made with the check its answer must pass: the parts of a long text,
    /// brought together.
    Checked {
        input: PreparedInput,
        check: Box<dyn AnswerCheck>,
    },
    /// A piece still to cut from its source, with the check its answer must pass: a records
    /// page read with the page before ([`crate::page_before`]).
    OpenChecked {
        opened: Arc<OpenSource>,
        check: Box<dyn AnswerCheck>,
    },
    /// A text-correction page sent *with the page* (#262): the page's rendered image is cut
    /// from `opened` (the original scan or PDF), while the OCR text travels in `check`'s
    /// request.
    WithPage {
        opened: Arc<OpenSource>,
        check: Box<dyn AnswerCheck>,
    },
}

/// How a call ended, after its retries.
pub(crate) enum Called {
    Answer {
        // Boxed: an answer is far larger than the enum's other variants.
        output: Box<ProcessOutput>,
        /// What the request carried, for provenance.
        sent: Vec<RequestSetting>,
        duration_ms: u64,
    },
    /// Stopped by a pause or cancel.
    Interrupted,
    /// The key or the account is unusable.
    Fatal(ProviderError),
    Failed(Option<ProviderError>),
    /// Not tried again: this month's spending reached its ceiling.
    OverCeiling,
}

/// How a piece ended, for the job's final status.
pub(crate) enum Outcome {
    Finished,
    Failed,
    /// Stopped part-way by a pause or cancel; the piece is pending again.
    Interrupted,
    /// The key or the account is unusable: stop the job.
    Fatal(String),
}

/// The text a model returned, tidied: a blank-page marker becomes an empty page.
pub(crate) fn clean(mut output: ProcessOutput) -> ProcessOutput {
    let trimmed = output.text.trim();
    if trimmed.eq_ignore_ascii_case("[BLANK PAGE]") {
        output.text = String::new();
    } else if trimmed.len() != output.text.len() {
        output.text = trimmed.to_string();
    }
    output
}

/// A provider's answer as the task stores it: a correction's or a translation's one field
/// becomes the page's text.
pub(crate) fn finish(task: Task, output: ProcessOutput) -> ProcessOutput {
    let mut output = clean(output);
    if task.rewrites_text() {
        output.text = kalamu_core::correction::text(&output.fields);
        output.fields = Vec::new();
    }
    output
}

/// The provider's formats for the task, narrowed to those the model reads: a text-only model
/// behind a provider that takes PDFs and images is sent text alone. A correction or a
/// translation sends text whatever the model reads. A model the catalogue lacks is left to its
/// provider.
pub(crate) fn accepted_inputs(
    provider: &dyn Provider,
    model: Option<&kalamu_catalog::ModelInfo>,
    task: Task,
) -> Vec<&'static str> {
    let tuning = model.map(|m| m.tuning(task, None)).unwrap_or_default();
    provider
        .accepted_inputs_for(task, &tuning)
        .iter()
        .copied()
        .filter(|mime| model.is_none_or(|m| m.inputs.iter().any(|i| i == mime)))
        .filter(|mime| !task.rewrites_text() || *mime == "text/plain")
        .collect()
}

/// The image formats a vision model accepts when a text correction sends each page's image
/// alongside its OCR text (*with the page*, #262).
pub(crate) fn accepted_images(
    provider: &dyn Provider,
    model: Option<&kalamu_catalog::ModelInfo>,
) -> Vec<&'static str> {
    provider
        .accepted_inputs(Task::Analysis)
        .iter()
        .copied()
        .filter(|mime| mime.starts_with("image/"))
        .filter(|mime| model.is_none_or(|m| m.inputs.iter().any(|i| i == mime)))
        .collect()
}

/// The most thinking an answer left empty is asked again with: `high`, past which a level costs
/// far more for what it adds, and is the researcher's to choose.
pub(crate) const MOST_THOUGHT_ASKED_AGAIN: &str = "high";

impl Engine {
    /// What a request to `model` asks beyond the prompt: the reasoning level chosen for the
    /// set-up (the suggestion when none was, the nearest the model has when it lacks it) and
    /// the model's whole output limit, from the catalogue, with the abilities that shape its
    /// request. A model the catalogue lacks is sent the level chosen and its provider's own
    /// limit, and is taken to have none of those abilities.
    pub(crate) fn tuning(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        chosen: Option<&str>,
    ) -> Tuning {
        self.current_catalog()
            .model(provider, model)
            .map(|m| m.tuning(task, chosen))
            .unwrap_or_else(|| Tuning {
                reasoning: chosen.map(str::to_string),
                ..Tuning::default()
            })
    }

    /// [`Engine::tuning`] for a set-up's options: its reasoning level, and a quick decision's
    /// resolution as the set-up settled it, sent in place of its model's default.
    pub(crate) fn tuning_of(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &str,
        options: &kalamu_core::SetupOptions,
    ) -> Tuning {
        let mut tuning = self.tuning(task, provider, model, options.reasoning.as_deref());
        if let Some(resolution) = &options.resolution {
            tuning.image_detail = Some(resolution.clone());
        }
        tuning
    }

    /// The failure of a piece asked of a model the catalogue marks as no longer served by its
    /// provider; `None` for any other model.
    pub(crate) fn retired(&self, provider: &ProviderId, model: &str) -> Option<ProviderError> {
        self.current_catalog()
            .model(provider, model)
            .filter(|m| m.retired)
            .map(|m| ProviderError::Retired(m.name.clone()))
    }

    /// What a set-up's model is sent: [`accepted_inputs`].
    pub(crate) fn accepted(
        &self,
        job: &Job,
        step: Step<'_>,
    ) -> Result<Vec<&'static str>, EngineError> {
        let provider = self.provider(step.provider)?;
        let catalog = self.current_catalog();
        let model = catalog.model(step.provider, step.model);
        Ok(accepted_inputs(provider.as_ref(), model, job.task))
    }

    /// A piece whose answer the cache serves ([`Engine::served`], which gave `state` its key):
    /// recorded as taken from it, nothing sent.
    pub(crate) fn take_cached(
        &self,
        mut state: PieceState,
        cached: &StoredResult,
    ) -> Result<Outcome, EngineError> {
        state.status = PieceStatus::Cached;
        state.clear_error();
        self.save(&mut state, Some(preview(&cached.output.text)))?;
        Ok(Outcome::Finished)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) async fn process_piece(
        &self,
        job: &Job,
        source: &SourceFile,
        step: Step<'_>,
        mut state: PieceState,
        key: CacheKey,
        input: Input,
        spent: Arc<Mutex<f64>>,
        stop: &StopSignal,
    ) -> Result<Outcome, EngineError> {
        // The set-up's options (speakers, timestamps), which the combining step shares.
        let options = job
            .setups
            .iter()
            .find(|s| s.id == state.setup_id)
            .map(|s| s.options.clone())
            .unwrap_or_default();
        // An answer cut off at a smaller longest answer than the model is asked for now, or read
        // by another model under the same name, is read again, under a key of its own
        // ([`crate::served`]).
        let (key, cached) = self.served(
            job.task,
            step.provider,
            step.model,
            options.reasoning.as_deref(),
            &key,
            self.digest_of(job.id, step.provider, step.model).as_deref(),
        )?;
        state.cache_key = Some(key.0.clone());
        if let Some(cached) = cached {
            return self.take_cached(state, &cached);
        }

        // Looked up for each piece, so a server the researcher removed while the job ran stops
        // it here, with the piece left as it was, and the call below keeps the provider it
        // found even if the list changes while it waits for the answer.
        let provider = self.provider(step.provider)?;
        let api_key = self.key_for(step.provider)?;

        state.status = PieceStatus::Running;
        self.save(&mut state, None)?;
        let mut check: Option<Box<dyn AnswerCheck>> = None;
        let prepared = match input {
            Input::Ready(input) => Ok(input),
            Input::Lines(passage) => {
                let input = passage.input.clone();
                check = Some(Box::new(passage));
                Ok(input)
            }
            Input::Cited(cite) => {
                let input = cite.input.clone();
                check = Some(Box::new(cite));
                Ok(input)
            }
            Input::Checked { input, check: own } => {
                check = Some(own);
                Ok(input)
            }
            Input::Open(opened) => self.cut(job, source, step, &state, opened).await?,
            Input::OpenChecked { opened, check: own } => {
                check = Some(own);
                self.cut(job, source, step, &state, opened).await?
            }
            Input::WithPage { opened, check: own } => {
                check = Some(own);
                self.cut_image(source, step, &state, opened).await?
            }
        };
        let input = match prepared {
            Ok(input) => input,
            // Paused or cancelled while FFmpeg cut the piece: it is read on resuming.
            Err(MediaError::Stopped) => {
                state.status = PieceStatus::Pending;
                state.clear_error();
                self.save(&mut state, None)?;
                return Ok(Outcome::Interrupted);
            }
            Err(e) => {
                crate::failure::Failure::media(&e, source).mark(&mut state);
                self.save(&mut state, None)?;
                return Ok(Outcome::Failed);
            }
        };

        let called = self
            .call(
                job,
                step,
                &provider,
                &api_key,
                &mut state,
                &input,
                &step.prompt.user_prompt,
                &options,
                &spent,
                stop,
                check.as_deref(),
            )
            .await?;
        match called {
            Called::Answer {
                output,
                sent,
                duration_ms,
            } => {
                let output = finish(job.task, *output);
                let paid = Paid {
                    job: state.job_id,
                    source: state.source_id,
                    kind: SpendingKind::Piece,
                };
                // Its first lines taken before the answer is handed over, not a copy of it.
                let shown = preview(&output.text);
                let cost = self.store_answer(&key, step, output, sent, duration_ms, paid)?;
                state.status = PieceStatus::Done;
                state.clear_error();
                self.save(&mut state, Some(shown))?;
                self.add_cost(job.id, &spent, cost);
                Ok(Outcome::Finished)
            }
            Called::Interrupted => {
                state.status = PieceStatus::Pending;
                state.clear_error();
                self.save(&mut state, None)?;
                Ok(Outcome::Interrupted)
            }
            Called::Fatal(err) => {
                state.fail(&err);
                self.save(&mut state, None)?;
                Ok(Outcome::Fatal(err.to_string()))
            }
            Called::Failed(err) => {
                match err {
                    Some(err) => state.fail(&err),
                    None => {
                        state.status = PieceStatus::Failed;
                        state.clear_error();
                    }
                }
                self.save(&mut state, None)?;
                Ok(Outcome::Failed)
            }
            Called::OverCeiling => {
                over_ceiling(&mut state);
                self.save(&mut state, None)?;
                Ok(Outcome::Failed)
            }
        }
    }

    /// Cuts a piece from its source in the formats the set-up's model reads, off the async
    /// threads.
    async fn cut(
        &self,
        job: &Job,
        source: &SourceFile,
        step: Step<'_>,
        state: &PieceState,
        opened: Arc<OpenSource>,
    ) -> Result<Result<PreparedInput, MediaError>, EngineError> {
        let accepted = self.accepted(job, step)?;
        let most = self.most_request_bytes(step.provider, step.model);
        let side = self.image_max_side(step.provider, step.model);
        let stem = crate::source_stem(&source.file_name, "page");
        let piece = state.piece.clone();
        tokio::task::spawn_blocking(move || {
            opened
                .prepare_within(&piece, &accepted, &stem, most)
                .and_then(|input| fitted(input, side))
        })
        .await
        .map_err(|e| EngineError::Output(e.to_string()))
    }

    /// Cuts a page image from `opened` for a vision-assisted correction (*with the page*, #262).
    async fn cut_image(
        &self,
        source: &SourceFile,
        step: Step<'_>,
        state: &PieceState,
        opened: Arc<OpenSource>,
    ) -> Result<Result<PreparedInput, MediaError>, EngineError> {
        let provider = self.provider(step.provider)?;
        let catalog = self.current_catalog();
        let model = catalog.model(step.provider, step.model);
        let accepted = accepted_images(provider.as_ref(), model);
        let most = self.most_request_bytes(step.provider, step.model);
        let side = self.image_max_side(step.provider, step.model);
        let stem = crate::source_stem(&source.file_name, "page");
        let piece = state.piece.clone();
        tokio::task::spawn_blocking(move || {
            opened
                .prepare_within(&piece, &accepted, &stem, most)
                .and_then(|input| fitted(input, side))
        })
        .await
        .map_err(|e| EngineError::Output(e.to_string()))
    }

    /// The longest side, in pixels, of a picture sent to `model`, as the catalogue's
    /// `image_max_side` says (a model of a server of the researcher's own); none, the picture
    /// as prepared.
    pub(crate) fn image_max_side(&self, provider: &ProviderId, model: &str) -> Option<u32> {
        self.current_catalog()
            .model(provider, model)
            .and_then(|m| m.image_max_side)
    }

    /// The most one request to `model` may weigh, as the catalogue's `max_request_mb` says, in
    /// decimal megabytes (the smaller reading, as providers state them); none when it says
    /// nothing.
    pub(crate) fn most_request_bytes(&self, provider: &ProviderId, model: &str) -> Option<u64> {
        self.current_catalog()
            .model(provider, model)
            .and_then(|m| m.limits.max_request_mb)
            .map(|mb| u64::from(mb) * 1_000_000)
    }

    /// Stores an answer under its key with what it cost, writes what it cost to the spending
    /// ledger for whom it was `paid`, and returns the cost.
    pub(crate) fn store_answer(
        &self,
        key: &CacheKey,
        step: Step<'_>,
        output: ProcessOutput,
        sent: Vec<RequestSetting>,
        duration_ms: u64,
        paid: Paid,
    ) -> Result<Option<f64>, EngineError> {
        let catalog = self.current_catalog();
        let cost = catalog
            .model(step.provider, step.model)
            .and_then(|m| catalog.actual_cost(m, &output.usage));
        let usage = output.usage.clone();
        let timed = output.timing.is_some();
        self.store.put_result(&StoredResult {
            cache_key: key.0.clone(),
            provider: step.provider.clone(),
            model: step.model.to_string(),
            output,
            request: sent,
            cost_usd: cost,
            duration_ms,
            created_at: Timestamp::now(),
            read_on: self.read_on(paid.job, step.provider, step.model),
        })?;
        self.record_spending(paid, step.provider, step.model, &usage, cost)?;
        if timed {
            self.pace_changed(step.provider, step.model);
        }
        self.after_answer(paid.job, step.provider, step.model);
        Ok(cost)
    }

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

    /// Stores a piece's new state and reports it.
    pub(crate) fn save(
        &self,
        state: &mut PieceState,
        preview: Option<String>,
    ) -> Result<(), EngineError> {
        state.updated_at = Timestamp::now();
        self.store.upsert_piece(state)?;
        // Every path that fails a piece saves it here, so the log has each failure, as the
        // diagnostics file needs (#380). The error is the sentence the researcher reads, as the
        // retries below log theirs; keys never reach it, and the diagnostics file cuts paths.
        if state.status == PieceStatus::Failed {
            tracing::warn!(
                job = %state.job_id,
                source = %state.source_id,
                piece = state.index,
                error = state.error.as_deref().unwrap_or("no reason given"),
                "a piece failed"
            );
        }
        self.emit(ProgressEvent::PieceUpdated {
            job_id: state.job_id,
            setup_id: state.setup_id,
            source_id: state.source_id,
            index: state.index,
            piece: state.piece.clone(),
            status: state.status,
            error: state.error.clone(),
            preview,
        });
        Ok(())
    }

    /// Records what a failed call was billed for (an answer refused for breaking its fields),
    /// and adds it to what the job has spent, so the cost shown is the cost charged. Failures
    /// the provider did not bill record nothing.
    pub(crate) fn charge(
        &self,
        state: &PieceState,
        provider: &ProviderId,
        model: &str,
        err: &ProviderError,
        spent: &Mutex<f64>,
    ) -> Result<(), EngineError> {
        let Some(usage) = err.billed() else {
            return Ok(());
        };
        self.bill(state, provider, model, usage, spent)
    }

    /// Records a call billed though nothing was kept from it, and adds it to what the job has
    /// spent.
    pub(crate) fn bill(
        &self,
        state: &PieceState,
        provider: &ProviderId,
        model: &str,
        usage: &Usage,
        spent: &Mutex<f64>,
    ) -> Result<(), EngineError> {
        let catalog = self.current_catalog();
        let cost = catalog
            .model(provider, model)
            .and_then(|m| catalog.actual_cost(m, usage));
        self.store.add_charge(&Charge {
            job_id: state.job_id,
            setup_id: state.setup_id,
            source_id: state.source_id,
            index: state.index,
            usage: usage.clone(),
            cost_usd: cost,
            created_at: Timestamp::now(),
        })?;
        let paid = Paid {
            job: state.job_id,
            source: state.source_id,
            kind: SpendingKind::Refused,
        };
        self.record_spending(paid, provider, model, usage, cost)?;
        self.add_cost(state.job_id, spent, cost);
        Ok(())
    }

    /// Adds an answer's cost to what the job has spent, and reports the new total.
    pub(crate) fn add_cost(&self, job_id: JobId, spent: &Mutex<f64>, cost: Option<f64>) {
        let Some(cost) = cost else { return };
        let total = {
            let mut spent = lock(spent);
            *spent += cost;
            *spent
        };
        self.emit(ProgressEvent::CostUpdated {
            job_id,
            spent_usd: total,
        });
    }
}

/// Calls to a provider that could not connect, in a row and across all its calls, after which
/// a job pauses until a request passes again: a network that dropped or a computer just woken
/// fails them all, where one alone may be a hiccup.
pub(crate) const UNREACHABLE_IN_A_ROW: u32 = 3;

pub(crate) fn preview(text: &str) -> String {
    text.chars().take(400).collect()
}

/// `input` made no larger than `side` pixels on its longest side where the model has one
/// ([`Engine::image_max_side`]), before anything is sent; anything but a picture, untouched.
pub(crate) fn fitted(input: PreparedInput, side: Option<u32>) -> Result<PreparedInput, MediaError> {
    match side {
        Some(side) => kalamu_media::within_side(input, side),
        None => Ok(input),
    }
}

/// Marks a piece failed because this month's spending reached its ceiling, worded by the
/// interface from the engine's own id.
pub(crate) fn over_ceiling(state: &mut PieceState) {
    let ceiling = EngineError::MonthCeiling;
    state.fail_saying(ceiling.to_string(), FailureReason::new(ceiling.code()));
}
