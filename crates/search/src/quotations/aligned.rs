//! A quotation set word by word against a source's text: where it stands, and what differs.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::words::{Spelling, Word, key, line, shown, words};

/// How faithful a quotation is, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Verdict {
    /// Every word, in order. Capitals, punctuation, spaces and words broken across lines are
    /// not compared.
    Exact,
    /// A few words differ.
    Close,
    /// Clearly the passage, changed in several places.
    Differs,
    NotFound,
}

/// A stretch of a quotation and of its source, the same in both or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Stretch {
    pub same: bool,
    /// The draft's words; empty where it leaves some out.
    pub draft: String,
    /// The source's; empty where the draft adds some.
    pub source: String,
}

/// A text cut into words, each with its letters as they are compared.
pub(crate) struct Lettered {
    pub text: Vec<char>,
    pub words: Vec<Word>,
    keys: Vec<Vec<char>>,
}

impl Lettered {
    pub fn new(text: &str) -> Self {
        let text = shown(text);
        let words = words(&text, true);
        let keys = words
            .iter()
            .map(|w| {
                let mut k = Vec::new();
                key(&text[w.start..w.end], Spelling::default(), &mut k);
                k
            })
            .collect();
        Self { text, words, keys }
    }

    /// The text of some of its words, `[from, to)`, on one line.
    pub fn said(&self, from: usize, to: usize) -> String {
        if from >= to {
            return String::new();
        }
        line(&self.text[self.words[from].start..self.words[to - 1].end])
    }
}

/// Where a quotation stands in a source, its words `[from, to)`, and how it differs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Aligned {
    pub from: usize,
    pub to: usize,
    pub stretches: Vec<Stretch>,
    /// How many words differ.
    pub differing: u32,
    pub words: u32,
}

/// Whether two words are one misread or respelled: a third of their letters changed at most.
pub(crate) fn alike(a: &[char], b: &[char]) -> bool {
    let long = a.len().max(b.len());
    let most = long / 3;
    if a.len().abs_diff(b.len()) > most || (a.first() != b.first() && a.last() != b.last()) {
        return false;
    }
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = (corner + usize::from(x != y)).min(up + 1).min(row[j] + 1);
            corner = up;
        }
    }
    row[b.len()] <= most
}

/// A word of a quotation and one of its source set against each other; None on the side that has
/// no word there.
pub(crate) type Step = (Option<usize>, Option<usize>);

/// Sets the words of `quote` against those of `source`, in order: against the stretch closest to
/// it when it may stand `anywhere` in it, against the whole otherwise.
pub(crate) fn steps(quote: &[Vec<char>], source: &[Vec<char>], anywhere: bool) -> Vec<Step> {
    let (m, n) = (quote.len(), source.len());
    // The cost of the quotation's first words against the source up to each word: a word changed
    // for one like it costs 1, for another 2, as one left out and one added do. Where each came
    // from is kept to be read back.
    #[derive(Clone, Copy, PartialEq)]
    enum From {
        Start,
        Both,
        Quote,
        Source,
        /// One word of the quotation is two of the source: `porteparole`, `porte-parole`.
        Split,
        /// Two words of the quotation are one of the source.
        Joined,
    }
    let is_both = |whole: &[char], a: &[char], b: &[char]| {
        whole.len() == a.len() + b.len() && whole.starts_with(a) && whole.ends_with(b)
    };
    let width = n + 1;
    let mut from = vec![From::Start; (m + 1) * width];
    let mut higher: Vec<u32> = vec![0; width];
    let mut above: Vec<u32> = vec![0; width];
    if !anywhere {
        above = (0..=n as u32).collect();
        from[1..width].fill(From::Source);
    }
    let mut row: Vec<u32> = vec![0; width];
    for i in 1..=m {
        row[0] = i as u32;
        from[i * width] = From::Quote;
        let word = &quote[i - 1];
        for j in 1..=n {
            let other = &source[j - 1];
            let change = if word == other {
                0
            } else if alike(word, other) {
                1
            } else {
                2
            };
            let both = above[j - 1] + change;
            let (left_out, added) = (row[j - 1] + 1, above[j] + 1);
            let mut best = if both <= left_out && both <= added {
                (both, From::Both)
            } else if added <= left_out {
                (added, From::Quote)
            } else {
                (left_out, From::Source)
            };
            if j > 1 && above[j - 2] < best.0 && is_both(word, &source[j - 2], other) {
                best = (above[j - 2], From::Split);
            }
            if i > 1 && higher[j - 1] < best.0 && is_both(other, &quote[i - 2], word) {
                best = (higher[j - 1], From::Joined);
            }
            (row[j], from[i * width + j]) = best;
        }
        // The row just read becomes the one above, and the oldest is written over.
        std::mem::swap(&mut higher, &mut above);
        std::mem::swap(&mut above, &mut row);
    }
    let end = if anywhere {
        (1..=n).min_by_key(|j| above[*j]).unwrap_or(n)
    } else {
        n
    };

    // Read back into pairs of words.
    let mut steps: Vec<Step> = Vec::new();
    let (mut i, mut j) = (m, end);
    while i > 0 || (!anywhere && j > 0) {
        match from[i * width + j] {
            From::Both => {
                steps.push((Some(i - 1), Some(j - 1)));
                i -= 1;
                j -= 1;
            }
            From::Split => {
                steps.push((None, Some(j - 1)));
                steps.push((Some(i - 1), Some(j - 2)));
                i -= 1;
                j -= 2;
            }
            From::Joined => {
                steps.push((Some(i - 1), None));
                steps.push((Some(i - 2), Some(j - 1)));
                i -= 2;
                j -= 1;
            }
            From::Quote | From::Start => {
                steps.push((Some(i - 1), None));
                i -= 1;
            }
            From::Source => {
                steps.push((None, Some(j - 1)));
                j -= 1;
            }
        }
    }
    steps.reverse();
    steps
}

