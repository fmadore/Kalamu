//! Multimodal preparation for search by meaning (#475): embeds a project's images, PDF pages,
//! audio windows (4 minutes, 16 kHz mono WAV) and video segments (1 minute, 4 sampled JPEG
//! frames) into the same `EmbeddingSpace` as text chunks, using the embedder's optional media
//! encoder (`Embedder::embed_media`).
//!
//! Nothing leaves the computer when using local EmbeddingGemma 2; originals are only read and
//! never modified; every embedded item is written to `vectors.sqlite` immediately so pause and
//! resume never re-embed completed items.

use std::collections::HashSet;
use std::path::Path;
use std::sync::{Arc, Mutex};

use kalamu_core::{
    Document, DocumentId, EmbeddingModel, EmbeddingRun, EmbeddingRunState, EmbeddingSpace,
    InputKind, MediaEmbedItem, MediaEmbedRequest, MediaKind, MediaVector, PieceRef, ProjectId,
    ProviderError, SpaceChoice, StopSignal, Timestamp,
};
use kalamu_media::{AudioFormat, OpenSource, within_side};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Meaning, MeaningError, MeaningProgress, Ready, Running};
use crate::control::lock;

/// Longest side in pixels for images and rendered PDF pages sent to the multimodal embedder.
const MEDIA_IMAGE_MAX_SIDE: u32 = 1_024;
/// Longest side in pixels for sampled video frames.
const MEDIA_VIDEO_MAX_SIDE: u32 = 768;
/// Duration of one audio embedding window (4 minutes = 240 s × 25 tok/s = 6,000 tokens, safely
/// inside EmbeddingGemma 2's 8,192-token context).
const MEDIA_AUDIO_WINDOW_MS: u64 = 4 * 60 * 1_000;
/// Duration of one video embedding window (1 minute).
const MEDIA_VIDEO_WINDOW_MS: u64 = 60 * 1_000;
/// Frames sampled per video window (4 × 140 = 560 tokens).
const MEDIA_VIDEO_FRAMES: u32 = 4;

/// What preparing a project's images, audio and video for multimodal search by meaning would
/// embed, before anything runs (#475).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MediaCounts {
    /// Whether the project's chosen embedding model supports images, audio and video.
    pub supported: bool,
    /// Whether the optional multimodal projector is downloaded and ready to run.
    pub ready: bool,
    /// Total embeddable media parts (images, PDF pages, audio windows, video segments) across
    /// project documents whose original files exist on disk.
    pub items: u32,
    /// Parts already embedded and current in the project's vector space.
    pub prepared: u32,
    /// Parts still to embed.
    pub missing: u32,
    /// Project documents with media whose original file is missing on disk (skipped).
    pub missing_files: u32,
}

#[derive(Debug, Clone)]
struct PlannedPart {
    doc_index: usize,
    kind: MediaKind,
    part: u32,
    of: u32,
    page: Option<u32>,
    start_ms: Option<u64>,
    end_ms: Option<u64>,
}

struct MediaPlan {
    documents: Vec<Document>,
    pending: Vec<PlannedPart>,
    items: u32,
    prepared: u32,
    missing_files: u32,
}

