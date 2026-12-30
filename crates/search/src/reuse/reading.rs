//! A document's text as it is set beside another's: its pages one after the other, their words
//! numbered through, and where in the document each stands.

use std::ops::Range;
use std::sync::Arc;

use kalamu_core::table_tags::JOINER;
use kalamu_core::{Passage, PassagePart};

use crate::concordance::placed;
use crate::words::{Spelling, Word, key, line, shown, words};

/// How two words are compared: accents and the spellings of early print set aside, so that two
/// printings of one text are not told apart by how each was set or read.
const SPELLING: Spelling = Spelling {
    any_accent: true,
    case: false,
    old: true,
};
/// How many words the review is given to find a passage by.
const FIRST: usize = 8;

/// Hands `each` every word of a text as it is compared.
pub(crate) fn each_word(text: &str, each: &mut dyn FnMut(&[char])) {
    let text = shown(text);
    let mut word = Vec::new();
    for w in words(&text, SPELLING.old) {
        key(&text[w.start..w.end], SPELLING, &mut word);
        each(&word);
    }
}

/// The words of a text as they are spelled, accents and capitals told apart.
pub(crate) fn exact(text: &str) -> Vec<Vec<char>> {
    const EXACT: Spelling = Spelling {
        any_accent: false,
        case: true,
        old: false,
    };
    let text = shown(text);
    let spelled = |w: Word| {
        let mut word = Vec::new();
        key(&text[w.start..w.end], EXACT, &mut word);
        word
    };
    words(&text, EXACT.old).into_iter().map(spelled).collect()
}

/// The words of a text as they are compared.
pub(crate) fn compared(text: &str) -> Vec<Vec<char>> {
    let mut out = Vec::new();
    each_word(text, &mut |word| out.push(word.to_vec()));
    out
}

/// Some pages of a document, one after the other.
#[derive(Default)]
pub(crate) struct Reading {
    pages: Vec<ReadPage>,
    /// Their words as they are compared.
    pub words: Vec<Vec<char>>,
}

struct ReadPage {
    passage: Arc<Passage>,
    part: usize,
    text: Vec<char>,
    words: Vec<Word>,
    /// The number of its first word.
    from: usize,
}

/// Where a passage of a document stands.
pub(crate) struct Standing {
    /// The page or part it begins on, and the one it ends on.
    pub first: Arc<Passage>,
    pub last: Arc<Passage>,
    /// Where it begins in the text of the first and ends in that of the last, in characters.
    pub start: usize,
    pub end: usize,
    /// The words the review looks for to open it there, which of their occurrences it is, and
    /// when it is said in a recording.
    pub words: String,
    pub nth: u32,
    pub at_ms: Option<u64>,
    /// Every page of it was reviewed.
    pub reviewed: bool,
}

impl Reading {
    pub fn push(&mut self, passage: &Arc<Passage>) {
        for (part, said) in passage.parts.iter().enumerate() {
            let text = shown(&said.text);
            let words = words(&text, SPELLING.old);
            let from = self.words.len();
            self.words.extend(words.iter().map(|w| {
                let mut word = Vec::new();
                key(&text[w.start..w.end], SPELLING, &mut word);
                word
            }));
            self.pages.push(ReadPage {
                passage: passage.clone(),
                part,
                text,
                words,
                from,
            });
        }
    }

    /// Where some words stand in it, one after the other: those chosen in the review, the first
    /// or the last of which may be cut in the middle.
    pub fn find(&self, words: &[Vec<char>]) -> Option<Range<usize>> {
        let n = words.len();
        [
            (0, n),
            (1, n),
            (0, n.saturating_sub(1)),
            (1, n.saturating_sub(1)),
        ]
        .into_iter()
        .filter(|(from, to)| from < to)
        .find_map(|(from, to)| {
            let words = &words[from..to];
            let mut places = self.words.windows(words.len());
            let at = places.position(|w| w == words)?;
            Some(at..at + words.len())
        })
    }

    fn page(&self, word: usize) -> &ReadPage {
        let after = self.pages.partition_point(|p| p.from <= word);
        &self.pages[after.saturating_sub(1)]
    }

    /// The text of some words as it reads: lines joined, the words broken across them too, and
    /// each paragraph on a line of its own. With what follows them up to the next word when the
    /// text goes `on`, else with the punctuation that closes them.
    pub fn text(&self, words: Range<usize>, on: bool) -> String {
        let mut out = String::new();
        let mut at = words.start;
        while at < words.end {
            let page = self.page(at);
            let to = words.end.min(page.from + page.words.len());
            let start = page.words[at - page.from].start;
            let end = match page.words.get(to - page.from) {
                Some(next) if on => next.start,
                None if on || to < words.end => page.text.len(),
                _ => closed(&page.text, page.words[to - page.from - 1].end),
            };
            if !out.is_empty() && !out.ends_with(char::is_whitespace) {
                // A sentence that runs over the page goes on.
                let goes_on = page.text[start].is_lowercase();
                out.push(if goes_on { ' ' } else { '\n' });
            }
            tidy(&page.text[start..end], &mut out);
            at = to;
        }
        out
    }

    /// The whole of it as it reads.
    pub fn whole(&self) -> String {
        self.text(0..self.words.len(), false)
    }

