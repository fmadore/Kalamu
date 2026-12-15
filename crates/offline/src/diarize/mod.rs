//! Offline speaker diarisation shared by Whisper and Cohere Transcribe 2, in pure Rust
//! (`tract-onnx` + `rustfft`): no Python, no native ONNX Runtime libraries to bundle, identical
//! across Windows (x64 and ARM64), macOS (Apple Silicon, standalone and App Store sandbox), and
//! Linux (x86-64).
//!
//! Two pinned ONNX models are downloaded together on demand from Settings › Offline models
//! (32.5 MB total):
//!
//! - **Segmentation**: `pyannote-segmentation-3.0` (MIT, 5.99 MB), 10-second windows with 50%
//!   overlap, decoding 7 powerset classes (`silence`, 3 single speakers, 3 two-speaker overlaps).
//! - **Speaker embeddings**: `wespeaker-voxceleb-resnet34-LM` (CC-BY-4.0, 26.53 MB), 256-dim
//!   embeddings extracted from pure-Rust 80-bin Kaldi log-Mel filterbanks (`fbank.rs`), clustered
//!   across the entire piece with average-linkage AHC (`cluster.rs`), and aligned to Whisper or
//!   Cohere segments (`align.rs`).
//!
//! See [decision](../../../../docs/decisions/2026-12-14-offline-speaker-diarisation.md).

mod align;
mod cluster;
mod fbank;

use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, TryLockError, Weak};
use std::time::{Duration, Instant};

use kalamu_core::{ProviderError, RequestSetting, Segment, StopSignal};
use tract_onnx::prelude::{
    Framework, InferenceModelExt, IntoRunnable, IntoTensor, TypedRunnableModel, tvec,
};
use tract_onnx::tract_hir::tract_ndarray::Array3;

use crate::cpu::threads;
use crate::host::{self, IDLE_UNLOAD, lock};
use crate::models::{ModelFile, ModelManager, ModelSet, Release};
use crate::whisper::SAMPLE_RATE;

use align::{SpeakerTurn, assign_and_join};
use cluster::{DEFAULT_COSINE_THRESHOLD, agglomerative, l2_normalize};
use fbank::{FbankExtractor, NUM_MEL_BINS};

/// Model id shown in Settings › Offline models and carried in `JobHold::NotDownloaded`.
pub const DIARISER_ID: &str = "speaker-diarisation";

/// Provenance label naming the two pinned ONNX weights.
pub const DIARISATION_PROVENANCE_MODEL: &str =
    "pyannote-segmentation-3.0 + wespeaker-voxceleb-resnet34-LM";

/// `k2-fsa` ONNX conversion of `pyannote/segmentation-3.0` (MIT, CNRS).
const SEGMENTATION_REPO: &str = "https://huggingface.co/csukuangfj/sherpa-onnx-pyannote-segmentation-3-0/resolve/9403a6902bb58e3d5ae8c7e77c3422de279db2e0";
/// Official WeSpeaker ONNX export of `wespeaker-voxceleb-resnet34-LM` (CC-BY-4.0).
const EMBEDDING_REPO: &str = "https://huggingface.co/Wespeaker/wespeaker-voxceleb-resnet34-LM/resolve/f0c48c298fd835726c27956a5d617bad7115627e";

/// Segmentation ONNX model, paired with the WeSpeaker embedding model below.
pub const SEGMENTATION_MODEL: ModelFile = ModelFile {
    id: "pyannote-segmentation-3.0",
    file: "model.onnx",
    bytes: 5_992_913,
    sha256: "220ad67ca923bef2fa91f2390c786097bf305bceb5e261d4af67b38e938e1079",
    source: SEGMENTATION_REPO,
    languages: &[],
    pair: None,
};

/// The downloadable speaker-labelling entry: WeSpeaker ResNet34-LM paired with
/// `pyannote-segmentation-3.0` (downloaded, sized, verified, and removed as one unit).
pub static DIARISATION_MODELS: [ModelFile; 1] = [ModelFile {
    id: DIARISER_ID,
    file: "voxceleb_resnet34_LM.onnx",
    bytes: 26_530_309,
    sha256: "7bb2f06e9df17cdf1ef14ee8a15ab08ed28e8d0ef5054ee135741560df2ec068",
    source: EMBEDDING_REPO,
    languages: &[],
    pair: Some(&SEGMENTATION_MODEL),
}];

