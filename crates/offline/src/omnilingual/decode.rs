//! The model's answer made into words with their times.
//!
//! For each fiftieth of a second the model scores every character it knows, and a first one that
//! stands for none. The best of each is taken, the same one running on is one character, and a
//! space ends a word (greedy CTC decoding). The model is not told what language it hears: in a very
//! short passage it may take one for another and write it in that one's alphabet, so the languages
//! chosen for the job say which letters it may write.

use std::collections::HashSet;

use kalamu_core::LanguageChoice;
use kalamu_core::alphabets::{Alphabet, alphabet_of, written_in};
use kalamu_core::timed::unspaced;
use unicode_normalization::char::is_combining_mark;
use unicode_script::{Script, UnicodeScript};

use crate::speech_protocol::RawSegment;

use super::network::Scores;

/// Centiseconds a score stands for.
const STEP_CS: usize = 2;

/// Centiseconds a word goes on after the last moment its last letter was the best: the model is
/// sure of a letter before its sound ends.
const TAIL_CS: i64 = 15;

/// The place that stands for no character.
const NONE: usize = 0;

/// The characters the model writes, each at its place in the answer. The first few places are not
/// characters, and a few characters no text should hold: controls, marks of direction, the
/// replacement character.
pub(super) struct Characters(Vec<Option<char>>);