/// Sets `quote` against the stretch of `source` closest to it. What the source adds at
/// `boundary`, where a page ends and the next begins, is a page number or a running title, and
/// does not count. None when either is empty.
pub(crate) fn align(
    quote: &Lettered,
    source: &Lettered,
    boundary: Option<usize>,
) -> Option<Aligned> {
    let steps = steps(&quote.keys, &source.keys, true);
    let same =
        |step: &Step| matches!(step, (Some(a), Some(b)) if quote.keys[*a] == source.keys[*b]);
    let first = steps.iter().find_map(|s| s.1)?;
    let end = steps.iter().rev().find_map(|s| s.1)? + 1;
    let mut out = Aligned {
        from: first,
        to: end,
        stretches: Vec::new(),
        differing: 0,
        words: quote.words.len() as u32,
    };
    let (mut a, mut b) = (0, first);
    for run in steps.chunk_by(|x, y| same(x) == same(y)) {
        let (from_a, from_b) = (a, b);
        a += run.iter().filter(|s| s.0.is_some()).count();
        b += run.iter().filter(|s| s.1.is_some()).count();
        // `porteparole` and `porte-parole` are the same letters cut into words otherwise.
        let equal =
            same(&run[0]) || quote.keys[from_a..a].concat() == source.keys[from_b..b].concat();
        let between = from_a == a && boundary.is_some_and(|w| (from_b..=b).contains(&w));
        if !equal && !between {
            out.differing += (a - from_a).max(b - from_b) as u32;
        }
        let (draft, said) = (quote.said(from_a, a), source.said(from_b, b));
        match out.stretches.last_mut() {
            Some(last) if last.same && equal => {
                last.draft = format!("{} {draft}", last.draft);
                last.source = format!("{} {said}", last.source);
            }
            _ => out.stretches.push(Stretch {
                same: equal,
                draft,
                source: said,
            }),
        }
    }
    Some(out)
}

/// The verdict on a quotation of `words` words, `differing` of which differ.
pub(crate) fn verdict(differing: u32, words: u32) -> Verdict {
    // In a quotation this short, any difference makes it another phrase.
    const SHORT: u32 = 4;
    let share = f64::from(differing) / f64::from(words.max(1));
    if differing == 0 && words > 0 {
        Verdict::Exact
    } else if words < SHORT {
        Verdict::NotFound
    } else if (differing <= 3 && share <= 0.25) || share <= 0.1 {
        Verdict::Close
    } else if share <= 0.5 && words - differing.min(words) >= SHORT {
        Verdict::Differs
    } else {
        Verdict::NotFound
    }
}

