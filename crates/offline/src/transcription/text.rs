//! The text the speech engines write, made into what Kalamu keeps: the known failures of Whisper
//! and of transcribe.cpp's models cut back — loops, the subtitle credits Whisper learnt from its
//! training data, the replacement characters a token cut inside a character leaves — before the
//! lines are joined into sentences.

use kalamu_core::Segment;
use kalamu_core::timed::unspaced;

use crate::diarize::{MAX_PAUSE_MS, MAX_TURN_MS};

/// How many times running a word, or a group of words, is repeated before it counts as a loop.
const LOOP_WORD: usize = 6;
const LOOP_GROUP: usize = 4;
/// The longest group compared, in words. A word of a script written without spaces is often two
/// characters, so there a group may hold twice as many.
const LOOP_SPAN: usize = 8;
/// How many lines in a row saying the same count as a loop: people say a thing twice.
const LOOP_LINES: usize = 3;

/// A word as loops are compared: without case or the punctuation around it.
pub(crate) fn bare(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

/// Adds `next` to `text`, a space between them unless one of the two has it already, or both are of
/// a script written without.
pub(crate) fn append(text: &mut String, next: &str) {
    let apart = match (text.chars().next_back(), next.chars().next()) {
        (Some(last), Some(first)) => {
            !last.is_whitespace() && !first.is_whitespace() && !(unspaced(last) && unspaced(first))
        }
        _ => false,
    };
    if apart {
        text.push(' ');
    }
    text.push_str(next);
}

/// Strip U+FFFD replacement characters left when a Whisper token cuts inside a multi-byte
/// UTF-8 sequence.
pub(crate) fn strip_replacement(text: &str) -> String {
    text.replace('\u{FFFD}', "")
}

/// A word as `collapse_repeats` compares it, with the punctuation that follows it.
struct Token<'a> {
    text: &'a str,
    /// Whether a space came before it; the words of an unspaced script join up again without.
    spaced: bool,
}

/// The words of `text`: what lies between spaces, except that each letter of a script written
/// without spaces is a word of its own. Punctuation stays with the word before it, so text in
/// other scripts splits exactly as on whitespace.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    for word in text.split_whitespace() {
        let mut start = 0;
        // Whether the word being read has a letter yet, and whether that letter belongs to an
        // unspaced script, so that only punctuation may follow it.
        let (mut lettered, mut closed) = (false, false);
        for (index, c) in word.char_indices() {
            if !c.is_alphanumeric() {
                continue;
            }
            if closed || (lettered && unspaced(c)) {
                out.push(Token {
                    text: &word[start..index],
                    spaced: start == 0,
                });
                start = index;
            }
            lettered = true;
            closed = unspaced(c);
        }
        out.push(Token {
            text: &word[start..],
            spaced: start == 0,
        });
    }
    out
}

/// The text with a word said over and over, or a group of words, kept once: Whisper's loops
/// on noise or silence. Words repeated a few times, as people do, are left. In scripts written
/// without spaces each character counts as a word, with groups up to 16 characters. Ported from
/// Live Translation's `whisper/reconcile.rs`.
fn collapse_repeats(text: &str) -> String {
    let all = tokens(text);
    let keys: Vec<String> = all.iter().map(|token| bare(token.text)).collect();
    let span = if text.chars().any(unspaced) {
        2 * LOOP_SPAN
    } else {
        LOOP_SPAN
    };
    let mut out: Vec<&Token<'_>> = Vec::new();
    let mut i = 0;
    'words: while i < all.len() {
        for n in 1..=span {
            let needed = if n == 1 { LOOP_WORD } else { LOOP_GROUP };
            if i + n * needed > all.len() || keys[i..i + n].iter().all(String::is_empty) {
                continue;
            }
            let mut times = 1;
            while i + (times + 1) * n <= all.len()
                && keys[i + times * n..i + (times + 1) * n] == keys[i..i + n]
            {
                times += 1;
            }
            if times >= needed {
                out.extend(&all[i..i + n]);
                i += times * n;
                continue 'words;
            }
        }
        out.push(&all[i]);
        i += 1;
    }
    let mut joined = String::with_capacity(text.len());
    for token in out {
        if token.spaced && !joined.is_empty() {
            joined.push(' ');
        }
        joined.push_str(token.text);
    }
    joined
}