fn parts_for_document(doc_index: usize, doc: &Document) -> Option<Vec<PlannedPart>> {
    match doc.source.kind {
        InputKind::Image | InputKind::Pdf => {
            if !Path::new(&doc.source.path).is_file() {
                return None;
            }
            let pages = doc.source.page_count.unwrap_or(1).max(1);
            Some(
                (0..pages)
                    .map(|part| PlannedPart {
                        doc_index,
                        kind: MediaKind::Image,
                        part,
                        of: pages,
                        page: Some(part + 1),
                        start_ms: None,
                        end_ms: None,
                    })
                    .collect(),
            )
        }
        InputKind::Audio => {
            if !Path::new(&doc.source.path).is_file() {
                return None;
            }
            let duration = doc.source.duration_ms.unwrap_or(0);
            if duration == 0 {
                return Some(Vec::new());
            }
            let windows = duration.div_ceil(MEDIA_AUDIO_WINDOW_MS).max(1) as u32;
            Some(
                (0..windows)
                    .map(|part| {
                        let start = u64::from(part) * MEDIA_AUDIO_WINDOW_MS;
                        let end = (start + MEDIA_AUDIO_WINDOW_MS).min(duration);
                        PlannedPart {
                            doc_index,
                            kind: MediaKind::Audio,
                            part,
                            of: windows,
                            page: None,
                            start_ms: Some(start),
                            end_ms: Some(end),
                        }
                    })
                    .collect(),
            )
        }
        InputKind::Video => {
            if !Path::new(&doc.source.path).is_file() {
                return None;
            }
            let duration = doc.source.duration_ms.unwrap_or(0);
            if duration == 0 {
                return Some(Vec::new());
            }
            let windows = duration.div_ceil(MEDIA_VIDEO_WINDOW_MS).max(1) as u32;
            Some(
                (0..windows)
                    .map(|part| {
                        let start = u64::from(part) * MEDIA_VIDEO_WINDOW_MS;
                        let end = (start + MEDIA_VIDEO_WINDOW_MS).min(duration);
                        PlannedPart {
                            doc_index,
                            kind: MediaKind::Video,
                            part,
                            of: windows,
                            page: None,
                            start_ms: Some(start),
                            end_ms: Some(end),
                        }
                    })
                    .collect(),
            )
        }
        InputKind::Text | InputKind::YouTube => Some(Vec::new()),
    }
}

impl Meaning {
    fn plan_media(
        &self,
        project: ProjectId,
        space: &EmbeddingSpace,
    ) -> Result<MediaPlan, MeaningError> {
        let documents = self.search.project_documents(project)?;
        let doc_ids: Vec<DocumentId> = documents.iter().map(|d| d.id).collect();
        let stamps = self.vectors.media_stamps(space, &doc_ids)?;
        let have: HashSet<(DocumentId, String, MediaKind, u32)> = stamps
            .into_iter()
            .map(|s| (s.document_id, s.sha256, s.kind, s.part))
            .collect();

        let mut pending = Vec::new();
        let mut items = 0u32;
        let mut prepared = 0u32;
        let mut missing_files = 0u32;
        for (idx, doc) in documents.iter().enumerate() {
            match parts_for_document(idx, doc) {
                None => missing_files += 1,
                Some(parts) => {
                    for p in parts {
                        items += 1;
                        if have.contains(&(doc.id, doc.source.sha256.clone(), p.kind, p.part)) {
                            prepared += 1;
                        } else {
                            pending.push(p);
                        }
                    }
                }
            }
        }
        Ok(MediaPlan {
            documents,
            pending,
            items,
            prepared,
            missing_files,
        })
    }

    pub(super) fn media_counts(
        &self,
        project: ProjectId,
        choice: Option<&SpaceChoice>,
        model: Option<&EmbeddingModel>,
    ) -> Result<Option<MediaCounts>, MeaningError> {
        let (Some(choice), Some(model)) = (choice, model) else {
            return Ok(None);
        };
        let Ok(embedder) = self.embedder(model) else {
            return Ok(None);
        };
        if !embedder.supports_media(&model.id) {
            return Ok(None);
        }
        let ready = embedder.check_media_ready(&model.id).is_ok();
        let plan = self.plan_media(project, &choice.space)?;
        Ok(Some(MediaCounts {
            supported: true,
            ready,
            items: plan.items,
            prepared: plan.prepared,
            missing: plan.pending.len() as u32,
            missing_files: plan.missing_files,
        }))
    }

    /// Checks that the project's images, audio and video can be prepared now (model supports
    /// media and optional multimodal projector is downloaded), and claims the project's running
    /// slot. Execute with [`Meaning::run_media`].
    pub fn check_media(&self, project: ProjectId) -> Result<Ready, MeaningError> {
        let ready = self.ready(project)?;
        if !ready.embedder.supports_media(&ready.model.id) {
            return Err(MeaningError::NotReady(ProviderError::Other(format!(
                "{} does not support embedding images, audio or video.",
                ready.model.name
            ))));
        }
        ready
            .embedder
            .check_media_ready(&ready.model.id)
            .map_err(MeaningError::NotReady)?;
        let mut running = lock(&self.running);
        if running.contains_key(&project) {
            return Err(MeaningError::AlreadyRunning);
        }
        running.insert(
            project,
            Running {
                provider: ready.model.provider.clone(),
                model: ready.model.id.clone(),
                stop: StopSignal::default(),
                asked: Arc::new(Mutex::new(None)),
                progress: Arc::new(Mutex::new(None)),
            },
        );
        Ok(ready)
    }

