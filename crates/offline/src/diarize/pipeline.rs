//! The diarisation pass itself: pyannote segmentation over overlapping windows, WeSpeaker
//! embeddings, clustering across the piece, and the speaker turns decoded from the votes.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use kalamu_core::{ProviderError, StopSignal};
use tract_onnx::prelude::{IntoTensor, TypedRunnableModel, tvec};
use tract_onnx::tract_hir::tract_ndarray::Array3;

use super::align::SpeakerTurn;
use super::cluster::{DEFAULT_COSINE_THRESHOLD, agglomerative, l2_normalize};
use super::fbank::{FbankExtractor, NUM_MEL_BINS};
use crate::cpu::threads;
use crate::host::lock;
use crate::transcription::SAMPLE_RATE;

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

/// Runs pyannote segmentation, extracts WeSpeaker embeddings in parallel, clusters across the
/// whole piece, and decodes cleaned speaker turns.
pub(super) fn diarize_samples(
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
