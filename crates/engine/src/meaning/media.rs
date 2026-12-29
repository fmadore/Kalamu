//! Multimodal preparation for search by meaning (#475): embeds a project's images, PDF pages,
//! audio windows (4 minutes, 16 kHz mono WAV) and video segments (1-minute 4-frame JPEG windows
//! when FFmpeg includes video decoders, or 4-minute 16 kHz mono WAV audio-track windows with
//! Kalamu's bundled audio-only LGPL FFmpeg) into the same `EmbeddingSpace` as text chunks, using
//! the embedder's optional media encoder (`Embedder::embed_media`).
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
    /// Original files of the project's documents missing on disk (skipped), each image of a
    /// document made of several counted.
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

/// The parts a document is prepared in, and how many of its files are no longer where they were. A
/// document made of images is prepared page by page, the pages of a file that is gone left out.
fn parts_for_document(
    doc_index: usize,
    doc: &Document,
    video_frames: bool,
) -> (Vec<PlannedPart>, u32) {
    let source = &doc.source;
    let picture = |part: u32, of: u32| PlannedPart {
        doc_index,
        kind: MediaKind::Image,
        part,
        of,
        page: Some(part + 1),
        start_ms: None,
        end_ms: None,
    };
    // A transcript imported from a subtitle file is searched by its text; the recording paired
    // with it is never sent for the search.
    if matches!(
        source.kind,
        InputKind::Text | InputKind::YouTube | InputKind::Captions
    ) {
        return (Vec::new(), 0);
    }
    if source.is_page_set() {
        let of = source.pages.iter().map(|p| p.frames.max(1)).sum();
        let (mut parts, mut gone, mut first) = (Vec::new(), 0, 0);
        for file in &source.pages {
            let next = first + file.frames.max(1);
            if Path::new(&file.path).is_file() {
                parts.extend((first..next).map(|part| picture(part, of)));
            } else {
                gone += 1;
            }
            first = next;
        }
        return (parts, gone);
    }
    if !Path::new(&source.path).is_file() {
        return (Vec::new(), 1);
    }
    let parts = match source.kind {
        InputKind::Image | InputKind::Pdf => {
            let pages = source.page_count.unwrap_or(1).max(1);
            (0..pages).map(|part| picture(part, pages)).collect()
        }
        InputKind::Audio => stretches(
            doc_index,
            MediaKind::Audio,
            source.duration_ms,
            MEDIA_AUDIO_WINDOW_MS,
        ),
        InputKind::Video => {
            let window_ms = if video_frames {
                MEDIA_VIDEO_WINDOW_MS
            } else {
                MEDIA_AUDIO_WINDOW_MS
            };
            stretches(doc_index, MediaKind::Video, source.duration_ms, window_ms)
        }
        InputKind::Text | InputKind::YouTube | InputKind::Captions => Vec::new(),
    };
    (parts, 0)
}

