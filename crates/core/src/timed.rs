//! A transcript's timed lines: read from the `[hh:mm:ss]` markers a model writes into its text,
//! joined where two parts of a recording overlap, and as the researcher's correction leaves them
//! (`left`); and where they say nothing for a long while (`wordless`). A shared reading of stored
//! results, used by the review, the search and the exports. And a speech model's lines joined into
//! the turns of each voice (`turns`), as every engine and provider keeps them.

mod laid;
mod left;
mod turns;
mod wordless;

pub use left::{TimesLost, as_left, lines_left};
pub use turns::{MAX_PAUSE_MS, MAX_TURN_MS, join_turns};
pub use wordless::{WORDLESS_MS, Wordless, wordless, wordless_for};

use crate::Segment;

/// The timed lines of one piece whose model wrote `[hh:mm:ss]` markers into its text, each
/// ending where the next begins, for the review.
pub fn timed_lines(text: &str) -> Vec<Segment> {
    let mut out = segments_from_text(text, 0);
    close_ends(&mut out);
    out
}

/// A silence this long, in a recording whose transcript has no full stop, ends what was said.
pub const PAUSE_MS: u64 = 1_000;

/// Closes each segment at the next one's start when the model gave no end. A subtitle a file
/// gave keeps the times written there, none too short.
pub fn close_ends(segments: &mut [Segment]) {
    for i in 0..segments.len() {
        if segments[i].cue.is_none() && segments[i].end_ms <= segments[i].start_ms {
            let next = segments.get(i + 1).map(|s| s.start_ms);
            segments[i].end_ms = next
                .filter(|&n| n > segments[i].start_ms)
                .unwrap_or(segments[i].start_ms + 4_000);
        }
    }
}

/// The mark that opens a visual note in a transcript of a video: what is seen rather than said
/// (text on screen, a slide, a change of scene), written by the model on a timed line of its own,
/// as `[00:01:23] [Visual: a slide titled "Les écoles coloniales"]`. Left in English as the
/// other marks a prompt asks for are, so the exports find it whatever the transcript's language.
pub const VISUAL_NOTE: &str = "[Visual:";

/// Whether a timed line is a visual note rather than speech: its text, the time and any
/// speaker's label taken off, is one note in its brackets. A note written inside a speaker's
/// words is part of them.
pub fn is_visual_note(text: &str) -> bool {
    let text = text.trim();
    text.len() > VISUAL_NOTE.len()
        && text
            .get(..VISUAL_NOTE.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(VISUAL_NOTE))
        && text.ends_with(']')
}

/// The spoken lines of a timeline, its visual notes left out, each closed where the next spoken
/// line begins: what subtitles show, since the viewer sees the picture for themselves. A line
/// that was a file's subtitle stays, whatever it says.
pub fn spoken(segments: &[Segment]) -> Vec<Segment> {
    let mut out: Vec<Segment> = segments
        .iter()
        .filter(|s| s.cue.is_some() || !is_visual_note(&s.text))
        .cloned()
        .collect();
    close_ends(&mut out);
    out
}

/// Reads lines like `[00:01:05] Speaker 2: text`. Lines without a timestamp continue the
/// previous segment, and those before the first one are said from the start: no word is left
/// out. A text with no timestamp has no segments. Times are shifted by `offset_ms`.
pub fn segments_from_text(text: &str, offset_ms: u64) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::new();
    let mut timed = false;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let stamp = parse_stamp(line);
        timed |= stamp.is_some();
        match (stamp, out.last_mut()) {
            (None, Some(last)) => {
                last.text.push(' ');
                last.text.push_str(line);
            }
            (stamp, _) => {
                let (ms, rest) = stamp.unwrap_or((0, line));
                let (speaker, body) = split_speaker(rest);
                out.push(Segment {
                    start_ms: offset_ms + ms,
                    end_ms: 0,
                    speaker,
                    text: body.to_string(),
                    cue: None,
                });
            }
        }
    }
    if !timed {
        out.clear();
    }
    out
}

