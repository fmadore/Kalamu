//! A preparation run and a question's embedding: the calls themselves, retried as the engine
//! retries a piece, each batch's vectors written as it returns and its cost recorded with the
//! run, so a run stopped by a pause, a quit or a crash goes on later without embedding anything
//! twice.

use std::sync::{Arc, Mutex};

use kalamu_core::{
    ApiKey, ChunkVector, EmbedRequest, EmbedRole, Embedded, Embedder, EmbeddingModel, EmbeddingRun,
    EmbeddingRunState, ProjectId, ProviderError, SpaceChoice, StopSignal, Timestamp,
};

use super::answer::refused;
use super::{Meaning, MeaningError, MeaningProgress, Running, cost};
use crate::ReadFrom;
use crate::control::lock;
use crate::retry::{Call, Next, Retry, Tried, usual};

/// A question, or a project whose text to send is not chosen yet.
const NOTHING_READ: ReadFrom = ReadFrom::Results(Vec::new());

/// What a run needs, checked before it starts: the model, its embedder and key, the
/// researcher's consent.
pub struct Ready {
    pub(super) project: ProjectId,
    pub(super) choice: SpaceChoice,
    pub(super) model: EmbeddingModel,
    pub(super) embedder: Arc<dyn Embedder>,
    pub(super) key: Option<ApiKey>,
    max_chars: usize,
}

impl Ready {
    pub fn project(&self) -> ProjectId {
        self.project
    }
}

impl Meaning {
    /// A preparation that failed before its first call (the server's version of the model not
    /// read): recorded as a failed run, so the set-up says why, and returned.
    pub(super) fn failed_before(&self, ready: &Ready, e: MeaningError) -> MeaningError {
        let now = Timestamp::now();
        let mut run = EmbeddingRun {
            id: 0,
            project_id: ready.project,
            space: ready.choice.space.clone(),
            state: EmbeddingRunState::Failed,
            chunks: 0,
            tokens: 0,
            cost_usd: None,
            started_at: now,
            ended_at: Some(now),
            error: Some(e.code().to_string()),
            detail: e.detail(),
        };
        match self.log.start_run(&run) {
            Ok(id) => {
                run.id = id;
                self.emit(MeaningProgress {
                    project_id: ready.project,
                    run,
                    done: 0,
                    total: 0,
                });
            }
            Err(err) => tracing::warn!(error = %err, "a failed preparation was not recorded"),
        }
        e
    }
}

/// A call for vectors, as [`crate::retry::send`] makes it.
struct Embedding<'a> {
    meaning: &'a Meaning,
    ready: &'a Ready,
    role: EmbedRole,
    texts: &'a [String],
    from: &'a ReadFrom,
    stop: &'a StopSignal,
}

impl Call for Embedding<'_> {
    type Answer = Embedded;
    type Early = MeaningError;

    /// Asked of each attempt, the first one too: while the call waited its turn or the end of a
    /// limit, the project, or one with a document of it, may have been kept on this computer.
    async fn attempt(&mut self) -> Result<Result<Embedded, ProviderError>, Self::Early> {
        let ready = self.ready;
        self.meaning.check_kept_part(ready, self.from)?;
        let request = EmbedRequest {
            model: &ready.model.id,
            role: self.role,
            texts: self.texts,
            dimensions: ready.model.length_asked(ready.choice.space.dimensions),
            stop: self.stop,
        };
        Ok(ready.embedder.embed(ready.key.as_ref(), request).await)
    }

    fn failed(
        &mut self,
        err: ProviderError,
        _in_a_row: u32,
        retry: &mut Retry,
    ) -> Next<Self::Early> {
        let next = usual(err, retry);
        if let Next::Wait(delay, e) = &next {
            tracing::info!(?delay, error = %e, "embedding retried");
        }
        next
    }
}

/// How a call ended.
enum Called {
    Answer(Embedded),
    Stopped,
    Failed(MeaningError),
}

impl Meaning {
    /// What calling the project's model needs, or why it cannot be called: no model chosen,
    /// one no longer offered, a local one not downloaded, no key, or no consent for a cloud one.
    pub(super) fn ready(&self, project: ProjectId) -> Result<Ready, MeaningError> {
        let choice = self.current(project)?;
        let model = self
            .model(&choice.space)
            .ok_or_else(|| MeaningError::UnknownModel(choice.space.model.clone()))?;
        let embedder = self.embedder(&model)?;
        embedder
            .check_ready(&model.id)
            .map_err(MeaningError::NotReady)?;
        let key = if embedder.needs_key() {
            Some(
                self.engine
                    .keys
                    .key(&model.provider)
                    .ok_or_else(|| MeaningError::MissingKey(model.provider.to_string()))?,
            )
        } else {
            None
        };
        // What is sent is not chosen yet: a question is the project's own.
        self.check_kept(project, &model, embedder.as_ref(), &NOTHING_READ)?;
        // Consent is asked wherever the text leaves this computer: a company's service, or a
        // server of the researcher's own on the network.
        if embedder.reach() != kalamu_core::Reach::ThisComputer && !self.consented(&choice) {
            return Err(MeaningError::NoConsent(model.provider.to_string()));
        }
        let max_chars = self.max_chars(&model);
        Ok(Ready {
            project,
            choice,
            model,
            embedder,
            key,
            max_chars,
        })
    }