/// Subtitle credits Whisper learnt from its training data and writes over silence or music.
fn is_credit(text: &str) -> bool {
    let text = text.to_lowercase();
    text.contains("amara.org")
        || ["sous-titres réalisés", "sous-titrage st", "subtitles by"]
            .iter()
            .any(|credit| text.starts_with(credit))
}

/// Each line cleaned of what the models invent inside one: credits dropped, words said over and
/// over kept once.
pub(crate) fn cleaned(segments: Vec<Segment>) -> Vec<Segment> {
    segments
        .into_iter()
        .filter_map(|mut segment| {
            let text = strip_replacement(&segment.text);
            if is_credit(&text) {
                return None;
            }
            segment.text = collapse_repeats(text.trim());
            (!segment.text.is_empty()).then_some(segment)
        })
        .collect()
}

/// The lines without the models' loops: three or more in a row saying the same kept as one,
/// lasting as long as they did. Asked once the speakers are known, since a reply several people
/// give is no loop, nor is one given again after a pause: only what one voice says on end is
/// folded, and into lines no longer than a turn.
pub(crate) fn without_repeated_lines(segments: &[Segment]) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::with_capacity(segments.len());
    for run in segments.chunk_by(says_again) {
        if run.len() < LOOP_LINES {
            out.extend_from_slice(run);
            continue;
        }
        let first = out.len();
        for line in run {
            match out[first..].last_mut() {
                Some(kept) if line.end_ms.saturating_sub(kept.start_ms) <= MAX_TURN_MS => {
                    kept.end_ms = kept.end_ms.max(line.end_ms);
                }
                _ => out.push(line.clone()),
            }
        }
    }
    out
}

/// Whether `next` says the words of `line` again, in the same voice and without a pause.
fn says_again(line: &Segment, next: &Segment) -> bool {
    let words = |text: &str| text.split_whitespace().map(bare).collect::<Vec<_>>();
    line.speaker == next.speaker
        && next.start_ms.saturating_sub(line.end_ms) <= MAX_PAUSE_MS
        && words(&line.text) == words(&next.text)
}

