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

/// Why a key typed or pasted is refused before the keychain is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyRefused {
    Empty,
    /// The first character no provider issues in a key, as `U+200B at position 10`: the
    /// character is named, never the key, since error lines get screenshotted.
    Character(String),
}

impl std::fmt::Display for KeyRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("the key is empty"),
            Self::Character(detail) => f.write_str(detail),
        }
    }
}

/// The key as it is saved: without the spaces around it, refused when empty or when it holds
/// a character no provider issues in a key (a space, an invisible character pasted with it).
pub fn checked(key: &str) -> Result<&str, KeyRefused> {
    let key = key.trim();
    if key.is_empty() {
        return Err(KeyRefused::Empty);
    }
    match key.chars().zip(1..).find(|(c, _)| !matches!(c, '!'..='~')) {
        Some((c, pos)) => Err(KeyRefused::Character(format!(
            "character U+{:04X} at position {pos}",
            u32::from(c)
        ))),
        None => Ok(key),
    }
}

/// Saves the provider's key, already [`checked`], in the keychain under [`SERVICE`].
pub fn save(provider: &ProviderId, key: &str) -> keyring::Result<()> {
    entry(SERVICE, provider)?.set_password(key)
}

/// Removes the provider's key from the keychain, the legacy entry too, so a key not yet moved
/// does not come back; a key that is not there is no error.
pub fn remove(provider: &ProviderId) -> keyring::Result<()> {
    for service in [SERVICE, LEGACY_SERVICE] {
        match entry(service, provider)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_as_providers_issue_them_pass() {
        for key in [
            // Joined at compile time so secret scanners do not flag a made-up key.
            concat!("AIza", "SyA-1b2C3d4E5f6G7h8I9j0K_lMnOpQrStU"),
            "sk-proj-Ab3dEf_gH1jK-lMn0pQ",
            concat!("sk-ant-", "api03-abc_DEF-123"),
        ] {
            assert_eq!(checked(key), Ok(key), "{key}");
        }
        assert_eq!(checked("  sk-abc \n"), Ok("sk-abc"));
    }

    #[test]
    fn a_pasted_space_or_invisible_character_is_named_without_the_key() {
        let err = checked("sk-secret\u{200B}value")
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert_eq!(err, "character U+200B at position 10");
        assert!(!err.contains("secret"));
        assert!(checked("sk-abc def").is_err());
        assert_eq!(checked("   "), Err(KeyRefused::Empty));
    }

    #[test]
    fn accounts_follow_the_provider_id() {
        assert_eq!(account(&ProviderId::new("gemini")), "gemini-api-key");
    }
}
