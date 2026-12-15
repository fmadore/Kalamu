//! A job Kalamu pauses itself, with a reason the interface words ([`JobHold`]), and the work
//! that keeps the computer awake.
//!
//! A hold is a pause like the researcher's: nothing new starts, the pieces in flight finish and
//! are kept, the run ends as paused, nothing is lost and nothing is paid twice, and Start
//! resumes it. The hold adds
//! why, and, for a lost connection, a watch that resumes the job once a request to the provider
//! passes again: another call's, or a request for its list of models, which costs nothing and
//! carries no file. Pausing the job, cancelling or deleting it, or starting it ends the watch.
//! A hold lives as long as the app: after a restart the job is an ordinary paused one, but for
//! a hold about spending, which the job database keeps ([`crate::spending`]).

use std::sync::Arc;
use std::time::Duration;

use kalamu_core::{
    ApiKey, Job, JobHold, JobId, ProgressEvent, ProviderError, ProviderId, StopSignal,
};
use tokio::sync::watch;

use crate::Engine;
use crate::control::lock;
use crate::gate::Told;

/// The longest wait between two requests asking whether the connection is back.
const LONGEST_PROBE_WAIT: Duration = Duration::from_secs(120);

/// A job held, and the signal that ends its watch.
pub(crate) struct Held {
    pub hold: JobHold,
    watch: StopSignal,
}

impl Engine {
    /// Pauses the running job `id` for `hold`, when `stop` is its run's own signal, so that a
    /// passage asked from the review never pauses the job it belongs to. The job's pieces in
    /// flight finish and are kept, as on any pause. True when the job is paused (or already
    /// stopping), false when the call is not part of its run.
    pub(crate) fn hold_job(&self, id: JobId, hold: JobHold, stop: &StopSignal) -> bool {
        let Some(control) = self.running_control(id) else {
            return false;
        };
        let mut control = lock(&control);
        if !control.stop.same(stop) {
            return false;
        }
        // The researcher's own pause or cancel, asked first, is kept as theirs.
        if !(control.cancel || control.pause) {
            tracing::warn!(job = %id, ?hold, "job paused by Kalamu");
            control.hold = Some(hold);
            control.pause = true;
        }
        let pausing = !control.stop.is_stopped();
        control.stop.finish_in_flight();
        drop(control);
        if pausing {
            self.emit(ProgressEvent::JobPausing { job_id: id });
        }
        true
    }

    /// Records the hold of a job whose run just ended as paused, and starts watching for the
    /// moment it can go on, for a hold Kalamu lifts itself.
    pub(crate) fn keep_held(self: &Arc<Self>, id: JobId, hold: JobHold) {
        // The run has ended: calls sent before the pause are back and paid, so a hold about
        // spending says what the job cost by then, not when it was paused.
        let hold = match hold {
            // The month's figure, likewise, with every job's calls back.
            JobHold::Month {
                limit_usd,
                spent_usd,
            } => JobHold::Month {
                limit_usd,
                spent_usd: self
                    .store
                    .spent_this_month(&self.engines_inside())
                    .map_or(spent_usd, |now| spent_usd.max(now)),
            },
            hold if hold.is_kept() => hold.spent_by_now(self.store.spent(id).ok()),
            hold => hold,
        };
        let watch = StopSignal::default();
        match &hold {
            JobHold::Unreachable { provider } => {
                self.watch_connection(id, provider.clone(), watch.clone());
            }
            // Kept in the job database too, as a restart does not lift it (#281).
            JobHold::Ceiling { .. } | JobHold::PastEstimate { .. } | JobHold::Month { .. } => {
                if let Err(e) = self.keep_hold(id, &hold) {
                    tracing::warn!(job = %id, error = %e, "the hold could not be kept");
                }
            }
            // The researcher frees space, or downloads the model, and starts the job again:
            // nothing to watch.
            JobHold::DiskFull { .. } | JobHold::NotDownloaded { .. } => {}
        }
        let old = lock(&self.holds).insert(id, Held { hold, watch });
        if let Some(old) = old {
            old.watch.stop();
        }
    }

    /// Forgets the hold of `id` and ends its watch: the researcher started, paused, cancelled
    /// or deleted the job, or Kalamu started it again.
    pub(crate) fn release_hold(&self, id: JobId) {
        self.release_watch(id);
        if let Err(e) = self.forget_kept_hold(id) {
            tracing::warn!(job = %id, error = %e, "the kept hold could not be cleared");
        }
    }

