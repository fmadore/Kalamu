//! What one voice says on end, cut into lines by the time of each of its words. Gemini Transcribe 1
//! gives the speech of a long recording in one part when no speakers are asked for: kept as one
//! line, it had one time for three quarters of an hour, and subtitles that followed nothing
//! (#687).

use kalamu_core::timed::{append, as_left, ends_sentence};
use kalamu_core::{Segment, Task};

use kalamu_core::timed::{MAX_PAUSE_MS, MAX_TURN_MS};

/// Once a line has lasted this long, it ends with the sentence being said.
const LINE_MS: u64 = 10_000;

/// The lines that `words` make, each with its time and its voice, in the words of the model's own
/// `text` of them when it gave one. They are one line when they last no longer than a turn. A
/// longer stretch is cut after a sentence, at a pause no turn holds, and, where neither comes in
/// time, at the longest silence there is: so passages the model left out show between two lines.
pub(crate) fn lines(words: &[Segment], text: Option<&str>) -> Vec<Segment> {
    let (Some(first), Some(last)) = (words.first(), words.last()) else {
        return Vec::new();
    };
    let whole = || {
        let mut line = joined(words);
        if let Some(text) = text {
            line.text = text.to_string();
        }
        vec![line]
    };
    if last.end_ms.saturating_sub(first.start_ms) <= MAX_TURN_MS {
        return whole();
    }
    let mut from = 0;
    let cut: Vec<Segment> = cuts(words)
        .into_iter()
        .map(|to| joined(&words[std::mem::replace(&mut from, to)..to]))
        .collect();
    match text {
        // Its own text is laid on them as a correction of theirs would be, no word of it left out.
        Some(text) => as_left(Task::AudioTranscription, &cut, text).unwrap_or_else(|_| whole()),
        None => cut,
    }
}

/// Where each line ends, by the number of the word after it.
fn cuts(words: &[Segment]) -> Vec<usize> {
    let pause = |at: usize| words[at].start_ms.saturating_sub(words[at - 1].end_ms);
    let ends = |at: usize| ends_sentence(&words[at - 1].text);
    let lasts = |from: usize, to: usize| {
        let (first, last) = (&words[from], &words[to - 1]);
        last.end_ms.saturating_sub(first.start_ms)
    };
    let mut out = Vec::new();
    let mut from = 0;
    for at in 1..words.len() {
        let to = if pause(at) > MAX_PAUSE_MS || (ends(at) && lasts(from, at) >= LINE_MS) {
            at
        } else if lasts(from, at + 1) > MAX_TURN_MS {
            // The best place of its second half.
            let half = from + (at - from).div_ceil(2);
            let best = (half..=at).max_by_key(|&at| (ends(at), pause(at)));
            best.unwrap_or(at)
        } else {
            continue;
        };
        out.push(to);
        from = to;
    }
    out.push(words.len());
    out
}

