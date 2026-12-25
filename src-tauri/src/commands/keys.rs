//! API keys: saved in the system keychain, never sent to the interface.

use kalamu_catalog::Catalog;
use kalamu_core::{ApiKey, ProviderId};
use kalamu_engine::KeySource;
use tauri::State;

use super::{AppState, KeyStatus};
use crate::errors::{AppError, CmdResult, id};

/// Which providers have a key. Off the window's thread: the first time, each provider's key is
/// read from the keychain, and on a Mac the Keychain may ask the researcher first.
#[tauri::command]
pub async fn key_status(state: State<'_, AppState>) -> CmdResult<Vec<KeyStatus>> {
    let catalog = state.engine.catalog();
    let keys = state.keys.clone();
    super::off_thread(move || Ok(statuses(&catalog, |provider| keys.has(provider)))).await
}

/// Each provider of the catalogue, with whether it has a key (`has`) or asks for none.
fn statuses(catalog: &Catalog, has: impl Fn(&ProviderId) -> bool) -> Vec<KeyStatus> {
    catalog
        .providers
        .iter()
        .map(|p| {
            // An offline engine needs no key, nor a server of the researcher's own that asks
            // for none: neither is ever refused for want of one.
            let keyless = p.local || p.own.as_ref().is_some_and(|own| !own.key);
            KeyStatus {
                provider: p.id.clone(),
                saved: keyless || has(&p.id),
                local: p.local,
            }
        })
        .collect()
}

/// Refuses a key set or cleared here for a server of the researcher's own: its key is saved with
/// the server (`save_server`), so that the server's entry and the keychain always agree.
fn not_a_server(provider: &ProviderId) -> CmdResult<()> {
    if kalamu_catalog::is_own_id(provider.as_str()) {
        return Err(AppError::new(id::SERVER_KEY_ELSEWHERE, provider));
    }
    Ok(())
}

#[tauri::command]
pub async fn set_api_key(
    state: State<'_, AppState>,
    provider: ProviderId,
    key: String,
) -> CmdResult<()> {
    not_a_server(&provider)?;
    let keys = state.keys.clone();
    super::off_thread(move || keys.set(&provider, &key)).await
}

#[tauri::command]
pub async fn clear_api_key(state: State<'_, AppState>, provider: ProviderId) -> CmdResult<()> {
    not_a_server(&provider)?;
    let keys = state.keys.clone();
    super::off_thread(move || keys.clear(&provider)).await
}

/// Lists the provider's models with the saved key: proves the key works, and shows models the
/// catalogue does not list yet. A server of the researcher's own that asks for no key is asked
/// without one.
#[tauri::command]
pub async fn test_api_key(
    state: State<'_, AppState>,
    provider: ProviderId,
) -> CmdResult<Vec<String>> {
    let p = state.engine.provider(&provider)?;
    let key = if !p.needs_key() && p.server().is_some() {
        ApiKey::new("")
    } else {
        let keys = state.keys.clone();
        let provider = provider.clone();
        super::off_thread(move || {
            keys.key(&provider)
                .ok_or_else(|| AppError::new(id::MISSING_KEY, &provider))
        })
        .await?
    };
    Ok(p.list_models(&key).await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An engine on this computer is never refused for want of a key, and is said to be one: a
    /// computer with no key and nothing downloaded is a first launch, which opens on the
    /// welcome.
    #[test]
    fn an_engine_on_this_computer_is_not_taken_for_a_key_saved() {
        let catalog = Catalog::bundled();
        let none = statuses(&catalog, |_| false);
        assert!(none.iter().any(|k| k.local));
        for key in &none {
            assert_eq!(key.saved, key.local, "{}", key.provider.as_str());
        }
        let one = statuses(&catalog, |p| p.as_str() == "mistral");
        let saved: Vec<&str> = one
            .iter()
            .filter(|k| k.saved && !k.local)
            .map(|k| k.provider.as_str())
            .collect();
        assert_eq!(saved, ["mistral"]);
    }
}
