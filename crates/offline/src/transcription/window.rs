//! The steps of one window that the speech engines take around their own decoding: the speech
//! found in it, padded to what a model reads, the lines it gave placed back in the recording,
//! and the note the job's preview shows; and all of them in turn, for an engine whose windows ask
//! nothing more ([`by_windows`]) or that hears one passage of talk at a time ([`by_talk`]).

use kalamu_core::timed::append;
use kalamu_core::{ProviderError, Segment, StopSignal};

use crate::speech_protocol::RawSegment;

use super::audio::windows;
use super::talk::talk;
use super::text::strip_replacement;
use super::vad::{Speech, Vad};
use super::{LINE_CHARS, SAMPLE_RATE};

/// The lines of `samples`, about `window` of them at a time: the speech of each window, heard by
/// `vad` when it is given and made long enough for a model, through `decode`, whose lines keep the
/// text it gave them. A window without speech is not decoded, so that no model invents text over
/// it. Asked to stop, it does so before the next window.
pub(crate) fn by_windows(
    samples: &[f32],
    window: usize,
    mut vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    decode: impl FnMut(&[f32]) -> Result<Vec<RawSegment>, ProviderError>,
) -> Result<Vec<Segment>, ProviderError> {
    let windows = windows(samples, window)
        .into_iter()
        .map(|(start, end)| (start, speech_in(&samples[start..end], vad.as_deref_mut())));
    in_turn(windows, stop, on_preview, decode)
}

/// As [`by_windows`], one passage of talk at a time, about `longest` samples at most, with its
/// silences as they are ([`talk`]).
pub(crate) fn by_talk(
    samples: &[f32],
    longest: usize,
    vad: Option<&mut Vad>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    decode: impl FnMut(&[f32]) -> Result<Vec<RawSegment>, ProviderError>,
) -> Result<Vec<Segment>, ProviderError> {
    let passages = talk(samples, longest, vad, stop)?
        .into_iter()
        .map(|talk| (talk.start, Some(Speech::whole(&samples[talk]))));
    in_turn(passages, stop, on_preview, decode)
}

/// The lines of each of `pieces`, given by where it starts and the speech in it, if any.
fn in_turn(
    pieces: impl ExactSizeIterator<Item = (usize, Option<Speech>)>,
    stop: &StopSignal,
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    mut decode: impl FnMut(&[f32]) -> Result<Vec<RawSegment>, ProviderError>,
) -> Result<Vec<Segment>, ProviderError> {
    let mut segments = Vec::new();
    let total = pieces.len();
    let mut pieces = pieces.enumerate();
    loop {
        // Before the next is looked at for speech.
        if stop.is_stopped() {
            return Err(ProviderError::Interrupted);
        }
        let Some((index, (start, speech))) = pieces.next() else {
            return Ok(segments);
        };
        let Some(speech) = speech else {
            continue;
        };
        let lines = decode(&padded(&speech))?;
        segments.extend(lines.into_iter().map(|mut line| {
            let text = std::mem::take(&mut line.text);
            placed(&line, text, start, &speech)
        }));
        preview(on_preview, index, total, &segments);
    }
}

/// The speech of `window` to decode: only what `vad` heard, when it is given and detection
/// worked, else the whole window; `None` when it heard no speech, and there is nothing to decode.
pub(crate) fn speech_in(window: &[f32], vad: Option<&mut Vad>) -> Option<Speech> {
    match vad.map(|vad| vad.speech(window)) {
        Some(Some(ranges)) => Speech::join(window, &ranges),
        _ => Some(Speech::whole(window)),
    }
}

/// The speech's samples, made at least a second long: the models need that much audio.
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
    for line in lines {
        let cleaned = strip_replacement(&line.text);
        let text = cleaned.trim();
        if !text.is_empty() && keep(&line, text) {
            segments.push(placed(&line, text.to_owned(), start, speech));
        }
    }
}

/// `line` with `text`, at its times in the recording: decoded from `speech`, of the window starting
/// at sample `start`.
fn placed(line: &RawSegment, text: String, start: usize, speech: &Speech) -> Segment {
    let offset_ms = (start * 1000 / SAMPLE_RATE) as u64;
    // A line wholly inside a pause starts after the stretch before it ends: it is kept as an
    // instant rather than given an end before its start.
    let start_ms = offset_ms + speech.original_start_ms(line.start_cs);
    let end_ms = (offset_ms + speech.original_end_ms(line.end_cs)).max(start_ms);
    Segment {
        start_ms,
        end_ms,
        speaker: None,
        text,
        cue: None,
    }
}

/// Tells the job's preview that window `index` of `total` is done, with the last words so far (as
/// many of the last lines as make one), when the piece has more than one window.
pub(crate) fn preview(
    on_preview: Option<&(dyn Fn(String) + Send + Sync)>,
    index: usize,
    total: usize,
    segments: &[Segment],
) {
    if let Some(report) = on_preview
        && total > 1
    {
        let mut length = 0;
        let last = segments.iter().rev().take_while(|line| {
            let first = length == 0;
            length += line.text.chars().count() + 1;
            first || length <= LINE_CHARS
        });
        let from = segments.len() - last.count();
        let mut tail = String::new();
        for line in &segments[from..] {
            append(&mut tail, &line.text);
        }
        let tail = tail.trim();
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
        preview(Some(&report), 1, 3, std::slice::from_ref(&line));
        // Short lines are shown together, a long one alone.
        let long = Segment {
            text: "e".repeat(90),
            ..line.clone()
        };
        preview(Some(&report), 2, 3, &[long, line.clone(), line]);
        assert_eq!(
            *notes.lock().unwrap(),
            ["[1/3]", "[2/3] Oui.", "[3/3] Oui. Oui."]
        );
    }
}
