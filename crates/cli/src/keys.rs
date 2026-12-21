//! Where the command line's keys come from: `KALAMU_<PROVIDER>_API_KEY` when it is set and not
//! blank (`KALAMU_GEMINI_API_KEY`, `KALAMU_OWN_0000ABCD_API_KEY` for a server of one's own), else
//! the system keychain's entry the app's Settings wrote (`kalamu_shell::keychain`), unless
//! `--no-keychain`. Each key is read once, when a request first needs it, and kept in memory
//! only: never printed, logged or written.
//!
//! `keys` says which providers have a key and where it comes from; `keys save`, `keys test` and
//! `keys remove` do what Settings › API keys' Save, Test and Remove do, through the same entries
//! and checks (`kalamu_shell::keychain`). A key to save is read from the standard input, or typed
//! unseen at a terminal: never an argument, which the shell's history and the process list
//! would keep.

use std::collections::HashMap;
use std::sync::Mutex;

use clap::Subcommand;
use kalamu_core::{ApiKey, ProviderId};
use kalamu_engine::KeySource;
use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::session;
use crate::shell::Shell;
use kalamu_shell::keychain;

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

/// The provider keys an environment holds, by their variables' names and never their values:
/// every `KALAMU_<PROVIDER>_API_KEY` set and not blank, in order. `kalamu-cli` names them when
/// it hands a command to the open app, whose engine does not read them.
pub fn environment_keys(
    vars: impl Iterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> Vec<String> {
    let mut names: Vec<String> = vars
        .filter(|(_, value)| !value.to_string_lossy().trim().is_empty())
        .filter_map(|(name, _)| name.into_string().ok())
        .filter(|name| {
            name.strip_prefix("KALAMU_")
                .and_then(|rest| rest.strip_suffix("_API_KEY"))
                .is_some_and(|provider| !provider.is_empty())
        })
        .collect();
    names.sort();
    names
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

#[derive(Subcommand)]
pub enum KeysAction {
    /// Save a provider's key in the system keychain, as Settings › API keys saves it. The key
    /// is read from the standard input, or typed unseen at a terminal.
    Save {
        /// The provider, as `keys` lists it (gemini, openai, anthropic, mistral…).
        provider: String,
    },
    /// Ask the provider which models its key opens, which proves the key works: the key is
    /// sent to the provider, as Settings' Test sends it.
    Test {
        /// The provider, as `keys` lists it.
        provider: String,
    },
    /// Remove a provider's key from the system keychain.
    Remove {
        /// The provider, as `keys` lists it.
        provider: String,
    },
}

/// The system keychain as the key commands use it; tests give one in memory, so that no test
/// ever reads or writes the real one.
pub trait Keychain: Send + Sync {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String>;
    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String>;
    fn remove(&self, provider: &ProviderId) -> Result<(), String>;
}

/// The system's own keychain, through the entries the app writes.
pub struct SystemKeychain;

impl Keychain for SystemKeychain {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String> {
        keychain::read(provider).map_err(|e| e.to_string())
    }

    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String> {
        keychain::save(provider, key).map_err(|e| e.to_string())
    }

    fn remove(&self, provider: &ProviderId) -> Result<(), String> {
        keychain::remove(provider).map_err(|e| e.to_string())
    }
}

/// What the key commands are handed: the keychain, unless `--no-keychain`; how the environment
/// is read; the keys a test reads, from the environment then the keychain.
pub struct KeyPlaces<'a> {
    pub keychain: Option<&'a dyn Keychain>,
    pub env: &'a (dyn Fn(&str) -> Option<String> + Sync),
    pub keys: &'a dyn KeySource,
}

/// `keys`, or `keys save`, `keys test`, `keys remove`. `typed` gives the key to save.
pub async fn dispatch(
    shell: &Shell,
    action: Option<KeysAction>,
    places: &KeyPlaces<'_>,
    typed: &(dyn Fn(&str) -> Result<String, CliError> + Sync),
    out: Out,
) -> Result<Code, CliError> {
    match action {
        None => status(shell, places, out),
        Some(KeysAction::Save { provider }) => {
            let provider = keyed_provider(shell, &provider)?;
            let Some(keychain) = places.keychain else {
                return Err(CliError::Usage(
                    "--no-keychain reads keys from the environment only: a key is saved in the \
                     system keychain, so run keys save without it"
                        .into(),
                ));
            };
            let name = provider_name(shell, &provider);
            let typed = typed(&name)?;
            let key = keychain::checked(&typed)
                .map_err(|refused| CliError::Usage(format!("the key is refused: {refused}")))?;
            keychain.save(&provider, key).map_err(|e| {
                CliError::Other(format!(
                    "the key could not be saved in the keychain ({e}); without a keychain, set {} \
                     instead",
                    env_name(&provider)
                ))
            })?;
            out.say(
                format!("Saved the {name} key in the system keychain"),
                json!({ "event": "key_saved", "provider": provider }),
            );
            Ok(Code::Done)
        }
        Some(KeysAction::Remove { provider }) => {
            let provider = keyed_provider(shell, &provider)?;
            let Some(keychain) = places.keychain else {
                return Err(CliError::Usage(
                    "--no-keychain never touches the system keychain: run keys remove without it"
                        .into(),
                ));
            };
            keychain.remove(&provider).map_err(|e| {
                CliError::Other(format!(
                    "the key could not be removed from the keychain: {e}"
                ))
            })?;
            let name = provider_name(shell, &provider);
            out.say(
                format!("Removed the {name} key from the system keychain"),
                json!({ "event": "key_removed", "provider": provider }),
            );
            if (places.env)(&env_name(&provider)).is_some_and(|k| !k.trim().is_empty()) {
                out.note(format!(
                    "{} is still set: the command line goes on reading the key from it.",
                    env_name(&provider)
                ));
            }
            Ok(Code::Done)
        }
        Some(KeysAction::Test { provider }) => test(shell, &provider, places.keys, out).await,
    }
}

/// Where each provider's key comes from, as Settings › API keys says Saved or No key.
fn status(shell: &Shell, places: &KeyPlaces<'_>, out: Out) -> Result<Code, CliError> {
    let catalog = shell.engine.catalog();
    for p in &catalog.providers {
        // An offline engine needs no key, nor a server of the researcher's own that asks for
        // none: always usable.
        let keyless = p.local || p.own.as_ref().is_some_and(|own| !own.key);
        let variable = env_name(&p.id);
        let from = if keyless {
            "not_needed"
        } else if (places.env)(&variable).is_some_and(|k| !k.trim().is_empty()) {
            "environment"
        } else {
            match places.keychain.map(|k| k.read(&p.id)) {
                Some(Ok(Some(_))) => "keychain",
                Some(Ok(None)) => "none",
                Some(Err(e)) => {
                    tracing::warn!(provider = %p.id, error = %e, "the keychain could not be read");
                    "unreadable"
                }
                None => "none",
            }
        };
        let words = match from {
            "not_needed" => "needs no key".to_string(),
            "environment" => format!("key from {variable}"),
            "keychain" => "key saved in the system keychain".to_string(),
            "unreadable" => "the keychain could not be read".to_string(),
            _ if places.keychain.is_none() => format!("no key in {variable} (keychain not read)"),
            _ => "no key".to_string(),
        };
        out.say(
            format!("{:<16} {:<28} {words}", p.id.as_str(), p.name),
            json!({
                "event": "key",
                "provider": p.id,
                "name": p.name,
                "from": from,
                "variable": (!keyless).then_some(variable),
            }),
        );
    }
    Ok(Code::Done)
}

/// The provider's models listed with its key, as Settings' Test lists them: the key works.
async fn test(
    shell: &Shell,
    asked: &str,
    keys: &dyn KeySource,
    out: Out,
) -> Result<Code, CliError> {
    let id = catalogue_provider(shell, asked)?;
    let p = shell.engine.provider(&id)?;
    // A server of the researcher's own that asks for no key is asked without one.
    let key = if !p.needs_key() && p.server().is_some() {
        ApiKey::new("")
    } else if !p.needs_key() {
        return Err(CliError::Usage(format!(
            "{id} runs on this computer and needs no key"
        )));
    } else {
        keys.key(&id).ok_or_else(|| {
            CliError::NotFound(format!(
                "no key for {id}: set {} or save one with keys save {id}",
                env_name(&id)
            ))
        })?
    };
    let models = p
        .list_models(&key)
        .await
        .map_err(|e| CliError::Other(format!("the key did not work: {e}")))?;
    let name = provider_name(shell, &id);
    out.say(
        format!(
            "The {name} key works: {} {} available",
            models.len(),
            if models.len() == 1 { "model" } else { "models" }
        ),
        json!({ "event": "key_works", "provider": id, "models": models }),
    );
    Ok(Code::Done)
}

/// A provider of the catalogue, by its id in any case.
fn catalogue_provider(shell: &Shell, asked: &str) -> Result<ProviderId, CliError> {
    let catalog = shell.engine.catalog();
    catalog
        .providers
        .iter()
        .find(|p| p.id.as_str().eq_ignore_ascii_case(asked.trim()))
        .map(|p| p.id.clone())
        .ok_or_else(|| {
            CliError::NotFound(format!(
                "no provider is named {asked}: {}",
                catalog
                    .providers
                    .iter()
                    .map(|p| p.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
        })
}

/// A provider whose key is saved or removed here: an online one of the catalogue. An offline
/// engine needs none, and a server of the researcher's own keeps its key with the server, so
/// that the server's entry and the keychain always agree (as the app refuses it,
/// `SERVER_KEY_ELSEWHERE`).
fn keyed_provider(shell: &Shell, asked: &str) -> Result<ProviderId, CliError> {
    let id = catalogue_provider(shell, asked)?;
    if kalamu_catalog::is_own_id(id.as_str()) {
        return Err(CliError::Usage(format!(
            "{id} is a server of your own: its key is saved with the server, in the app's \
             Settings › Ollama and other servers"
        )));
    }
    if shell
        .engine
        .catalog()
        .providers
        .iter()
        .any(|p| p.id == id && p.local)
    {
        return Err(CliError::Usage(format!(
            "{id} runs on this computer and needs no key"
        )));
    }
    Ok(id)
}

fn provider_name(shell: &Shell, id: &ProviderId) -> String {
    shell
        .engine
        .catalog()
        .providers
        .iter()
        .find(|p| p.id == *id)
        .map_or_else(|| id.to_string(), |p| p.name.clone())
}

/// The key to save: typed unseen at a terminal, or read whole from the standard input (a pipe,
/// a file), never echoed.
pub fn read_typed(name: &str) -> Result<String, CliError> {
    let unread = |e: std::io::Error| CliError::Other(format!("the key could not be read: {e}"));
    if session::stdin_is_tty() {
        session::prompt_line(&format!("{name} key (not shown): "), true)
            .ok_or_else(|| CliError::Other("the key could not be read".into()))
    } else {
        session::read_stdin_to_string().map_err(unread)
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
