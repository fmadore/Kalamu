//! The pass itself: who speaks when, in windows that overlap, what each voice heard in them is
//! like, the same voices brought together across the piece, and the speaker turns decoded from
//! the votes.

use std::ops::Range;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use kalamu_core::{ProviderError, StopSignal};

use super::align::SpeakerTurn;
use super::cluster::{DEFAULT_COSINE_THRESHOLD, agglomerative, l2_normalize};
use super::fbank::FbankExtractor;
use super::network::{LOCAL_SPEAKERS, Networks};
use crate::cpu::threads;
use crate::host::lock;
use crate::onnx::Threads;
use crate::transcription::SAMPLE_RATE;

/// pyannote-segmentation-3.0 geometry at 16 kHz.
const WINDOW_SAMPLES: usize = 10 * SAMPLE_RATE; // 160_000 (10 s)
const WINDOW_SHIFT: usize = 5 * SAMPLE_RATE; // 80_000 (5 s, 50% overlap)
const RECEPTIVE_FIELD_SIZE: usize = 991;
const RECEPTIVE_FIELD_SHIFT: usize = 270;
/// The most sound heard of a voice in one window to know it by: five seconds, for predictable
/// speed on the processor.
const MAX_EMBEDDING_SAMPLES: usize = 5 * SAMPLE_RATE;
/// The least of it a voice is known by (~0.35 s).
const MIN_EMBEDDING_SAMPLES: usize = 5_600;
/// Merge gaps of the same speaker shorter than 0.5 s; drop turns shorter than 0.25 s.
const MIN_DURATION_OFF_MS: u64 = 500;
const MIN_DURATION_ON_MS: u64 = 250;

/// Which of a window's voices speak, for each of its frames.
type Speaking = Vec<[bool; LOCAL_SPEAKERS]>;

/// Who speaks when in `samples`, as cleaned turns.
pub(super) fn diarize_samples(
    networks: &Networks,
    samples: &[f32],
    expected_speakers: Option<u32>,
    stop: &StopSignal,
) -> Result<Vec<SpeakerTurn>, ProviderError> {
    let starts = windows(samples.len());
    let heard: Vec<Speaking> = each(&starts, stop, |&start, threads| {
        let sound = &samples[start..samples.len().min(start + WINDOW_SAMPLES)];
        let mut window = vec![0.0f32; WINDOW_SAMPLES];
        window[..sound.len()].copy_from_slice(sound);
        networks.who_speaks(&window, threads)
    })?;

    let voices = voices(samples.len(), &starts, &heard);
    let fbank = FbankExtractor::new();
    let alike = each(&voices, stop, |voice, threads| {
        let (frames, features) = fbank.extract(&voice.said.sound(samples));
        let mut like = networks.voice(frames, &features, threads)?;
        l2_normalize(&mut like);
        Ok(like)
    })?;

    // Across the whole piece at once, so that a speaker keeps one number from window to window.
    let numbers = agglomerative(&alike, DEFAULT_COSINE_THRESHOLD, expected_speakers);
    let Some(speakers) = numbers.iter().max().map(|last| last + 1) else {
        return Ok(Vec::new());
    };
    let mut numbered = vec![[None; LOCAL_SPEAKERS]; starts.len()];
    for (voice, &number) in voices.iter().zip(&numbers) {
        numbered[voice.window][voice.local] = Some(number);
    }

    // Each window that hears a moment votes for who speaks then.
    let mut votes = vec![0u32; (samples.len() / RECEPTIVE_FIELD_SHIFT + 1) * speakers];
    for ((&start, speaking), numbered) in starts.iter().zip(&heard).zip(&numbered) {
        let first = ((start as f64) / RECEPTIVE_FIELD_SHIFT as f64).round() as usize;
        let moments = votes.chunks_exact_mut(speakers).skip(first);
        for (moment, speaking) in moments.zip(speaking) {
            for (number, _) in numbered.iter().zip(speaking).filter(|(_, speaks)| **speaks) {
                if let Some(number) = number {
                    moment[*number] += 1;
                }
            }
        }
    }
    Ok(votes_to_turns(votes.chunks_exact(speakers)))
}

/// Where each window starts, until one reaches the end of the sound.
fn windows(samples: usize) -> Vec<usize> {
    let after_the_first = samples
        .saturating_sub(WINDOW_SAMPLES)
        .div_ceil(WINDOW_SHIFT);
    (0..=after_the_first).map(|i| i * WINDOW_SHIFT).collect()
}

