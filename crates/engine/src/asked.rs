//! What every request the researcher makes from the review goes through, whatever it asks (a
//! passage corrected, a region read again): recorded before its call; answered from the cache
//! for nothing when the same was asked before; otherwise called, once however often the same is
//! asked meanwhile ([`crate::single`]), through the engine's [`Engine::call`], with the
//! provider's retries, raced against a stop signal the researcher can raise; recorded after it
//! (answered, failed, cancelled), a refusal the provider billed charged to a piece; then decided,
//! the decision and what it writes recorded in one transaction.
//!
//! Each kind says, through [`Asked`], where it is kept, what it is about, which answers it
//! refuses before they are stored, and how it reads an answer; what it sends, what it costs
//! beforehand and what accepting writes stay in its own module.
//!
//! No job is made: a request belongs to the result reviewed, and its cost to that result's job.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kalamu_catalog::Catalog;
use kalamu_core::{
    ApiKey, CacheKey, Correction, Job, JobId, JobStore, LanguageChoice, PassageProposal,
    PieceState, PreparedInput, Proposal, ProposalStatus, ProviderId, RegionReading, Setup, SetupId,
    SourceId, SpendingKind, StopSignal, StoreError, StoredResult, Task, Timestamp,
};

use crate::control::lock;
use crate::piece::Called;
use crate::served::AskedOf;
use crate::single::AskEstimate;
use crate::spending::Paid;
use crate::{Engine, EngineError};

/// A kind of request made from the review, as the steps every kind goes through need it.
pub(crate) trait Asked: Proposal + Clone + Send + Sync + 'static {
    /// What accepting or undoing it writes, in the same transaction as its record.
    type Effect;
    fn load(store: &dyn JobStore, id: &str) -> Result<Self, StoreError>;
    /// Records it as it stands, by its id, with what a decision writes.
    fn record(&self, store: &dyn JobStore, effect: Option<&Self::Effect>)
    -> Result<(), StoreError>;
    /// The document it is about, by its job and source, and whom it is sent to.
    fn about(&self) -> (JobId, SourceId, &ProviderId);
    /// Why the model's answer is refused before it is stored: not kept, so asking again calls
    /// again, and billed all the same.
    fn refusal(&self, answer: &str) -> Option<String>;
    /// Reads an answer, the model's or the cache's, into the record: offered, or failed.
    fn answered(&mut self, answer: &StoredResult);
}

/// One call of a request: its request frozen as a job's would be.
pub(crate) struct Call {
    /// The job the request belongs to, its task and settings those of the request.
    pub job: Job,
    pub setup: Setup,
    /// The piece a refusal the provider billed is charged to.
    pub charged: PieceState,
    pub input: PreparedInput,
    pub key: CacheKey,
}

/// How a call ended.
enum Ended {
    /// The answer as stored, just paid for or, when `cached`, one stored already.
    Answer {
        stored: Box<StoredResult>,
        cached: bool,
    },
    Interrupted,
    Failed(String),
}

/// Requests of one kind waiting for their model, by id, each with what stops waiting for it.
pub(crate) type Calls = Mutex<HashMap<String, StopSignal>>;

/// Every single call the engine waits on for the researcher, kind by kind: an id is its kind's
/// alone, so stopping one never reaches another kind's.
#[derive(Default)]
pub(crate) struct WaitingCalls {
    /// Passages asked about from the review ([`crate::passage`]).
    pub(crate) passages: Calls,
    /// Regions asked to be read again from the review ([`crate::region_reading`]).
    pub(crate) region_readings: Calls,
    /// Cross-interview calls ([`crate::cross_interview`]).
    pub(crate) cross_interviews: Calls,
    /// Answers asked from the passages a search by meaning found ([`crate::meaning`]).
    pub(crate) answers: Calls,
}

/// A request waiting for its model, by id, so the researcher can stop waiting; no longer listed
/// once dropped.
pub(crate) struct Waiting<'a> {
    waiting: &'a Calls,
    id: String,
    pub stop: StopSignal,
}