pub static DIARISATION: ModelSet = ModelSet {
    files: &DIARISATION_MODELS,
    companion: None,
};

/// pyannote-segmentation-3.0 geometry at 16 kHz.
const WINDOW_SAMPLES: usize = 10 * SAMPLE_RATE; // 160_000 (10 s)
const WINDOW_SHIFT: usize = 5 * SAMPLE_RATE; // 80_000 (5 s, 50% overlap)
const RECEPTIVE_FIELD_SIZE: usize = 991;
const RECEPTIVE_FIELD_SHIFT: usize = 270;
const NUM_LOCAL_SPEAKERS: usize = 3;
/// Cap audio fed into WeSpeaker per chunk-speaker at 5 seconds for predictable CPU speed.
const MAX_EMBEDDING_SAMPLES: usize = 5 * SAMPLE_RATE;
/// Minimum speech duration (~0.35 s) to extract a reliable speaker embedding.
const MIN_EMBEDDING_SAMPLES: usize = 5_600;
/// Minimum number of Mel frames required by ResNet34-LM.
const MIN_EMBEDDING_FRAMES: usize = 10;
/// Merge gaps of the same speaker shorter than 0.5 s; drop turns shorter than 0.25 s.
const MIN_DURATION_OFF_MS: u64 = 500;
const MIN_DURATION_ON_MS: u64 = 250;

/// Powerset decoding for pyannote-segmentation-3.0's 7 output classes.
const POWERSET: [[bool; NUM_LOCAL_SPEAKERS]; 7] = [
    [false, false, false], // 0: silence
    [true, false, false],  // 1: s0
    [false, true, false],  // 2: s1
    [false, false, true],  // 3: s2
    [true, true, false],   // 4: s0 + s1
    [true, false, true],   // 5: s0 + s2
    [false, true, true],   // 6: s1 + s2
];

struct Loaded {
    segmentation: Arc<TypedRunnableModel>,
    embedding: Arc<TypedRunnableModel>,
    last_used: Instant,
}

/// Shared offline speaker diariser used by both [`crate::Whisper`] and [`crate::CohereTranscribe`].
pub struct Diarizer {
    inner: Arc<Inner>,
}

struct Inner {
    models: ModelManager,
    loaded: Mutex<Option<Loaded>>,
    /// One diarisation pass at a time so embedding worker threads do not oversubscribe the CPU.
    turn: Mutex<()>,
    janitor: Mutex<bool>,
}

impl Diarizer {
    pub fn new(models: ModelManager) -> Self {
        let diarizer = Self {
            inner: Arc::new(Inner {
                models,
                loaded: Mutex::new(None),
                turn: Mutex::new(()),
                janitor: Mutex::new(false),
            }),
        };
        let releaser: Weak<dyn Release> = Arc::downgrade(&diarizer.inner) as _;
        diarizer.inner.models.on_remove(releaser);
        diarizer
    }

    pub fn models(&self) -> &ModelManager {
        &self.inner.models
    }

    /// Whether both pinned ONNX files are installed on disk.
    pub fn is_installed(&self) -> bool {
        self.inner.models.is_ready(&DIARISATION_MODELS[0])
    }

    /// Checks that the speaker-labelling models are installed, returning
    /// `ProviderError::NotInstalled("speaker-diarisation")` otherwise.
    pub fn check_ready(&self) -> Result<(), ProviderError> {
        if self.is_installed() {
            Ok(())
        } else {
            Err(ProviderError::NotInstalled(DIARISER_ID.to_owned()))
        }
    }

    /// Releases cached models on app exit, waiting up to `limit` for an in-flight pass.
    pub fn release(&self, limit: Duration) -> bool {
        let deadline = Instant::now() + limit;
        let _turn = loop {
            match self.inner.turn.try_lock() {
                Ok(turn) => break turn,
                Err(TryLockError::Poisoned(e)) => break e.into_inner(),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(TryLockError::WouldBlock) => return false,
            }
        };
        *lock(&self.inner.loaded) = None;
        true
    }

