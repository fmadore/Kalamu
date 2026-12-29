//! Speech detection before a speech engine, with Silero's voice-activity model, when it is
//! downloaded.
//!
//! Each window is looked through for speech, and only the speech is decoded: the stretches
//! found, a little widened, joined with a tenth of a second of silence between them, as
//! whisper.cpp's own `vad` mode does, and every line's times mapped back to the recording. A
//! window with no speech is not decoded at all, so silence and music cost nothing and Whisper has
//! no chance to invent text over them.
//!
//! Silero hears no voice in a recording far too quiet (a cassette digitised at the wrong level, a
//! person far from the microphone), so it is given each window with its quiet passages made louder
//! ([`levelled`]); the speech engines are given the recording as it is.
//!
//! whisper.cpp's `vad` switch is not used: it applies only in `whisper_full`, while whisper-rs
//! calls `whisper_full_with_state`, where it does nothing. Before this module, Kalamu set it and
//! its provenance said `vad: true`, but every window was decoded whole.

use std::ops::Range;

use whisper_rs::{WhisperVadContext, WhisperVadContextParams, WhisperVadParams};

use super::SAMPLE_RATE;

const SAMPLES_PER_CENTISECOND: f32 = 160.0;
/// Kept on each side of a stretch of speech, so a soft first or last syllable is not cut.
const MARGIN: usize = SAMPLE_RATE / 5;
/// The silence put between two stretches joined: enough for Whisper to hear a pause.
const GAP: usize = SAMPLE_RATE / 10;

/// How loud a quiet passage is made before the detection, as the root mean square of its loudest
/// twentieth of a second: an ordinary voice's, well above what Silero needs.
const LEVEL: f32 = 0.1;
/// The most a passage is amplified: beyond, there is only noise.
const MOST: f32 = 100.0;
/// How many seconds before and after each one count in how loud it is.
const AROUND: usize = 2;

/// The voice-activity model, loaded once and kept with the speech model.
pub(crate) struct Vad(WhisperVadContext);

impl Vad {
    /// The model at `path`; `None` (logged) when it will not load, and the windows are then
    /// decoded whole.
    pub fn load(path: &str) -> Option<Self> {
        whisper_rs::install_logging_hooks();
        let mut params = WhisperVadContextParams::new();
        // One thread avoids multi-second ggml busy-wait stalls seen on Windows ARM64 with two
        // threads (Live Translation parity, #466); Silero VAD takes milliseconds on one core.
        params.set_n_threads(1);
        params.set_use_gpu(false);
        match WhisperVadContext::new(path, params) {
            Ok(context) => Some(Self(context)),
            Err(error) => {
                tracing::warn!(path, %error, "the voice-activity model did not load");
                None
            }
        }
    }

    /// Where `samples` hold speech, in samples; empty when nowhere. `None` when detection
    /// failed: the caller then decodes everything, as speech detection must never lose words.
    pub fn speech(&mut self, samples: &[f32]) -> Option<Vec<Range<usize>>> {
        match self
            .0
            .segments_from_samples(WhisperVadParams::new(), &levelled(samples))
        {
            Ok(segments) => Some(
                segments
                    .map(|s| to_samples(s.start)..to_samples(s.end))
                    .collect(),
            ),
            Err(error) => {
                tracing::warn!(%error, "speech detection failed on a window");
                None
            }
        }
    }
}

