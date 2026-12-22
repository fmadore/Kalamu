//! How a model runs on its server while a job reads with it, and how long a page takes there
//! (#375).
//!
//! **How it runs.** Once a model's first answer of a run is kept, its provider is asked once
//! what its server holds in memory ([`Provider::loaded`]: Ollama's `/api/ps`), on a task of its
//! own so the job does not wait, and what it says of the model is sent to the interface
//! ([`ProgressEvent::ModelLoaded`]) and written to the log, without the server's name or
//! address. Asked after the first answer, not before, since only then is the model loaded;
//! asked once a run, never on a timer, which would add load to a server already slow. A
//! provider that says nothing (every company's service, every engine inside Kalamu) costs
//! nothing and sends no event.
//!
//! **How long a page takes.** The timing an answer keeps ([`kalamu_core::AnswerTiming`]) is
//! read back from the newest answers a model gave for a task ([`JobStore::answer_timings`]),
//! the model's loading left apart ([`PagePace`]), for New job's estimate. Kept in memory once
//! read, and read again once the model keeps another timed answer.
//!
//! [`JobStore::answer_timings`]: kalamu_core::JobStore::answer_timings

use std::collections::{HashMap, HashSet};

use kalamu_core::{JobId, PagePace, ProgressEvent, ProviderId, Task};

use crate::Engine;
use crate::control::lock;

/// The models whose load was already asked in each running job's run, by job.
pub(crate) type Asked = HashMap<JobId, HashSet<(ProviderId, String)>>;

/// What the newest answers of each model say of its pace, by provider, model and task, once
/// read; `None` for a model that kept no timing.
pub(crate) type Paces = HashMap<(ProviderId, String, Task), Option<PagePace>>;

/// How many of a model's newest answers its pace is measured over.
const PACE_ANSWERS: usize = 20;

impl Engine {
    /// Starts watching `job`'s run: each model's first answer asks how it runs.
    pub(crate) fn watch_loads(&self, job: JobId) {
        lock(&self.runs.loads_asked).insert(job, HashSet::new());
    }

    /// Forgets `job`'s run once it ends: the next run asks again.
    pub(crate) fn forget_loads(&self, job: JobId) {
        lock(&self.runs.loads_asked).remove(&job);
    }

    /// After an answer of `model` of `provider` was kept for `job`: the first of the run asks
    /// the provider how the model runs, on a task of its own. Answers outside a running job (a
    /// passage asked from the review) ask nothing.
    pub(crate) fn after_answer(&self, job: JobId, provider: &ProviderId, model: &str) {
        let first = lock(&self.runs.loads_asked)
            .get_mut(&job)
            .is_some_and(|asked| asked.insert((provider.clone(), model.to_string())));
        if !first {
            return;
        }
        let (Ok(serving), Ok(key)) = (self.provider(provider), self.key_for(provider)) else {
            return;
        };
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let (events, provider, model) = (self.events.clone(), provider.clone(), model.to_string());
        runtime.spawn(async move {
            let Some(load) = serving
                .loaded(&key)
                .await
                .and_then(|loads| loads.into_iter().find(|l| l.model == model))
            else {
                return;
            };
            tracing::info!(
                job = %job,
                model = %load.model,
                size_mb = load.size_bytes / 1_000_000,
                graphics_percent = load.graphics_percent,
                context = ?load.context,
                "how the model runs on its server"
            );
            let _ = events.send(ProgressEvent::ModelLoaded {
                job_id: job,
                provider,
                model,
                load,
            });
        });
    }

    /// How long `model` of `provider` took over a page of `task`, from its newest timed
    /// answers; `None` before it kept any, or when the job database cannot say.
    pub(crate) fn page_pace(
        &self,
        provider: &ProviderId,
        model: &str,
        task: Task,
    ) -> Option<PagePace> {
        let wanted = (provider.clone(), model.to_string(), task);
        if let Some(pace) = lock(&self.runs.paces).get(&wanted) {
            return *pace;
        }
        let timings = self
            .store
            .answer_timings(provider, model, task, PACE_ANSWERS)
            .ok()?;
        let pace = PagePace::of(&timings);
        lock(&self.runs.paces).insert(wanted, pace);
        pace
    }

    /// A timed answer of `model` was kept: its pace is read again when next asked.
    pub(crate) fn pace_changed(&self, provider: &ProviderId, model: &str) {
        lock(&self.runs.paces).retain(|(p, m, _), _| !(p == provider && m == model));
    }
}