pub(crate) fn parse_stamp(line: &str) -> Option<(u64, &str)> {
    let rest = line.strip_prefix('[')?;
    let (stamp, rest) = rest.split_once(']')?;
    let parts: Vec<u64> = stamp
        .split(':')
        .map(|p| p.trim().parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let secs = match parts.as_slice() {
        [h, m, s] => h * 3600 + m * 60 + s,
        [m, s] => m * 60 + s,
        _ => return None,
    };
    Some((secs * 1000, rest.trim_start()))
}

fn split_speaker(rest: &str) -> (Option<String>, &str) {
    if let Some((label, body)) = rest.split_once(':') {
        let label = label.trim();
        if crate::speakers::looks_like_label(label) {
            return (Some(label.to_string()), body.trim_start());
        }
    }
    (None, rest)
}

/// Whether `text` ends with a sentence: a full stop or another such mark, whatever quotation mark
/// or bracket closes after it.
pub fn ends_sentence(text: &str) -> bool {
    text.trim_end_matches(|c: char| "\"'»”’)]」』】》".contains(c) || c.is_whitespace())
        .ends_with(['.', '?', '!', '…', '。', '？', '！', '؟', '।', '።', '፧'])
}

/// Adds `next` to `text`, a space between them unless one of the two has it already, or both are of
/// a script written without: its letters, or its full-width marks (`，`, `？`), which hold theirs.
pub fn append(text: &mut String, next: &str) {
    let close =
        |c: char| unspaced(c) || (('\u{FF01}'..='\u{FF65}').contains(&c) && !c.is_alphanumeric());
    let apart = match (text.chars().next_back(), next.chars().next()) {
        (Some(last), Some(first)) => {
            !last.is_whitespace() && !first.is_whitespace() && !(close(last) && close(first))
        }
        _ => false,
    };
    if apart {
        text.push(' ');
    }
    text.push_str(next);
}

/// Scripts written without spaces between words, where the only boundaries to compare on are
/// characters: Chinese, Japanese, Thai, Lao, Khmer, Myanmar and Tibetan. Korean uses spaces.
pub fn unspaced(c: char) -> bool {
    matches!(c,
        '\u{0E00}'..='\u{0EFF}' // Thai, Lao
        | '\u{0F00}'..='\u{0FFF}' // Tibetan
        | '\u{1000}'..='\u{109F}' // Myanmar
        | '\u{1780}'..='\u{17FF}' // Khmer
        | '\u{3000}'..='\u{30FF}' // CJK punctuation, Hiragana, Katakana
        | '\u{3100}'..='\u{312F}' // Bopomofo
        | '\u{31F0}'..='\u{31FF}' // Katakana extensions
        | '\u{3400}'..='\u{4DBF}' // CJK extension A
        | '\u{4E00}'..='\u{9FFF}' // CJK unified ideographs
        | '\u{F900}'..='\u{FAFF}' // CJK compatibility ideographs
        | '\u{FF66}'..='\u{FF9F}' // Half-width Katakana
        | '\u{20000}'..='\u{2FA1F}' // CJK extensions B onwards
    )
}

/// A word as compared across a piece overlap: case-folded, punctuation dropped, so `"We,"` at
/// the start of one piece matches `"we"` at the end of the previous one.
fn normalise(word: &str) -> String {
    word.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Remove from the start of `current` what `previous` already ended with. Only reconciles an
/// actual time overlap; a repeated phrase later in a recording is kept. Ported from Live
/// Translation's `whisper/reconcile.rs`.
pub fn trim_overlap<'a>(previous: &str, current: &'a str, overlaps: bool) -> &'a str {
    if !overlaps {
        return current;
    }
    // On the first letter: an opening "「" or "…" says nothing about the script.
    if current
        .chars()
        .find(|c| c.is_alphanumeric())
        .is_some_and(unspaced)
    {
        trim_characters(previous, current)
    } else {
        trim_words(previous, current)
    }
}