/// `samples` with what is quiet made louder, by a gain that follows the recording from second to
/// second. What is loud enough stays as it is.
#[allow(
    clippy::cast_precision_loss,
    reason = "a window is a few million samples at most"
)]
fn levelled(samples: &[f32]) -> Vec<f32> {
    let loudness = |part: &[f32]| {
        let power = part.iter().map(|s| s * s).sum::<f32>() / part.len() as f32;
        power.sqrt()
    };
    let loudest: Vec<f32> = samples
        .chunks(SAMPLE_RATE)
        .map(|second| {
            second
                .chunks(SAMPLE_RATE / 20)
                .map(loudness)
                .fold(0.0, f32::max)
        })
        .collect();
    let gains: Vec<f32> = (0..loudest.len())
        .map(|second| {
            let around = second.saturating_sub(AROUND)..(second + AROUND + 1).min(loudest.len());
            let level = loudest[around].iter().copied().fold(0.0, f32::max);
            // Of nothing at all: the most, and it stays nothing.
            (LEVEL / level).clamp(1.0, MOST)
        })
        .collect();
    samples
        .iter()
        .enumerate()
        .map(|(at, sample)| {
            // From the middle of a second to the middle of the next, the gain goes from one's to
            // the other's.
            let from_middle = at.saturating_sub(SAMPLE_RATE / 2);
            let (second, along) = (from_middle / SAMPLE_RATE, from_middle % SAMPLE_RATE);
            let (gain, next) = (gains[second], gains[(second + 1).min(gains.len() - 1)]);
            let gain = gain + (next - gain) * along as f32 / SAMPLE_RATE as f32;
            (sample * gain).clamp(-1.0, 1.0)
        })
        .collect()
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to zero and rounded; a window is a few million samples at most"
)]
fn to_samples(centiseconds: f32) -> usize {
    (centiseconds.max(0.0) * SAMPLES_PER_CENTISECOND).round() as usize
}

/// `ranges` of the speech heard in `len` samples, in order, each widened by [`MARGIN`], those that
/// then touch merged.
pub(super) fn widened(ranges: &[Range<usize>], len: usize) -> Vec<Range<usize>> {
    let mut merged: Vec<Range<usize>> = Vec::new();
    let mut sorted = ranges.to_vec();
    sorted.sort_by_key(|r| r.start);
    for range in sorted {
        // An empty or inverted range is no speech: widening it would make one.
        if range.start >= range.end {
            continue;
        }
        let start = range.start.saturating_sub(MARGIN).min(len);
        let end = range.end.saturating_add(MARGIN).min(len);
        if start >= end {
            continue;
        }
        match merged.last_mut() {
            Some(last) if start <= last.end => last.end = last.end.max(end),
            _ => merged.push(start..end),
        }
    }
    merged
}

/// A window's speech, joined, and where each part of it came from.
#[derive(Debug, PartialEq)]
pub(crate) struct Speech {
    pub samples: Vec<f32>,
    /// Each stretch: where it starts in `samples`, where in the window, and its length.
    stretches: Vec<(usize, usize, usize)>,
}

impl Speech {
    /// All of `samples`, as one stretch: for a window decoded without speech detection.
    pub fn whole(samples: &[f32]) -> Self {
        Self {
            samples: samples.to_vec(),
            stretches: vec![(0, 0, samples.len())],
        }
    }

    /// The stretches of `samples` in `ranges`, each widened by [`MARGIN`], those that then touch
    /// merged, joined with [`GAP`] of silence between them. `None` when there is no speech.
    pub fn join(samples: &[f32], ranges: &[Range<usize>]) -> Option<Self> {
        let merged = widened(ranges, samples.len());
        if merged.is_empty() {
            return None;
        }
        let mut speech = Self {
            samples: Vec::new(),
            stretches: Vec::new(),
        };
        for range in merged {
            if !speech.samples.is_empty() {
                speech.samples.resize(speech.samples.len() + GAP, 0.0);
            }
            speech
                .stretches
                .push((speech.samples.len(), range.start, range.len()));
            speech.samples.extend_from_slice(&samples[range]);
        }
        Some(speech)
    }

    /// Where a line starting at sample `joined` of the joined speech started in the window. A
    /// start in a gap between stretches counts as the start of the next one; one past the end,
    /// as the end of the last.
    pub fn original_start(&self, joined: usize) -> usize {
        self.original(joined, Gap::Next)
    }

    /// Where a line ending at sample `joined` of the joined speech ended in the window. An end
    /// in a gap between stretches counts as the end of the one before, never as the start of the
    /// next, which would stretch the line across the silence taken out between them.
    pub fn original_end(&self, joined: usize) -> usize {
        self.original(joined, Gap::Previous)
    }

    fn original(&self, joined: usize, gap: Gap) -> usize {
        let mut before = None;
        for &(at, from, len) in &self.stretches {
            if joined < at {
                return match (gap, before) {
                    (Gap::Previous, Some(end)) => end,
                    _ => from,
                };
            }
            if joined <= at + len {
                return from + (joined - at);
            }
            before = Some(from + len);
        }
        self.stretches
            .last()
            .map_or(joined, |&(_, from, len)| from + len)
    }