    /// Refuses a model off this computer for a project kept on it, neither its text nor a
    /// question of it sent elsewhere, and for what was read `from` a document of another that
    /// such a project has too.
    fn check_kept(
        &self,
        project: ProjectId,
        model: &EmbeddingModel,
        embedder: &dyn Embedder,
        from: &ReadFrom,
    ) -> Result<(), MeaningError> {
        if embedder.reach() == kalamu_core::Reach::ThisComputer {
            return Ok(());
        }
        let provider = self.engine.provider_name(&model.provider);
        self.engine
            .check_kept_text_off(project, from, provider)
            .map_err(refused)
    }

    /// [`Self::check_kept`] for what is `ready`, asked again for each part of a preparation and
    /// each attempt: the project, or one with a document of it, may be kept since the last.
    pub(super) fn check_kept_part(
        &self,
        ready: &Ready,
        from: &ReadFrom,
    ) -> Result<(), MeaningError> {
        self.check_kept(ready.project, &ready.model, ready.embedder.as_ref(), from)
    }

    /// Checks that the project's text can be prepared now, and claims the project so a second
    /// run does not start beside it. The run itself is [`Meaning::run`].
    pub fn check(&self, project: ProjectId) -> Result<Ready, MeaningError> {
        self.claimed(self.ready(project)?)
    }

    /// Claims the project for a run with what is ready, or refuses while one goes on.
    pub(super) fn claimed(&self, ready: Ready) -> Result<Ready, MeaningError> {
        let mut running = lock(&self.running);
        if running.contains_key(&ready.project) {
            return Err(MeaningError::AlreadyRunning);
        }
        running.insert(
            ready.project,
            Running {
                provider: ready.model.provider.clone(),
                model: ready.model.id.clone(),
                stop: StopSignal::default(),
                asked: Arc::new(Mutex::new(None)),
                progress: Arc::new(Mutex::new(None)),
            },
        );
        Ok(ready)
    }

    /// Embeds what the project's text needs with its model, batch by batch, until it is done,
    /// paused, cancelled or fails. Returns the run as recorded.
    pub async fn run(self: Arc<Self>, ready: Ready) -> Result<EmbeddingRun, MeaningError> {
        let project = ready.project;
        // The computer kept awake while the text is embedded.
        let _awake = self.engine.stay_awake();
        let outcome = self.run_claimed(ready).await;
        lock(&self.running).remove(&project);
        outcome
    }

    /// Records how a run ended, and says it: failed with `failure`, stopped as `stopped` says
    /// (paused or cancelled), or done. A failure is the one returned, whether or not its record
    /// could be written; a run that ended well and could not be recorded returns that error.
    pub(super) fn end_run(
        &self,
        mut run: EmbeddingRun,
        failure: Option<MeaningError>,
        stopped: Option<EmbeddingRunState>,
        tell: &dyn Fn(&EmbeddingRun),
    ) -> Result<EmbeddingRun, MeaningError> {
        run.ended_at = Some(Timestamp::now());
        run.state = match &failure {
            Some(e) => {
                run.error = Some(e.code().to_string());
                run.detail = e.detail();
                EmbeddingRunState::Failed
            }
            None => stopped.unwrap_or(EmbeddingRunState::Done),
        };
        let recorded = self.log.update_run(&run);
        // A run's cost is written to the ledger with it: the month's total is read again.
        self.engine.ledger_changed();
        match failure {
            Some(e) => {
                if let Err(err) = recorded {
                    tracing::warn!(error = %err, "a failed preparation was not recorded");
                }
                tell(&run);
                Err(e)
            }
            None => {
                recorded?;
                tell(&run);
                Ok(run)
            }
        }
    }