    fn start_janitor(&self) {
        if tokio::runtime::Handle::try_current().is_err() {
            return;
        }
        host::sweep_idle(&self.inner, &self.inner.janitor, |inner| {
            let Ok(_turn) = inner.turn.try_lock() else {
                return;
            };
            let mut loaded = lock(&inner.loaded);
            if loaded
                .as_ref()
                .is_some_and(|l| l.last_used.elapsed() > IDLE_UNLOAD)
            {
                tracing::info!("releasing the idle offline diarisation models");
                *loaded = None;
            }
        });
    }

    /// Runs speaker diarisation over 16 kHz mono `samples` and labels + merges `segments`.
    /// Intended to be called inside `tokio::task::spawn_blocking`.
    pub(crate) fn label_segments(
        &self,
        samples: &[f32],
        segments: Vec<Segment>,
        expected_speakers: Option<u32>,
        stop: &StopSignal,
    ) -> Result<Vec<Segment>, ProviderError> {
        if segments.is_empty() || samples.is_empty() {
            return Ok(segments);
        }
        self.start_janitor();
        let _turn = lock(&self.inner.turn);
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let emb_model_file = &DIARISATION_MODELS[0];
        let seg_model_file = &SEGMENTATION_MODEL;
        let emb_lease = self.inner.models.lease(emb_model_file)?;
        let seg_lease = self.inner.models.lease(seg_model_file)?;

        let (seg_model, emb_model) = {
            let mut loaded = lock(&self.inner.loaded);
            if loaded.is_none() {
                let seg_bytes = seg_lease.read_verified()?;
                let emb_bytes = emb_lease.read_verified()?;
                let started = Instant::now();
                let segmentation = load_onnx(&seg_bytes, "segmentation")?;
                let embedding = load_onnx(&emb_bytes, "speaker embedding")?;
                tracing::info!(
                    elapsed_ms = started.elapsed().as_millis(),
                    "offline speaker diarisation models loaded"
                );
                *loaded = Some(Loaded {
                    segmentation,
                    embedding,
                    last_used: Instant::now(),
                });
            }
            let current = loaded.as_mut().ok_or_else(|| {
                ProviderError::Other("Speaker diarisation models failed to stay loaded".into())
            })?;
            current.last_used = Instant::now();
            (current.segmentation.clone(), current.embedding.clone())
        };

        let turns = diarize_samples(&seg_model, &emb_model, samples, expected_speakers, stop)?;
        Ok(assign_and_join(segments, &turns))
    }
}

impl Release for Inner {
    fn release(&self, _id: &'static str) {
        let mut loaded = lock(&self.loaded);
        if loaded.is_some() {
            tracing::info!("releasing the deleted offline diarisation models");
            *loaded = None;
        }
    }
}

/// What provenance records when offline speaker diarisation runs.
pub(crate) fn provenance_settings(expected_speakers: Option<u32>) -> Vec<RequestSetting> {
    let mut out = vec![
        RequestSetting::new("diarize", true),
        RequestSetting::new("diarisation_model", DIARISATION_PROVENANCE_MODEL),
        RequestSetting::new("diarisation_device", "cpu"),
    ];
    if let Some(n) = expected_speakers {
        out.push(RequestSetting::new("speakers", n));
    }
    out
}

fn load_onnx(bytes: &[u8], label: &str) -> Result<Arc<TypedRunnableModel>, ProviderError> {
    let mut cursor = Cursor::new(bytes);
    tract_onnx::onnx()
        .model_for_read(&mut cursor)
        .and_then(|m| m.into_typed())
        .and_then(|m| m.into_optimized())
        .and_then(|m| m.into_runnable())
        .map_err(|e| ProviderError::Other(format!("Could not load the offline {label} model: {e}")))
}

