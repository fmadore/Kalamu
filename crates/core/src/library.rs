//! Pages fetched from a library's IIIF manifest (#286): where each came from, kept with the page
//! so provenance can name the manifest and the canvas
//! ([decision](../../../docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
//!
//! Reading the manifest and fetching the images is `kalamu-iiif`'s; the domain only records
//! the addresses. The page is an image file like any other once fetched: read under its own
//! fingerprint, so the cache, resume and provenance hold as for a photograph.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{SourceFile, Timestamp};

/// Where a page fetched from a library came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageOrigin {
    /// The manifest's address, as the researcher gave it (or as Kalamu read it, in `https`).
    pub manifest: String,
    /// The canvas's identifier in the manifest: the library's own name for the page.
    pub canvas: String,
    /// The canvas's place in the manifest's order, from 1.
    pub index: u32,
    /// The image's address Kalamu fetched, its size parameter included.
    pub image: String,
    /// When the image was fetched.
    pub fetched_at: Timestamp,
    /// The canvas's label as the library gives it (`NP`, `f. 1r`), kept where the page came
    /// from; the page is named by it only once the researcher takes it as its label (#52).
    /// Absent from pages fetched before labels could be typed, whose label is the canvas's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
}

impl SourceFile {
    /// The manifest a document of pages was fetched from, when every page came from the same
    /// one; `None` for a document of the researcher's own files, or one mixing several sources.
    pub fn library_manifest(&self) -> Option<&str> {
        let first = self.pages.first()?.origin.as_ref()?.manifest.as_str();
        self.pages
            .iter()
            .all(|p| p.origin.as_ref().is_some_and(|o| o.manifest == first))
            .then_some(first)
    }

    /// Whether any page of the source was fetched from a library: its files are in Kalamu's
    /// data folder, not beside the researcher's, so results need a folder of their own.
    pub fn from_library(&self) -> bool {
        self.pages.iter().any(|p| p.origin.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PageFile;

    fn page(name: &str, manifest: Option<&str>) -> PageFile {
        PageFile {
            id: String::new(),
            path: format!("/data/libraries/abc/{name}"),
            file_name: name.into(),
            sha256: name.repeat(8),
            size_bytes: 10,
            modified_ms: None,
            frames: 1,
            label: Some("f. 1r".into()),
            origin: manifest.map(|m| PageOrigin {
                manifest: m.into(),
                canvas: format!("{m}/canvas/{name}"),
                index: 1,
                image: format!("https://images.example.org/{name}/full/1500,/0/default.jpg"),
                fetched_at: Timestamp(1),
                label: None,
            }),
        }
    }

    #[test]
    fn a_document_names_its_manifest_only_when_every_page_shares_it() {
        let m = "https://library.example.org/iiif/vol1/manifest";
        let fetched =
            SourceFile::image_document("Vol. 1", vec![page("p1", Some(m)), page("p2", Some(m))]);
        assert_eq!(fetched.library_manifest(), Some(m));
        assert!(fetched.from_library());

        let mixed =
            SourceFile::image_document("Mixed", vec![page("p1", Some(m)), page("p2", None)]);
        assert_eq!(mixed.library_manifest(), None);
        assert!(mixed.from_library());

        let own = SourceFile::image_document("Own", vec![page("p1", None), page("p2", None)]);
        assert_eq!(own.library_manifest(), None);
        assert!(!own.from_library());
    }

    #[test]
    fn the_origin_is_kept_with_the_page_and_absent_from_pages_without_one() {
        let m = "https://library.example.org/iiif/vol1/manifest";
        let json = serde_json::to_value(page("p1", Some(m))).unwrap_or_default();
        assert_eq!(json["origin"]["manifest"], m);
        assert_eq!(json["origin"]["canvas"], format!("{m}/canvas/p1"));
        let plain = serde_json::to_value(page("p1", None)).unwrap_or_default();
        assert!(plain.get("origin").is_none());
        // A page stored before #286 reads with no origin.
        let old: PageFile = serde_json::from_value(serde_json::json!({
            "id": "x", "path": "/a.jpg", "file_name": "a.jpg", "sha256": "aa", "size_bytes": 1
        }))
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(old.origin, None);
    }
}
