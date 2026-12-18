//! API keys in the system keychain (Credential Manager on Windows, the Keychain on macOS, the
//! desktop's Secret Service on Linux), one
//! entry per provider, adapted from Live Translation's `secrets.rs`. Keys are read on the Rust
//! side only, when a request needs them; they never reach the interface, the job database,
//! logs or provenance.
//!
//! In debug builds a `GEMINI_API_KEY`-style environment variable is accepted as a fallback for
//! development, never for a server of the researcher's own (`own-…`), whose key is saved with
//! the server.

use std::collections::HashMap;
use std::sync::Mutex;

use kalamu_core::{ApiKey, ProviderId};
use kalamu_engine::KeySource;

use crate::errors::{AppError, id};

use crate::headless::keychain;

/// A keychain error as the interface tells it: no keychain at all is told apart, with what to do.
fn keychain_error(error: keyring::Error) -> AppError {
    let id = if crate::platform::keychain_missing(&error) {
        id::NO_KEYCHAIN
    } else {
        id::KEYCHAIN
    };
    AppError::new(id, error)
}

fn env_var(provider: &ProviderId) -> String {
    match provider.as_str() {
        "anthropic" => "ANTHROPIC_API_KEY".into(),
        other => format!("{}_API_KEY", other.to_ascii_uppercase()),
    }
}

/// Keys from the keychain, cached in memory so a job does not hit the keychain on every
/// page.
#[derive(Default)]
pub struct CredentialKeys {
    cache: Mutex<HashMap<ProviderId, Option<String>>>,
}

/// Whether this is the test build, whose keys live in memory only and which never asks or
/// writes the keychain (`test_overrides`).
const KEYCHAIN: bool = !cfg!(feature = "test-overrides");

impl CredentialKeys {
    /// The test build's keys, held in memory from the start; the keychain is never asked.
    #[cfg(feature = "test-overrides")]
    pub fn held(keys: HashMap<ProviderId, Option<String>>) -> Self {
        Self {
            cache: Mutex::new(keys),
        }
    }

    fn read(provider: &ProviderId) -> Result<Option<String>, keyring::Error> {
        if !KEYCHAIN {
            return Ok(None);
        }
        // The keychain's entry, a legacy one moved (shared with `kalamu-cli`).
        if let Some(key) = keychain::read(provider)? {
            return Ok(Some(key));
        }
        // Never for a server of the researcher's own, whose entry says whether it holds a key:
        // a variable could not be told from a key in the keychain.
        if cfg!(debug_assertions) && !kalamu_catalog::is_own_id(provider.as_str()) {
            return Ok(std::env::var(env_var(provider))
                .ok()
                .filter(|k| !k.trim().is_empty()));
        }
        Ok(None)
    }

    /// A failed read must abort replacement before the previous entry is removed.
    pub fn before_replacement(&self, provider: &ProviderId) -> Result<Option<String>, AppError> {
        if KEYCHAIN {
            Self::read(provider).map_err(keychain_error)
        } else {
            Ok(self.lock().get(provider).cloned().flatten())
        }
    }

    pub fn set(&self, provider: &ProviderId, key: &str) -> Result<(), AppError> {
        // Checked and saved as `kalamu-cli keys save` checks and saves it.
        let key =
            keychain::checked(key).map_err(|refused| AppError::new(id::KEY_FORMAT, refused))?;
        if KEYCHAIN {
            keychain::save(provider, key).map_err(keychain_error)?;
        }
        self.lock().insert(provider.clone(), Some(key.to_string()));
        Ok(())
    }

    pub fn clear(&self, provider: &ProviderId) -> Result<(), AppError> {
        if KEYCHAIN {
            keychain::remove(provider).map_err(keychain_error)?;
        }
        self.lock().insert(provider.clone(), None);
        Ok(())
    }

    pub fn has(&self, provider: &ProviderId) -> bool {
        self.key(provider).is_some()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<ProviderId, Option<String>>> {
        crate::lock(&self.cache)
    }
}

impl KeySource for CredentialKeys {
    /// The key, read from the keychain the first time and then from memory. Only an answer is
    /// kept, a key or the keychain's word that there is none: a read that failed (the keychain
    /// locked, its prompt refused) is asked again next time, so the key does not look missing
    /// until the app is restarted.
    fn key(&self, provider: &ProviderId) -> Option<ApiKey> {
        {
            let cache = self.lock();
            if let Some(known) = cache.get(provider) {
                return known.clone().map(ApiKey::new);
            }
        }
        // Release the cache mutex before reading the OS keychain so a blocking keychain prompt
        // or slow read never stalls callers reading other providers' cached keys.
        match Self::read(provider) {
            Ok(key) => {
                // A concurrent clear or replacement wins over a slow keychain read.
                self.lock()
                    .entry(provider.clone())
                    .or_insert(key)
                    .clone()
                    .map(ApiKey::new)
            }
            Err(e) => {
                tracing::warn!(provider = %provider, error = %e, "the keychain could not be read");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_and_variables_follow_the_provider_id() {
        assert_eq!(
            keychain::account(&ProviderId::new("gemini")),
            "gemini-api-key"
        );
        assert_eq!(env_var(&ProviderId::new("anthropic")), "ANTHROPIC_API_KEY");
        assert_eq!(env_var(&ProviderId::new("openai")), "OPENAI_API_KEY");
    }
}
