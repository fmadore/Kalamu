//! One piece's call: taken from the cache, or prepared, sent to its provider with retries, and
//! stored; and what every path that stores an answer shares (the piece's new state, its cost).

use std::sync::{Arc, Mutex};

use kalamu_core::accents::joined;
use kalamu_core::{
    CacheKey, Charge, FailureReason, Job, JobId, PieceState, PieceStatus, PreparedInput,
    ProcessOutput, ProgressEvent, Provider, ProviderError, ProviderId, RequestSetting, Setup,
    SourceFile, SpendingKind, Step, StopSignal, StoredResult, Task, Timestamp, Tuning, Usage,
};
use kalamu_media::{MediaError, OpenSource};

use crate::check::AnswerCheck;
use crate::control::lock;
use crate::spending::Paid;
use crate::{Engine, EngineError};

mod call;

pub(crate) use call::UNREACHABLE_IN_A_ROW;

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
/// becomes the page's text, and a text's accents are joined to their letters ([`joined`]), as an
/// analysis's answers were when they were read.
pub(crate) fn finish(task: Task, output: ProcessOutput) -> ProcessOutput {
    let mut output = clean(output);
    if task.rewrites_text() {
        output.text = kalamu_core::correction::text(&output.fields);
        output.fields = Vec::new();
    }
    if task.yields_text() {
        join_accents(&mut output);
    }
    output
}

/// The accents of a text, of its speakers' names and of the words placed on its page, joined to
/// their letters.
fn join_accents(output: &mut ProcessOutput) {
    output.text = joined(&output.text);
    for segment in &mut output.segments {
        segment.text = joined(&segment.text);
        segment.speaker = segment.speaker.as_deref().map(joined);
    }
    for region in &mut output.regions {
        region.text = joined(&region.text);
        for word in region.lines.iter_mut().flat_map(|l| &mut l.words) {
            word.text = joined(&word.text);
        }
    }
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
        .filter(|mime| model.is_none_or(|m| m.inputs_for(task).iter().any(|i| i == mime)))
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
        .filter(|mime| model.is_none_or(|m| m.inputs_for(Task::Analysis).iter().any(|i| i == mime)))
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

    /// Whether a set-up's model is sent the text of a page rather than the page: a correction or
    /// a translation, its provider gone or not, or a model that reads text alone.
    pub(crate) fn sends_text(&self, job: &Job, setup: &Setup) -> bool {
        job.task.rewrites_text()
            || self
                .accepted(job, setup.step())
                .is_ok_and(|accepted| accepted == ["text/plain"])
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
            Input::Open(opened) => {
                let accepted = self.accepted(job, step)?;
                self.cut(source, step, &state, opened, accepted).await?
            }
            Input::OpenChecked { opened, check: own } => {
                check = Some(own);
                let accepted = self.accepted(job, step)?;
                self.cut(source, step, &state, opened, accepted).await?
            }
            // A vision-assisted correction (*with the page*, #262): the page as a picture.
            Input::WithPage { opened, check: own } => {
                check = Some(own);
                let accepted = self.accepted_pictures(step)?;
                self.cut(source, step, &state, opened, accepted).await?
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
                still_to_read(&mut state);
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

    /// Cuts a piece from its source in one of the formats `accepted`, off the async threads:
    /// those the set-up's model reads ([`Engine::accepted`]), or the pictures it reads, for a
    /// page sent beside its text ([`Engine::accepted_pictures`]).
    async fn cut(
        &self,
        source: &SourceFile,
        step: Step<'_>,
        state: &PieceState,
        opened: Arc<OpenSource>,
        accepted: Vec<&'static str>,
    ) -> Result<Result<PreparedInput, MediaError>, EngineError> {
        let most = self.most_request_bytes(step.provider, step.model);
        let side = self.image_max_side(step.provider, step.model);
        let stem = crate::source_stem(&source.file_name, "page");
        let (source, piece) = (source.clone(), state.piece.clone());
        tokio::task::spawn_blocking(move || {
            opened.prepare_as_added(&source, &piece, &accepted, &stem, most, side)
        })
        .await
        .map_err(|e| EngineError::Output(e.to_string()))
    }

    /// The picture formats the step's model reads ([`accepted_images`]).
    fn accepted_pictures(&self, step: Step<'_>) -> Result<Vec<&'static str>, EngineError> {
        let provider = self.provider(step.provider)?;
        let catalog = self.current_catalog();
        let model = catalog.model(step.provider, step.model);
        Ok(accepted_images(provider.as_ref(), model))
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

    /// Keeps an answer: stored under `key` with what it cost, as the catalogue prices its usage
    /// for the provider and model it was read `by`, and returned as stored. What every path
    /// that keeps an answer shares (a piece, a batch's, a project's single call); each then
    /// writes its own line to the spending ledger.
    pub(crate) fn keep_answer(
        &self,
        key: &str,
        by: (&ProviderId, &str),
        output: ProcessOutput,
        request: Vec<RequestSetting>,
        duration_ms: u64,
        read_on: Option<kalamu_core::ReadOn>,
    ) -> Result<StoredResult, kalamu_core::StoreError> {
        let (provider, model) = by;
        let catalog = self.current_catalog();
        let cost_usd = catalog
            .model(provider, model)
            .and_then(|m| catalog.actual_cost(m, &output.usage));
        let stored = StoredResult {
            cache_key: key.to_string(),
            provider: provider.clone(),
            model: model.to_string(),
            output,
            request,
            cost_usd,
            duration_ms,
            created_at: Timestamp::now(),
            read_on,
        };
        self.store.put_result(&stored)?;
        Ok(stored)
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
        let timed = output.timing.is_some();
        let read_on = self.read_on(paid.job, step.provider, step.model);
        let by = (step.provider, step.model);
        let stored = self.keep_answer(&key.0, by, output, sent, duration_ms, read_on)?;
        let cost = stored.cost_usd;
        self.record_spending(paid, step.provider, step.model, &stored.output.usage, cost)?;
        if timed {
            self.pace_changed(step.provider, step.model);
        }
        self.after_answer(paid.job, step.provider, step.model);
        Ok(cost)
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

/// Puts back in the queue a piece that had to be sent and has no answer yet. It keeps no key: the
/// answer stored under it, if any, is not one the piece can take, and the next start is to
/// count it among those that send ([`Engine::setup_all_cached`]).
pub(crate) fn still_to_read(state: &mut PieceState) {
    state.status = PieceStatus::Pending;
    state.cache_key = None;
    state.clear_error();
}

/// Marks a piece failed because this month's spending reached its ceiling, worded by the
/// interface from the engine's own id.
pub(crate) fn over_ceiling(state: &mut PieceState) {
    let ceiling = EngineError::MonthCeiling;
    state.fail_saying(ceiling.to_string(), FailureReason::new(ceiling.code()));
}