    /// Where a passage stands: some of the document's words.
    pub fn standing(&self, words: Range<usize>) -> Option<Standing> {
        if words.is_empty() || words.end > self.words.len() {
            return None;
        }
        let (first, last) = (self.page(words.start), self.page(words.end - 1));
        let start = first.words.get(words.start - first.from)?.start;
        let end = last.words.get(words.end - 1 - last.from)?.end;
        let held = first.from + first.words.len();
        let to = words.end.min(held).min(words.start + FIRST);
        let said = line(&first.text[start..first.words.get(to - 1 - first.from)?.end]);
        let part: &PassagePart = first.passage.parts.get(first.part)?;
        let (nth, at_ms) = placed(&first.passage, part, &said, start);
        let within = |p: &&ReadPage| p.from < words.end && p.from + p.words.len() > words.start;
        Some(Standing {
            first: first.passage.clone(),
            last: last.passage.clone(),
            start,
            end,
            words: said,
            nth,
            at_ms,
            reviewed: self.pages.iter().filter(within).all(|p| p.passage.reviewed),
        })
    }
}

/// Where what closes a word ends, from the end of the word: a full stop, a closing mark after
/// its space, but not what opens or belongs to the word that comes next.
fn closed(text: &[char], from: usize) -> usize {
    let after = text[from..].iter();
    let marks = after
        .take_while(|c| !c.is_alphanumeric() && !"\n«([“„-'’".contains(**c))
        .count();
    let mut end = from + marks;
    while end > from && text[end - 1].is_whitespace() {
        end -= 1;
    }
    end
}

/// Writes a text after `out` as it reads: a word broken across lines whole, the lines of a
/// paragraph joined, a blank line one line break.
fn tidy(text: &[char], out: &mut String) {
    let mut at = 0;
    while at < text.len() {
        let c = text[at];
        let spaces = |from: usize| {
            text[from..]
                .iter()
                .take_while(|c| c.is_whitespace())
                .count()
        };
        if c.is_whitespace() {
            let n = spaces(at);
            let lines = text[at..at + n].iter().filter(|c| **c == '\n').count();
            out.push(if lines > 1 { '\n' } else { ' ' });
            at += n;
            continue;
        }
        if matches!(c, '-' | '\u{2010}' | '\u{2011}' | '¬' | '=') {
            let n = spaces(at + 1);
            let next = text.get(at + 1 + n);
            let broken = text[at + 1..at + 1 + n].contains(&'\n');
            let before = at > 0 && text[at - 1].is_alphanumeric();
            if broken && before && next.is_some_and(|c| c.is_lowercase()) {
                at += 1 + n;
                continue;
            }
        }
        if c != JOINER {
            out.push(c);
        }
        at += 1;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::{JobId, PassageKey, PieceRef, SetupId, SourceId};

    use super::*;

    fn reading(pages: &[&str]) -> Reading {
        let key = PassageKey {
            job_id: JobId::new(),
            setup_id: SetupId::new(),
            source_id: SourceId::new(),
            index: 0,
        };
        let mut out = Reading::default();
        for (at, text) in pages.iter().enumerate() {
            out.push(&Arc::new(Passage {
                key: PassageKey {
                    index: at as u32,
                    ..key
                },
                stamp: String::new(),
                piece: PieceRef::page(at as u32 + 1),
                reviewed: at == 0,
                corrected: false,
                words: 0,
                parts: vec![PassagePart {
                    field: None,
                    entry: None,
                    entry_number: None,
                    reason: false,
                    text: (*text).into(),
                    lines: Vec::new(),
                    by_hand: Vec::new(),
                }],
            }));
        }
        out
    }

    #[test]
    fn a_text_reads_in_paragraphs_over_its_pages() {
        let r = reading(&[
            "Tabaski.\n\nLa commu-\nnauté de Bobo a\ncélébré, dit-on, la fête « dans la joie » \
             (hier",
            "12\nsoir). L'imam parle.",
        ]);
        let n = r.words.len();
        assert_eq!(
            r.text(0..n, false),
            "Tabaski.\nLa communauté de Bobo a célébré, dit-on, la fête « dans la joie » (hier\n12 \
             soir). L'imam parle."
        );
        assert_eq!(r.text(1..3, true), "La communauté ");
        assert_eq!(r.text(10..14, false), "fête « dans la joie »");
        assert_eq!(r.text(3..8, false), "de Bobo a célébré, dit");
    }

    #[test]
    fn a_passage_is_placed_by_its_pages() {
        let r = reading(&["Un deux trois. Un deux quatre", "cinq six"]);
        let at = r.standing(3..8).unwrap();
        assert_eq!((at.first.key.index, at.last.key.index), (0, 1));
        assert_eq!((at.start, at.end), (15, 8));
        assert_eq!((at.words.as_str(), at.nth), ("Un deux quatre", 0));
        assert!(!at.reviewed && r.standing(0..3).unwrap().reviewed);
        let at = r.standing(3..5).unwrap();
        assert_eq!((at.words.as_str(), at.nth), ("Un deux", 1));
    }

    #[test]
    fn words_chosen_are_found_though_the_first_or_last_is_cut() {
        let r = reading(&["Les fidèles ont prié", "pour la paix"]);
        assert_eq!(r.find(&compared("fidèles ont prié pour")), Some(1..5));
        assert_eq!(r.find(&compared("dèles ont prié pour la pa")), Some(2..6));
        assert_eq!(r.find(&compared("autre chose")), None);
        assert_eq!(r.find(&[]), None);
    }
}
