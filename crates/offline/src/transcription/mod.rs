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

use kalamu_core::timed::{join_turns, wordless_for};
use kalamu_core::{
    CutReason, LanguageChoice, PCM_16K_MONO, ProcessOutput, Provider, ProviderError,
    RequestSetting, Segment, StopSignal, StoredResult, Task, Usage,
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

/// What provenance records of the voice-activity model: whether only the speech was decoded.
const VAD: &str = "vad";
/// And that the quiet passages were made louder for it ([`vad`]), which versions up to 2.3.0 did
/// not do nor say.
const QUIET_RAISED: &str = "vad_raises_quiet";

/// What provenance records of the voice-activity model: whether only the speech was decoded,
/// with which model and how it was heard.
pub(crate) fn voice_detection(on: bool) -> Vec<RequestSetting> {
    let mut settings = vec![RequestSetting::new(VAD, on)];
    if on {
        settings.push(RequestSetting::new(
            "vad_model",
            models::VAD.file.trim_end_matches(".bin"),
        ));
        settings.push(RequestSetting::new(QUIET_RAISED, true));
    }
    settings
}

/// The least a transcript of an earlier version says nothing for to be made again: longer than
/// people who talk together stop.
const UNHEARD_MS: u64 = 10_000;

/// Whether `earlier` may lack words that are heard now: only what the voice-activity model found
/// was decoded, before the quiet passages were made louder for it, and there is no word in it, or
/// none for a while.
pub(crate) fn may_lack_words(earlier: &StoredResult) -> bool {
    if !earlier.sent_with(VAD, true) || earlier.sent_with(QUIET_RAISED, true) {
        return false;
    }
    let lines = &earlier.output.segments;
    let length_ms = Duration::try_from_secs_f64(earlier.output.usage.audio_seconds)
        .ok()
        .and_then(|length| u64::try_from(length.as_millis()).ok());
    lines.is_empty() || !wordless_for(UNHEARD_MS, lines, length_ms).is_empty()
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

    /// A transcript of `seconds` of recording with a line of three seconds at each of `at`, its
    /// voices looked for as `settings` record it.
    fn heard(at: &[u64], seconds: usize, settings: Vec<RequestSetting>) -> StoredResult {
        let lines = at.iter().map(|&start| Segment {
            start_ms: start * 1_000,
            end_ms: start * 1_000 + 3_000,
            speaker: None,
            text: "Nous sommes arrivés à Kayes.".into(),
            cue: None,
        });
        let samples = seconds * SAMPLE_RATE;
        StoredResult {
            cache_key: "k".into(),
            provider: kalamu_core::ProviderId::new("whisper"),
            model: "whisper-base".into(),
            output: output(lines.collect(), None, samples, "ggml-base".into()),
            request: settings,
            cost_usd: None,
            duration_ms: 0,
            created_at: kalamu_core::Timestamp(0),
            read_on: None,
        }
    }

    /// What versions up to 2.3.0 recorded.
    fn before() -> Vec<RequestSetting> {
        let mut settings = voice_detection(true);
        settings.retain(|s| s.name != QUIET_RAISED);
        assert_eq!(settings.len(), 2, "{settings:?}");
        settings
    }

    #[test]
    fn a_transcript_with_a_silence_heard_before_quiet_voices_were_may_lack_words() {
        // Someone too far from the microphone answered from the ninth second to the thirtieth.
        assert!(may_lack_words(&heard(&[0, 3, 6, 30], 33, before())));
        // Nothing at all was heard, or nothing at the end.
        assert!(may_lack_words(&heard(&[], 33, before())));
        assert!(may_lack_words(&heard(&[0, 3, 6], 33, before())));
        // Every pause is one people make.
        assert!(!may_lack_words(&heard(&[0, 9, 18, 27], 33, before())));
        // Quiet voices were heard already, or the whole recording was read.
        assert!(!may_lack_words(&heard(&[0], 33, voice_detection(true))));
        assert!(!may_lack_words(&heard(&[0], 33, voice_detection(false))));
        assert!(!may_lack_words(&heard(&[0], 33, Vec::new())));
    }

    /// Heard again by a model that is there to hear it, never downloaded for that.
    #[test]
    fn an_engine_gives_more_only_while_it_has_the_model() {
        let dir = tempfile::tempdir().unwrap();
        let base = models::find("whisper-base").unwrap();
        let manager = ModelManager::new(dir.path().to_owned(), &models::WHISPER);
        let whisper = crate::Whisper::new(manager);
        let old = heard(&[], 33, before());
        assert!(!whisper.gives_more_now(&old));
        let file = std::fs::File::create(dir.path().join(base.file)).unwrap();
        file.set_len(base.bytes).unwrap();
        assert!(whisper.gives_more_now(&old));
        assert!(!whisper.gives_more_now(&heard(&[], 33, voice_detection(true))));
    }
}