impl<'a> Waiting<'a> {
    pub fn new(waiting: &'a Calls, id: &str) -> Self {
        let stop = StopSignal::default();
        lock(waiting).insert(id.to_string(), stop.clone());
        Self {
            waiting,
            id: id.to_string(),
            stop,
        }
    }

    /// Stops waiting for the request `id`; nothing when it is not waiting.
    pub fn cancel(waiting: &Calls, id: &str) {
        if let Some(stop) = lock(waiting).get(id) {
            stop.stop();
        }
    }
}

impl Drop for Waiting<'_> {
    fn drop(&mut self) {
        lock(self.waiting).remove(&self.id);
    }
}

impl Engine {
    /// The key a request to `provider` needs (none for a model on this computer), once the
    /// provider is ready for `model` and `languages`.
    pub(crate) fn ready_key(
        &self,
        provider: &ProviderId,
        model: &str,
        languages: &LanguageChoice,
    ) -> Result<ApiKey, EngineError> {
        let found = self.provider(provider)?;
        let api_key = self.key_for(provider)?;
        found
            .check_ready(model, languages)
            .map_err(EngineError::NotReady)?;
        Ok(api_key)
    }

    /// What asking `task` of `setup`'s model would cost, `usd` at its prices: nothing when the
    /// answer stored under `key` would be served.
    pub(crate) fn estimated(
        &self,
        task: Task,
        setup: &Setup,
        key: &CacheKey,
        usd: impl FnOnce(&Catalog) -> Option<f64>,
    ) -> Result<AskEstimate, EngineError> {
        let cached = self.would_serve(AskedOf::setup(task, setup), key)?;
        self.asking_costs(&setup.provider, cached, usd)
    }

    /// Answers a request, recorded as asked before anything is sent: from the cache, for nothing,
    /// when the answer is stored and would be served; else by the model, asked once however often
    /// the same is asked meanwhile. Recorded again as it ended: answered, failed, or cancelled
    /// when `stop` is raised meanwhile. A service's call goes on alone after a stop, so an answer
    /// that arrives after is still stored and asking again costs nothing.
    pub(crate) async fn answer_asked<P: Asked>(
        &self,
        mut proposal: P,
        call: Call,
        stop: &StopSignal,
    ) -> Result<P, EngineError> {
        let (task, setup) = (call.job.task, &call.setup);
        // What keeps the model from answering is said before the request is recorded, unless an
        // answer is stored, which needs neither a key nor money.
        if !self.would_serve(AskedOf::setup(task, setup), &call.key)? {
            self.ready_key(&setup.provider, &setup.model, &call.job.settings.languages)?;
            if self.month_ceiling_blocks(&setup.provider, &setup.model) {
                return Err(EngineError::MonthCeiling);
            }
        }
        let me = self
            .me
            .upgrade()
            .ok_or_else(|| EngineError::Output("the engine is closing".into()))?;
        proposal.record(&*self.store, None)?;
        let called = {
            let (stop, judge) = (stop.clone(), proposal.clone());
            let under_way = self.under_way(&stop);
            tokio::spawn(async move {
                let _under_way = under_way;
                // The same asked while a call for it runs waits for that call, which holds this
                // to its end even when no one waits for it any more.
                let _alone = me.one_at_a_time(&call.key).lock_owned().await;
                me.call_once(call, &judge, &stop).await
            })
        };
        let ended = tokio::select! {
            joined = called => Some(joined),
            () = stopped(stop) => None,
        };
        let mut lifecycle = proposal.lifecycle();
        *lifecycle.answered_at = Some(Timestamp::now());
        match ended {
            None | Some(Ok(Ok(Ended::Interrupted))) => lifecycle.cancel(),
            Some(Err(e)) => lifecycle.fail(e.to_string()),
            Some(Ok(Err(e))) => lifecycle.fail(e.to_string()),
            Some(Ok(Ok(Ended::Failed(reason)))) => lifecycle.fail(reason),
            Some(Ok(Ok(Ended::Answer { stored, cached }))) => {
                lifecycle.answered_from(&stored, cached);
                proposal.answered(&stored);
            }
        }
        proposal.record(&*self.store, None)?;
        Ok(proposal)
    }