/// A recording cut into stretches of `window_ms`; none for one whose length is unknown.
fn stretches(
    doc_index: usize,
    kind: MediaKind,
    duration_ms: Option<u64>,
    window_ms: u64,
) -> Vec<PlannedPart> {
    let duration = duration_ms.unwrap_or(0);
    let windows = duration.div_ceil(window_ms) as u32;
    (0..windows)
        .map(|part| {
            let start = u64::from(part) * window_ms;
            PlannedPart {
                doc_index,
                kind,
                part,
                of: windows,
                page: None,
                start_ms: Some(start),
                end_ms: Some((start + window_ms).min(duration)),
            }
        })
        .collect()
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

        let video_frames = self
            .engine
            .config
            .ffmpeg
            .as_ref()
            .is_some_and(kalamu_media::Ffmpeg::supports_video_frames);
        let mut pending = Vec::new();
        let mut items = 0u32;
        let mut prepared = 0u32;
        let mut missing_files = 0u32;
        for (idx, doc) in documents.iter().enumerate() {
            let (parts, gone) = parts_for_document(idx, doc, video_frames);
            missing_files += gone;
            for p in parts {
                items += 1;
                if have.contains(&(doc.id, doc.source.sha256.clone(), p.kind, p.part)) {
                    prepared += 1;
                } else {
                    pending.push(p);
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
        // Each document's file compared once with what was added: one changed since would be
        // kept under the fingerprint of what it held then, and taken for prepared ever after.
        let mut compared: Option<(usize, bool)> = None;

        for part in &plan.pending {
            if stop.is_stopped() {
                break;
            }
            let doc = &plan.documents[part.doc_index];
            let same = match compared {
                Some((index, same)) if index == part.doc_index => same,
                _ => {
                    let source = doc.source.clone();
                    let checked =
                        tokio::task::spawn_blocking(move || kalamu_media::check_unchanged(&source))
                            .await
                            .map_err(|e| e.to_string())
                            .and_then(|r| r.map_err(|e| e.to_string()));
                    if let Err(error) = &checked {
                        tracing::warn!(document = %doc.id, error, "a document's media left out");
                    }
                    compared = Some((part.doc_index, checked.is_ok()));
                    checked.is_ok()
                }
            };
            if !same {
                continue;
            }
            let item = match self.extract_part(doc, part, &mut opened_cache, &stop).await {
                Ok(None) => continue,
                Ok(Some(item)) => item,
                Err(ProviderError::Interrupted) => break,
                Err(e) => {
                    tracing::warn!(
                        document = %doc.id,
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
                    // Not written, or not recorded: the run ends here as failed, never left
                    // recorded as running.
                    if let Err(e) = self.vectors.put_media(&space, &[mv]) {
                        failure = Some(e.into());
                        break;
                    }
                    run.chunks += 1;
                    if let Err(e) = self.log.update_run(&run) {
                        failure = Some(e.into());
                        break;
                    }
                    tell(&run);
                }
                Err(ProviderError::Interrupted) => break,
                Err(e) => {
                    failure = Some(MeaningError::Provider(e));
                    break;
                }
            }
        }

        let stopped = stop
            .is_stopped()
            .then(|| (*lock(&asked)).unwrap_or(EmbeddingRunState::Paused));
        self.end_run(run, failure, stopped, &tell)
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
                        let mut source = doc.source.clone();
                        let engine = self.engine.clone();
                        let stop_open = stop.clone();
                        let src = tokio::task::spawn_blocking(move || {
                            // Its pages as a job made now would read them: upright, and prepared.
                            engine
                                .attach_preparations(&mut source)
                                .map_err(|e| ProviderError::Other(e.to_string()))?;
                            let ffmpeg = engine.config.ffmpeg.as_ref();
                            OpenSource::open_with_stop(&source, ffmpeg, &stop_open)
                                .map_err(|e| ProviderError::Other(e.to_string()))
                        })
                        .await
                        .map_err(|e| ProviderError::Other(e.to_string()))??;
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
                        Some(end_ms),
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
                let default_window = if ffmpeg.supports_video_frames() {
                    MEDIA_VIDEO_WINDOW_MS
                } else {
                    MEDIA_AUDIO_WINDOW_MS
                };
                let end_ms = part.end_ms.unwrap_or(default_window);
                let stop_ff = stop.clone();
                if ffmpeg.supports_video_frames() {
                    let ff_video = ffmpeg.clone();
                    let path_video = path.clone();
                    let stop_video = stop_ff.clone();
                    let frames_result = tokio::task::spawn_blocking(move || {
                        ff_video.extract_video_frames(
                            &path_video,
                            start_ms,
                            end_ms,
                            MEDIA_VIDEO_FRAMES,
                            MEDIA_VIDEO_MAX_SIDE,
                            &stop_video,
                        )
                    })
                    .await
                    .map_err(|e| ProviderError::Other(e.to_string()))?;
                    match frames_result {
                        Ok(frames) if !frames.is_empty() => {
                            return Ok(Some(MediaEmbedItem::Frames(frames)));
                        }
                        Err(kalamu_media::MediaError::Stopped) => {
                            return Err(ProviderError::Interrupted);
                        }
                        Ok(_) | Err(_) => {
                            // Fall back to the video's audio track when the codec is unsupported
                            // or the segment yields no frames.
                        }
                    }
                }
                let wav_bytes = tokio::task::spawn_blocking(move || {
                    ffmpeg.extract_with_stop(
                        &path,
                        start_ms,
                        Some(end_ms),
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
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_core::{
        PageFile, Preparation, ProjectStore, SourceDescription, SourceFile, SourceId,
    };

    #[test]
    fn video_windows_use_audio_length_when_ffmpeg_is_audio_only() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("interview.mp4");
        std::fs::write(&file, b"mp4").unwrap();
        let doc = Document {
            id: DocumentId::new(),
            project_id: ProjectId::new(),
            title: "interview".into(),
            source: SourceFile {
                id: SourceId::new(),
                path: file.display().to_string(),
                file_name: "interview.mp4".into(),
                sha256: "abc".into(),
                size_bytes: 3,
                modified_ms: None,
                kind: InputKind::Video,
                page_count: None,
                duration_ms: Some(5 * 60 * 1_000),
                split_spreads: false,
                even_out_volume: false,
                dense_pages: None,
                title: None,
                derived_from: None,
                pages: Vec::new(),
                prepared: Vec::new(),
                origin_sha256: None,
                origin_path: None,
                chosen_pages: Vec::new(),
                imported: None,
                read_as: None,
            },
            tags: Vec::new(),
            source_description: SourceDescription::default(),
            reference: None,
            created_at: Timestamp(0),
        };

        let (audio_only, _) = parts_for_document(0, &doc, false);
        assert_eq!(audio_only.len(), 2);
        assert_eq!(audio_only[0].kind, MediaKind::Video);
        assert_eq!(audio_only[0].start_ms, Some(0));
        assert_eq!(audio_only[0].end_ms, Some(MEDIA_AUDIO_WINDOW_MS));
        assert_eq!(audio_only[1].start_ms, Some(MEDIA_AUDIO_WINDOW_MS));
        assert_eq!(audio_only[1].end_ms, Some(5 * 60 * 1_000));

        let (with_frames, _) = parts_for_document(0, &doc, true);
        assert_eq!(with_frames.len(), 5);
        assert_eq!(with_frames[0].end_ms, Some(MEDIA_VIDEO_WINDOW_MS));
    }

    /// A page is prepared as a job made now would read it: upright where its scanner marked it as
    /// lying on a side, and cropped where the researcher cropped it.
    #[tokio::test]
    async fn a_picture_is_prepared_as_a_job_reads_it() {
        let f = super::super::tests::fixture(1);
        f.local.take_media();
        f.choose("offline");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("scan.tif");
        let pages = kalamu_media::sample_tiff(&[(90, 120, 6), (80, 120, 8)]);
        std::fs::write(&path, pages).unwrap();
        let mut source = kalamu_media::inspect(&path, None).unwrap();
        let lower_half = Preparation {
            crop: Some([0, 5_000, 10_000, 10_000]),
            ..Preparation::default()
        };
        f.meaning
            .engine
            .save_preparation(&source, 2, lower_half)
            .unwrap();
        // As a project keeps its document: nothing of it is told there.
        source.prepared.clear();
        let scan = Document {
            id: DocumentId::new(),
            project_id: f.project,
            title: "Scan".into(),
            source,
            tags: Vec::new(),
            source_description: SourceDescription::default(),
            reference: None,
            created_at: Timestamp(2),
        };
        f.store.put_document(&scan).unwrap();

        let ready = f.meaning.check_media(f.project).unwrap();
        f.meaning.clone().run_media(ready).await.unwrap();
        let sizes: Vec<(u32, u32)> = f
            .local
            .media_items()
            .iter()
            .map(|item| match item {
                MediaEmbedItem::Image { bytes } => {
                    let page = image::load_from_memory(bytes).unwrap();
                    (page.width(), page.height())
                }
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(sizes, [(90, 120), (80, 60)]);
    }

    /// A document photographed page by page has no file of its own: it was taken for one whose
    /// file is missing, and none of its pages was ever prepared (#581).
    #[tokio::test]
    async fn a_document_made_of_several_images_is_prepared_page_by_page() {
        let f = super::super::tests::fixture(1);
        f.local.take_media();
        f.choose("offline");
        let dir = tempfile::tempdir().unwrap();
        let photographs: Vec<PageFile> = (1..=3)
            .map(|n| {
                let path = dir.path().join(format!("page-{n}.png"));
                image::RgbImage::from_pixel(8, 8, image::Rgb([n * 40, 0, 0]))
                    .save(&path)
                    .unwrap();
                PageFile::of(&kalamu_media::inspect(&path, None).unwrap()).unwrap()
            })
            .collect();
        let register = Document {
            id: DocumentId::new(),
            project_id: f.project,
            title: "Register".into(),
            source: SourceFile::image_document("Register", photographs),
            tags: Vec::new(),
            source_description: SourceDescription::default(),
            reference: None,
            created_at: Timestamp(2),
        };
        f.store.put_document(&register).unwrap();

        let ready = f.meaning.check_media(f.project).unwrap();
        let run = f.meaning.clone().run_media(ready).await.unwrap();
        assert_eq!((run.state, run.chunks), (EmbeddingRunState::Done, 3));
        assert_eq!(f.local.media_items().len(), 3);

        // One page moved away since: the two others are still there, and counted.
        std::fs::remove_file(dir.path().join("page-2.png")).unwrap();
        let (parts, gone) = parts_for_document(0, &register, false);
        let pages: Vec<_> = parts.iter().map(|p| (p.page, p.of)).collect();
        assert_eq!(pages, [(Some(1), 3), (Some(3), 3)]);
        assert_eq!(gone, 1);
    }
}