fn trim_words<'a>(previous: &str, current: &'a str) -> &'a str {
    let before: Vec<String> = previous
        .split_whitespace()
        .map(normalise)
        .filter(|w| !w.is_empty())
        .collect();
    // Each comparable word of `current` with the byte offset just past it; pure punctuation
    // ("—", "…") has nothing to compare and is skipped.
    let mut words = Vec::new();
    let mut rest = current;
    while let Some(start) = rest.find(|c: char| !c.is_whitespace()) {
        let word_len = rest[start..]
            .find(char::is_whitespace)
            .unwrap_or(rest.len() - start);
        let end = start + word_len;
        let word = normalise(&rest[start..end]);
        let offset = current.len() - rest.len() + end;
        if !word.is_empty() {
            words.push((word, offset));
        }
        rest = &rest[end..];
    }
    // Longest match first: with "yes yes" on both sides a one-word match would leave a "yes".
    for k in (1..=before.len().min(words.len())).rev() {
        let suffix = &before[before.len() - k..];
        if words[..k].iter().map(|(w, _)| w).eq(suffix.iter()) {
            let remainder = &current[words[k - 1].1..];
            // Drop punctuation left dangling at the cut: ", and then" reads as "and then".
            return remainder
                .trim_start_matches(|c: char| c.is_whitespace() || !c.is_alphanumeric());
        }
    }
    current
}

