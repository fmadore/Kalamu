//! Where the command line's keys come from: `KALAMU_<PROVIDER>_API_KEY` when it is set and not
//! blank (`KALAMU_GEMINI_API_KEY`, `KALAMU_OWN_0000ABCD_API_KEY` for a server of one's own), else
//! the system keychain's entry the app's Settings wrote (`headless::keychain`), unless
//! `--no-keychain`. Each key is read once, when a request first needs it, and kept in memory
//! only: never printed, logged or written.

use std::collections::HashMap;
use std::sync::Mutex;

use kalamu_core::{ApiKey, ProviderId};
use kalamu_engine::KeySource;

use crate::headless::keychain;

/// The environment variable that holds a provider's key: `KALAMU_GEMINI_API_KEY`.
pub fn env_name(provider: &ProviderId) -> String {
    let id: String = provider
        .as_str()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase()
            } else {
                '_'
            }
        })
        .collect();
    format!("KALAMU_{id}_API_KEY")
}

/// How the keychain is read for a provider; tests give their own.
type ReadKeychain = Box<dyn Fn(&ProviderId) -> Option<String> + Send + Sync>;
/// How the environment is read; tests give their own.
type ReadEnv = Box<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// The keys, read once each, from the environment and then the keychain.
pub struct CliKeys {
    env: ReadEnv,
    keychain: Option<ReadKeychain>,
    found: Mutex<HashMap<ProviderId, Option<String>>>,
}

impl CliKeys {
    /// The environment's variables and, unless `keychain` is false, the system keychain.
    pub fn new(keychain: bool) -> Self {
        let read: ReadKeychain = Box::new(|provider| match keychain::read(provider) {
            Ok(key) => key,
            Err(e) => {
                // The error says what the keychain answered, never a key.
                tracing::warn!(provider = %provider, error = %e, "the keychain could not be read");
                None
            }
        });
        Self::reading(
            Box::new(|name| std::env::var(name).ok()),
            keychain.then_some(read),
        )
    }

    fn reading(env: ReadEnv, keychain: Option<ReadKeychain>) -> Self {
        Self {
            env,
            keychain,
            found: Mutex::new(HashMap::new()),
        }
    }

    /// Keys given whole, for tests: as if each were in the environment.
    #[cfg(test)]
    pub fn given(keys: &[(&str, &str)]) -> Self {
        let keys: HashMap<String, String> = keys
            .iter()
            .map(|(p, k)| (env_name(&ProviderId::new(*p)), (*k).to_string()))
            .collect();
        Self::reading(Box::new(move |name| keys.get(name).cloned()), None)
    }

    fn read(&self, provider: &ProviderId) -> Option<String> {
        let clean = |key: String| Some(key.trim().to_string()).filter(|k| !k.is_empty());
        (self.env)(&env_name(provider))
            .and_then(clean)
            .or_else(|| self.keychain.as_ref()?(provider).and_then(clean))
    }
}

impl KeySource for CliKeys {
    fn key(&self, provider: &ProviderId) -> Option<ApiKey> {
        let mut found = self.found.lock().unwrap_or_else(|p| p.into_inner());
        found
            .entry(provider.clone())
            .or_insert_with(|| self.read(provider))
            .clone()
            .map(ApiKey::new)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn id(s: &str) -> ProviderId {
        ProviderId::new(s)
    }

    #[test]
    fn variable_names_follow_the_provider_id() {
        assert_eq!(env_name(&id("gemini")), "KALAMU_GEMINI_API_KEY");
        assert_eq!(env_name(&id("own-0000abcd")), "KALAMU_OWN_0000ABCD_API_KEY");
    }

    #[test]
    fn the_environment_comes_first_and_a_blank_variable_counts_as_unset() {
        let env: ReadEnv = Box::new(|name| match name {
            "KALAMU_GEMINI_API_KEY" => Some("  env-gemini-key ".into()),
            "KALAMU_OPENAI_API_KEY" => Some("   ".into()),
            _ => None,
        });
        let keychain: ReadKeychain = Box::new(|p| Some(format!("keychain-{}-key", p.as_str())));
        let keys = CliKeys::reading(env, Some(keychain));
        let key = |p: &str| keys.key(&id(p)).map(|k| k.expose().to_string());
        assert_eq!(key("gemini").as_deref(), Some("env-gemini-key"));
        assert_eq!(key("openai").as_deref(), Some("keychain-openai-key"));
    }

    #[test]
    fn without_the_keychain_only_the_environment_counts() {
        let env: ReadEnv =
            Box::new(|name| (name == "KALAMU_MISTRAL_API_KEY").then(|| "m-key".into()));
        let keys = CliKeys::reading(env, None);
        assert!(keys.key(&id("mistral")).is_some());
        assert!(keys.key(&id("gemini")).is_none());
    }

    #[test]
    fn a_key_never_shows_in_debug_output() {
        let keys = CliKeys::given(&[("gemini", "plain-secret-value")]);
        let key = keys.key(&id("gemini"));
        assert!(!format!("{key:?}").contains("plain-secret-value"));
    }
}
