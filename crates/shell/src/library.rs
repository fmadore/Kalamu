//! A volume from a library's IIIF manifest address (#286), as both shells fetch it: the app's
//! *Add from a digital library* and `kalamu-cli run --library`. The reading, the address rule
//! and the polite fetching are `kalamu-iiif`'s, the document the engine's; this is what the
//! shells do around them: the server's limits asked once, the pages kept in the data folder's
//! `libraries`, then read as New job reads files and made one document in the manifest's order
//! ([decision](../../../docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
//!
//! Nothing of the researcher's is sent: only the addresses the manifest gives.

use std::path::{Path, PathBuf};

use kalamu_core::{InputWarning, PageOrigin, SourceFile, StopSignal};
use kalamu_engine::{Engine, EngineError, ImageDocument, LibraryPage};
use kalamu_iiif::volume::{self, FetchedPage};
use kalamu_iiif::{FetchPlan, FetchProgress, FetchReport, IiifError, Library, Volume};

/// The languages a manifest's labels are read in: the interface's, then English.
pub fn languages(language: &str) -> Vec<String> {
    let mut out = vec![language.to_string()];
    if !language.starts_with("en") {
        out.push("en".into());
    }
    out
}

/// How many pages `pages` (places in the manifest; all when empty) asks of `volume`, when that
/// is more than [`kalamu_iiif::CONFIRM_ABOVE`]: the researcher confirms before anything is
/// fetched.
pub fn to_confirm(volume: &Volume, pages: &[u32]) -> Option<usize> {
    let count = if pages.is_empty() {
        volume.pages.len()
    } else {
        pages.len()
    };
    (count > kalamu_iiif::CONFIRM_ABOVE).then_some(count)
}

/// The folder of the data folder `data` where the pages of `volume` are kept: fetching the same
/// volume again goes on from what it holds.
pub fn folder(data: &Path, volume: &Volume) -> PathBuf {
    volume::folder_for(&data.join("libraries"), &volume.address)
}

/// Fetches the pages `pages` of `volume` (all when empty) into the data folder `data`, a few at
/// a time, `progress` told how far it has come; `stop` ends it, the pages being fetched
/// finishing first. The first page's `info.json` gives the server's limits for the volume;
/// without it the manifest's own say is enough.
pub async fn fetch(
    library: &Library,
    volume: &Volume,
    pages: &[u32],
    data: &Path,
    stop: &StopSignal,
    progress: impl Fn(FetchProgress) + Send + Sync + 'static,
) -> Result<FetchReport, IiifError> {
    let limits = match FetchPlan::first_service(volume, pages) {
        Some(service) => match library.small(&service.info_url()).await {
            Ok(info) => serde_json::from_slice::<serde_json::Value>(&info.bytes)
                .ok()
                .map(|json| service.with_info(&json)),
            Err(e) => {
                tracing::info!(error = %e, "no info.json read; the manifest's limits are used");
                None
            }
        },
        None => None,
    };
    let plan = FetchPlan::of(volume, pages, limits.as_ref());
    if plan.pages.is_empty() {
        return Err(IiifError::NoImage);
    }
    volume::fetch(library, &plan, &folder(data, volume), stop, progress).await
}

/// One page fetched, read as New job reads a file: its source and warnings, or why not.
pub struct PageRead {
    pub path: String,
    pub read: Result<(SourceFile, Vec<InputWarning>), EngineError>,
}

/// The pages fetched read as files, and the one document the engine made of those it could
/// read, named `name`, in the manifest's order; none when no page could be read.
pub struct LibraryFiles {
    pub document: Option<ImageDocument>,
    pub files: Vec<PageRead>,
}

/// Reads the pages fetched from the manifest at `manifest` and makes them one document named
/// `name`, each page knowing the canvas it came from and its label. Reads the disk: off the
/// interface's thread.
pub fn library_files(
    engine: &Engine,
    manifest: &str,
    name: &str,
    pages: Vec<FetchedPage>,
) -> Result<LibraryFiles, EngineError> {
    let paths: Vec<String> = pages.iter().map(|p| p.path.clone()).collect();
    let inspected = engine.inspect(&paths);
    let mut files = Vec::new();
    let mut made = Vec::new();
    for (page, read) in pages.into_iter().zip(inspected) {
        if let Ok((source, _)) = &read {
            made.push(LibraryPage {
                source: source.clone(),
                label: Some(page.label),
                origin: PageOrigin {
                    manifest: manifest.to_string(),
                    canvas: page.canvas,
                    index: page.index,
                    image: page.image,
                    fetched_at: page.fetched_at,
                    // The canvas's label, set by `library_document`.
                    label: None,
                },
            });
        }
        files.push(PageRead {
            path: page.path,
            read,
        });
    }
    let document = if made.is_empty() {
        None
    } else {
        Some(engine.library_document(name, made)?)
    };
    Ok(LibraryFiles { document, files })
}
