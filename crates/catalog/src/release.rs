//! The release a copy of Kalamu installed from the releases page is told about: the catalogue
//! names the version last released, and a newer one than the copy running is offered with a
//! link to its page. Nothing is fetched for it beyond the catalogue itself, and the link is made
//! here from a version checked to be only numbers, so nothing downloaded becomes an address.

use kalamu_core::Version;
use serde::Serialize;
use ts_rs::TS;

use crate::Catalog;

/// Where each release is published, followed by its tag (`v1.5.0`).
const RELEASES: &str = "https://github.com/fmadore/Kalamu/releases/tag/v";

/// A release newer than the copy running, and the page it is published on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Release {
    /// `1.6.0`.
    pub version: String,
    /// Its page on the repository's releases, always `https://github.com/...`.
    pub url: String,
}

impl Catalog {
    /// The release the catalogue names, when it is newer than `running` (this copy's version);
    /// `None` when it names none, names one that is not a plain version number, or names this
    /// one or an older one.
    pub fn newer_release(&self, running: &str) -> Option<Release> {
        let latest = Version::release(self.latest_version.as_deref()?.trim())?;
        let running = Version::running(running)?;
        (latest > running).then(|| Release {
            version: latest.to_string(),
            url: format!("{RELEASES}{latest}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_release_is_offered_with_its_page() {
        let mut catalog = Catalog::empty();
        catalog.latest_version = Some("1.6.0".into());
        assert_eq!(
            catalog.newer_release("1.5.0"),
            Some(Release {
                version: "1.6.0".into(),
                url: "https://github.com/fmadore/Kalamu/releases/tag/v1.6.0".into(),
            })
        );
        assert!(catalog.newer_release("1.6.0-rc.1").is_some());
        assert_eq!(catalog.newer_release("1.6.0"), None);
        assert_eq!(catalog.newer_release("1.10.0"), None);
        assert_eq!(catalog.newer_release("not a version"), None);
    }

    #[test]
    fn nothing_is_offered_from_a_missing_or_odd_version() {
        let mut catalog = Catalog::empty();
        assert_eq!(catalog.newer_release("1.5.0"), None);
        for odd in [
            "latest",
            "2.0",
            "v2.0.0",
            "2.0.0-beta",
            "2.0.0 https://example.com",
        ] {
            catalog.latest_version = Some(odd.into());
            assert_eq!(catalog.newer_release("1.5.0"), None, "{odd}");
        }
    }

    /// The bundled catalogue names a version no newer than this build, so a fresh copy never
    /// tells itself about itself.
    #[test]
    fn the_bundled_catalogue_names_a_release_no_newer_than_this_build() {
        let bundled = Catalog::bundled();
        let latest = bundled.latest_version.as_deref().unwrap_or_default();
        assert!(Version::release(latest).is_some(), "{latest}");
        assert_eq!(bundled.newer_release(env!("CARGO_PKG_VERSION")), None);
    }
}
