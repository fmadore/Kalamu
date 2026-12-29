//! The steps of one window that both speech engines take around their own decoding: the speech
//! found in it, padded to what a model reads, the lines it gave placed back in the recording,
//! and the note the job's preview shows.

use kalamu_core::Segment;

use crate::speech_protocol::RawSegment;

use super::SAMPLE_RATE;
use super::text::strip_replacement;
use super::vad::{Speech, Vad};

/// The speech of `window` to decode: only what `vad` heard, when it is given and detection
/// worked, else the whole window; `None` when it heard no speech, and there is nothing to decode.
pub(crate) fn speech_in(window: &[f32], vad: Option<&mut Vad>) -> Option<Speech> {
    match vad.map(|vad| vad.speech(window)) {
        Some(Some(ranges)) => Speech::join(window, &ranges),
        _ => Some(Speech::whole(window)),
    }
}

/// The speech's samples, made at least a second long: both models need that much audio.
/// Padding affects inference, not timestamps.
pub(crate) fn padded(speech: &Speech) -> Vec<f32> {
    let mut audio = speech.samples.clone();
    audio.resize(audio.len().max(SAMPLE_RATE), 0.0);
    audio
}

/// Appends to `segments` the `lines` decoded from `speech`, of the window starting at sample
/// `start`, with their times in the recording: without the replacement characters a token cut
/// inside a character leaves, and only those with text that `keep` accepts.
pub(crate) fn push_lines(
    segments: &mut Vec<Segment>,
    lines: Vec<RawSegment>,
    start: usize,
    speech: &Speech,
    mut keep: impl FnMut(&RawSegment, &str) -> bool,
) {
    let offset_ms = (start * 1000 / SAMPLE_RATE) as u64;
    for line in lines {
        let cleaned = strip_replacement(&line.text);
        let text = cleaned.trim();
        if text.is_empty() || !keep(&line, text) {
            continue;
        }
        // A line wholly inside a pause starts after the stretch before it ends: it is kept as an
        // instant rather than given an end before its start.
        let start_ms = offset_ms + speech.original_start_ms(line.start_cs);
        let end_ms = (offset_ms + speech.original_end_ms(line.end_cs)).max(start_ms);
        segments.push(Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.to_owned(),
            cue: None,
        });
    }
}

/// Tells the job's preview that window `index` of `total` is done, with the last line so far,
/// when the piece has more than one window.
pub(crate) fn preview(
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    index: usize,
    total: usize,
    segments: &[Segment],
) {
    if let Some(report) = on_preview
        && total > 1
    {
        let tail = segments.last().map(|s| s.text.as_str()).unwrap_or_default();
        let note = if tail.is_empty() {
            format!("[{}/{total}]", index + 1)
        } else {
            format!("[{}/{total}] {tail}", index + 1)
        };
        report(note);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    fn raw(text: &str, start_cs: i64, end_cs: i64) -> RawSegment {
        RawSegment {
            text: text.into(),
            start_cs,
            end_cs,
            no_speech: 0.0,
            mean_logprob: 0.0,
        }
    }

    #[test]
    fn a_window_without_detection_is_decoded_whole_and_padded_to_a_second() {
        let window = vec![0.1; SAMPLE_RATE / 2];
        let speech = speech_in(&window, None).unwrap();
        assert_eq!(speech.samples, window);
        let audio = padded(&speech);
        assert_eq!(audio.len(), SAMPLE_RATE);
        assert_eq!(audio[SAMPLE_RATE - 1], 0.0);
    }

    #[test]
    fn lines_are_placed_in_the_recording_cleaned_and_filtered() {
        let speech = Speech::whole(&vec![0.0; 10 * SAMPLE_RATE]);
        let mut segments = Vec::new();
        let lines = vec![
            raw(" Bonjour\u{FFFD}. ", 100, 250),
            raw("   ", 250, 300),
            raw("Merci.", 300, 400),
        ];
        // The window starts two minutes in.
        push_lines(
            &mut segments,
            lines,
            120 * SAMPLE_RATE,
            &speech,
            |_, text| text != "Merci.",
        );
        assert_eq!(
            segments,
            [Segment {
                start_ms: 121_000,
                end_ms: 122_500,
                speaker: None,
                text: "Bonjour.".into(),
                cue: None,
            }]
        );
    }

    #[test]
    fn a_line_ending_in_a_pause_does_not_span_the_silence_taken_out() {
        // Speech from 1 to 2 s and from 100 to 101 s of a two-minute window: joined, the first
        // stretch (widened by 0.2 s each side) runs from 0 to 1.4 s, then 0.1 s of pause.
        let window = vec![0.0; 120 * SAMPLE_RATE];
        let speech = Speech::join(
            &window,
            &[
                SAMPLE_RATE..2 * SAMPLE_RATE,
                100 * SAMPLE_RATE..101 * SAMPLE_RATE,
            ],
        )
        .unwrap();
        let mut segments = Vec::new();
        // Ends at 1.45 s, in the pause; the second line lies wholly inside it.
        let lines = vec![raw("Oui.", 0, 145), raw("Non.", 142, 148)];
        push_lines(&mut segments, lines, 0, &speech, |_, _| true);
        assert_eq!(segments[0].start_ms, 800);
        assert_eq!(segments[0].end_ms, 2_200);
        assert_eq!(segments[1].start_ms, 99_800);
        assert_eq!(segments[1].end_ms, 99_800);
    }

    #[test]
    fn the_preview_numbers_windows_only_when_there_are_several() {
        let notes = Mutex::new(Vec::new());
        let report = |note: String| notes.lock().unwrap().push(note);
        let line = Segment {
            start_ms: 0,
            end_ms: 1,
            speaker: None,
            text: "Oui.".into(),
            cue: None,
        };
        preview(Some(&report), 0, 1, &[]);
        preview(Some(&report), 0, 3, &[]);
        preview(Some(&report), 1, 3, &[line]);
        assert_eq!(*notes.lock().unwrap(), ["[1/3]", "[2/3] Oui."]);
    }
}