    /// Forgets the hold of `id` held in memory and ends its watch, leaving one the job database
    /// keeps.
    pub(crate) fn release_watch(&self, id: JobId) {
        if let Some(held) = lock(&self.holds).remove(&id) {
            held.watch.stop();
        }
    }

    /// Why Kalamu paused `id` itself, while it waits.
    pub(crate) fn hold_of(&self, id: JobId) -> Option<JobHold> {
        lock(&self.holds).get(&id).map(|h| h.hold.clone())
    }

    /// The first offline model, or language data, that `job` reads with and that is not
    /// downloaded, as the hold that says so (#379); none when every one is there, or the job
    /// uses none.
    pub(crate) fn not_downloaded(&self, job: &Job) -> Option<JobHold> {
        job.setups.iter().find_map(|setup| {
            let checks =
                std::iter::once((&setup.provider, setup.model.as_str(), Some(&setup.options)))
                    .chain(setup.merge_step().map(|m| (m.provider, m.model, None)));
            for (provider_id, model, options) in checks {
                let Ok(provider) = self.provider(provider_id) else {
                    continue;
                };
                let ready = match options {
                    Some(opts) => {
                        provider.check_ready_with_options(model, &job.settings.languages, opts)
                    }
                    None => provider.check_ready(model, &job.settings.languages),
                };
                if let Err(ProviderError::NotInstalled(missing)) = ready {
                    return Some(JobHold::NotDownloaded {
                        provider: provider_id.clone(),
                        model: missing,
                    });
                }
            }
            None
        })
    }

    /// Resumes `id` once a request to `provider` passes again: asked after 3 base delays (15 s
    /// in the app), then twice as long each time up to two minutes, and at once when another
    /// call to the provider passes meanwhile.
    fn watch_connection(self: &Arc<Self>, id: JobId, provider: ProviderId, watch: StopSignal) {
        let engine = Arc::downgrade(self);
        let mut wait = (self.config.base_delay * 3).min(LONGEST_PROBE_WAIT);
        let gate = self.gate(&provider);
        tokio::spawn(async move {
            loop {
                gate.passed_or(wait).await;
                if watch.is_stopped() {
                    return;
                }
                let Some(engine) = engine.upgrade() else {
                    return;
                };
                if engine.connection_back(&provider).await {
                    // Still held by this watch, not started or released meanwhile.
                    if watch.is_stopped() {
                        return;
                    }
                    tracing::info!(job = %id, %provider, "connection back: job resumed");
                    if let Err(e) = engine.start(id) {
                        tracing::warn!(job = %id, error = %e, "the job could not be resumed");
                        engine.release_hold(id);
                    }
                    return;
                }
                wait = (wait * 2).min(LONGEST_PROBE_WAIT);
            }
        });
    }

    /// Whether `provider` answers again: asked for its list of models, free and without a file.
    /// Any answer but a connection not made counts: a key now refused stops the job resumed,
    /// as it would have before.
    async fn connection_back(&self, provider: &ProviderId) -> bool {
        let Ok(found) = self.provider(provider) else {
            return false;
        };
        let key = if found.needs_key() {
            match self.keys.key(provider) {
                Some(key) => key,
                None => return false,
            }
        } else {
            ApiKey::new("")
        };
        let answer = found.list_models(&key).await;
        let gate = self.gate(provider);
        match &answer {
            Ok(_) => gate.tell(Told::Passed),
            Err(err) => gate.tell(Told::Failed(err)),
        };
        !matches!(
            answer,
            Err(ProviderError::Unreachable(_) | ProviderError::Transient(_))
        )
    }

    /// Kept while work runs at once, so that the computer stays awake: the shell keeps it
    /// awake while any is held ([`Engine::awake`]). A job waiting for a batch holds none.
    pub(crate) fn stay_awake(&self) -> Awake {
        self.awake.send_modify(|n| *n += 1);
        Awake(self.awake.clone())
    }

    /// How many pieces of work run at once now, each needing the computer awake; the shell
    /// keeps it from sleeping while this is above zero.
    pub fn awake(&self) -> watch::Receiver<u32> {
        self.awake.subscribe()
    }
}

/// Work that needs the computer awake, until dropped.
pub(crate) struct Awake(watch::Sender<u32>);

impl Drop for Awake {
    fn drop(&mut self) {
        self.0.send_modify(|n| *n = n.saturating_sub(1));
    }
}
