//! The model list checked for an update: downloaded from Kalamu's repository, checked, and kept
//! in the data folder (`catalog.json`) when it is newer than the one in use. Settings' *Check
//! for an updated model list*, the app's check at startup and `kalamu-cli models --refresh` all
//! come here; each shell then hands the engine the list with the researcher's servers merged in,
//! which no list on disk ever holds.

use std::path::Path;

use kalamu_catalog::{Catalog, CatalogError};

/// Why no list was downloaded or kept.
#[derive(Debug)]
pub enum RefreshError {
    /// The repository could not be reached, or did not answer with the list.
    Download(String),
    /// The list is larger than [`kalamu_catalog::MAX_BYTES`]: not downloaded further, set
    /// aside.
    TooLarge,
    /// The list is for a newer version of Kalamu: not a bad list, nothing to say in Settings.
    TooNew(CatalogError),
    /// The list failed Kalamu's checks and is set aside.
    Refused(CatalogError),
}

impl RefreshError {
    /// Whether the list downloaded was set aside for failing its checks, as Settings says
    /// under its list's date until a list passes.
    pub fn refused(&self) -> bool {
        matches!(self, Self::TooLarge | Self::Refused(_))
    }
}

impl std::fmt::Display for RefreshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Download(e) => write!(f, "the model list could not be downloaded: {e}"),
            Self::TooLarge => write!(f, "larger than {} bytes", kalamu_catalog::MAX_BYTES),
            Self::TooNew(e) | Self::Refused(e) => e.fmt(f),
        }
    }
}

/// The list at `url` downloaded and checked: its text, kept as it came, and the list it holds.
/// A list larger than [`kalamu_catalog::MAX_BYTES`] is not downloaded further.
pub async fn download(
    http: &reqwest::Client,
    url: &str,
) -> Result<(String, Catalog), RefreshError> {
    let download = |e: &dyn std::fmt::Display| RefreshError::Download(e.to_string());
    let mut response = http.get(url).send().await.map_err(|e| download(&e))?;
    if !response.status().is_success() {
        return Err(download(&response.status()));
    }
    let limit = kalamu_catalog::MAX_BYTES;
    if response.content_length().is_some_and(|n| n > limit as u64) {
        return Err(RefreshError::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| download(&e))? {
        body.extend_from_slice(&chunk);
        if body.len() > limit {
            return Err(RefreshError::TooLarge);
        }
    }
    let text = String::from_utf8(body)
        .map_err(|e| RefreshError::Refused(CatalogError::Invalid(e.to_string())))?;
    match Catalog::from_json(&text) {
        Ok(list) => Ok((text, list)),
        Err(e @ CatalogError::TooNew) => Err(RefreshError::TooNew(e)),
        Err(e) => Err(RefreshError::Refused(e)),
    }
}

/// Keeps the text of a list downloaded at `cache`, written whole through a file beside it. One
/// that cannot be written is fetched again later: said in the log only.
pub fn keep(cache: &Path, text: &str) {
    let pending = cache.with_extension("json.pending");
    if let Err(e) = std::fs::write(&pending, text).and_then(|()| std::fs::rename(&pending, cache)) {
        let _ = std::fs::remove_file(&pending);
        tracing::warn!(error = %e, "the model list downloaded could not be kept");
    }
}

/// Whether the list kept from the last download, at `cache`, fails its checks: the list in use
/// is then the one bundled with Kalamu. A list for a newer Kalamu is not a bad one.
pub fn kept_refused(cache: &Path) -> bool {
    std::fs::read_to_string(cache).is_ok_and(
        |text| matches!(Catalog::from_json(&text), Err(e) if !matches!(e, CatalogError::TooNew)),
    )
}
