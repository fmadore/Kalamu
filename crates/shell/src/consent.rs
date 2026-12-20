//! The researcher's consent to send their files to a provider, as both shells hold and ask it.
//!
//! Consent is recorded in Settings (`ai_consent`), given in the app's window and withdrawn when
//! a server's address changes or it is removed ([`crate::servers::forget_consent`]). The engine
//! enforces it on every path that makes or starts work, asking [`Agreed`], which answers from
//! the settings as they stand at that moment. A shell asks earlier only to word its own answer:
//! what the window must ask the researcher (`Engine::unconsented`), and what the command line
//! must be allowed for one run ([`to_ask`]).

use std::sync::{Arc, Mutex, PoisonError};

use kalamu_core::{Consents, ProviderId};
use kalamu_engine::{Engine, EngineError};

use crate::settings::Settings;

/// What the researcher agreed to, read from the settings the shell holds, as they are when the
/// engine asks: the app's own, changed under its lock by its window's commands; the command
/// line's, changed by its one way of saving them. The settings' lock is taken for the answer:
/// a shell never holds it across a call that makes or starts work.
pub struct Agreed(Arc<Mutex<Settings>>);

impl Agreed {
    pub fn new(settings: Arc<Mutex<Settings>>) -> Arc<Self> {
        Arc::new(Self(settings))
    }
}

impl Consents for Agreed {
    fn agreed(&self, provider: &ProviderId) -> bool {
        // A lock poisoned by a panic elsewhere still holds the settings as last saved.
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .ai_consent
            .contains(provider)
    }
}

/// The providers among `providers` the researcher has yet to agree to, as
/// `Engine::unconsented` lists them; refused when one is a provider the engine does not know
/// (a server since removed), which can be sent nothing. What the command line asks before it
/// agrees for one run (`--allow-send`, or the researcher's yes at a terminal).
pub fn to_ask(engine: &Engine, providers: Vec<ProviderId>) -> Result<Vec<ProviderId>, EngineError> {
    for provider in &providers {
        engine.provider(provider)?;
    }
    Ok(engine.unconsented(providers))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn consent_is_read_from_the_settings_as_they_are_when_asked() {
        let server = ProviderId::new("own-0000abcd");
        let settings = Arc::new(Mutex::new(Settings {
            ai_consent: vec![server.clone()],
            ..Settings::default()
        }));
        let agreed = Agreed::new(settings.clone());
        assert!(agreed.agreed(&server));
        assert!(!agreed.agreed(&ProviderId::new("gemini")));
        // Withdrawn, as when the server's address changes: refused from the next request on.
        settings.lock().unwrap().ai_consent.clear();
        assert!(!agreed.agreed(&server));
    }
}
