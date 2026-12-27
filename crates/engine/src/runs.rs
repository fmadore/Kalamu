//! What the engine holds of the jobs while they run, and of those it paused itself.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use kalamu_core::JobId;
use tokio::sync::watch;

use crate::control::Control;
use crate::{brought, held, identity, loaded};

pub(crate) struct Runs {
    /// The jobs running, by id, with what each was asked to do ([`crate::control`]).
    pub(crate) running: Mutex<HashMap<JobId, Arc<Mutex<Control>>>>,
    /// Jobs Kalamu paused itself, by id, with why ([`held`]).
    pub(crate) holds: Mutex<HashMap<JobId, held::Held>>,
    /// What each running job's providers said of their models at its start ([`identity`]).
    pub(crate) identities: Mutex<identity::Identities>,
    /// The answers each set-up of a running job takes from the job that one was made from
    /// ([`brought`]).
    pub(crate) brought: Mutex<brought::Taken>,
    /// The models whose load was asked in each running job's run ([`loaded`]).
    pub(crate) loads_asked: Mutex<loaded::Asked>,
    /// How long a page takes each model, once read from its answers ([`loaded`]).
    pub(crate) paces: Mutex<loaded::Paces>,
    /// Work running at once, which needs the computer awake.
    pub(crate) awake: watch::Sender<u32>,
}

impl Default for Runs {
    fn default() -> Self {
        Self {
            running: Mutex::default(),
            holds: Mutex::default(),
            identities: Mutex::default(),
            brought: Mutex::default(),
            loads_asked: Mutex::default(),
            paces: Mutex::default(),
            awake: watch::channel(0).0,
        }
    }
}
