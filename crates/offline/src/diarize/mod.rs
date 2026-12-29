//! Offline speaker diarisation shared by the speech models, in pure Rust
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
mod models;
mod pipeline;

use std::io::Cursor;
use std::sync::{Arc, Mutex, TryLockError, Weak};
use std::time::{Duration, Instant};

use kalamu_core::{ProviderError, RequestSetting, Segment, StopSignal};
use tract_onnx::prelude::{Framework, InferenceModelExt, IntoRunnable, TypedRunnableModel};

use crate::host::{self, IDLE_UNLOAD, lock};
use crate::models::{ModelManager, Release};

pub(crate) use align::{MAX_PAUSE_MS, MAX_TURN_MS, join_turns};
pub use models::{
    DIARISATION, DIARISATION_MODELS, DIARISATION_PROVENANCE_MODEL, DIARISER_ID, SEGMENTATION_MODEL,
};
use pipeline::diarize_samples;

struct Loaded {
    segmentation: Arc<TypedRunnableModel>,
    embedding: Arc<TypedRunnableModel>,
    last_used: Instant,
}

/// Shared offline speaker diariser used by [`crate::Whisper`] and [`crate::TranscribeCpp`].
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
        Ok(align::assign(segments, &turns))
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