    async fn run_claimed(&self, ready: Ready) -> Result<EmbeddingRun, MeaningError> {
        let (stop, asked) = match lock(&self.running).get(&ready.project) {
            Some(r) => (r.stop.clone(), r.asked.clone()),
            None => (StopSignal::default(), Arc::new(Mutex::new(None))),
        };
        // The model as its provider gives it now: a model pulled again on its server is
        // prepared in a space of its own.
        let choice = match self.space_now(&ready).await {
            Ok(choice) => choice,
            Err(e) => return Err(self.failed_before(&ready, e)),
        };
        let space = choice.space.clone();
        let search = self.search.clone();
        let (project, max_chars) = (ready.project, ready.max_chars);
        let planning = stop.clone();
        let preparation = tokio::task::spawn_blocking({
            let space = space.clone();
            move || {
                search.meaning_preparation(project, &space, max_chars, &|| planning.is_stopped())
            }
        })
        .await
        .map_err(|e| MeaningError::Provider(ProviderError::Other(e.to_string())))??;
        // Refused before the first call when any of it may not leave, not halfway through.
        if let Err(e) = self.check_kept_part(&ready, &read_from(&preparation.pending)) {
            return Err(self.failed_before(&ready, e));
        }
        self.vectors.put(&space, &preparation.empty)?;

        let mut run = EmbeddingRun {
            id: 0,
            project_id: project,
            space: space.clone(),
            state: EmbeddingRunState::Running,
            chunks: 0,
            tokens: 0,
            cost_usd: (!ready.model.local && ready.model.input_price.is_some()).then_some(0.0),
            started_at: Timestamp::now(),
            ended_at: None,
            error: None,
            detail: None,
        };
        run.id = self.log.start_run(&run)?;
        let total = preparation.pending.len() as u32;
        let tell = |run: &EmbeddingRun| {
            self.emit(MeaningProgress {
                project_id: project,
                run: run.clone(),
                done: run.chunks,
                total,
            });
        };
        tell(&run);

        let limits = ready.embedder.limits(&ready.model.id);
        let per_call = limits.texts.max(1);
        let call_chars = ready.embedder.call_chars(&ready.model.id);
        let mut failure = None;
        for batch in pack_batches(&preparation.pending, per_call, call_chars) {
            if stop.is_stopped() {
                break;
            }
            // A preparation embeds a whole project, batch after batch, each written to the
            // ledger as it lands: the month's ceiling stops it between batches, as it pauses a
            // job, and what is embedded is kept for when it is run again.
            if !ready.model.local && self.engine.month_ceiling_reached() {
                failure = Some(MeaningError::PreparationAtCeiling);
                break;
            }
            let texts: Vec<String> = batch.iter().map(|c| c.text.clone()).collect();
            let from = read_from(batch);
            match self
                .call(&ready, EmbedRole::Passage, &texts, &from, &stop)
                .await
            {
                Called::Answer(answer) => {
                    let dimensions = space.dimensions as usize;
                    if answer.vectors.len() != batch.len()
                        || answer.vectors.iter().any(|v| v.len() != dimensions)
                    {
                        failure = Some(MeaningError::BadAnswer);
                        break;
                    }
                    let chunks: Vec<ChunkVector> = batch
                        .iter()
                        .zip(answer.vectors)
                        .map(|(c, vector)| ChunkVector {
                            key: c.key,
                            chunk: c.chunk,
                            of: c.of,
                            stamp: c.stamp.clone(),
                            content: c.content.clone(),
                            start: c.start,
                            end: c.end,
                            vector,
                        })
                        .collect();
                    // Written before anything else, so a crash after a call loses only it. Not
                    // written: the run ends here as failed, never left recorded as running.
                    if let Err(e) = self.vectors.put(&space, &chunks) {
                        failure = Some(e.into());
                        break;
                    }
                    run.chunks += batch.len() as u32;
                    run.tokens += answer.input_tokens;
                    if !ready.model.local {
                        run.cost_usd = cost(run.tokens, ready.model.input_price);
                    }
                    let recorded = self.log.update_run(&run);
                    // Its cost is written to the ledger with it.
                    self.engine.ledger_changed();
                    if let Err(e) = recorded {
                        failure = Some(e.into());
                        break;
                    }
                    tell(&run);
                }
                Called::Stopped => break,
                Called::Failed(e) => {
                    failure = Some(e);
                    break;
                }
            }
        }
        let stopped = stop
            .is_stopped()
            .then(|| (*lock(&asked)).unwrap_or(EmbeddingRunState::Paused));
        self.end_run(run, failure, stopped, &tell)
    }