/// One line of `words`, from the start of the first to the end of the last.
fn joined(words: &[Segment]) -> Segment {
    let mut text = String::new();
    for word in words {
        append(&mut text, word.text.trim());
    }
    Segment {
        start_ms: words.first().map_or(0, |w| w.start_ms),
        end_ms: words.last().map_or(0, |w| w.end_ms),
        speaker: words.first().and_then(|w| w.speaker.clone()),
        text,
        cue: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Words of 400 ms, each after the silence given.
    fn words(said: &[(u64, &str)]) -> Vec<Segment> {
        let mut at = 0;
        said.iter()
            .map(|(silence, word)| {
                let start_ms = at + silence;
                at = start_ms + 400;
                Segment {
                    start_ms,
                    end_ms: at,
                    speaker: Some("Speaker 1".into()),
                    text: (*word).into(),
                    cue: None,
                }
            })
            .collect()
    }

    fn lasts(line: &Segment) -> u64 {
        line.end_ms - line.start_ms
    }

    /// Sentences of eight words, one every four seconds.
    fn sermon(sentences: usize) -> Vec<(u64, &'static str)> {
        let sentence = [
            (800, "Mes"),
            (0, "frères,"),
            (0, "nous"),
            (0, "devons"),
            (0, "parler"),
            (0, "de"),
            (0, "la"),
            (0, "paix."),
        ];
        sentence.repeat(sentences)
    }

    #[test]
    fn what_lasts_no_longer_than_a_turn_is_one_line_in_its_own_words() {
        let said = words(&sermon(7));
        let own = "Mes frères, nous devons parler de la paix.";
        let made = lines(&said, Some(own));
        assert_eq!(made.len(), 1);
        assert_eq!(
            (made[0].start_ms, made[0].end_ms, made[0].text.as_str()),
            (800, 28_000, own)
        );
        assert_eq!(made[0].speaker.as_deref(), Some("Speaker 1"));
        assert!(lines(&[], Some(own)).is_empty());
    }

    /// Forty-five minutes given at once are lines of a few sentences, each with its own time, and
    /// no word is lost.
    #[test]
    fn a_long_stretch_is_cut_after_its_sentences() {
        let said = words(&sermon(675));
        let text = said.iter().map(|w| w.text.as_str());
        let text = text.collect::<Vec<_>>().join(" ");
        let made = lines(&said, Some(&text));
        assert_eq!(made.len(), 225);
        for (number, line) in made.iter().enumerate() {
            assert_eq!(line.start_ms, 12_000 * number as u64 + 800);
            assert_eq!(lasts(line), 11_200);
            assert!(line.text.starts_with("Mes frères,") && line.text.ends_with("la paix."));
        }
        let kept: Vec<&str> = made.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(kept.join(" "), text);
        // The words alone make the same lines.
        assert_eq!(lines(&said, None), made);
    }

    /// What the model skipped shows as the silence between two lines, wherever in a sentence.
    #[test]
    fn a_passage_left_out_shows_between_two_lines() {
        let mut said = sermon(10);
        said[35].0 = 180_000;
        let made = lines(&words(&said), None);
        let gap = made
            .windows(2)
            .find(|pair| pair[1].start_ms - pair[0].end_ms > 60_000);
        let gap = gap.unwrap_or_else(|| panic!("{made:?}"));
        assert!(gap[0].text.ends_with("nous"), "{}", gap[0].text);
        assert!(gap[1].text.starts_with("devons"), "{}", gap[1].text);
    }

    /// Speech written without full stops is cut where the speaker breathed.
    #[test]
    fn without_sentences_a_line_ends_at_the_longest_silence() {
        let mut said = vec![(0, "daya"); 200];
        // 24 seconds in, a breath; the longer one, near the start, would leave a scrap.
        said[60].0 = 700;
        said[10].0 = 900;
        let made = lines(&words(&said), None);
        assert_eq!(made[0].text.split(' ').count(), 60);
        assert!(made.iter().all(|line| lasts(line) <= MAX_TURN_MS));
        let words: usize = made.iter().map(|l| l.text.split(' ').count()).sum();
        assert_eq!(words, 200);
    }

    #[test]
    fn a_script_without_spaces_is_cut_without_adding_any() {
        let said = ["我们", "今天", "在", "这里", "谈", "和平。"].map(|w| (0, w));
        let said = words(&said.repeat(30));
        let text: String = said.iter().map(|w| w.text.as_str()).collect();
        let made = lines(&said, Some(&text));
        assert!(made.len() > 4, "{}", made.len());
        assert!(made.iter().all(|line| line.text.ends_with("和平。")));
        assert!(made.iter().all(|line| !line.text.contains(' ')));
        let kept: String = made.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(kept, text);
    }

    /// The model's text is what is kept where it is not quite its words, and in one line when it
    /// shares none with them.
    #[test]
    fn its_own_text_is_kept_where_it_differs_from_its_words() {
        let said = words(&sermon(12));
        let sentence = "Mes frères, nous devons parler de la paix.";
        let text = [sentence; 12]
            .join(" ")
            .replacen("la paix", "« la » paix", 1);
        let made = lines(&said, Some(&text));
        assert_eq!(made.len(), 4);
        let kept: Vec<&str> = made.iter().map(|l| l.text.as_str()).collect();
        assert_eq!(kept.join(" "), text);
        let other = "بسم الله الرحمن الرحيم";
        let made = lines(&said, Some(other));
        assert_eq!(made.len(), 1);
        assert_eq!((made[0].text.as_str(), made[0].start_ms), (other, 800));
    }
}
