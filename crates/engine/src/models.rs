//! The providers and the catalogue the engine runs with, replaced whole while the app runs: when
//! the researcher adds, changes or removes a server of their own, and when the model list is
//! refreshed.

use std::sync::{Arc, PoisonError, RwLock};

use kalamu_catalog::Catalog;
use kalamu_core::{Provider, ProviderId};

use crate::{Engine, EngineError, spending};

/// What is in use now. One lock for the three, so a server saved while the list is refreshed
/// never leaves the prices made from the providers or the list of a moment before.
pub(crate) struct Models(RwLock<InUse>);

struct InUse {
    providers: Arc<[Arc<dyn Provider>]>,
    /// The catalogue as the shell gave it.
    listed: Arc<Catalog>,
    /// The same as the engine prices work with it ([`spending::priced_here`]).
    priced: Arc<Catalog>,
}

impl InUse {
    fn new(listed: Arc<Catalog>, providers: Arc<[Arc<dyn Provider>]>) -> Self {
        Self {
            priced: Arc::new(spending::priced_here(&listed, &providers)),
            providers,
            listed,
        }
    }
}

impl Models {
    pub(crate) fn new(catalog: Catalog, providers: Vec<Arc<dyn Provider>>) -> Self {
        Self(RwLock::new(InUse::new(Arc::new(catalog), providers.into())))
    }

    /// Reads one of the three, shared: asking costs a count, never a copy.
    fn read<T: ?Sized>(&self, part: impl FnOnce(&InUse) -> &Arc<T>) -> Arc<T> {
        Arc::clone(part(&self.0.read().unwrap_or_else(PoisonError::into_inner)))
    }

    fn replace(&self, change: impl FnOnce(&InUse) -> InUse) {
        let mut now = self.0.write().unwrap_or_else(PoisonError::into_inner);
        *now = change(&now);
    }
}

impl Engine {
    /// The catalogue in use, as the shell gave it: shared, so asking costs a count and never a
    /// copy of every model. A caller that changes one clones it (`Catalog::clone(&…)`).
    pub fn catalog(&self) -> Arc<Catalog> {
        self.models.read(|m| &m.listed)
    }

    /// The catalogue in use with the prices the engine applies, shared: what it reads several
    /// times per piece.
    pub(crate) fn current_catalog(&self) -> Arc<Catalog> {
        self.models.read(|m| &m.priced)
    }

    pub fn set_catalog(&self, catalog: Catalog) {
        let listed = Arc::new(catalog);
        self.models
            .replace(|now| InUse::new(listed, Arc::clone(&now.providers)));
    }

    /// Replaces the providers, as [`Engine::set_catalog`] replaces the catalogue: the shell
    /// calls it with the fixed providers and one per server of the researcher's own whenever
    /// a server is added, changed or removed, so a server is usable at once. A call already
    /// sent keeps the provider it was sent to; every later lookup, a running job's next piece
    /// included, finds the new list, and a provider no longer in it is an unknown provider.
    pub fn set_providers(&self, providers: Vec<Arc<dyn Provider>>) {
        self.models
            .replace(|now| InUse::new(Arc::clone(&now.listed), providers.into()));
    }

    /// The providers in use, shared.
    pub(crate) fn current_providers(&self) -> Arc<[Arc<dyn Provider>]> {
        self.models.read(|m| &m.providers)
    }

    pub fn provider(&self, id: &ProviderId) -> Result<Arc<dyn Provider>, EngineError> {
        self.current_providers()
            .iter()
            .find(|p| &p.id() == id)
            .cloned()
            .ok_or_else(|| EngineError::UnknownProvider(id.to_string()))
    }
}