    /// Embeds the project's pending images, PDF pages, audio windows and video segments one by
    /// one into `vectors.sqlite`, recording progress and honouring pause/cancel (#475).
    pub async fn run_media(self: Arc<Self>, ready: Ready) -> Result<EmbeddingRun, MeaningError> {
        let project = ready.project;
        let _awake = self.engine.stay_awake();
        let outcome = self.run_media_claimed(ready).await;
        lock(&self.running).remove(&project);
        outcome
    }

    async fn run_media_claimed(&self, ready: Ready) -> Result<EmbeddingRun, MeaningError> {
        let (stop, asked) = match lock(&self.running).get(&ready.project) {
            Some(r) => (r.stop.clone(), r.asked.clone()),
            None => (StopSignal::default(), Arc::new(Mutex::new(None))),
        };
        let choice = match self.space_now(&ready).await {
            Ok(choice) => choice,
            Err(e) => return Err(self.failed_before(&ready, e)),
        };
        let space = choice.space.clone();
        let plan = self.plan_media(ready.project, &space)?;

        let mut run = EmbeddingRun {
            id: 0,
            project_id: ready.project,
            space: space.clone(),
            state: EmbeddingRunState::Running,
            chunks: 0,
            tokens: 0,
            cost_usd: None,
            started_at: Timestamp::now(),
            ended_at: None,
            error: None,
            detail: None,
        };
        run.id = self.log.start_run(&run)?;
        let total = plan.pending.len() as u32;
        let tell = |run: &EmbeddingRun| {
            self.emit(MeaningProgress {
                project_id: ready.project,
                run: run.clone(),
                done: run.chunks,
                total,
            });
        };
        tell(&run);

        let mut failure: Option<MeaningError> = None;
        let mut opened_cache: Option<(usize, Arc<OpenSource>)> = None;

        for part in &plan.pending {
            if stop.is_stopped() {
                break;
            }
            let doc = &plan.documents[part.doc_index];
            let item = match self.extract_part(doc, part, &mut opened_cache, &stop).await {
                Ok(None) => continue,
                Ok(Some(item)) => item,
                Err(ProviderError::Interrupted) => break,
                Err(e) => {
                    tracing::warn!(
                        document = %doc.title,
                        part = part.part,
                        error = %e,
                        "skipping media part that could not be extracted"
                    );
                    continue;
                }
            };
            let items = [item];
            let req = MediaEmbedRequest {
                model: &ready.model.id,
                items: &items,
                dimensions: ready.model.length_asked(space.dimensions),
                stop: &stop,
            };
            match ready.embedder.embed_media(ready.key.as_ref(), req).await {
                Ok(answer) => {
                    let Some(vector) = answer.vectors.into_iter().next() else {
                        failure = Some(MeaningError::BadAnswer);
                        break;
                    };
                    if vector.len() != space.dimensions as usize {
                        failure = Some(MeaningError::BadAnswer);
                        break;
                    }
                    let mv = MediaVector {
                        document_id: doc.id,
                        sha256: doc.source.sha256.clone(),
                        kind: part.kind,
                        part: part.part,
                        of: part.of,
                        page: part.page,
                        start_ms: part.start_ms,
                        end_ms: part.end_ms,
                        vector,
                    };
                    self.vectors.put_media(&space, &[mv])?;
                    run.chunks += 1;
                    self.log.update_run(&run)?;
                    tell(&run);
                }
                Err(ProviderError::Interrupted) => break,
                Err(e) => {
                    failure = Some(MeaningError::Provider(e));
                    break;
                }
            }
        }

        run.ended_at = Some(Timestamp::now());
        run.state = match &failure {
            Some(e) => {
                run.error = Some(e.code().to_string());
                run.detail = Some(e.to_string());
                EmbeddingRunState::Failed
            }
            None if stop.is_stopped() => (*lock(&asked)).unwrap_or(EmbeddingRunState::Paused),
            None => EmbeddingRunState::Done,
        };
        self.log.update_run(&run)?;
        tell(&run);
        match failure {
            Some(e) => Err(e),
            None => Ok(run),
        }
    }

