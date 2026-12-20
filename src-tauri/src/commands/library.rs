//! **Add from a digital library (IIIF)** (#286): a IIIF manifest read, its thumbnails shown,
//! and the pages chosen fetched into the data folder and made one ordered document. Wiring only:
//! the reading, the address rule and the polite fetching are `kalamu-iiif`'s, the document the
//! engine's, and what both shells do around them `crates/shell/src/library.rs`'s, which
//! `kalamu-cli run --library` calls too
//! ([decision](../../../docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
//!
//! Nothing of the researcher's is sent: only the addresses the manifest gives. The library
//! sees this computer's address and what is read, as a browser would show it.

use std::sync::{Mutex, OnceLock};

use base64::Engine as _;
use kalamu_core::StopSignal;
use kalamu_engine::ImageDocument;
use kalamu_iiif::volume::FailedPage;
use kalamu_iiif::{IiifError, Library, LibraryRead, Volume};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

use super::{AppState, InspectedFile};
use crate::LIBRARY_PROGRESS_EVENT;
use crate::errors::{AppError, CmdResult, id};
use kalamu_shell::library as shared;

/// The one client to libraries, so its few requests at a time hold for the whole app.
fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(|| Library::new(env!("CARGO_PKG_VERSION")))
}

/// The last volume read, so fetching its pages reads the same manifest the researcher saw
/// without asking the library again.
fn last_read() -> &'static Mutex<Option<Volume>> {
    static LAST: OnceLock<Mutex<Option<Volume>>> = OnceLock::new();
    LAST.get_or_init(|| Mutex::new(None))
}

/// The fetch under way's stop.
fn fetching() -> &'static Mutex<StopSignal> {
    static STOP: OnceLock<Mutex<StopSignal>> = OnceLock::new();
    STOP.get_or_init(|| Mutex::new(StopSignal::default()))
}

/// What a fetch gave: the document of the pages kept, their files as New job lists them, and
/// the pages that could not be fetched.
#[derive(Debug, Clone, Serialize, TS)]
#[ts(export)]
pub struct LibraryFetched {
    pub document: Option<ImageDocument>,
    pub files: Vec<InspectedFile>,
    pub failed: Vec<FailedPage>,
    pub stopped: bool,
}

/// Reads the manifest or collection at `address`, its labels in `language`.
#[tauri::command]
pub async fn read_library_address(address: String, language: String) -> CmdResult<LibraryRead> {
    let read = library()
        .read(&address, &shared::languages(&language))
        .await?;
    if let LibraryRead::Volume(volume) = &read {
        *crate::lock(last_read()) = Some(volume.clone());
    }
    Ok(read)
}

/// A thumbnail from the library, as a `data:` address the window shows: the window itself
/// never asks a library for anything.
#[tauri::command]
pub async fn library_thumbnail(url: String) -> CmdResult<String> {
    let (mime, bytes) = library().small(&url).await?.into_image()?;
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&bytes)
    ))
}

/// Fetches the pages `pages` (by their place in the manifest; all when empty) of the volume at
/// `address` into the data folder, telling the interface how far it has come, and makes them
/// one document named `name`. More than [`kalamu_iiif::CONFIRM_ABOVE`] pages need `confirmed`.
#[tauri::command]
pub async fn fetch_library_pages(
    app: AppHandle,
    state: State<'_, AppState>,
    address: String,
    pages: Vec<u32>,
    name: String,
    language: String,
    confirmed: bool,
) -> CmdResult<LibraryFetched> {
    // The stop is this fetch's from the start, so Stop pressed while the manifest or the first
    // page's `info.json` is read reaches it too.
    let stop = StopSignal::default();
    {
        let mut current = crate::lock(fetching());
        current.stop();
        *current = stop.clone();
    }
    let library = library();
    let asked = library.address(&address)?;
    let known = crate::lock(last_read())
        .clone()
        .filter(|v| v.address == asked.as_str());
    let volume = match known {
        Some(volume) => volume,
        None => match library
            .read(&address, &shared::languages(&language))
            .await?
        {
            LibraryRead::Volume(volume) => volume,
            LibraryRead::Collection(_) => return Err(IiifError::NoPages.into()),
        },
    };
    if let Some(count) = shared::to_confirm(&volume, &pages)
        && !confirmed
    {
        return Err(AppError::with(
            id::LIBRARY_CONFIRM_MANY,
            [("count", count.to_string())],
        ));
    }
    let tell = app.clone();
    let report = shared::fetch(
        library,
        &volume,
        &pages,
        &state.paths.data,
        &stop,
        move |progress| {
            let _ = tell.emit(LIBRARY_PROGRESS_EVENT, progress);
        },
    )
    .await?;

    let engine = state.engine.clone();
    let manifest = volume.address.clone();
    let failed = report.failed.clone();
    let stopped = report.stopped;
    super::off_thread(move || {
        let made = shared::library_files(&engine, &manifest, &name, report.pages)?;
        let files = made
            .files
            .into_iter()
            .map(|page| match page.read {
                Ok((source, warnings)) => InspectedFile {
                    path: page.path,
                    source: Some(source),
                    warnings,
                    error: None,
                    pieces: None,
                },
                Err(e) => InspectedFile {
                    path: page.path,
                    source: None,
                    warnings: Vec::new(),
                    error: Some(e.into()),
                    pieces: None,
                },
            })
            .collect();
        Ok(LibraryFetched {
            document: made.document,
            files,
            failed,
            stopped,
        })
    })
    .await
}

/// Stops the fetch under way: pages being fetched finish, no new one is asked, those waiting
/// their turn included. What was kept stays, and fetching again goes on from there.
#[tauri::command]
pub fn stop_library_fetch() {
    crate::lock(fetching()).stop();
}
