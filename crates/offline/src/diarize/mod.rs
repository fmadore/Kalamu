//! Offline speaker diarisation shared by the speech models, in pure Rust (RTen, through
//! `onnx.rs`, and `rustfft`): no Python, no native ONNX Runtime libraries to bundle, identical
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
//!   across the entire piece with average-linkage AHC (`cluster.rs`), and aligned to the speech
//!   model's segments (`align.rs`).
//!
//! See the decisions of [14 December](../../../../docs/decisions/2026-12-14-offline-speaker-diarisation.md)
//! and [30 December](../../../../docs/decisions/2026-12-30-speaker-labels-by-rten.md).
mod align;
mod cluster;
mod fbank;
mod models;
mod network;
mod pipeline;

use std::sync::Arc;
use std::time::{Duration, Instant};

use kalamu_core::{ProviderError, RequestSetting, Segment, StopSignal};

use crate::models::ModelManager;
use crate::transcription::{Loaded, Slot};

pub(crate) use align::{MAX_PAUSE_MS, MAX_TURN_MS, join_turns};
pub use models::{DIARISATION, DIARISATION_MODELS, DIARISATION_PROVENANCE_MODEL, DIARISER_ID};
use network::Networks;
use pipeline::diarize_samples;

/// The speaker labels, shared by every offline speech engine.
pub struct Diarizer {
    models: ModelManager,
    /// The two networks kept in memory between pieces, one pass at a time.
    slot: Arc<Slot<Networks>>,
}

impl Diarizer {
    pub fn new(models: ModelManager) -> Self {
        let slot = Slot::new(
            &models,
            "releasing the idle offline diarisation models",
            "releasing the deleted offline diarisation models",
        );
        Self { models, slot }
    }

    pub fn models(&self) -> &ModelManager {
        &self.models
    }

    /// Whether both pinned ONNX files are installed on disk.
    pub fn is_installed(&self) -> bool {
        self.models.is_ready(&DIARISATION_MODELS[0])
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
        self.slot.release(limit)
    }

    /// Runs speaker diarisation over 16 kHz mono `samples` and labels `segments`, whose lines the
    /// caller joins into turns ([`join_turns`]).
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
        self.slot.start_janitor();
        let _turn = self.slot.turn();
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let mut current = self.load()?;
        let turns = diarize_samples(&current.engine, samples, expected_speakers, stop);
        current.last_used = Instant::now();
        self.slot.put(current);
        Ok(align::assign(segments, &turns?))
    }

    /// The networks in memory: those kept, or read from their files, whose hashes are checked.
    fn load(&self) -> Result<Loaded<Networks>, ProviderError> {
        let failed = |e: String| {
            ProviderError::Other(format!("Could not load the offline speaker models: {e}"))
        };
        let model = &DIARISATION_MODELS[0];
        // Taken before the networks kept, the order `ModelManager::remove` relies on.
        let leases = self.models.verified_leases(model)?;
        if let Some(kept) = self.slot.take() {
            return Ok(kept);
        }
        let [voice, talk] = leases.as_slice() else {
            return Err(failed("one of the two files is missing".into()));
        };
        let started = Instant::now();
        let engine = Networks::open(talk.path(), voice.path()).map_err(failed)?;
        tracing::info!(
            elapsed_ms = started.elapsed().as_millis(),
            "offline speaker diarisation models loaded"
        );
        Ok(Loaded {
            engine,
            model,
            last_used: Instant::now(),
        })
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::path::PathBuf;

    use super::*;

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
        let _turn = diarizer.slot.turn();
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
        let model = &DIARISATION_MODELS[0];
        for file in std::iter::once(model).chain(model.pair) {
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
        let samples = crate::transcription::audio::to_float(&wav[data_pos + 8..]);

        // Synthetic segments roughly covering Julie's and Paul's turns in the 90 s sample.
        let segments = vec![
            Segment {
                start_ms: 100,
                end_ms: 7_500,
                speaker: None,
                text: "Question 1".into(),
                cue: None,
            },
            Segment {
                start_ms: 9_200,
                end_ms: 20_000,
                speaker: None,
                text: "Answer 1".into(),
                cue: None,
            },
            Segment {
                start_ms: 21_800,
                end_ms: 24_800,
                speaker: None,
                text: "Question 2".into(),
                cue: None,
            },
            Segment {
                start_ms: 26_300,
                end_ms: 37_500,
                speaker: None,
                text: "Answer 2".into(),
                cue: None,
            },
            Segment {
                start_ms: 39_300,
                end_ms: 40_700,
                speaker: None,
                text: "Question 3".into(),
                cue: None,
            },
            Segment {
                start_ms: 42_100,
                end_ms: 52_000,
                speaker: None,
                text: "Answer 3".into(),
                cue: None,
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
