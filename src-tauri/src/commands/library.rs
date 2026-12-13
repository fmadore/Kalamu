//! **Add from a digital library (IIIF)** (#286): a IIIF manifest read, its thumbnails shown,
//! and the pages chosen fetched into the data folder and made one ordered document. Wiring only:
//! the reading, the address rule and the polite fetching are `kalamu-iiif`'s, the document the
//! engine's ([decision](../../../docs/decisions/2026-11-28-iiif-a-volume-from-a-librarys-address.md)).
//!
//! Nothing of the researcher's is sent: only the addresses the manifest gives. The library
//! sees this computer's address and what is read, as a browser would show it.

use std::sync::{Mutex, OnceLock};

use base64::Engine as _;
use kalamu_core::{PageOrigin, StopSignal};
use kalamu_engine::{ImageDocument, LibraryPage};
use kalamu_iiif::volume::{self, FailedPage};
use kalamu_iiif::{FetchPlan, IiifError, Library, LibraryRead, Volume};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

use super::{AppState, InspectedFile};
use crate::LIBRARY_PROGRESS_EVENT;
use crate::errors::{AppError, CmdResult, id};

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

/// The languages a manifest's labels are read in: the interface's, then English.
fn languages(language: &str) -> Vec<String> {
    let mut out = vec![language.to_string()];
    if !language.starts_with("en") {
        out.push("en".into());
    }
    out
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
    let read = library().read(&address, &languages(&language)).await?;
    if let LibraryRead::Volume(volume) = &read {
        *last_read().lock().unwrap_or_else(|p| p.into_inner()) = Some(volume.clone());
    }
    Ok(read)
}

/// A thumbnail from the library, as a `data:` address the window shows: the window itself
/// never asks a library for anything.
#[tauri::command]
pub async fn library_thumbnail(url: String) -> CmdResult<String> {
    let fetched = library().small(&url).await?;
    let mime = match fetched.bytes.as_slice() {
        [0xFF, 0xD8, 0xFF, ..] => "image/jpeg",
        [0x89, b'P', b'N', b'G', ..] => "image/png",
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => "image/webp",
        [b'G', b'I', b'F', ..] => "image/gif",
        _ => return Err(IiifError::NotAnImage(fetched.content_type.unwrap_or_default()).into()),
    };
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(&fetched.bytes)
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
        let mut current = fetching().lock().unwrap_or_else(|p| p.into_inner());
        current.stop();
        *current = stop.clone();
    }
    let library = library();
    let asked = library.address(&address)?;
    let known = last_read()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone()
        .filter(|v| v.address == asked.as_str());
    let volume = match known {
        Some(volume) => volume,
        None => match library.read(&address, &languages(&language)).await? {
            LibraryRead::Volume(volume) => volume,
            LibraryRead::Collection(_) => return Err(IiifError::NoPages.into()),
        },
    };
    let count = if pages.is_empty() {
        volume.pages.len()
    } else {
        pages.len()
    };
    if count > kalamu_iiif::CONFIRM_ABOVE && !confirmed {
        return Err(AppError::with(
            "library.confirm_many",
            [("count", count.to_string())],
        ));
    }
    // The first page's `info.json` gives the server's limits for the volume; without it the
    // manifest's own say is enough.
    let limits = match FetchPlan::first_service(&volume, &pages) {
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
    let plan = FetchPlan::of(&volume, &pages, limits.as_ref());
    if plan.pages.is_empty() {
        return Err(IiifError::NoImage.into());
    }
    let folder = volume::folder_for(&state.paths.data.join("libraries"), &volume.address);
    let tell = app.clone();
    let report = volume::fetch(library, &plan, &folder, &stop, move |progress| {
        let _ = tell.emit(LIBRARY_PROGRESS_EVENT, progress);
    })
    .await?;

    let engine = state.engine.clone();
    let manifest = volume.address.clone();
    let failed = report.failed.clone();
    let stopped = report.stopped;
    tokio::task::spawn_blocking(move || -> CmdResult<LibraryFetched> {
        let paths: Vec<String> = report.pages.iter().map(|p| p.path.clone()).collect();
        let inspected = engine.inspect(&paths);
        let mut files = Vec::new();
        let mut made = Vec::new();
        for (page, result) in report.pages.into_iter().zip(inspected) {
            match result {
                Ok((source, warnings)) => {
                    files.push(InspectedFile {
                        path: page.path.clone(),
                        source: Some(source.clone()),
                        warnings,
                        error: None,
                        pieces: None,
                    });
                    made.push(LibraryPage {
                        source,
                        label: Some(page.label),
                        origin: PageOrigin {
                            manifest: manifest.clone(),
                            canvas: page.canvas,
                            index: page.index,
                            image: page.image,
                            fetched_at: page.fetched_at,
                            // The canvas's label, set by `library_document`.
                            label: None,
                        },
                    });
                }
                Err(e) => files.push(InspectedFile {
                    path: page.path,
                    source: None,
                    warnings: Vec::new(),
                    error: Some(e.into()),
                    pieces: None,
                }),
            }
        }
        let document = if made.is_empty() {
            None
        } else {
            Some(engine.library_document(&name, made)?)
        };
        Ok(LibraryFetched {
            document,
            files,
            failed,
            stopped,
        })
    })
    .await
    .map_err(|e| AppError::new(id::INTERNAL, e))?
}

/// Stops the fetch under way: pages being fetched finish, no new one is asked, those waiting
/// their turn included. What was kept stays, and fetching again goes on from there.
#[tauri::command]
pub fn stop_library_fetch() {
    fetching().lock().unwrap_or_else(|p| p.into_inner()).stop();
}