/// Runs pyannote segmentation, extracts WeSpeaker embeddings in parallel, clusters across the
/// whole piece, and decodes cleaned speaker turns.
fn diarize_samples(
    seg_model: &Arc<TypedRunnableModel>,
    emb_model: &Arc<TypedRunnableModel>,
    samples: &[f32],
    expected_speakers: Option<u32>,
    stop: &StopSignal,
) -> Result<Vec<SpeakerTurn>, ProviderError> {
    let mut chunk_offsets = Vec::new();
    let mut pos = 0usize;
    while pos < samples.len() {
        chunk_offsets.push(pos);
        if pos + WINDOW_SAMPLES >= samples.len() {
            break;
        }
        pos += WINDOW_SHIFT;
    }

    // 1. Segmentation over overlapping 10-second windows.
    let mut all_labels: Vec<Vec<[bool; NUM_LOCAL_SPEAKERS]>> =
        Vec::with_capacity(chunk_offsets.len());
    for &offset in &chunk_offsets {
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let mut chunk = vec![0.0f32; WINDOW_SAMPLES];
        let avail = (samples.len() - offset).min(WINDOW_SAMPLES);
        chunk[..avail].copy_from_slice(&samples[offset..offset + avail]);
        let input = Array3::from_shape_vec((1, 1, WINDOW_SAMPLES), chunk)
            .map_err(|e| ProviderError::Other(format!("Segmentation input shape error: {e}")))?;
        let out = seg_model
            .run(tvec!(input.into_tensor().into()))
            .map_err(|e| ProviderError::Other(format!("Speaker segmentation failed: {e}")))?;
        let first = out.first().ok_or_else(|| {
            ProviderError::Other("Speaker segmentation returned no output".into())
        })?;
        let view = first
            .to_plain_array_view::<f32>()
            .map_err(|e| ProviderError::Other(format!("Segmentation output read error: {e}")))?;
        let frames = view.shape().get(1).copied().unwrap_or(0);
        let classes = view.shape().get(2).copied().unwrap_or(0);
        if classes < POWERSET.len() {
            return Err(ProviderError::Other(format!(
                "Unexpected segmentation class count: {classes}"
            )));
        }
        let mut chunk_labels = Vec::with_capacity(frames);
        for f in 0..frames {
            let mut best_c = 0usize;
            let mut best_v = f32::NEG_INFINITY;
            for c in 0..POWERSET.len() {
                let v = view[[0, f, c]];
                if v > best_v {
                    best_v = v;
                    best_c = c;
                }
            }
            chunk_labels.push(POWERSET[best_c]);
        }
        all_labels.push(chunk_labels);
    }

    // 2. Collect candidate speech spans per (chunk, local_speaker).
    struct Candidate {
        chunk_idx: usize,
        local_speaker: usize,
        audio: Vec<f32>,
    }
    let mut candidates = Vec::new();
    for (ci, chunk_labels) in all_labels.iter().enumerate() {
        let offset = chunk_offsets[ci];
        let num_frames = chunk_labels.len();
        if num_frames == 0 {
            continue;
        }
        for spk in 0..NUM_LOCAL_SPEAKERS {
            let mut clean = Vec::new();
            let mut fallback = Vec::new();
            for (fi, active) in chunk_labels.iter().enumerate() {
                if !active[spk] {
                    continue;
                }
                let active_count = active.iter().filter(|&&b| b).count();
                let s0 = offset + (fi * WINDOW_SAMPLES) / num_frames;
                let s1 = (offset + ((fi + 1) * WINDOW_SAMPLES) / num_frames).min(samples.len());
                if s1 > s0 {
                    if active_count == 1 && clean.len() < MAX_EMBEDDING_SAMPLES {
                        let take = (MAX_EMBEDDING_SAMPLES - clean.len()).min(s1 - s0);
                        clean.extend_from_slice(&samples[s0..s0 + take]);
                    }
                    if fallback.len() < MAX_EMBEDDING_SAMPLES {
                        let take = (MAX_EMBEDDING_SAMPLES - fallback.len()).min(s1 - s0);
                        fallback.extend_from_slice(&samples[s0..s0 + take]);
                    }
                }
            }
            let audio = if clean.len() >= MIN_EMBEDDING_SAMPLES {
                clean
            } else if fallback.len() >= MIN_EMBEDDING_SAMPLES {
                fallback
            } else {
                continue;
            };
            candidates.push(Candidate {
                chunk_idx: ci,
                local_speaker: spk,
                audio,
            });
        }
    }

    if candidates.is_empty() {
        return Ok(Vec::new());
    }

    // 3. Extract WeSpeaker embeddings across CPU worker threads (leaving cores for the UI).
    let fbank = FbankExtractor::new();
    let workers = usize::try_from(threads(
        std::thread::available_parallelism().map_or(2, usize::from),
    ))
    .unwrap_or(1)
    .clamp(1, candidates.len());
    let next_idx = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Vec<f32>>>> = Mutex::new(vec![None; candidates.len()]);
    let failure: Mutex<Option<ProviderError>> = Mutex::new(None);

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    if stop.is_stopped() {
                        let mut fail = lock(&failure);
                        if fail.is_none() {
                            *fail = Some(ProviderError::Interrupted);
                        }
                        return;
                    }
                    if lock(&failure).is_some() {
                        return;
                    }
                    let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                    let Some(candidate) = candidates.get(idx) else {
                        return;
                    };
                    let (n_frames, feats) = fbank.extract(&candidate.audio);
                    if n_frames < MIN_EMBEDDING_FRAMES {
                        continue;
                    }
                    let emb = run_embedding(emb_model, n_frames, feats);
                    match emb {
                        Ok(mut vec) => {
                            l2_normalize(&mut vec);
                            lock(&results)[idx] = Some(vec);
                        }
                        Err(e) => {
                            let mut fail = lock(&failure);
                            if fail.is_none() {
                                *fail = Some(e);
                            }
                            return;
                        }
                    }
                }
            });
        }
    });

    if let Some(err) = lock(&failure).take() {
        return Err(err);
    }

    let extracted = lock(&results);
    let mut pairs = Vec::new();
    let mut embeddings = Vec::new();
    for (candidate, maybe_emb) in candidates.iter().zip(extracted.iter()) {
        if let Some(emb) = maybe_emb {
            pairs.push((candidate.chunk_idx, candidate.local_speaker));
            embeddings.push(emb.clone());
        }
    }
    if embeddings.is_empty() {
        return Ok(Vec::new());
    }

    // 4. Cluster embeddings across the whole piece.
    let cluster_labels = agglomerative(&embeddings, DEFAULT_COSINE_THRESHOLD, expected_speakers);
    let num_speakers = cluster_labels.iter().copied().max().map_or(0, |m| m + 1);
    if num_speakers == 0 {
        return Ok(Vec::new());
    }

    // 5. Reconstruct per-frame global speaker activity across overlapping chunks.
    let total_frames = samples.len() / RECEPTIVE_FIELD_SHIFT + 1;
    let mut votes = vec![vec![0u32; num_speakers]; total_frames];
    let mut spk_map: HashMap<(usize, usize), usize> = HashMap::with_capacity(pairs.len());
    for (&pair, &cid) in pairs.iter().zip(&cluster_labels) {
        spk_map.insert(pair, cid);
    }
    for (ci, chunk_labels) in all_labels.iter().enumerate() {
        let base_frame =
            ((chunk_offsets[ci] as f64) / RECEPTIVE_FIELD_SHIFT as f64).round() as usize;
        for (fi, active) in chunk_labels.iter().enumerate() {
            let gf = base_frame + fi;
            if gf >= total_frames {
                break;
            }
            for (spk, &is_on) in active.iter().enumerate() {
                if is_on && let Some(&cid) = spk_map.get(&(ci, spk)) {
                    votes[gf][cid] += 1;
                }
            }
        }
    }

    Ok(votes_to_turns(&votes))
}