    /// The answer kept, when it would be served by the model as it is now; else the call itself,
    /// with the provider's retries: its answer stored with its cost, as a job's piece's is;
    /// refused by `judge` and billed to the charged piece, not stored.
    async fn call_once<P: Asked>(
        &self,
        call: Call,
        judge: &P,
        stop: &StopSignal,
    ) -> Result<Ended, EngineError> {
        // Stopped while another call for the same answer ran: nothing is sent.
        if stop.is_stopped() {
            return Ok(Ended::Interrupted);
        }
        let Call {
            job,
            setup,
            mut charged,
            input,
            key,
        } = call;
        // Asked again: the wait for that call may have been long.
        let (about, source, to) = judge.about();
        self.check_kept_ask(about, source, to)?;
        self.check_consent(std::slice::from_ref(to))?;
        let identity = self.identity_now(&setup.provider, &setup.model).await;
        let digest = identity.as_ref().and_then(|i| i.digest.as_deref());
        let (key, kept) = self.served(AskedOf::setup(job.task, &setup), &key, digest)?;
        if let Some(stored) = kept {
            return Ok(Ended::Answer {
                stored: Box::new(stored),
                cached: true,
            });
        }
        if self.month_ceiling_blocks(&setup.provider, &setup.model) {
            return Ok(Ended::Failed(EngineError::MonthCeiling.to_string()));
        }
        let api_key = self.ready_key(&setup.provider, &setup.model, &job.settings.languages)?;
        let provider = self.provider(&setup.provider)?;
        let spent = Arc::new(Mutex::new(self.store.spent(job.id)?));
        let called = self
            .call(
                &job,
                setup.step(),
                &provider,
                &api_key,
                &mut charged,
                &input,
                &setup.prompt.user_prompt,
                &setup.options,
                &spent,
                stop,
                None,
            )
            .await?;
        match called {
            Called::Answer(mut answer) => {
                answer.output = crate::piece::finish(job.task, answer.output);
                if let Some(reason) = judge.refusal(&answer.output.text) {
                    // Paid for, though nothing is kept: charged to the piece reviewed.
                    self.bill(
                        &charged,
                        &setup.provider,
                        &setup.model,
                        &answer.output.usage,
                        &spent,
                    )?;
                    return Ok(Ended::Failed(reason));
                }
                let paid = Paid {
                    job: charged.job_id,
                    source: charged.source_id,
                    kind: SpendingKind::Review,
                };
                let read_on = self.read_now(&setup, identity);
                let stored = self.store_answer(&key, setup.step(), *answer, read_on, paid)?;
                Ok(Ended::Answer {
                    stored: Box::new(stored),
                    cached: false,
                })
            }
            Called::Interrupted => Ok(Ended::Interrupted),
            Called::Fatal(e) => Ok(Ended::Failed(e.to_string())),
            Called::Failed(e) => Ok(Ended::Failed(
                e.map_or_else(|| "The model did not answer".to_string(), |e| e.to_string()),
            )),
            Called::OverCeiling => Ok(Ended::Failed(EngineError::MonthCeiling.to_string())),
        }
    }

    /// Stops the requests from the review that would now send a document kept on this computer
    /// elsewhere, as [`Engine::pause_kept_jobs`] pauses the jobs: what a service was already sent
    /// comes back and is kept.
    pub(crate) fn stop_kept_asks(&self) {
        self.stop_refused::<PassageProposal>(&self.waiting.passages);
        self.stop_refused::<RegionReading>(&self.waiting.region_readings);
    }

    fn stop_refused<P: Asked>(&self, waiting: &Calls) {
        let waiting: Vec<(String, StopSignal)> = lock(waiting)
            .iter()
            .map(|(id, stop)| (id.clone(), stop.clone()))
            .collect();
        for (id, stop) in waiting {
            // One not recorded yet sent nothing, and asks again before it does.
            let Ok(asked) = P::load(&*self.store, &id) else {
                continue;
            };
            let (job, source, to) = asked.about();
            if let Err(e) = self.check_kept_ask(job, source, to) {
                tracing::warn!(job = %job, error = %e, "a request from the review was stopped");
                stop.stop();
            }
        }
    }

