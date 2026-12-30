//! What the offline speech engines, whisper.cpp (`whisper/`), transcribe.cpp (`transcribe_cpp/`)
//! and RTen (`omnilingual/`), share, written once: the recording as floats cut into windows at
//! pauses (`audio.rs`), Silero's voice-activity detection (`vad.rs`), the text cleaned of the loops
//! and credits the first two write and joined into sentences (`text.rs`), the
//! one-transcription-at-a-time slot that keeps a model loaded between pieces (`slot.rs`), and the
//! steps of a window and a piece that are the same in all (`window.rs`, and the functions below).
//!
//! What differs stays with each engine: Whisper's placement on a graphics processor, its
//! language detection, prompt and translation; transcribe.cpp's helper program and its families'
//! languages; how Omnilingual ASR's letters are read and made into lines. [`SpeechEngine`] is what
//! the shells know of those other than Whisper.

pub(crate) mod audio;
mod slot;
mod talk;
pub(crate) mod text;
pub(crate) mod vad;
pub(crate) mod window;

use std::sync::Arc;
use std::time::Duration;

use kalamu_core::{
    CutReason, LanguageChoice, PCM_16K_MONO, ProcessOutput, Provider, ProviderError,
    RequestSetting, Segment, StopSignal, Task, Usage, timed::join_turns,
};

use crate::diarize::Diarizer;
use crate::models::{self, ModelManager};
use crate::speech_protocol::MAX_LINE_CHARS;
use crate::{EngineName, cpu};

pub(crate) use slot::{Loaded, Slot};

pub(crate) const SAMPLE_RATE: usize = 16_000;
/// The longest line, as the subtitle export's cues.
pub(crate) const LINE_CHARS: usize = MAX_LINE_CHARS as usize;

/// A speech engine beside Whisper, as both shells hold it: its models listed in Settings and by
/// `kalamu-cli offline`, and let go of as the app closes. One more is one more line where the
/// shell makes them.
pub trait SpeechEngine: Provider {
    fn engine(&self) -> EngineName;

    /// The name errors and the log give it.
    fn name(&self) -> &'static str;

    fn models(&self) -> &ModelManager;

    /// Whether this copy of Kalamu can run it: always, but for an engine with a program of its own
    /// that the copy may not carry.
    fn available(&self) -> bool {
        true
    }

    /// Lets go of the model it keeps in memory, waiting at most `limit` for a transcription under
    /// way; whether it did.
    fn release(&self, limit: Duration) -> bool;
}

/// Refuses languages none of which a model reads (`read`), before a job starts: left to itself it
/// would write one of its own for a recording in another. No choice, or several with one it reads
/// among them, is left to the model.
pub(crate) fn readable(
    name: &str,
    read: &[&str],
    choice: &LanguageChoice,
) -> Result<(), ProviderError> {
    let codes = choice.codes();
    if codes.is_empty() || codes.iter().any(|code| read.contains(&code.as_str())) {
        return Ok(());
    }
    let asked: Vec<&str> = codes.iter().map(|code| code.as_str()).collect();
    Err(ProviderError::Unsupported(format!(
        "{name} does not read {}; choose Whisper or a cloud model",
        asked.join(", ")
    )))
}

/// Every engine but Whisper writes the language spoken, never English from another.
pub(crate) fn no_translation(model: &str, translate: bool) -> Result<(), ProviderError> {
    if translate {
        Err(ProviderError::Unsupported(format!(
            "{model} does not translate into English"
        )))
    } else {
        Ok(())
    }
}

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

/// What the engines read: 16 kHz mono audio, for a transcription only.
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

/// The lines with their speakers, when they were asked for and a diarizer is there. After the
/// transcription's turn: labelling runs on the processor beside the next piece's model.
pub(crate) fn labelled(
    diarizer: Option<&Arc<Diarizer>>,
    diarize: bool,
    samples: &[f32],
    segments: Vec<Segment>,
    expected_speakers: Option<u32>,
    stop: &StopSignal,
) -> Result<Vec<Segment>, ProviderError> {
    match diarizer {
        Some(diarizer) if diarize => {
            let stop = stop.in_flight();
            diarizer.label_segments(samples, segments, expected_speakers, &stop)
        }
        _ => Ok(segments),
    }
}

/// A piece's lines as they are kept, once [`labelled`]: without the loops of Whisper and
/// transcribe.cpp's models, which are looked for inside one speaker's words, then each speaker's
/// lines joined into turns.
pub(crate) fn finished(labelled: &[Segment]) -> Vec<Segment> {
    join_turns(text::without_repeated_lines(labelled))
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
        let kept = labelled(None, true, &[], lines.clone(), None, &StopSignal::default()).unwrap();
        assert_eq!(finished(&kept), lines);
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