fn trim_characters<'a>(previous: &str, current: &'a str) -> &'a str {
    // Letters and digits only, as `trim_words` compares them: Whisper ends nearly every piece in
    // these scripts with "。", "、" or "？", which no start of the next piece would match.
    fn letters(text: &str) -> Vec<(char, usize)> {
        text.char_indices()
            .filter(|(_, c)| c.is_alphanumeric())
            .flat_map(|(at, c)| {
                c.to_lowercase()
                    .map(move |lower| (lower, at + c.len_utf8()))
            })
            .collect()
    }
    let before: Vec<char> = letters(previous).into_iter().map(|(c, _)| c).collect();
    let after = letters(current);
    // Longest match first, all of `current` included. Two characters is a word in these scripts;
    // one is too often a coincidence.
    for k in (2..=before.len().min(after.len())).rev() {
        if after[..k]
            .iter()
            .map(|(c, _)| c)
            .eq(&before[before.len() - k..])
        {
            return current[after[k - 1].1..]
                .trim_start_matches(|c: char| c.is_whitespace() || !c.is_alphanumeric());
        }
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_in_text_become_segments() {
        // The one rule for a label: a long name in another alphabet is one, a time is not.
        let named = segments_from_text(
            "[00:01] Александра Константинопольская: Да.\n[00:02] 12:30 the meeting began",
            0,
        );
        assert_eq!(
            named[0].speaker.as_deref(),
            Some("Александра Константинопольская")
        );
        assert_eq!(named[1].speaker, None);
        assert_eq!(named[1].text, "12:30 the meeting began");
        let segs = segments_from_text("[00:01:05] Speaker 2: Oui.\ncontinued\n[01:10] Hm.", 1000);
        assert_eq!(segs.len(), 2);
        assert_eq!(segs[0].start_ms, 66_000);
        assert_eq!(segs[0].speaker.as_deref(), Some("Speaker 2"));
        assert_eq!(segs[0].text, "Oui. continued");
        assert_eq!(segs[1].start_ms, 71_000);
        assert_eq!(segs[1].speaker, None);
    }

    #[test]
    fn a_space_comes_between_two_texts_that_need_one() {
        let joined = |parts: &[&str]| {
            let mut text = String::new();
            for part in parts {
                append(&mut text, part);
            }
            text
        };
        assert_eq!(joined(&["ina", "zuwa", " gobe ", "to"]), "ina zuwa gobe to");
        assert_eq!(joined(&["我们", "好", "ok", "谢"]), "我们好 ok 谢");
        assert_eq!(joined(&["你好，", "请坐", "！", "ok"]), "你好，请坐！ ok");
        assert_eq!(joined(&["", "", "ina", ""]), "ina");
    }

    #[test]
    fn a_sentence_ends_whatever_closes_after_it() {
        for ended in ["Oui.", "« Oui. »", "(Oui !) ", "谢谢。", "شكراً؟", "ሰላም።"]
        {
            assert!(ends_sentence(ended), "{ended}");
        }
        for open in ["", "Oui,", "« Oui »", "Oui. Et"] {
            assert!(!ends_sentence(open), "{open}");
        }
    }

    #[test]
    fn each_timed_line_ends_where_the_next_begins() {
        let lines = timed_lines("[00:00:02] A: Bonjour.\n[00:00:07] B: Oui.");
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].start_ms, lines[0].end_ms), (2_000, 7_000));
        assert_eq!((lines[1].start_ms, lines[1].end_ms), (7_000, 11_000));
    }

    #[test]
    fn visual_notes_are_their_own_lines_and_subtitles_leave_them_out() {
        let text = "[00:00:02] Speaker 1: Bonjour.\n\
                    [00:00:05] [Visual: a slide titled \"Écoles\"]\n\
                    [00:00:09] Speaker 2: Oui, [Visual: he points] là.";
        let segs = segments_from_text(text, 0);
        assert_eq!(segs.len(), 3);
        // A note has no speaker: its brackets are not a label.
        assert_eq!(segs[1].speaker, None);
        assert!(is_visual_note(&segs[1].text));
        assert!(!is_visual_note(&segs[0].text));
        // A note inside a speaker's words is part of them.
        assert!(!is_visual_note(&segs[2].text));
        assert!(is_visual_note("[visual: titre à l'écran]"));
        assert!(!is_visual_note("[Visual:"));
        assert!(!is_visual_note("[laughter]"));
        // Without the note, the first line runs on until the second speaker.
        let mut timed = segs.clone();
        timed.iter_mut().for_each(|s| s.end_ms = 0);
        let spoken = spoken(&timed);
        assert_eq!(spoken.len(), 2);
        assert_eq!((spoken[0].start_ms, spoken[0].end_ms), (2_000, 9_000));
    }

    #[test]
    fn text_without_markers_has_no_timed_lines() {
        assert!(timed_lines("Pas de minutage ici.").is_empty());
        assert!(timed_lines("Speaker 1: Pas ici.\nNi là.").is_empty());
    }

    /// A model that leaves the first time out, or a researcher who writes times from the second
    /// paragraph on, still has every word in the files.
    #[test]
    fn words_before_the_first_marker_are_said_from_the_start() {
        let text = "Speaker 1: Bonjour,\nasseyez-vous.\n\n[00:00:07] Speaker 2: Merci.";
        let lines = segments_from_text(text, 60_000);
        let shown: Vec<_> = lines
            .iter()
            .map(|l| (l.start_ms, l.speaker.as_deref(), l.text.as_str()))
            .collect();
        assert_eq!(
            shown,
            [
                (60_000, Some("Speaker 1"), "Bonjour, asseyez-vous."),
                (67_000, Some("Speaker 2"), "Merci."),
            ]
        );
    }

    #[test]
    fn overlap_trims_matching_words_and_preserves_non_overlapping_repeats() {
        assert_eq!(
            trim_overlap("bonjour tout le monde", "tout le monde et bienvenue", true),
            "et bienvenue"
        );
        assert_eq!(
            trim_overlap("bonjour tout le monde.", "Monde, et bienvenue", true),
            "et bienvenue"
        );
        assert_eq!(
            trim_overlap("C'est l'heure.", "l’heure — on commence", true),
            "on commence"
        );
        assert_eq!(trim_overlap("yes yes", "yes yes", true), "");
        assert_eq!(trim_overlap("yes yes", "yes yes", false), "yes yes");
        // Whole words only, never word fragments.
        assert_eq!(
            trim_overlap("and then we went there", "here we go", true),
            "here we go"
        );
    }

    #[test]
    fn overlap_trims_unspaced_scripts_by_characters() {
        assert_eq!(trim_overlap("你好世界朋友", "世界朋友再见", true), "再见");
        assert_eq!(
            trim_overlap("今日はいい天気。", "いい天気、ですね", true),
            "ですね"
        );
        assert_eq!(trim_overlap("สวัสดีครับ", "ครับวันนี้", true), "วันนี้");
        assert_eq!(trim_overlap("你好你好你好", "你好你好", true), "");
        // One shared character is too often a coincidence.
        assert_eq!(trim_overlap("我们", "们好", true), "们好");
    }
}