    /// One call for `texts`, read `from` the project's documents, tried again after a rate limit
    /// or a passing failure as the engine tries a piece again ([`crate::retry`]), the wait cut
    /// short by a stop.
    async fn call(
        &self,
        ready: &Ready,
        role: EmbedRole,
        texts: &[String],
        from: &ReadFrom,
        stop: &StopSignal,
    ) -> Called {
        // The provider's pace, shared with its jobs' calls: a limit one of them meets holds
        // these too, and the other way round.
        let gate = self.engine.gate(&ready.embedder.id());
        // A preparation's batch waits out a provider's limits as a job's piece does, without
        // counting them as attempts: an ordinary limit a minute never fails the run. A
        // question, which the researcher waits on, counts them.
        let mut retry = Retry::new(&self.engine.config);
        if matches!(role, EmbedRole::Passage) {
            retry = retry.patient();
        }
        let mut embedding = Embedding {
            meaning: self,
            ready,
            role,
            texts,
            from,
            stop,
        };
        match crate::retry::send(&mut embedding, &gate, retry, stop).await {
            Tried::Answer(answer) => Called::Answer(answer),
            Tried::Stopped => Called::Stopped,
            Tried::Failed(last) => Called::Failed(MeaningError::Provider(
                last.unwrap_or_else(|| ProviderError::Other("no attempt".into())),
            )),
            Tried::Ended(refused) => Called::Failed(refused),
        }
    }

    /// The question's vector, with the project's model: refused without consent for a cloud
    /// model, its tokens added to what the project's questions cost.
    pub(crate) async fn embed_query(
        &self,
        choice: &SpaceChoice,
        model: &EmbeddingModel,
        text: String,
    ) -> Result<Vec<f32>, MeaningError> {
        let ready = self.ready(choice.project_id)?;
        // A question is compared with the vectors the model made: a model pulled again since
        // on its server moves the project to a space of its own, to be prepared again.
        let now = self.space_now(&ready).await?;
        if now.space != choice.space {
            return Err(MeaningError::ModelChanged(model.name.clone()));
        }
        let price = (!model.local).then_some(model.input_price).flatten();
        if price.is_some_and(|p| p > 0.0) && self.engine.month_ceiling_reached() {
            return Err(MeaningError::MonthCeiling);
        }
        let stop = StopSignal::default();
        let texts = std::slice::from_ref(&text);
        let answer = match self
            .call(&ready, EmbedRole::Query, texts, &NOTHING_READ, &stop)
            .await
        {
            Called::Answer(a) => a,
            Called::Stopped => return Err(MeaningError::Provider(ProviderError::Interrupted)),
            Called::Failed(e) => return Err(e),
        };
        let recorded = self.log.add_query(
            choice.project_id,
            &choice.space,
            answer.input_tokens,
            cost(answer.input_tokens, price),
        );
        // A question's cost is written to the ledger with it.
        self.engine.ledger_changed();
        recorded?;
        let vector = answer
            .vectors
            .into_iter()
            .next()
            .filter(|v| v.len() == choice.space.dimensions as usize)
            .ok_or(MeaningError::BadAnswer)?;
        Ok(vector)
    }
}

/// The results `chunks` were cut from.
fn read_from(chunks: &[kalamu_search::PendingChunk]) -> ReadFrom {
    ReadFrom::Results(
        chunks
            .iter()
            .map(|c| (c.key.job_id, c.key.source_id))
            .collect(),
    )
}

/// Packs pending chunks into slices of at most `max_texts` items and, when `max_chars` is set,
/// at most `max_chars` total characters per call (a single chunk longer than `max_chars` still
/// goes alone).
fn pack_batches<T: HasText>(items: &[T], max_texts: usize, max_chars: Option<usize>) -> Vec<&[T]> {
    let max_texts = max_texts.max(1);
    let Some(max_chars) = max_chars else {
        return items.chunks(max_texts).collect();
    };
    let mut batches = Vec::new();
    let mut start = 0;
    while start < items.len() {
        let mut end = start;
        let mut chars = 0;
        while end < items.len() && end - start < max_texts {
            let len = items[end].text().chars().count();
            if end > start && chars + len > max_chars {
                break;
            }
            chars += len;
            end += 1;
        }
        batches.push(&items[start..end]);
        start = end;
    }
    batches
}

trait HasText {
    fn text(&self) -> &str;
}

impl HasText for kalamu_search::PendingChunk {
    fn text(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
mod pack_tests {
    use super::*;

    impl HasText for &str {
        fn text(&self) -> &str {
            self
        }
    }

    #[test]
    fn respects_both_text_count_and_total_char_budget() {
        let items = ["aaaa", "bbbb", "cccc", "dd", "ee"];
        let batches = pack_batches(&items, 4, Some(8));
        assert_eq!(batches, vec![&items[0..2], &items[2..5]]);
        // Without a char budget, falls back to fixed-size chunks.
        let fixed = pack_batches(&items, 2, None);
        assert_eq!(fixed, vec![&items[0..2], &items[2..4], &items[4..5]]);
    }
}