fn run_embedding(
    emb_model: &Arc<TypedRunnableModel>,
    n_frames: usize,
    feats: Vec<f32>,
) -> Result<Vec<f32>, ProviderError> {
    let input = Array3::from_shape_vec((1, n_frames, NUM_MEL_BINS), feats)
        .map_err(|e| ProviderError::Other(format!("Embedding input shape error: {e}")))?;
    let out = emb_model
        .run(tvec!(input.into_tensor().into()))
        .map_err(|e| ProviderError::Other(format!("Speaker embedding failed: {e}")))?;
    let first = out
        .first()
        .ok_or_else(|| ProviderError::Other("Speaker embedding returned no output".into()))?;
    let view = first
        .to_plain_array_view::<f32>()
        .map_err(|e| ProviderError::Other(format!("Embedding output read error: {e}")))?;
    Ok(view.iter().copied().collect())
}

/// Converts per-frame speaker vote histograms into merged, denoised [`SpeakerTurn`]s.
fn votes_to_turns(votes: &[Vec<u32>]) -> Vec<SpeakerTurn> {
    let scale_ms = (RECEPTIVE_FIELD_SHIFT as f64 / SAMPLE_RATE as f64) * 1000.0;
    let offset_ms = (RECEPTIVE_FIELD_SIZE as f64 / SAMPLE_RATE as f64) * 500.0;

    let mut raw: Vec<SpeakerTurn> = Vec::new();
    let mut current: Option<(usize, usize, usize)> = None;
    for (gf, frame_votes) in votes.iter().enumerate() {
        let winner = frame_votes
            .iter()
            .enumerate()
            .filter(|&(_, &c)| c > 0)
            .max_by(|(a_i, a_c), (b_i, b_c)| a_c.cmp(b_c).then_with(|| b_i.cmp(a_i)))
            .map(|(i, _)| i);
        match (current, winner) {
            (Some((start, _end, spk)), Some(w)) if w == spk => {
                current = Some((start, gf + 1, spk));
            }
            (Some((start, end, spk)), next) => {
                raw.push(SpeakerTurn {
                    start_ms: (start as f64 * scale_ms + offset_ms).round().max(0.0) as u64,
                    end_ms: (end as f64 * scale_ms + offset_ms).round().max(0.0) as u64,
                    speaker: spk,
                });
                current = next.map(|w| (gf, gf + 1, w));
            }
            (None, Some(w)) => {
                current = Some((gf, gf + 1, w));
            }
            (None, None) => {}
        }
    }
    if let Some((start, end, spk)) = current {
        raw.push(SpeakerTurn {
            start_ms: (start as f64 * scale_ms + offset_ms).round().max(0.0) as u64,
            end_ms: (end as f64 * scale_ms + offset_ms).round().max(0.0) as u64,
            speaker: spk,
        });
    }

    // Merge short same-speaker gaps, then drop sub-250 ms blips.
    let mut merged: Vec<SpeakerTurn> = Vec::with_capacity(raw.len());
    for turn in raw {
        if let Some(last) = merged.last_mut()
            && last.speaker == turn.speaker
            && turn.start_ms.saturating_sub(last.end_ms) <= MIN_DURATION_OFF_MS
        {
            last.end_ms = last.end_ms.max(turn.end_ms);
        } else {
            merged.push(turn);
        }
    }
    merged.retain(|t| t.end_ms.saturating_sub(t.start_ms) >= MIN_DURATION_ON_MS);
    merged
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn model_set_pins_valid_hashes_and_pair() {
        assert_eq!(DIARISATION_MODELS.len(), 1);
        let main = &DIARISATION_MODELS[0];
        assert_eq!(main.id, DIARISER_ID);
        let pair = main.pair.unwrap();
        for file in [main, pair] {
            assert_eq!(file.sha256.len(), 64, "{}", file.id);
            assert!(
                file.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "{}",
                file.id
            );
            assert!(file.bytes > 1_000_000, "{}", file.id);
        }
    }

    #[test]
    fn check_ready_and_release_behave_when_not_installed() {
        let dir = tempfile::tempdir().unwrap();
        let diarizer = Diarizer::new(ModelManager::new(dir.path().to_owned(), &DIARISATION));
        assert!(!diarizer.is_installed());
        assert_eq!(
            diarizer.check_ready(),
            Err(ProviderError::NotInstalled(DIARISER_ID.to_owned()))
        );
        assert!(diarizer.release(Duration::ZERO));
        let _turn = lock(&diarizer.inner.turn);
        assert!(!diarizer.release(Duration::from_millis(20)));
    }

    #[test]
    fn provenance_settings_record_model_device_and_optional_speakers() {
        let auto = provenance_settings(None);
        assert!(
            auto.iter()
                .any(|s| s.name == "diarize" && s.value == "true")
        );
        assert!(
            auto.iter()
                .any(|s| s.name == "diarisation_model" && s.value == DIARISATION_PROVENANCE_MODEL)
        );
        assert!(
            auto.iter()
                .any(|s| s.name == "diarisation_device" && s.value == "cpu")
        );
        assert!(!auto.iter().any(|s| s.name == "speakers"));

        let fixed = provenance_settings(Some(2));
        assert!(fixed.iter().any(|s| s.name == "speakers" && s.value == "2"));
    }

    /// Real multi-speaker diarisation of `samples/interview-two-speakers.wav` (90 s, two French
    /// voices) through the pinned ONNX weights. Run with:
    /// `DIARIZE_SMOKE_DIR=<folder-with-both-onnx-files> cargo test -p kalamu-offline diarize::tests::smoke -- --ignored --nocapture --exact`
    #[tokio::test]
    #[ignore = "needs DIARIZE_SMOKE_DIR containing model.onnx and voxceleb_resnet34_LM.onnx"]
    async fn smoke() {
        let src_dir = PathBuf::from(std::env::var_os("DIARIZE_SMOKE_DIR").unwrap());
        let dir = tempfile::tempdir().unwrap();
        for file in [&DIARISATION_MODELS[0], &SEGMENTATION_MODEL] {
            let from = src_dir.join(file.file);
            let to = dir.path().join(file.file);
            std::fs::hard_link(&from, &to)
                .or_else(|_| std::fs::copy(&from, &to).map(|_| ()))
                .unwrap();
        }
        let diarizer = Arc::new(Diarizer::new(ModelManager::new(
            dir.path().to_owned(),
            &DIARISATION,
        )));
        assert!(diarizer.is_installed());

        let wav = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../samples/interview-two-speakers.wav"),
        )
        .unwrap();
        let data_pos = wav.windows(4).position(|w| w == b"data").unwrap();
        let samples = crate::whisper::audio::to_float(&wav[data_pos + 8..]);

        // Synthetic segments roughly covering Julie's and Paul's turns in the 90 s sample.
        let segments = vec![
            Segment {
                start_ms: 100,
                end_ms: 7_500,
                speaker: None,
                text: "Question 1".into(),
            },
            Segment {
                start_ms: 9_200,
                end_ms: 20_000,
                speaker: None,
                text: "Answer 1".into(),
            },
            Segment {
                start_ms: 21_800,
                end_ms: 24_800,
                speaker: None,
                text: "Question 2".into(),
            },
            Segment {
                start_ms: 26_300,
                end_ms: 37_500,
                speaker: None,
                text: "Answer 2".into(),
            },
            Segment {
                start_ms: 39_300,
                end_ms: 40_700,
                speaker: None,
                text: "Question 3".into(),
            },
            Segment {
                start_ms: 42_100,
                end_ms: 52_000,
                speaker: None,
                text: "Answer 3".into(),
            },
        ];

        let started = Instant::now();
        let labelled = tokio::task::spawn_blocking(move || {
            diarizer.label_segments(&samples, segments, None, &StopSignal::default())
        })
        .await
        .unwrap()
        .unwrap();
        println!(
            "Diarised 90 s interview in {:.2?}: {:?}",
            started.elapsed(),
            labelled
                .iter()
                .map(|s| (&s.speaker, &s.text))
                .collect::<Vec<_>>()
        );
        assert_eq!(labelled.len(), 6);
        assert_eq!(labelled[0].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(labelled[1].speaker.as_deref(), Some("Speaker 2"));
        assert_eq!(labelled[2].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(labelled[3].speaker.as_deref(), Some("Speaker 2"));
        assert_eq!(labelled[4].speaker.as_deref(), Some("Speaker 1"));
        assert_eq!(labelled[5].speaker.as_deref(), Some("Speaker 2"));
    }
}
