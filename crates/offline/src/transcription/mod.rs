//! What the two offline speech engines, whisper.cpp (`whisper/`) and transcribe.cpp
//! (`transcribe_cpp/`), share, written once: the recording as floats cut into windows at pauses
//! (`audio.rs`), Silero's voice-activity detection (`vad.rs`), the text cleaned of the loops and
//! credits both write and joined into sentences (`text.rs`), the one-transcription-at-a-time
//! slot that keeps a model loaded between pieces (`slot.rs`), and the steps of a window and a
//! piece that are the same in both (`window.rs`, and the functions below).
//!
//! What differs stays with each engine: Whisper's placement on a graphics processor, its
//! language detection, prompt and translation; transcribe.cpp's helper program and
//! its families' languages.

pub(crate) mod audio;
mod slot;
pub(crate) mod text;
pub(crate) mod vad;
pub(crate) mod window;

use std::sync::Arc;

use kalamu_core::{
    CutReason, PCM_16K_MONO, ProcessOutput, ProviderError, RequestSetting, Segment, StopSignal,
    Task, Usage,
};

use crate::cpu;
use crate::diarize::{Diarizer, join_turns};
use crate::models;

pub(crate) use slot::{Loaded, Slot};

pub(crate) const SAMPLE_RATE: usize = 16_000;

pub(crate) fn ensure_cpu() -> Result<(), ProviderError> {
    let missing = cpu::missing_features();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(ProviderError::Unsupported(format!(
            "This processor lacks {}, which offline transcription needs; use a cloud model",
            missing.join(", ")
        )))
    }
}

/// What provenance records of the voice-activity model: whether only the speech was decoded,
/// and with which model.
pub(crate) fn voice_detection(on: bool) -> Vec<RequestSetting> {
    let mut settings = vec![RequestSetting::new("vad", on)];
    if on {
        settings.push(RequestSetting::new(
            "vad_model",
            models::VAD.file.trim_end_matches(".bin"),
        ));
    }
    settings
}

/// What both engines read: 16 kHz mono audio, for a transcription only.
pub(crate) fn accepted_inputs(task: Task) -> &'static [&'static str] {
    match task {
        Task::AudioTranscription => &[PCM_16K_MONO],
        _ => &[],
    }
}

/// Refuses anything but 16 kHz audio, in a sentence naming the `engine`.
pub(crate) fn ensure_pcm(mime: &str, engine: &str) -> Result<(), ProviderError> {
    if mime == PCM_16K_MONO {
        Ok(())
    } else {
        Err(ProviderError::Unsupported(format!(
            "{engine} reads 16 kHz audio, not {mime}"
        )))
    }
}

/// When speakers are to be labelled: the offline diarizer is configured and its models are
/// downloaded.
pub(crate) fn diarizer_ready(
    diarizer: Option<&Arc<Diarizer>>,
    diarize: bool,
) -> Result<(), ProviderError> {
    if diarize {
        match diarizer {
            Some(diarizer) => diarizer.check_ready()?,
            None => {
                return Err(ProviderError::Unsupported(
                    "Offline speaker labelling is not configured".into(),
                ));
            }
        }
    }
    Ok(())
}

/// A piece's lines as they are kept: with their speakers when they were asked for and a diarizer
/// is there, then without the models' loops, which are looked for inside one speaker's words, and
/// last each speaker's lines joined into turns. After the transcription's turn: labelling runs on
/// the processor beside the next piece's model.
pub(crate) fn finished(
    diarizer: Option<&Arc<Diarizer>>,
    diarize: bool,
    samples: &[f32],
    segments: Vec<Segment>,
    expected_speakers: Option<u32>,
    stop: &StopSignal,
) -> Result<Vec<Segment>, ProviderError> {
    let labelled = match diarizer {
        Some(diarizer) if diarize => {
            let stop = stop.in_flight();
            diarizer.label_segments(samples, segments, expected_speakers, &stop)?
        }
        _ => segments,
    };
    Ok(join_turns(text::without_repeated_lines(&labelled)))
}

/// A piece's result: its lines, as running text too, and the length of audio it took.
pub(crate) fn output(
    segments: Vec<Segment>,
    detected_language: Option<kalamu_core::LanguageCode>,
    sample_count: usize,
    model_version: String,
) -> ProcessOutput {
    let text = text::sentences(&segments);
    ProcessOutput {
        decisions: Vec::new(),
        text,
        segments,
        detected_language,
        usage: Usage {
            audio_seconds: sample_count as f64 / SAMPLE_RATE as f64,
            ..Usage::default()
        },
        model_version: Some(model_version),
        fields: Vec::new(),
        regions: Vec::new(),
        truncated: false,
        cut_reason: CutReason::Limit,
        warnings: Vec::new(),
        timing: None,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn only_16_khz_audio_is_read_and_the_refusal_names_the_engine() {
        assert!(ensure_pcm(PCM_16K_MONO, "Whisper").is_ok());
        assert_eq!(
            ensure_pcm("audio/mpeg", "Cohere Transcribe"),
            Err(ProviderError::Unsupported(
                "Cohere Transcribe reads 16 kHz audio, not audio/mpeg".into()
            ))
        );
        assert_eq!(accepted_inputs(Task::AudioTranscription), [PCM_16K_MONO]);
        assert!(accepted_inputs(Task::TextExtraction).is_empty());
    }

    #[test]
    fn speakers_are_checked_only_when_asked_for() {
        assert!(diarizer_ready(None, false).is_ok());
        assert!(matches!(
            diarizer_ready(None, true),
            Err(ProviderError::Unsupported(_))
        ));
        let lines = vec![Segment {
            start_ms: 0,
            end_ms: 1_000,
            speaker: None,
            text: "Bonjour.".into(),
            cue: None,
        }];
        let kept = finished(None, true, &[], lines.clone(), None, &StopSignal::default()).unwrap();
        assert_eq!(kept, lines);
    }

    #[test]
    fn the_output_runs_the_lines_as_sentences_and_counts_the_audio() {
        let lines = vec![Segment {
            start_ms: 0,
            end_ms: 1_000,
            speaker: None,
            text: "Bonjour.".into(),
            cue: None,
        }];
        let out = output(lines, None, 2 * SAMPLE_RATE, "ggml-base".into());
        assert_eq!(out.text, "Bonjour.");
        assert!((out.usage.audio_seconds - 2.0).abs() < f64::EPSILON);
        assert_eq!(out.model_version.as_deref(), Some("ggml-base"));
    }
}