    /// [`Self::original_start`] for whisper.cpp's centiseconds, in milliseconds.
    pub fn original_start_ms(&self, centiseconds: i64) -> u64 {
        to_ms(self.original_start(from_centiseconds(centiseconds)))
    }

    /// [`Self::original_end`] for whisper.cpp's centiseconds, in milliseconds.
    pub fn original_end_ms(&self, centiseconds: i64) -> u64 {
        to_ms(self.original_end(from_centiseconds(centiseconds)))
    }
}

/// Which side a time in the gap between two stretches belongs to.
#[derive(Clone, Copy)]
enum Gap {
    Next,
    Previous,
}

fn from_centiseconds(centiseconds: i64) -> usize {
    usize::try_from(centiseconds)
        .unwrap_or(0)
        .saturating_mul(SAMPLE_RATE / 100)
}

fn to_ms(sample: usize) -> u64 {
    (sample as u64).saturating_mul(1000) / SAMPLE_RATE as u64
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::single_range_in_vec_init
)]
mod tests {
    use super::*;

    const SECOND: usize = SAMPLE_RATE;

    /// A tone of `seconds`, as loud as `peak`.
    fn tone(seconds: usize, peak: f32) -> Vec<f32> {
        (0..seconds * SECOND)
            .map(|i| peak * (i as f32 * 0.3).sin())
            .collect()
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |peak, s| peak.max(s.abs()))
    }

    #[test]
    fn a_quiet_passage_is_made_louder_and_an_ordinary_one_left_as_it_is() {
        // An ordinary voice, then one a hundred times quieter, then hardly anything.
        let samples = [tone(10, 0.3), tone(10, 0.003), tone(10, 0.000_1)].concat();
        let louder = levelled(&samples);
        assert_eq!(louder.len(), samples.len());
        assert_eq!(louder[..11 * SECOND], samples[..11 * SECOND]);
        // As loud as an ordinary voice, reached little by little.
        let quiet = &louder[13 * SECOND..18 * SECOND];
        assert!(
            (peak(quiet) - LEVEL * 2f32.sqrt()).abs() < 0.002,
            "{}",
            peak(quiet)
        );
        let step = |at: usize| peak(&louder[at..at + SECOND / 10]) / peak(quiet);
        assert!(step(11 * SECOND) < 0.03);
        assert!((0.5..0.7).contains(&step(12 * SECOND)));
        // Never more than the most.
        assert!((peak(&louder[25 * SECOND..]) - 0.01).abs() < 0.000_1);

        assert_eq!(levelled(&[0.0; 100]), [0.0; 100]);
        assert!(levelled(&[]).is_empty());
        // What is already as loud as it may be is never cut.
        assert_eq!(levelled(&tone(1, 1.0)), tone(1, 1.0));
    }

    #[test]
    fn speech_is_joined_with_short_pauses_and_times_map_back() {
        // Ten seconds; speech from 1 to 2 s and from 6 to 7 s.
        let samples: Vec<f32> = (0..10 * SECOND).map(|i| i as f32).collect();
        let speech = Speech::join(&samples, &[6 * SECOND..7 * SECOND, SECOND..2 * SECOND]).unwrap();
        let first = SECOND - MARGIN..2 * SECOND + MARGIN;
        let second = 6 * SECOND - MARGIN..7 * SECOND + MARGIN;
        assert_eq!(speech.samples.len(), first.len() + GAP + second.len());
        assert_eq!(speech.samples[0], first.start as f32);
        // The first sample of the second stretch, after the pause, is 6 s less the margin.
        let at = first.len() + GAP;
        assert_eq!(speech.samples[at], second.start as f32);
        assert_eq!(speech.original_start(0), first.start);
        assert_eq!(speech.original_start(at + 10), second.start + 10);
        assert_eq!(speech.original_end(at + 10), second.start + 10);
        // A start in the pause: the start of what follows. Past the end: the end of the last.
        assert_eq!(speech.original_start(first.len() + 1), second.start);
        assert_eq!(speech.original_start(usize::MAX / 2), second.end);
        assert_eq!(speech.original_end(usize::MAX / 2), second.end);
        // whisper.cpp's centiseconds: one second into the joined speech.
        assert_eq!(speech.original_start_ms(100), 1_800);
        assert_eq!(speech.original_end_ms(100), 1_800);
    }

    #[test]
    fn an_end_in_a_pause_is_the_end_of_the_stretch_before() {
        // Two minutes; speech from 1 to 2 s and from 110 to 111 s.
        let samples = vec![0.0; 120 * SECOND];
        let speech =
            Speech::join(&samples, &[SECOND..2 * SECOND, 110 * SECOND..111 * SECOND]).unwrap();
        let first = SECOND - MARGIN..2 * SECOND + MARGIN;
        let second = 110 * SECOND - MARGIN..111 * SECOND + MARGIN;
        // A line overhanging the first stretch by 10 ms ends where that stretch ends, not 108 s
        // later where the next begins.
        let overhang = first.len() + SECOND / 100;
        assert_eq!(speech.original_end(overhang), first.end);
        assert_eq!(speech.original_start(overhang), second.start);
        // At the stretch's very end, and at the next one's very start, both agree.
        assert_eq!(speech.original_end(first.len()), first.end);
        assert_eq!(speech.original_end(first.len() + GAP), second.start);
        // In centiseconds: the first stretch is 1.4 s long; 1.45 s ends at 2.2 s, not 109.8 s.
        assert_eq!(speech.original_end_ms(145), 2_200);
        assert_eq!(speech.original_start_ms(145), 109_800);
    }

    #[test]
    fn empty_or_inverted_ranges_are_not_speech() {
        let samples = vec![0.0; 10 * SECOND];
        // Not written as literals: Clippy refuses a range it can see is empty.
        let (one, two, three) = (SECOND, 2 * SECOND, 3 * SECOND);
        assert_eq!(Speech::join(&samples, &[one..one, three..two]), None);
        // A range ending near usize::MAX does not overflow when widened.
        let edge = Speech::join(&samples, &[9 * SECOND..usize::MAX]).unwrap();
        assert_eq!(edge.samples.len(), SECOND + MARGIN);
    }

    #[test]
    fn stretches_that_touch_are_merged_and_silence_has_no_speech() {
        let samples = vec![0.0; 10 * SECOND];
        let close = Speech::join(
            &samples,
            &[SECOND..2 * SECOND, 2 * SECOND + 100..3 * SECOND],
        )
        .unwrap();
        assert_eq!(close.stretches.len(), 1);
        assert_eq!(Speech::join(&samples, &[]), None);
        // Within the window whatever whisper.cpp reports.
        let edge = Speech::join(&samples, &[9 * SECOND..12 * SECOND]).unwrap();
        assert_eq!(edge.samples.len(), SECOND + MARGIN);
    }

    /// The voice-activity model opened from a folder whose name has an accent, when the model
    /// is at hand: `WHISPER_VAD_MODEL` names `ggml-silero-v5.1.2.bin`. A test program has no
    /// UTF-8 code page manifest, unlike the app, so on Windows this shows that whisper.cpp needs
    /// none: it turns the UTF-8 path into wide characters itself.
    #[test]
    fn smoke_vad_opens_from_an_accented_folder() {
        let Ok(model) = std::env::var("WHISPER_VAD_MODEL") else {
            return;
        };
        let dir = tempfile::Builder::new()
            .prefix("kalamu-é-test")
            .tempdir()
            .unwrap();
        std::fs::copy(&model, dir.path().join(crate::models::VAD.file)).unwrap();
        let models =
            crate::models::ModelManager::new(dir.path().to_owned(), &crate::models::WHISPER);
        let path = models.vad_path().expect("an accented folder is readable");
        assert!(!path.is_ascii(), "{path}");
        let mut vad = Vad::load(&path).expect("whisper.cpp opens the accented path");
        assert_eq!(vad.speech(&vec![0.0; 2 * SECOND]), Some(Vec::new()));
    }

    #[test]
    fn a_window_decoded_whole_maps_to_itself() {
        let speech = Speech::whole(&[0.0; 32_000]);
        assert_eq!(speech.original_start(16_000), 16_000);
        assert_eq!(speech.original_end(16_000), 16_000);
        assert_eq!(speech.original_start_ms(150), 1_500);
        assert_eq!(speech.original_end_ms(150), 1_500);
    }
}