/// A quotation cut where it says something is left out or put in: at an ellipsis, in brackets
/// or not, and at words in square brackets. A letter in brackets at the start of a word, for a
/// capital changed, stays in the word. Cuts of fewer than three words are looked for only when
/// there is nothing longer.
pub(crate) fn pieces(text: &str) -> Vec<String> {
    let text = text.replace("...", "…");
    let chars: Vec<char> = text.chars().collect();
    let mut out = vec![String::new()];
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '['
            && let Some(n) = chars[i..].iter().position(|c| *c == ']')
        {
            let inside = &chars[i + 1..i + n];
            let joined = chars.get(i + n + 1).is_some_and(|c| c.is_alphabetic());
            match (inside, joined, out.last_mut()) {
                ([letter], true, Some(piece)) if letter.is_alphabetic() => piece.push(*letter),
                _ => out.push(String::new()),
            }
            i += n + 1;
            continue;
        }
        if chars[i] == '…' {
            out.push(String::new());
        } else if let Some(piece) = out.last_mut() {
            piece.push(chars[i]);
        }
        i += 1;
    }
    let words = |p: &String| crate::words::count(p);
    out.retain(|p| words(p) > 0);
    if out.iter().any(|p| words(p) >= 3) {
        out.retain(|p| words(p) >= 3);
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn set(quote: &str, source: &str) -> Aligned {
        align(&Lettered::new(quote), &Lettered::new(source), None).unwrap()
    }

    /// The stretches, those that differ as `draft|source`.
    fn said(a: &Aligned) -> Vec<String> {
        a.stretches
            .iter()
            .map(|s| {
                if s.same {
                    s.draft.clone()
                } else {
                    format!("{}|{}", s.draft, s.source)
                }
            })
            .collect()
    }

    const SOURCE: &str = "Ce matin, la commu-\nnauté musulmane de Bobo a célébré la Tabaski \
        dans la joie et le recueillement. Puis chacun rentra.";

    #[test]
    fn punctuation_capitals_and_broken_words_do_not_differ() {
        let a = set("La communauté musulmane de Bobo, a célébré", SOURCE);
        assert_eq!((a.differing, a.words), (0, 7));
        let a = set(
            "un porteparole a dit",
            "Il y eut un porte-parole. A dit oui",
        );
        assert_eq!(a.differing, 0);
        let a = set("قال الشيخ في المسجد", "ثم قَالَ الشَّيْخُ فِي المَسْجِدِ كلاما");
        assert_eq!(a.differing, 0);
    }

    #[test]
    fn words_changed_dropped_and_added_are_told_apart() {
        let a = set(
            "la communauté musulmane de Bobo a fêté la Tabaski dans la joie",
            SOURCE,
        );
        assert_eq!(
            said(&a),
            [
                "la communauté musulmane de Bobo a",
                "fêté|célébré",
                "la Tabaski dans la joie"
            ]
        );
        assert_eq!(verdict(a.differing, a.words), Verdict::Close);
        let a = set("a célébré Tabaski dans la grande joie", SOURCE);
        assert_eq!(
            said(&a),
            ["a célébré", "|la", "Tabaski dans la", "grande|", "joie"]
        );
        assert_eq!(a.differing, 2);
    }

    #[test]
    fn the_verdict_follows_how_much_differs() {
        assert_eq!(verdict(0, 5), Verdict::Exact);
        assert_eq!(verdict(1, 5), Verdict::Close);
        assert_eq!(verdict(2, 6), Verdict::Differs);
        assert_eq!(verdict(4, 6), Verdict::NotFound);
        assert_eq!(verdict(4, 60), Verdict::Close);
        assert_eq!(verdict(1, 3), Verdict::NotFound);
    }

    #[test]
    fn an_ellipsis_and_brackets_cut_a_quotation() {
        assert_eq!(
            pieces("[L]a communauté de Bobo [...] a célébré la Tabaski … oui"),
            ["La communauté de Bobo ", " a célébré la Tabaski "]
        );
        assert_eq!(pieces("il [l'imam] parle bien fort"), [" parle bien fort"]);
        assert_eq!(pieces("oui... non"), ["oui", " non"]);
    }
}
