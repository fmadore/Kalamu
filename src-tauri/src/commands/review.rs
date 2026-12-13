//! The review and comparison views.

use std::sync::Arc;

use base64::Engine as _;
use kalamu_core::analysis::cited::CitedEdit;
use kalamu_core::{
    Correction, DrawnRegion, JobId, PageHalf, PageRegions, RegionDraft, RowEdit, SetupId, SourceId,
    SpeakerNames,
};
use kalamu_engine::{
    CitedSource, ComparisonReport, DiffSpan, JobAgreement, JobScores, ListedAdded, PieceAsLeft,
    PieceAudio, PieceView,
};
use kalamu_media::OpenSource;
use tauri::{AppHandle, Manager, State};

use super::{AppState, PagePreview, off_thread};
use crate::errors::{AppError, CmdResult, id};

#[tauri::command]
pub async fn source_pieces(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
) -> CmdResult<Vec<PieceView>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.source_pieces(job_id, source_id)?)).await
}

/// The start of one piece's text as the researcher left it, for the job page's latest result:
/// read again when the page opens, so a correction saved in the review shows there (#386).
#[tauri::command]
pub async fn piece_as_left(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    index: u32,
) -> CmdResult<Option<PieceAsLeft>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.piece_as_left(job_id, setup_id, source_id, index)?)).await
}

/// Where to hear one piece of a recording in the review view. The file is served to the player
/// through the asset protocol, which streams it with range requests; only the files this
/// command names are opened to it, for the life of the app. `convert` asks for a copy FFmpeg
/// converted, when the player could not play the recording itself.
#[tauri::command]
pub async fn piece_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
    convert: bool,
) -> CmdResult<PieceAudio> {
    let engine = state.engine.clone();
    let audio =
        tokio::task::spawn_blocking(move || engine.piece_audio(job_id, source_id, index, convert))
            .await
            .map_err(|e| AppError::new(id::INTERNAL, e))??;
    app.asset_protocol_scope()
        .allow_file(&audio.path)
        .map_err(|e| AppError::new(id::INTERNAL, e))?;
    Ok(audio)
}

/// The text of a text source (plain text, Markdown, CSV, Word), for reviewing its analysis.
#[tauri::command]
pub async fn source_text(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
) -> CmdResult<String> {
    let job = state.engine.job(job_id)?;
    let source = job
        .sources
        .into_iter()
        .find(|s| s.id == source_id)
        .ok_or_else(|| AppError::new("job.not_found", source_id))?;
    tokio::task::spawn_blocking(move || match OpenSource::open(&source, None)? {
        OpenSource::Text(text) => text.text(),
        _ => Err(kalamu_media::MediaError::UnsupportedKind),
    })
    .await
    .map_err(|e| AppError::new(id::INTERNAL, e))?
    .map_err(|e| AppError::new("media.read", e))
}

/// One page of a source as a single-page PDF or an image, for the review view.
#[tauri::command]
pub async fn piece_preview(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
) -> CmdResult<PagePreview> {
    let prepared = page_of(&state, job_id, source_id, index).await?;
    Ok(PagePreview {
        mime: prepared.mime,
        data: base64::engine::general_purpose::STANDARD.encode(prepared.bytes),
    })
}

/// Where a page's text sits, for drawing over the scan in the review: the regions the engine
/// stored for one piece under one set-up, in fractions of the piece as `piece_preview` sends it,
/// each placed in the text shown where that is certain. Reads the store only.
#[tauri::command]
pub async fn page_regions(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    setup_id: SetupId,
    index: u32,
) -> CmdResult<PageRegions> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.page_regions(job_id, source_id, setup_id, index)?)).await
}

/// What the review's *Copy text* copies: the text the `.txt` export writes for piece `index`
/// under one set-up, or for the whole document when `index` is `None`, corrections and
/// speakers' names applied. Reads the store only.
#[tauri::command]
pub async fn plain_text(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    index: Option<u32>,
) -> CmdResult<String> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.plain_text(job_id, setup_id, source_id, index)?)).await
}

/// The researcher's regions on a page that has no text piece of its own (an analysis's or a
/// table of contents' review): those drawn there, in fractions of the page, or of the half, as
/// the review shows it. Reads the store only.
#[tauri::command]
pub async fn drawn_regions(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    page: u32,
    half: Option<PageHalf>,
) -> CmdResult<PageRegions> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.drawn_regions(job_id, source_id, page, half)?)).await
}