    async fn extract_part(
        &self,
        doc: &Document,
        part: &PlannedPart,
        opened_cache: &mut Option<(usize, Arc<OpenSource>)>,
        stop: &StopSignal,
    ) -> Result<Option<MediaEmbedItem>, ProviderError> {
        match part.kind {
            MediaKind::Image => {
                let opened = match opened_cache {
                    Some((idx, src)) if *idx == part.doc_index => src.clone(),
                    _ => {
                        let source = doc.source.clone();
                        let ffmpeg = self.engine.config.ffmpeg.clone();
                        let stop_open = stop.clone();
                        let src = tokio::task::spawn_blocking(move || {
                            OpenSource::open_with_stop(&source, ffmpeg.as_ref(), &stop_open)
                        })
                        .await
                        .map_err(|e| ProviderError::Other(e.to_string()))?
                        .map_err(|e| ProviderError::Other(e.to_string()))?;
                        let arc = Arc::new(src);
                        *opened_cache = Some((part.doc_index, arc.clone()));
                        arc
                    }
                };
                let page_num = part.page.unwrap_or(1);
                let title = doc.title.clone();
                let prepared = tokio::task::spawn_blocking(move || {
                    let input = opened.prepare(
                        &PieceRef::page(page_num),
                        &["image/jpeg", "image/png"],
                        &title,
                    )?;
                    within_side(input, MEDIA_IMAGE_MAX_SIDE)
                })
                .await
                .map_err(|e| ProviderError::Other(e.to_string()))?
                .map_err(|e| ProviderError::Other(e.to_string()))?;
                Ok(Some(MediaEmbedItem::Image {
                    bytes: prepared.bytes,
                }))
            }
            MediaKind::Audio => {
                let Some(ffmpeg) = self.engine.config.ffmpeg.clone() else {
                    return Err(ProviderError::Other(
                        "FFmpeg is required to prepare audio for search by meaning.".into(),
                    ));
                };
                let path = Path::new(&doc.source.path).to_path_buf();
                let start_ms = part.start_ms.unwrap_or(0);
                let end_ms = part.end_ms.unwrap_or(MEDIA_AUDIO_WINDOW_MS);
                let stop_ff = stop.clone();
                let wav_bytes = tokio::task::spawn_blocking(move || {
                    ffmpeg.extract_with_stop(
                        &path,
                        start_ms,
                        end_ms,
                        AudioFormat::Wav,
                        false,
                        &stop_ff,
                    )
                })
                .await
                .map_err(|e| ProviderError::Other(e.to_string()))?
                .map_err(|e| match e {
                    kalamu_media::MediaError::Stopped => ProviderError::Interrupted,
                    other => ProviderError::Other(other.to_string()),
                })?;
                Ok(Some(MediaEmbedItem::Audio { wav_bytes }))
            }
            MediaKind::Video => {
                let Some(ffmpeg) = self.engine.config.ffmpeg.clone() else {
                    return Err(ProviderError::Other(
                        "FFmpeg is required to prepare video for search by meaning.".into(),
                    ));
                };
                let path = Path::new(&doc.source.path).to_path_buf();
                let start_ms = part.start_ms.unwrap_or(0);
                let end_ms = part.end_ms.unwrap_or(MEDIA_VIDEO_WINDOW_MS);
                let stop_ff = stop.clone();
                let frames = tokio::task::spawn_blocking(move || {
                    ffmpeg.extract_video_frames(
                        &path,
                        start_ms,
                        end_ms,
                        MEDIA_VIDEO_FRAMES,
                        MEDIA_VIDEO_MAX_SIDE,
                        &stop_ff,
                    )
                })
                .await
                .map_err(|e| ProviderError::Other(e.to_string()))?
                .map_err(|e| match e {
                    kalamu_media::MediaError::Stopped => ProviderError::Interrupted,
                    other => ProviderError::Other(other.to_string()),
                })?;
                if frames.is_empty() {
                    return Ok(None);
                }
                Ok(Some(MediaEmbedItem::Frames(frames)))
            }
        }
    }
}