/// What `work` makes of each of `items`, in their order: as many at once as leave the processor
/// room for the interface, each on a thread of its own. The first failure ends it, and so does a
/// job stopped.
fn each<T: Sync, R: Send>(
    items: &[T],
    stop: &StopSignal,
    work: impl Fn(&T, &Threads) -> Result<R, String> + Sync,
) -> Result<Vec<R>, ProviderError> {
    let logical = std::thread::available_parallelism().map_or(2, usize::from);
    let workers = usize::try_from(threads(logical)).unwrap_or(1);
    let next = AtomicUsize::new(0);
    let made: Mutex<Vec<Option<R>>> = Mutex::new(items.iter().map(|_| None).collect());
    let failure: Mutex<Option<ProviderError>> = Mutex::new(None);
    std::thread::scope(|scope| {
        for _ in 0..workers.min(items.len()) {
            scope.spawn(|| {
                let own = Threads::new(1);
                while lock(&failure).is_none() {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(at) else {
                        return;
                    };
                    let worked = if stop.is_stopped() {
                        Err(ProviderError::Interrupted)
                    } else {
                        work(item, &own).map_err(|e| {
                            ProviderError::Other(format!("Labelling the speakers failed: {e}"))
                        })
                    };
                    match worked {
                        Ok(worked) => lock(&made)[at] = Some(worked),
                        Err(e) => {
                            lock(&failure).get_or_insert(e);
                        }
                    }
                }
            });
        }
    });
    match lock(&failure).take() {
        Some(failure) => Err(failure),
        None => Ok(std::mem::take(&mut *lock(&made))
            .into_iter()
            .flatten()
            .collect()),
    }
}

/// One of the voices heard in a window, and what it says there.
struct Voice {
    window: usize,
    local: usize,
    said: Stretches,
}

/// Stretches of the sound, [`MAX_EMBEDDING_SAMPLES`] of it at most.
#[derive(Default)]
struct Stretches {
    ranges: Vec<Range<usize>>,
    samples: usize,
}

impl Stretches {
    fn add(&mut self, stretch: Range<usize>) {
        let taken = stretch.len().min(MAX_EMBEDDING_SAMPLES - self.samples);
        if taken == 0 {
            return;
        }
        self.samples += taken;
        let end = stretch.start + taken;
        match self.ranges.last_mut() {
            Some(last) if last.end == stretch.start => last.end = end,
            _ => self.ranges.push(stretch.start..end),
        }
    }

    fn enough(&self) -> bool {
        self.samples >= MIN_EMBEDDING_SAMPLES
    }

    fn sound(&self, samples: &[f32]) -> Vec<f32> {
        let mut sound = Vec::with_capacity(self.samples);
        for range in &self.ranges {
            sound.extend_from_slice(&samples[range.clone()]);
        }
        sound
    }
}

/// The voices heard long enough to be known, by what each says alone or, failing that, by all it
/// says.
fn voices(samples: usize, starts: &[usize], heard: &[Speaking]) -> Vec<Voice> {
    let mut voices = Vec::new();
    for (window, (&start, speaking)) in starts.iter().zip(heard).enumerate() {
        let frames = speaking.len();
        for local in 0..LOCAL_SPEAKERS {
            let mut alone = Stretches::default();
            let mut all = Stretches::default();
            for (frame, speaking) in speaking.iter().enumerate().filter(|(_, s)| s[local]) {
                let from = start + frame * WINDOW_SAMPLES / frames;
                let to = start + (frame + 1) * WINDOW_SAMPLES / frames;
                let stretch = from..to.min(samples);
                if speaking.iter().filter(|speaks| **speaks).count() == 1 {
                    alone.add(stretch.clone());
                }
                all.add(stretch);
            }
            if let Some(said) = [alone, all].into_iter().find(Stretches::enough) {
                voices.push(Voice {
                    window,
                    local,
                    said,
                });
            }
        }
    }
    voices
}

