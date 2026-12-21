//! What a form is told of a model before anything starts (#498): whether it can run now and,
//! when not, why, as the engine's own providers and keys answer.

use crate::KeySource;
use kalamu_catalog::{Blocker, CannotRun, ResolvedSetupsAsk};

use super::*;

fn fake() -> ProviderId {
    ProviderId::new("fake")
}

fn asked(model: &str) -> ResolvedSetupsAsk {
    let choice =
        kalamu_catalog::Catalog::bundled().choice_of(Task::TextExtraction, &fake(), model, None);
    ResolvedSetupsAsk {
        task: Task::TextExtraction,
        setups: vec![choice],
        sources: None,
        needs: Vec::new(),
        kept_here: false,
    }
}

#[test]
fn a_model_says_why_it_cannot_run() {
    let f = fixture();
    assert_eq!(f.engine.why_not(&fake(), "fake-model"), None);
    assert!(f.engine.can_choose(&fake(), "fake-model"));
    assert!(f.engine.resolve_setups(&asked("fake-model")).ready);

    f.fake.not_downloaded.store(true, Ordering::SeqCst);
    assert_eq!(
        f.engine.why_not(&fake(), "fake-model"),
        Some(CannotRun::NotDownloaded)
    );
    assert!(!f.engine.can_choose(&fake(), "fake-model"));
    let resolved = f.engine.resolve_setups(&asked("fake-model"));
    assert!(!resolved.ready);
    assert_eq!(resolved.blockers.len(), 1);
    assert_eq!(resolved.blockers[0].reason, Blocker::NotDownloaded);

    assert_eq!(
        f.engine.why_not(&ProviderId::new("nowhere"), "a-model"),
        Some(CannotRun::Unavailable),
        "a provider this engine does not have"
    );
}

struct NoKeys;

impl KeySource for NoKeys {
    fn key(&self, _provider: &ProviderId) -> Option<kalamu_core::ApiKey> {
        None
    }
}

#[test]
fn a_provider_without_its_key_says_so_before_anything_else() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let provider = Fake::new();
    // Not downloaded either: the key is what the researcher is told of first.
    provider.not_downloaded.store(true, Ordering::SeqCst);
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = Engine::new(
        store,
        vec![provider],
        kalamu_catalog::Catalog::bundled(),
        PromptLibrary::in_memory(),
        Arc::new(NoKeys),
        test_config(dir.path()),
    );
    assert_eq!(
        engine.why_not(&fake(), "fake-model"),
        Some(CannotRun::KeyMissing)
    );
    let resolved = engine.resolve_setups(&asked("fake-model"));
    assert_eq!(resolved.blockers[0].reason, Blocker::KeyMissing);
    assert!(!resolved.ready);
}