impl Characters {
    /// From the model's own list, one a line: the character, a space, its place.
    pub fn parse(list: &str) -> Result<Self, String> {
        let mut characters = Vec::new();
        for (index, line) in list.lines().enumerate() {
            let (written, place) = line.rsplit_once(' ').ok_or("a line without its place")?;
            if place.parse() != Ok(index) {
                return Err(format!("{line:?} is not at its place, {index}"));
            }
            let mut letters = written.chars();
            characters.push(match (letters.next(), letters.next()) {
                (Some(c), None) if is_text(c) => Some(c),
                _ => None,
            });
        }
        Ok(Self(characters))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// The places of what may be written of a recording in `languages`, that of no character first:
    /// the letters of their alphabets, with the marks and the signs that go with these or with any.
    /// Everything when they are not known.
    pub fn writable(&self, languages: &LanguageChoice) -> Vec<usize> {
        let alphabets = alphabets(languages);
        let own = |c: char| match (&alphabets, alphabet_of(c)) {
            (Some(own), Some(alphabet)) => Some(own.contains(&alphabet)),
            (None, _) => Some(true),
            (Some(_), None) => None,
        };
        let characters = || {
            self.0
                .iter()
                .enumerate()
                .filter_map(|(at, c)| Some((at, (*c)?)))
        };
        let scripts: HashSet<Script> = characters()
            .filter(|(_, c)| alphabet_of(*c).is_some() && own(*c) == Some(true))
            .map(|(_, c)| c.script())
            .collect();
        let goes_with_them = |c: char| {
            let used_in = c.script_extension();
            used_in.is_common()
                || used_in.is_inherited()
                || used_in.iter().any(|script| scripts.contains(&script))
        };
        std::iter::once(NONE)
            .chain(
                characters()
                    .filter(|(_, c)| own(*c).unwrap_or_else(|| goes_with_them(*c)))
                    .map(|(at, _)| at),
            )
            .collect()
    }
}

fn is_text(c: char) -> bool {
    !c.is_control()
        && !matches!(
            c,
            '\u{200B}' | '\u{202A}'..='\u{202E}' | '\u{FEFF}' | '\u{FFFD}'
        )
}

/// The alphabets `languages` are written in; `None` when nothing was chosen, or a language that is
/// not known here. Latin is among them for a language written in it, and for Chinese, Japanese and
/// Korean, which hold abbreviations in it.
fn alphabets(languages: &LanguageChoice) -> Option<Vec<Alphabet>> {
    let mut all = Vec::new();
    for language in languages.codes() {
        let others = written_in(language)?;
        if others.iter().all(|a| *a == Alphabet::Romanian) || others.contains(&Alphabet::Chinese) {
            all.push(Alphabet::Latin);
        }
        all.extend_from_slice(others);
    }
    (!all.is_empty()).then_some(all)
}

/// The words heard, of what is `writable`, each with the space the model wrote before it, if any,
/// and its times from the start of the audio.
pub(super) fn words(
    scores: &Scores,
    characters: &Characters,
    writable: &[usize],
) -> Vec<RawSegment> {
    let mut words: Vec<RawSegment> = Vec::new();
    let mut space = false;
    let mut last = NONE;
    for (at, row) in scores.values.chunks_exact(scores.width).enumerate() {
        let best = writable
            .iter()
            .copied()
            .max_by(|a, b| row[*a].total_cmp(&row[*b]))
            .unwrap_or(NONE);
        let runs_on = best == last;
        last = best;
        let Some(c) = characters.0[best] else {
            continue;
        };
        if c.is_whitespace() {
            space = true;
            continue;
        }
        let end_cs = centiseconds(at + 1);
        match words.last_mut() {
            Some(word) if runs_on || (!space && twice(&word.text, c)) => word.end_cs = end_cs,
            Some(word) if !space && !parted(&word.text, c) => {
                word.text.push(c);
                word.end_cs = end_cs;
            }
            _ => words.push(RawSegment {
                text: if space {
                    format!(" {c}")
                } else {
                    c.to_string()
                },
                start_cs: centiseconds(at),
                end_cs,
                no_speech: 0.0,
                mean_logprob: 0.0,
            }),
        }
        space = false;
    }
    let end = centiseconds(scores.values.len() / scores.width);
    let next: Vec<i64> = words.iter().skip(1).map(|word| word.start_cs).collect();
    for (word, next) in words.iter_mut().zip(next.into_iter().chain([end])) {
        word.end_cs = (word.end_cs + TAIL_CS).min(next);
    }
    words
}

fn centiseconds(step: usize) -> i64 {
    i64::try_from(step * STEP_CS).unwrap_or(i64::MAX)
}

/// Whether `c` is the apostrophe `word` ends with, heard again: the model knows several, and may
/// write two of them for one (`ng'ʼombe`).
fn twice(word: &str, c: char) -> bool {
    let is_apostrophe = |c: char| matches!(c, '\'' | '’' | '‘' | 'ʼ' | 'ʻ' | '`' | '´' | 'ꞌ');
    is_apostrophe(c) && word.ends_with(is_apostrophe)
}

/// Whether `c` begins another word after `word` without a space between them: a letter of a script
/// written without spaces is a word of its own, with the marks and the punctuation after it.
fn parted(word: &str, c: char) -> bool {
    let is_letter = |c: &char| c.is_alphanumeric() && !is_combining_mark(*c);
    is_letter(&c)
        && word
            .chars()
            .rfind(is_letter)
            .is_some_and(|before| unspaced(before) || unspaced(c))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::LanguageCode;

    use super::*;

    /// A list as the model's: four places that are not characters, then those of `written`.
    fn characters(written: &str) -> Characters {
        let special = ["<s>", "<pad>", "</s>", "<unk>"].map(str::to_owned);
        let list: Vec<String> = special
            .into_iter()
            .chain(written.chars().map(String::from))
            .enumerate()
            .map(|(place, c)| format!("{c} {place}"))
            .collect();
        Characters::parse(&list.join("\n")).unwrap()
    }

    fn chosen(codes: &[&str]) -> LanguageChoice {
        LanguageChoice::Explicit(codes.iter().map(|c| LanguageCode::new(*c)).collect())
    }

    /// The scores of a model that is sure of `heard`, a character for each fiftieth of a second and
    /// `_` for none, and that would else write what `then` has at the same moment.
    fn scores(characters: &Characters, heard: &str, then: &str) -> Scores {
        let width = characters.len();
        let place = |c: char| {
            characters
                .0
                .iter()
                .position(|x| *x == Some(c))
                .unwrap_or(NONE)
        };
        let mut values = Vec::new();
        for (first, second) in heard.chars().zip(then.chars()) {
            let mut row = vec![-9.0; width];
            row[place(second)] = 1.0;
            row[place(first)] = 2.0;
            values.extend(row);
        }
        Scores { values, width }
    }

    fn heard(characters: &Characters, heard: &str, writable: &[usize]) -> Vec<(String, i64, i64)> {
        words(&scores(characters, heard, heard), characters, writable)
            .into_iter()
            .map(|word| (word.text, word.start_cs, word.end_cs))
            .collect()
    }

    #[test]
    fn a_character_running_on_is_one_and_a_space_ends_a_word() {
        let known = characters(" adefnm");
        let any = known.writable(&LanguageChoice::Auto);
        assert_eq!(
            heard(&known, "__nna__  _damm_m__  ", &any),
            [("na".into(), 4, 20), (" damm".into(), 20, 40)]
        );
        // A word goes on a little after its last letter, until the next one or the end.
        let long = format!("na{}  {}d{}", "_".repeat(20), " ".repeat(3), "_".repeat(20));
        assert_eq!(
            heard(&known, &long, &any),
            [("na".into(), 0, 19), (" d".into(), 54, 71)]
        );
        assert!(heard(&known, "____ __", &any).is_empty());
    }

    #[test]
    fn an_apostrophe_heard_as_two_is_one() {
        let known = characters(" 'ʼngombe");
        let any = known.writable(&LanguageChoice::Auto);
        let written = |sound: &str| -> String {
            let words = heard(&known, sound, &any).into_iter();
            words.map(|(text, ..)| text).collect()
        };
        assert_eq!(written("ng'ʼombe"), "ng'ombe");
        assert_eq!(written("ngʼ_''ombe"), "ngʼombe");
        assert_eq!(written("mbe' 'ngo"), "mbe' 'ngo");
    }

    /// Chinese has no spaces: each character is a word, with the punctuation after it.
    #[test]
    fn a_character_of_a_script_without_spaces_is_a_word() {
        let known = characters(" 我们好。abกั");
        let any = known.writable(&LanguageChoice::Auto);
        assert_eq!(
            heard(&known, "我_们_好。ab", &any),
            [
                ("我".into(), 0, 4),
                ("们".into(), 4, 8),
                ("好。".into(), 8, 12),
                ("ab".into(), 12, 16),
            ]
        );
        // A vowel sign stays with its consonant.
        assert_eq!(heard(&known, "กัก", &any).len(), 2);
    }

    #[test]
    fn only_the_alphabets_of_the_languages_chosen_are_written() {
        let known = characters(" abɛșላፈ፣لو،م\u{64E}дн我5.\u{301}\u{94D}क");
        let may = |languages: &LanguageChoice| -> String {
            let places = known.writable(languages);
            assert_eq!(places[0], NONE);
            places.iter().filter_map(|at| known.0[*at]).collect()
        };
        assert_eq!(may(&chosen(&["wo"])), " abɛ5.\u{301}");
        assert_eq!(may(&chosen(&["am"])), " ላፈ፣5.");
        assert_eq!(may(&chosen(&["ar"])), " لو،م\u{64E}5.");
        assert_eq!(may(&chosen(&["ha", "ar"])), " abɛلو،م\u{64E}5.\u{301}");
        assert_eq!(may(&chosen(&["ro"])), " abɛș5.\u{301}");
        assert_eq!(may(&chosen(&["ru"])), " дн5.\u{301}");
        assert_eq!(may(&chosen(&["hi"])), " 5.\u{94D}क");
        // Chinese holds abbreviations in Latin letters.
        assert_eq!(may(&chosen(&["zh"])), " abɛ我5.\u{301}");
        // Nothing chosen, or a language not known here: anything may be right.
        let all = known.0.iter().flatten().count();
        assert_eq!(may(&LanguageChoice::Auto).chars().count(), all);
        assert_eq!(may(&chosen(&["wo", "xx"])).chars().count(), all);
    }

    /// The next best is taken where the best is in another alphabet, or nothing.
    #[test]
    fn what_may_not_be_written_gives_way_to_the_next_best() {
        let known = characters(" naلو");
        let scores = scores(&known, "لnو_a", "n___a");
        let wolof = known.writable(&chosen(&["wo"]));
        let texts: Vec<String> = words(&scores, &known, &wolof)
            .into_iter()
            .map(|word| word.text)
            .collect();
        assert_eq!(texts, ["na"]);
    }

    #[test]
    fn a_list_out_of_order_is_refused_and_no_control_character_is_written() {
        assert!(Characters::parse("<s> 0\na 2").is_err());
        assert!(Characters::parse("a").is_err());
        let known = characters("a\u{202D}\u{FEFF}\u{FFFD}\u{7F}");
        assert_eq!(known.len(), 9);
        assert_eq!(known.writable(&LanguageChoice::Auto), [NONE, 4]);
    }
}
