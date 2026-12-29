//! A recording as the passages of talk in it, for a model that hears a few phrases together, with
//! the silences between them, better than it hears them one by one or with their silences taken out.
//! A passage is as long as the model takes well, and ends where nobody speaks for longest.

use std::ops::Range;

use kalamu_core::{ProviderError, StopSignal};

use super::SAMPLE_RATE;
use super::audio::windows;
use super::vad::{Vad, widened};

/// A silence as long as this is left out: a passage ends before it, and another begins after.
const PAUSE: usize = 3 * SAMPLE_RATE;
/// The silence kept before the first voice of a passage and after its last.
const AROUND: usize = SAMPLE_RATE;
/// What the voice-activity model looks through at once: little enough to stop soon when asked.
const LOOK: usize = 30 * SAMPLE_RATE;

/// Where the talk in `samples` is, in passages of about `longest` at most (a quarter more for a
/// voice that never pauses): what `vad` hears, when it is given, else everything. Asked to stop, it
/// does so before it looks further.
pub(super) fn talk(
    samples: &[f32],
    longest: usize,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
) -> Result<Vec<Range<usize>>, ProviderError> {
    let mut heard = Vec::new();
    for (start, end) in windows(samples, LOOK) {
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        match vad
            .as_deref_mut()
            .map(|vad| vad.speech(&samples[start..end]))
        {
            Some(Some(ranges)) => {
                heard.extend(ranges.iter().map(|r| start + r.start..start + r.end));
            }
            // Not looked at, or the detection failed: nothing said may be lost.
            _ => heard.push(start..end),
        }
    }
    Ok(passages(samples, &widened(&heard, samples.len()), longest))
}

/// The passages `voices` make, in order, each with the silence around it.
fn passages(samples: &[f32], voices: &[Range<usize>], longest: usize) -> Vec<Range<usize>> {
    let mut passages: Vec<Range<usize>> = Vec::new();
    let mut left = voices;
    while !left.is_empty() {
        let (passage, after) = left.split_at(fitting(left, longest));
        left = after;
        if let (Some(first), Some(last)) = (passage.first(), passage.last()) {
            passages.push(first.start..last.end);
        }
    }
    let mut around = Vec::new();
    for (i, passage) in passages.iter().enumerate() {
        // Up to the middle of the silence that parts it from the next, so that nothing is heard twice.
        let from = match i.checked_sub(1).and_then(|before| passages.get(before)) {
            Some(before) => usize::midpoint(before.end, passage.start),
            None => 0,
        };
        let to = match passages.get(i + 1) {
            Some(after) => usize::midpoint(passage.end, after.start),
            None => samples.len(),
        };
        let start = passage.start.saturating_sub(AROUND).max(from);
        let end = passage.end.saturating_add(AROUND).min(to);
        // One voice longer than a passage, without a silence, is cut where it is lowest.
        let cuts = windows(&samples[start..end], longest).into_iter();
        around.extend(cuts.map(|(from, to)| start + from..start + to));
    }
    around
}

/// How many of `voices` the next passage holds: those before a long pause that fit in `longest`,
/// and when more talk follows them at once, those before the longest silence of its second half.
fn fitting(voices: &[Range<usize>], longest: usize) -> usize {
    let silence = |after: usize| voices[after].start - voices[after - 1].end;
    let until = |count: usize| voices[count - 1].end - voices[0].start;
    let fit = (1..voices.len())
        .take_while(|&next| silence(next) < PAUSE && until(next + 1) <= longest)
        .count()
        + 1;
    if fit == voices.len() || silence(fit) >= PAUSE {
        return fit;
    }
    (1..=fit)
        .filter(|&count| until(count) >= longest / 2)
        .max_by_key(|&count| silence(count))
        .unwrap_or(fit)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const SECOND: usize = SAMPLE_RATE;

    /// `parts`, in tenths of a second.
    fn at(parts: &[(usize, usize)]) -> Vec<Range<usize>> {
        let tenth = SECOND / 10;
        parts.iter().map(|&(a, b)| a * tenth..b * tenth).collect()
    }

    #[test]
    fn a_passage_keeps_its_silences_and_leaves_out_a_long_one() {
        let samples = vec![0.0; 60 * SECOND];
        // Two seconds of silence are kept, three are not, but for one on each side.
        let voices = at(&[(20, 40), (60, 80), (110, 130), (135, 150)]);
        assert_eq!(
            passages(&samples, &voices, 20 * SECOND),
            at(&[(10, 90), (100, 160)])
        );
        assert!(passages(&samples, &[], 20 * SECOND).is_empty());
        // At the edges of the recording, and with less than two seconds between two passages.
        let voices = at(&[(5, 150), (166, 250), (400, 599)]);
        assert_eq!(
            passages(&samples, &voices, 20 * SECOND),
            at(&[(0, 158), (158, 260), (390, 600)])
        );
    }

    #[test]
    fn a_passage_ends_at_the_longest_silence_of_its_second_half() {
        // Of the silences at 3, 11, 15 and 19 s, the first is the longest but too early.
        let voices = at(&[
            (0, 30),
            (40, 110),
            (112, 150),
            (156, 190),
            (193, 260),
            (263, 300),
        ]);
        assert_eq!(fitting(&voices, 20 * SECOND), 3);
        assert_eq!(fitting(&voices[3..], 20 * SECOND), 3);
        // One voice longer than a passage stands alone.
        assert_eq!(fitting(&at(&[(0, 300), (302, 320)]), 20 * SECOND), 1);
    }

    #[test]
    fn a_voice_that_never_pauses_is_cut_where_it_is_lowest() {
        // Fifty seconds as loud, but for a tenth of a second at 14 s.
        let mut samples = vec![0.5; 50 * SECOND];
        samples[14 * SECOND..14 * SECOND + SECOND / 10].fill(0.0);
        let cuts = passages(&samples, &at(&[(0, 500)]), 20 * SECOND);
        assert_eq!(cuts.first().unwrap().end, 14 * SECOND + SECOND / 20);
        assert_eq!(cuts.last().unwrap().end, samples.len());
        for (before, after) in cuts.iter().zip(&cuts[1..]) {
            assert_eq!(before.end, after.start);
        }
        assert!(cuts.iter().all(|cut| cut.len() <= 25 * SECOND));
    }

    #[test]
    fn without_a_detection_all_is_talk_and_a_stop_ends_the_look() {
        let samples = vec![0.1; 70 * SECOND];
        let heard = talk(&samples, 20 * SECOND, None, &StopSignal::default()).unwrap();
        assert_eq!(heard.first().unwrap().start, 0);
        assert_eq!(heard.last().unwrap().end, samples.len());
        assert_eq!(heard.iter().map(Range::len).sum::<usize>(), samples.len());

        let stop = StopSignal::default();
        stop.stop();
        assert!(matches!(
            talk(&samples, 20 * SECOND, None, &stop),
            Err(ProviderError::Interrupted)
        ));
    }
}