/// The lines as running text: one sentence a line, as the lines of subtitle length are cut
/// inside sentences.
pub(crate) fn sentences(segments: &[Segment]) -> String {
    let mut out = String::new();
    for segment in segments {
        let text = segment.text.trim();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push(' ');
        }
        out.push_str(text);
        let end =
            text.trim_end_matches(|c: char| c.is_whitespace() || "\"'»”’)]」』】》".contains(c));
        if end.ends_with(['.', '?', '!', '…', '。', '？', '！', '؟']) {
            out.push('\n');
        }
    }
    out.trim_end().to_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn line(start_ms: u64, end_ms: u64, text: &str) -> Segment {
        Segment {
            start_ms,
            end_ms,
            speaker: None,
            text: text.to_owned(),
            cue: None,
        }
    }

    /// `lines` cleaned, then without their loops.
    fn without_loops(lines: Vec<Segment>) -> Vec<Segment> {
        without_repeated_lines(&cleaned(lines))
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
        assert_eq!(joined(&["", "", "ina", ""]), "ina");
    }

    #[test]
    fn loops_are_cut_back_and_what_people_say_twice_is_kept() {
        assert_eq!(
            collapse_repeats("Il a dit merci merci merci merci merci merci merci."),
            "Il a dit merci"
        );
        assert_eq!(
            collapse_repeats("on y va, on y va, on y va, on y va, on y va et puis"),
            "on y va, et puis"
        );
        assert_eq!(
            collapse_repeats("non, non, non, je ne crois pas"),
            "non, non, non, je ne crois pas"
        );
        let lines = vec![
            line(0, 1_000, "Bonjour."),
            line(1_000, 2_000, "Oui."),
            line(2_000, 3_000, "Oui."),
            line(3_000, 4_000, "Merci beaucoup."),
            line(4_000, 5_000, "Merci beaucoup."),
            line(5_000, 6_000, "merci beaucoup"),
            line(6_000, 9_000, "Merci beaucoup."),
            line(
                9_000,
                10_000,
                "Sous-titres réalisés par la communauté d'Amara.org",
            ),
            line(10_000, 11_000, "Au revoir."),
        ];
        let kept = without_loops(lines);
        let texts: Vec<_> = kept.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(
            texts,
            ["Bonjour.", "Oui.", "Oui.", "Merci beaucoup.", "Au revoir."]
        );
        assert_eq!((kept[3].start_ms, kept[3].end_ms), (3_000, 9_000));
    }

    #[test]
    fn a_reply_given_again_after_a_pause_is_no_loop() {
        let replies = vec![
            line(0, 1_000, "Oui."),
            line(30_000, 31_000, "Oui."),
            line(65_000, 66_000, "Oui."),
        ];
        assert_eq!(without_loops(replies.clone()), replies);
        // Two seconds are no pause, and a loop taken up again after one is folded on each side.
        let mut lines: Vec<_> = (0..3)
            .map(|i| line(i * 3_000, i * 3_000 + 1_000, "Oui."))
            .collect();
        lines.extend((0..4).map(|i| line(9_001 + i * 1_000, 10_001 + i * 1_000, "oui")));
        let kept = without_loops(lines);
        let times: Vec<_> = kept.iter().map(|s| (s.start_ms, s.end_ms)).collect();
        assert_eq!(times, [(0, 7_000), (9_001, 13_001)]);
    }

    #[test]
    fn a_long_loop_is_folded_into_lines_no_longer_than_a_turn() {
        let lines = (0..80)
            .map(|i| line(i * 1_000, (i + 1) * 1_000, "Merci."))
            .collect();
        let kept = without_loops(lines);
        let times: Vec<_> = kept.iter().map(|s| (s.start_ms, s.end_ms)).collect();
        assert_eq!(times, [(0, 30_000), (30_000, 60_000), (60_000, 80_000)]);
    }

    #[test]
    fn the_text_runs_one_sentence_a_line() {
        let lines = [
            line(0, 1_000, "Nous sommes arrivés à Bobo-Dioulasso"),
            line(1_000, 2_000, "en 1957, avec mon père."),
            line(2_000, 3_000, "Vous vous souvenez?"),
            line(3_000, 4_000, "« Oui. »"),
        ];
        assert_eq!(
            sentences(&lines),
            "Nous sommes arrivés à Bobo-Dioulasso en 1957, avec mon père.\nVous vous souvenez?\n« Oui. »"
        );
    }

    #[test]
    fn loops_in_unspaced_scripts_and_replacement_chars_are_cleaned() {
        assert_eq!(collapse_repeats("谢谢谢谢谢谢谢谢"), "谢");
        assert_eq!(
            collapse_repeats(
                "ありがとうございますありがとうございますありがとうございますありがとうございます"
            ),
            "ありがとうございます"
        );
        assert_eq!(collapse_repeats("สวัสดีสวัสดีสวัสดีสวัสดี"), "สวัสดี");
        assert_eq!(collapse_repeats("សួស្តីសួស្តីសួស្តីសួស្តី"), "សួស្តី");
        // Short natural repetition is kept.
        assert_eq!(collapse_repeats("谢谢谢谢"), "谢谢谢谢");
        let kept = without_loops(vec![line(0, 1_000, "你好\u{FFFD}世界")]);
        assert_eq!(kept[0].text, "你好世界");
    }

    #[test]
    fn sentences_break_on_cjk_and_arabic_punctuation() {
        let lines = [
            line(0, 1_000, "今天天气很好。"),
            line(1_000, 2_000, "你好吗？"),
            line(2_000, 3_000, "太好了！"),
            line(3_000, 4_000, "كيف حالك؟"),
            line(4_000, 5_000, "بخير."),
        ];
        assert_eq!(
            sentences(&lines),
            "今天天气很好。\n你好吗？\n太好了！\nكيف حالك؟\nبخير."
        );
    }
}
