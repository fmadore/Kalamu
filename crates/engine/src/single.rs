//! What every call made outside a job's run shares, whichever of the two paths makes it: a
//! request from the review (a passage corrected, a region read again: [`crate::asked`]) or a
//! project's own call (an answer from the passages found, a synthesis, a brief:
//! [`crate::project_call`]).
//!
//! - One call at a time for an answer ([`Engine::one_at_a_time`]): the same asked while a call
//!   for it runs (twice at once, or again after a stop) waits for that call and takes its answer
//!   from the cache, rather than paying for a second one.
//! - What the cache serves is what it serves a job's piece ([`crate::served`]), by the model its
//!   provider says it serves now ([`Engine::identity_now`]): a server's model pulled again under
//!   its name is another model here too, and an answer keeps where it was read.
//! - Known while it runs, waited for or not ([`Engine::answers_awaited`]), so that quitting waits
//!   for an answer paid for, as it waits for a job's pieces already sent
//!   ([`Engine::stop_answers`]).
//! - What it would cost is said before it is asked, by one rule ([`Engine::asking_costs`]).

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use kalamu_catalog::Catalog;
use kalamu_core::{
    CacheKey, ModelIdentity, ProgressEvent, ProviderId, Reach, ReadOn, Setup, StopSignal,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use ts_rs::TS;

use crate::control::lock;
use crate::{Engine, EngineError};

/// What asking for an answer outside a job would cost, before it is asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct AskEstimate {
    /// About what the call costs at the model's prices; none for a model without one, for
    /// nothing to pay on this computer (an engine inside Kalamu, a server of the researcher's
    /// own there given no price), or when the answer is stored already.
    pub usd: Option<f64>,
    /// Nothing leaves this computer.
    pub offline: bool,
    /// The same was asked of this model before: the stored answer is used, at no cost.
    pub cached: bool,
}

/// The calls made outside a job's run, now.
#[derive(Default)]
pub(crate) struct SingleCalls {
    /// What the call for each answer holds while it runs, by the answer's key as its request
    /// gives it.
    alone: Mutex<HashMap<String, Weak<tokio::sync::Mutex<()>>>>,
    under_way: Arc<Mutex<Calls>>,
}

/// The calls under way, those that wait for another call included.
#[derive(Default)]
struct Calls {
    /// What stops each, by a number of its own.
    stops: HashMap<u64, StopSignal>,
    next: u64,
    /// Kalamu is quitting: nothing new is sent.
    closing: bool,
}

/// A call under way until dropped.
pub(crate) struct UnderWay {
    calls: Arc<Mutex<Calls>>,
    number: u64,
    events: broadcast::Sender<ProgressEvent>,
}

impl UnderWay {
    fn say(&self, awaited: usize) {
        let answers = awaited as u32;
        // No window open is fine: closing asks for the count itself.
        let _ = self.events.send(ProgressEvent::AnswersAwaited { answers });
    }
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        let left = {
            let mut calls = lock(&self.calls);
            calls.stops.remove(&self.number);
            calls.stops.len()
        };
        self.say(left);
    }
}

impl Engine {
    /// How many answers asked outside a job are awaited from a model, whether or not the
    /// researcher still waits for them: what quitting waits for.
    pub fn answers_awaited(&self) -> u32 {
        lock(&self.single.under_way).stops.len() as u32
    }

    /// Ends the single calls as quitting ends the jobs' ([`Engine::stop_now`]): nothing new is
    /// sent, an answer already asked of a service comes back and is kept, being paid for, and one
    /// worked on by this computer or by a server of the researcher's own stops. Never undone: for
    /// an app that is closing.
    pub fn stop_answers(&self) {
        let mut calls = lock(&self.single.under_way);
        calls.closing = true;
        for stop in calls.stops.values() {
            stop.stop();
        }
    }

    /// Counts a call outside a job, which `stop` stops, until what is given is dropped.
    pub(crate) fn under_way(&self, stop: &StopSignal) -> UnderWay {
        let mut calls = lock(&self.single.under_way);
        if calls.closing {
            stop.stop();
        }
        let number = calls.next;
        calls.next += 1;
        calls.stops.insert(number, stop.clone());
        let now = calls.stops.len();
        drop(calls);
        let under_way = UnderWay {
            calls: self.single.under_way.clone(),
            number,
            events: self.events.clone(),
        };
        under_way.say(now);
        under_way
    }

    /// What one call for the answer under `key` holds while it runs; the same for every ask of
    /// that answer until the last lets go of it.
    pub(crate) fn one_at_a_time(&self, key: &CacheKey) -> Arc<tokio::sync::Mutex<()>> {
        let mut alone = lock(&self.single.alone);
        alone.retain(|_, call| call.strong_count() > 0);
        if let Some(call) = alone.get(key.root()).and_then(Weak::upgrade) {
            return call;
        }
        let call = Arc::new(tokio::sync::Mutex::new(()));
        alone.insert(key.root().to_string(), Arc::downgrade(&call));
        call
    }

    /// What asking `provider` would cost: nothing when an answer `cached` is served, nor on this
    /// computer for an engine inside Kalamu or a server of the researcher's own given no price
    /// (#412), a price typed for such a server kept; else `usd`, at the model's prices.
    pub(crate) fn asking_costs(
        &self,
        provider: &ProviderId,
        cached: bool,
        usd: impl FnOnce(&Catalog) -> Option<f64>,
    ) -> Result<AskEstimate, EngineError> {
        let offline = self.provider(provider)?.reach() == Reach::ThisComputer;
        let usd = if cached {
            None
        } else {
            usd(&self.current_catalog()).filter(|usd| !(offline && *usd == 0.0))
        };
        Ok(AskEstimate {
            usd,
            offline,
            cached,
        })
    }

    /// Where an answer that `setup`'s model gives now is read: the server as it stands, and the
    /// model as its provider said (`identity`).
    pub(crate) fn read_now(
        &self,
        setup: &Setup,
        identity: Option<ModelIdentity>,
    ) -> Option<ReadOn> {
        let server = self.provider(&setup.provider).ok().and_then(|p| p.server());
        ReadOn::of(server, identity)
    }
}