/// Saves a region the researcher drew over a scan, or the box they gave an engine's region, or
/// a change to either; gives it back as kept. The stored result is never changed, and nothing
/// is sent.
#[tauri::command]
pub async fn save_region(state: State<'_, AppState>, draft: RegionDraft) -> CmdResult<DrawnRegion> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.save_region(draft)?)).await
}

/// Deletes a region the researcher drew or adjusted; gives it back as it was, for *Undo*.
#[tauri::command]
pub async fn remove_region(state: State<'_, AppState>, id: String) -> CmdResult<DrawnRegion> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.remove_region(&id)?)).await
}

/// Puts back a region removed, with its id and dates.
#[tauri::command]
pub async fn restore_region(
    state: State<'_, AppState>,
    region: DrawnRegion,
) -> CmdResult<DrawnRegion> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.restore_region(region)?)).await
}

/// One page of a source drawn `width` pixels wide, for the review's strip of thumbnails: a
/// small PNG or JPEG instead of the whole page that `piece_preview` sends.
#[tauri::command]
pub async fn piece_thumbnail(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
    width: u32,
) -> CmdResult<PagePreview> {
    let prepared = page_of(&state, job_id, source_id, index).await?;
    let (mime, bytes) = tokio::task::spawn_blocking(move || {
        kalamu_media::thumbnail(&prepared.bytes, &prepared.mime, width)
    })
    .await
    .map_err(|e| AppError::new(id::INTERNAL, e))?
    .map_err(|e| AppError::new("media.read", e))?;
    Ok(PagePreview {
        mime,
        data: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}

/// One page of a source as a single-page PDF or an image, its source opened once for the
/// pages after it.
async fn page_of(
    state: &State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
) -> CmdResult<kalamu_core::PreparedInput> {
    let job = state.engine.job(job_id)?;
    let source = job
        .sources
        .iter()
        .find(|s| s.id == source_id)
        .cloned()
        .ok_or_else(|| AppError::new("job.not_found", source_id))?;
    // Only scans and images are previewed, never a link: a path that is not a file was moved
    // or deleted since the job read it. A document of pages has a file per page, checked below.
    fn missing(file: Option<&str>) -> Option<&str> {
        file.filter(|f| !std::path::Path::new(f).is_file())
    }
    if let Some(file) = missing(source.file_of(&kalamu_core::PieceRef::Whole)) {
        return Err(AppError::new(id::FILE_MISSING, file));
    }
    let cached = state.preview.lock().ok().and_then(|c| {
        c.as_ref()
            .filter(|(id, _)| *id == source_id)
            .map(|(_, o)| o.clone())
    });
    let opened = match cached {
        Some(o) => o,
        None => {
            let s = source.clone();
            // Previews are of pages only; recordings need no FFmpeg here.
            let o = tokio::task::spawn_blocking(move || OpenSource::open(&s, None))
                .await
                .map_err(|e| AppError::new(id::INTERNAL, e))?
                .map_err(|e| AppError::new("media.read", e))?;
            let o = Arc::new(o);
            *state.preview.lock().unwrap_or_else(|p| p.into_inner()) = Some((source_id, o.clone()));
            o
        }
    };
    let pieces = opened.pieces(
        source.split_spreads,
        job.settings.page_sample(),
        kalamu_media::DEFAULT_PIECE_MS,
    );
    let piece = pieces
        .get(index as usize)
        .cloned()
        .ok_or_else(|| AppError::new("media.read", format!("no piece {index}")))?;
    if let Some(file) = missing(source.file_of(&piece)) {
        return Err(AppError::new(id::FILE_MISSING, file));
    }
    tokio::task::spawn_blocking(move || {
        opened.prepare(
            &piece,
            &["application/pdf", "image/png", "image/jpeg", "image/webp"],
            "preview",
        )
    })
    .await
    .map_err(|e| AppError::new(id::INTERNAL, e))?
    .map_err(|e| AppError::new("media.read", e))
}

/// Stores a correction; the source's files are written again a few seconds after the last
/// one, or sooner when they are listed or exported.
#[tauri::command]
pub async fn save_correction(state: State<'_, AppState>, correction: Correction) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.save_correction(correction)?)).await
}

/// Makes one change to a page's rows in a records analysis (a cell, a row added or removed),
/// in the page's corrected answers; the files are written again as after a correction.
#[tauri::command]
pub async fn edit_rows(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    index: u32,
    change: RowEdit,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.edit_rows(job_id, setup_id, source_id, index, &change)?)).await
}

