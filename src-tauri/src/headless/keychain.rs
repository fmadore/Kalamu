//! The system keychain's entries for API keys (Credential Manager on Windows, the Keychain on
//! macOS, the desktop's Secret Service on Linux), one per provider, as the app writes them in
//! Settings and as `kalamu-cli` reads them. Through the `keyring` crate, which speaks to each
//! system's own keychain, so nothing here matches on the system. A key read here is never
//! logged, printed or written anywhere but its request.

use kalamu_core::ProviderId;

/// The bundle identifier.
pub const SERVICE: &str = "io.github.fmadore.kalamu";
/// The identifier before the app was renamed from Scriptorium (0.1 and 0.2). A key still
/// stored under it is moved to `SERVICE` the first time it is read.
pub const LEGACY_SERVICE: &str = "io.github.fmadore.scriptorium";

/// The entry's account for a provider's key: `gemini-api-key`, `own-…-api-key`.
pub fn account(provider: &ProviderId) -> String {
    format!("{}-api-key", provider.as_str())
}

/// The keychain's entry for a provider's key under `service`.
pub fn entry(service: &str, provider: &ProviderId) -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(service, &account(provider))
}

/// The key stored under `service`: `Ok(None)` when the keychain has none, an error when it
/// could not be asked (locked, its prompt refused).
pub fn stored(service: &str, provider: &ProviderId) -> keyring::Result<Option<String>> {
    match entry(service, provider)?.get_password() {
        Ok(key) => Ok(Some(key).filter(|key| !key.trim().is_empty())),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e),
    }
}

/// The provider's key in the keychain: under [`SERVICE`], else under [`LEGACY_SERVICE`], from
/// where it is moved, not copied, so the key lives in one place (left where it was if the new
/// entry cannot be written).
pub fn read(provider: &ProviderId) -> keyring::Result<Option<String>> {
    if let Some(key) = stored(SERVICE, provider)? {
        return Ok(Some(key));
    }
    if let Some(key) = stored(LEGACY_SERVICE, provider)? {
        if entry(SERVICE, provider).is_ok_and(|e| e.set_password(&key).is_ok())
            && let Ok(old) = entry(LEGACY_SERVICE, provider)
        {
            let _ = old.delete_credential();
        }
        return Ok(Some(key));
    }
    Ok(None)
}