    /// Leaves a request unused; nothing when it is not waiting for a decision.
    pub(crate) fn discard<P: Asked>(&self, id: &str) -> Result<(), EngineError> {
        let mut proposal = P::load(&*self.store, id)?;
        if proposal.status() != ProposalStatus::Answered {
            return Ok(());
        }
        proposal.lifecycle().discard(Timestamp::now());
        proposal.record(&*self.store, None)?;
        Ok(())
    }

    /// Records a decision (accepted or undone) with what it writes, in one transaction, and
    /// writes the job's files again a little later.
    pub(crate) fn write_decision<P: Asked>(
        &self,
        proposal: &P,
        effect: &P::Effect,
        job: JobId,
    ) -> Result<(), EngineError> {
        proposal.record(&*self.store, Some(effect))?;
        self.write_later(job);
        Ok(())
    }

    /// A finished piece of a set-up, or "nothing read".
    pub(crate) fn finished_piece(
        &self,
        job: JobId,
        setup: SetupId,
        source: SourceId,
        index: u32,
    ) -> Result<PieceState, EngineError> {
        self.store
            .source_pieces(job, setup, source)?
            .into_iter()
            .find(|p| p.index == index && p.status.is_finished())
            .ok_or(EngineError::NothingRead)
    }

    /// A finished piece's text as the review shows it: the correction, else the model's, with
    /// the speakers' names.
    pub(crate) fn shown_text(&self, state: &PieceState) -> Result<String, EngineError> {
        let corrections =
            self.store
                .source_corrections(state.job_id, state.setup_id, state.source_id)?;
        let speakers = kalamu_core::SpeakerIndex::new(self.store.source_speaker_names(
            state.job_id,
            state.setup_id,
            state.source_id,
        )?);
        Ok(self
            .store
            .text(state, &corrections, &speakers)?
            .unwrap_or_default())
    }

    /// The piece's correction as it stands (or none yet, as an empty one), and that correction
    /// with `replace` made in the text as the review shows it now, at `now`, the piece left
    /// reviewed or not as it was: `changed` when `replace` finds no longer what it replaces.
    pub(crate) fn correction_replacing(
        &self,
        state: &PieceState,
        now: Timestamp,
        replace: impl FnOnce(&str) -> Option<String>,
        changed: EngineError,
    ) -> Result<(Correction, Correction), EngineError> {
        let corrections =
            self.store
                .source_corrections(state.job_id, state.setup_id, state.source_id)?;
        let before = Correction::as_it_stands(&corrections, state, now);
        let corrected = replace(&self.shown_text(state)?).ok_or(changed)?;
        let after = Correction {
            text: Some(corrected),
            updated_at: now,
            ..before.clone()
        };
        Ok((before, after))
    }
}

/// The requests of a kind (`what`) that provenance lists. A store that keeps none answers none;
/// a job database that cannot be read fails the export, saying what it could not read, rather
/// than write provenance as if nothing had been asked.
pub(crate) fn kept<T>(
    what: &str,
    found: Result<Vec<T>, StoreError>,
) -> Result<Vec<T>, EngineError> {
    match found {
        Ok(found) => Ok(found),
        Err(StoreError::Database(e)) => Err(StoreError::Database(format!(
            "{what} could not be read for the provenance: {e}"
        ))
        .into()),
        Err(e) => Err(e.into()),
    }
}

/// Returns once `stop` is set.
pub(crate) async fn stopped(stop: &StopSignal) {
    while !stop.is_stopped() {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_waits_until_dropped_and_only_its_own_stop_is_raised() {
        let waiting = Mutex::new(HashMap::new());
        let first = Waiting::new(&waiting, "a");
        let second = Waiting::new(&waiting, "b");
        Waiting::cancel(&waiting, "a");
        assert!(first.stop.is_stopped());
        assert!(!second.stop.is_stopped());
        drop(first);
        assert!(!lock(&waiting).contains_key("a"));
        // No longer waiting: nothing to stop, and nothing breaks.
        Waiting::cancel(&waiting, "a");
        assert!(lock(&waiting).contains_key("b"));
        drop(second);
        assert!(lock(&waiting).is_empty());
    }
}