/// Makes one change to the entries of a field that cites the text (an entry's field typed, an
/// entry or one of its quotations removed), in the piece's corrected answers; the files are
/// written again as after a correction.
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn edit_cited(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
    index: u32,
    key: String,
    change: CitedEdit,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.edit_cited(job_id, setup_id, source_id, index, &key, &change)?))
        .await
}

/// The text one source of an analysis that cites it read, with its turns, so the review shows
/// each quotation in place.
#[tauri::command]
pub async fn cited_source(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
) -> CmdResult<CitedSource> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.cited_source(job_id, source_id)?)).await
}

/// Stores several corrections at once, all or none: a change across set-ups put back.
#[tauri::command]
pub async fn save_corrections(
    state: State<'_, AppState>,
    corrections: Vec<Correction>,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.save_corrections(corrections)?)).await
}

/// Renames a name an analysis listed, or takes it out when `to` is none, in every set-up that
/// found it, all or none; gives back those set-ups' corrections as they stood, to put back.
#[tauri::command]
pub async fn rename_listed(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
    key: String,
    from: String,
    to: Option<String>,
) -> CmdResult<Vec<Correction>> {
    let engine = state.engine.clone();
    off_thread(move || {
        Ok(engine.rename_listed(job_id, source_id, index, &key, &from, to.as_deref())?)
    })
    .await
}

/// Adds names or choices a model missed to list field `key` (one per line or between
/// semicolons), in the corrected answers of every set-up that read the piece, all or none; gives
/// back those set-ups' corrections as they stood, to put back, and what became of each item.
#[tauri::command]
pub async fn add_listed(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
    index: u32,
    key: String,
    items: Vec<String>,
) -> CmdResult<ListedAdded> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.add_listed(job_id, source_id, index, &key, &items)?)).await
}

/// Names the speakers of one set-up's transcription; the files are written again as after a
/// correction.
#[tauri::command]
pub async fn save_speaker_names(
    state: State<'_, AppState>,
    job_id: JobId,
    names: SpeakerNames,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.save_speaker_names(job_id, names)?)).await
}

#[tauri::command]
pub async fn export_source(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    source_id: SourceId,
) -> CmdResult<Vec<String>> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.export(job_id, setup_id, source_id)?)).await
}

/// An analysis that quotes the text as a REFI-QDA project (`.qdpx`) for NVivo, MAXQDA and
/// ATLAS.ti (#285), written at `path`: each document's text as the analysis read it, and each
/// quotation of the corrected answers as a passage coded under the analysis, the field and the
/// entry, saying who proposed it and whether it was checked. From what is stored; nothing is
/// sent. Refused before anything is written when the disk has too little room.
#[tauri::command]
pub async fn export_qda(
    state: State<'_, AppState>,
    job_id: JobId,
    setup_id: SetupId,
    path: String,
) -> CmdResult<()> {
    let engine = state.engine.clone();
    off_thread(move || {
        let origin = format!("Kalamu {}", env!("CARGO_PKG_VERSION"));
        let project = engine.qda_project(job_id, setup_id, &origin)?;
        let bytes = kalamu_export::qdpx(&project)
            .map_err(|e| crate::errors::AppError::new(crate::errors::id::FILE, e))?;
        let path = std::path::Path::new(&path);
        crate::storage::room_at(path, kalamu_core::disk::room_to_write(bytes.len() as u64))?;
        super::write_whole(path, &bytes)
    })
    .await
}

#[tauri::command]
pub async fn compare_source(
    state: State<'_, AppState>,
    job_id: JobId,
    source_id: SourceId,
) -> CmdResult<ComparisonReport> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.compare(job_id, source_id)?)).await
}

#[tauri::command]
pub async fn job_scores(state: State<'_, AppState>, job_id: JobId) -> CmdResult<JobScores> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job_scores(job_id)?)).await
}

/// How far the set-ups of an analysis agree over the whole job, field by field: read off the
/// window's thread, since it reads every piece's answer.
#[tauri::command]
pub async fn job_agreement(state: State<'_, AppState>, job_id: JobId) -> CmdResult<JobAgreement> {
    let engine = state.engine.clone();
    off_thread(move || Ok(engine.job_agreement(job_id)?)).await
}

#[tauri::command]
pub async fn diff_texts(left: String, right: String) -> CmdResult<Vec<DiffSpan>> {
    off_thread(move || Ok(kalamu_engine::diff(&left, &right))).await
}