/// Each moment's votes for each speaker made into merged, denoised [`SpeakerTurn`]s.
fn votes_to_turns<'a>(votes: impl Iterator<Item = &'a [u32]>) -> Vec<SpeakerTurn> {
    let scale_ms = (RECEPTIVE_FIELD_SHIFT as f64 / SAMPLE_RATE as f64) * 1000.0;
    let offset_ms = (RECEPTIVE_FIELD_SIZE as f64 / SAMPLE_RATE as f64) * 500.0;

    let mut raw: Vec<SpeakerTurn> = Vec::new();
    let mut current: Option<(usize, usize, usize)> = None;
    for (gf, frame_votes) in votes.enumerate() {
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
    use super::*;

    #[test]
    fn windows_overlap_by_half_until_one_reaches_the_end() {
        assert_eq!(windows(1), [0]);
        assert_eq!(windows(WINDOW_SAMPLES), [0]);
        assert_eq!(windows(WINDOW_SAMPLES + 1), [0, WINDOW_SHIFT]);
        assert_eq!(windows(WINDOW_SAMPLES + WINDOW_SHIFT), [0, WINDOW_SHIFT]);
        let last = windows(1_200 * SAMPLE_RATE).pop();
        assert_eq!(last, Some(1_190 * SAMPLE_RATE));
    }

    #[test]
    fn what_is_done_at_once_comes_back_in_order() {
        let items: Vec<usize> = (0..200).collect();
        let doubled = each(&items, &StopSignal::default(), |i, _| Ok(i * 2)).unwrap();
        assert!(doubled.iter().enumerate().all(|(i, d)| *d == i * 2));
        assert_eq!(doubled.len(), items.len());
        let nothing = each(&[], &StopSignal::default(), |(): &(), _| Ok(()));
        assert_eq!(nothing, Ok(Vec::new()));
    }

    #[test]
    fn a_failure_or_a_stop_ends_it() {
        let items: Vec<usize> = (0..200).collect();
        let failed = each(&items, &StopSignal::default(), |i, _| match i {
            7 => Err("no".to_string()),
            _ => Ok(()),
        });
        let said = "Labelling the speakers failed: no".to_string();
        assert_eq!(failed, Err(ProviderError::Other(said)));

        let stop = StopSignal::default();
        let stopped = each(&items, &stop, |i, _| {
            if *i == 7 {
                stop.stop();
            }
            Ok(())
        });
        assert_eq!(stopped, Err(ProviderError::Interrupted));
    }

    /// Ten frames of a second: the first voice speaks alone for two of them, the second never
    /// does, and the third is heard too briefly past the end of the sound.
    #[test]
    fn a_voice_is_known_by_what_it_says_alone_or_else_by_all_it_says() {
        let mut speaking = vec![[false; LOCAL_SPEAKERS]; 10];
        for (frame, voice) in [(0, 0), (1, 0), (3, 0), (3, 1), (5, 0), (5, 1), (9, 2)] {
            speaking[frame][voice] = true;
        }
        let second = SAMPLE_RATE;
        let known = voices(9 * second + 100, &[0], &[speaking]);
        let seconds = |r: &Range<usize>| (r.start / second, r.end / second);
        let said: Vec<_> = known
            .iter()
            .map(|voice| (voice.local, voice.said.ranges.iter().map(seconds).collect()))
            .collect();
        assert_eq!(said, [(0, vec![(0, 2)]), (1, vec![(3, 4), (5, 6)])]);
        let sound: Vec<f32> = (0..9 * second + 100).map(|i| i as f32).collect();
        let heard = known[1].said.sound(&sound);
        assert_eq!(heard.len(), 2 * second);
        assert_eq!(heard[second] as usize, 5 * second);
    }

    #[test]
    fn five_seconds_of_a_voice_are_enough() {
        let mut said = Stretches::default();
        said.add(0..3 * SAMPLE_RATE);
        said.add(3 * SAMPLE_RATE..9 * SAMPLE_RATE);
        said.add(20 * SAMPLE_RATE..30 * SAMPLE_RATE);
        let taken = 0..MAX_EMBEDDING_SAMPLES;
        assert_eq!(said.ranges, [taken]);
    }

    /// A speaker's short silence is no end of turn, and a tenth of a second is no turn.
    #[test]
    fn a_short_gap_is_closed_and_a_blip_dropped() {
        let moment = |ms: usize| ms * SAMPLE_RATE / 1_000 / RECEPTIVE_FIELD_SHIFT;
        let mut votes = vec![[0u32; 2]; moment(10_000)];
        for (from, to, speaker) in [(0, 2_000, 0), (2_300, 4_000, 0), (6_000, 6_100, 1)] {
            for moment in &mut votes[moment(from)..moment(to)] {
                moment[speaker] = 2;
            }
        }
        // As many votes for each: the first speaker.
        votes[moment(3_000)] = [1, 1];
        let turns = votes_to_turns(votes.iter().map(|moment| &moment[..]));
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].speaker, 0);
        assert!(turns[0].start_ms < 50 && (3_950..4_050).contains(&turns[0].end_ms));
    }
}
