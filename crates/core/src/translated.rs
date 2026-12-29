//! What in a translation is worth reading against its original (#679): paragraphs of the original
//! that nothing seems to translate, a number the translation does not hold where the original has
//! it, a term of the glossary sent with the page that it uses nowhere, a page much shorter or
//! longer than the others.
//!
//! Each is told from the two texts alone, on this computer, and read again whenever either
//! changes. It asks for a look, and says nothing of what a translation is worth: a passage that
//! none of them names is not vouched for, and one that is named is often right (a distance
//! converted, a number written in words). Only what the researcher looked at and found right is kept
//! ([`TranslationDoubt::key`]).

use std::collections::HashSet;
use std::ops::Range;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::alphabets::{Alphabet, main_alphabet};
use crate::fingerprint::sha256_hex;
use crate::glossary::Term;
use crate::regions::TextSpan;
use crate::{JobId, SetupId, Signal, SourceId, Timestamp};

mod matched;
mod numbers;
mod passages;
mod terms;

use matched::matched;
use numbers::{Held, Number};
use passages::Passage;

/// Raised when a translation may be told to hold something else to look at: written in the report,
/// so that two can be compared.
pub const CHECKS: u32 = 1;

/// The shortest paragraph that is missed: a heading, a page's number or a signature may be left
/// out or joined to another for good reasons.
const MISSED_FROM: u32 = 60;
/// The shortest page whose length says something, in characters of the original.
const LENGTH_FROM: usize = 400;
/// How many such pages say what is usual ([`Usual::of`]).
const USUAL_FROM: usize = 5;
/// How far from the usual a page's length is told, shorter and longer. Of 7,506 pages translated by
/// people into 54 languages, two are past it, one of them cut short.
const SHORT: f32 = 0.6;
const LONG: f32 = 1.67;
/// The share of the numbers looked for that a translation lacks in figures, past which it is one
/// that writes them in words, once there are this many. Of the numbers of French texts, those into
/// Arabic and six languages of Africa lack 14% at most, into Yoruba 39%, into Dyula 63%.
const IN_WORDS: f32 = 0.25;
const NUMBERS_FROM: u32 = 20;
/// How much longer than it is a translation that lost a passage would have been.
const WHOLE: [f32; 6] = [1.0, 1.15, 1.33, 1.6, 2.0, 2.7];

/// One thing to look at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TranslationDoubt {
    pub about: TranslationDoubtAbout,
    /// The passage of the original it stands in.
    pub original: TextSpan,
    /// The number or the term itself, in that passage.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub named: Option<TextSpan>,
    /// The passage of the translation that stands for it. Empty where none does: the place it
    /// would have.
    pub translation: TextSpan,
    /// The same as long as the passage and its translation keep their words: what the researcher
    /// found right is known by it, and is asked about again once either changed.
    pub key: String,
    /// The researcher looked, and found the translation right.
    #[serde(default)]
    pub accepted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TranslationDoubtAbout {
    /// Paragraphs of the original, one after the other, that nothing seems to translate.
    Paragraphs { count: u32 },
    /// A number that the passage translating it does not hold, and those that this passage holds
    /// and the original does not.
    Number {
        written: String,
        instead: Vec<String>,
    },
    /// A term of the glossary sent with the page, as the page writes it, whose translation is
    /// nowhere in the page's.
    Term {
        written: String,
        translation: String,
    },
    /// The whole page is so long, in percent of what is usual here; 0 for one left empty.
    Length { percent: u32 },
}

impl TranslationDoubtAbout {
    /// Every kind, as serialised, in the order they are listed.
    pub const KINDS: [&'static str; 4] = ["paragraphs", "number", "term", "length"];

    pub fn kind(&self) -> &'static str {
        match self {
            Self::Paragraphs { .. } => "paragraphs",
            Self::Number { .. } => "number",
            Self::Term { .. } => "term",
            Self::Length { .. } => "length",
        }
    }

    /// In English, for a report: what it is, the words of the original it is about, and those the
    /// translation has or should have instead.
    pub fn said(&self) -> [String; 3] {
        match self {
            Self::Paragraphs { count: 1 } => [
                "a paragraph that nothing seems to translate".into(),
                String::new(),
                String::new(),
            ],
            Self::Paragraphs { count } => [
                format!("{count} paragraphs that nothing seems to translate"),
                String::new(),
                String::new(),
            ],
            Self::Number { written, instead } => [
                "a number that is not in the translation".into(),
                written.clone(),
                instead.join("; "),
            ],
            Self::Term {
                written,
                translation,
            } => [
                "a term whose translation in the glossary is not used".into(),
                written.clone(),
                translation.clone(),
            ],
            Self::Length { percent } => [
                format!("the length of the page: {percent}% of the usual"),
                String::new(),
                String::new(),
            ],
        }
    }
}

/// What a page is still to be looked at for, as the review queue counts it; none once each was
/// found right.
pub fn signal(doubts: &[TranslationDoubt]) -> Option<Signal> {
    let (mut paragraphs, mut numbers, mut terms, mut length) = (0, 0, 0, None);
    let left = doubts.iter().filter(|doubt| !doubt.accepted);
    left.for_each(|doubt| match &doubt.about {
        TranslationDoubtAbout::Paragraphs { count } => paragraphs += count,
        TranslationDoubtAbout::Number { .. } => numbers += 1,
        TranslationDoubtAbout::Term { .. } => terms += 1,
        TranslationDoubtAbout::Length { percent } => length = Some(*percent),
    });
    let any = paragraphs + numbers + terms > 0 || length.is_some();
    any.then_some(Signal::Translation {
        paragraphs,
        numbers,
        terms,
        length,
    })
}

/// Something told of a translation that the researcher looked at and found right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedDoubt {
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// The piece of the source, from 0.
    pub index: u32,
    /// What it was, by its key ([`TranslationDoubt::key`]).
    pub key: String,
    pub accepted_at: Timestamp,
}

/// What a page says of the others of its document: how long it is, in characters, as it was read
/// and as the model translated it, and how many of its numbers are there in figures; a
/// transcript's times and speakers left aside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageMeasure {
    original: usize,
    translated: usize,
    /// Its numbers that are looked for in a translation, and those that are not in its own.
    numbers: u32,
    not_held: u32,
    /// The alphabet the page is mostly written in: a page in Chinese is half as long as its
    /// translation, whatever the others of the job are.
    pub alphabet: Option<Alphabet>,
}

impl PageMeasure {
    pub fn of(original: &str, translation: &str) -> Self {
        let (from, to) = (passages::numbers(original), passages::numbers(translation));
        let held = Held::of(translation, &to);
        let looked_for = from.iter().filter(|number| number.told());
        let mut numbers = 0;
        let not_held = looked_for
            .inspect(|_| numbers += 1)
            .filter(|number| !held.has(number))
            .count() as u32;
        Self {
            original: passages::length(original),
            translated: passages::length(translation),
            numbers,
            not_held,
            alphabet: main_alphabet(original),
        }
    }

    /// Whether it says something of what is usual for a page written in `alphabet`.
    pub fn tells_of(&self, alphabet: Option<Alphabet>) -> bool {
        self.original >= LENGTH_FROM && self.translated > 0 && self.alphabet == alphabet
    }
}

/// What is usual of a page's translation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Usual {
    /// How long it is for each character of its original.
    length: f32,
    /// It writes many of its numbers in words, as one into Yoruba or Dyula does: a number it has
    /// not in figures says nothing, unless another stands there.
    in_words: bool,
}

impl Usual {
    /// What is usual for a page written in `alphabet`, by the pages one model translated of its
    /// document, or of its job; `None` when fewer than five of them say
    /// ([`PageMeasure::tells_of`]).
    pub fn of<'a>(
        alphabet: Option<Alphabet>,
        pages: impl IntoIterator<Item = &'a PageMeasure>,
    ) -> Option<Self> {
        let telling = pages.into_iter().filter(|page| page.tells_of(alphabet));
        let (mut numbers, mut not_held) = (0, 0);
        let mut ratios: Vec<f32> = telling
            .map(|page| {
                numbers += page.numbers;
                not_held += page.not_held;
                page.translated as f32 / page.original as f32
            })
            .collect();
        ratios.sort_by(f32::total_cmp);
        (ratios.len() >= USUAL_FROM).then(|| Self {
            length: ratios[ratios.len() / 2],
            in_words: numbers >= NUMBERS_FROM && not_held as f32 > numbers as f32 * IN_WORDS,
        })
    }

    /// The same as long as it says the same of a page.
    pub fn mark(&self) -> String {
        format!("{}{}", self.length.to_bits(), u8::from(self.in_words))
    }
}

/// What a page's translation is to be looked at for, in the order of the page.
pub fn doubts(
    original: &str,
    translation: &str,
    terms: &[Term],
    usual: Option<Usual>,
) -> Vec<TranslationDoubt> {
    if original.trim().is_empty() {
        return Vec::new();
    }
    let (from, to) = passages::both(original, translation);
    let page = Page {
        original,
        translation,
        from: &from,
        to: &to,
    };
    let (length, translated) = (passages::length(original), passages::length(translation));
    if translated == 0 {
        return vec![page.whole(0)];
    }
    // Alone, a page says what is usual only once what it lost is set aside: of the lengths it may
    // have had whole, the one its passages match best.
    let own = translated as f32 / length.max(1) as f32;
    let ratios = match usual {
        Some(usual) => vec![usual.length],
        None => WHOLE.map(|more| own * more).to_vec(),
    };
    let matches = ratios
        .into_iter()
        .filter_map(|ratio| matched(&from, &to, ratio))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let matches = matches.map(|(_, matches)| matches).unwrap_or_default();
    let mut out = Vec::new();
    page.missed(&matches, &mut out);
    if out.is_empty() {
        out.extend(usual.and_then(|usual| page.length(usual, length, own)));
    }
    page.numbers(
        &matches,
        usual.is_some_and(|usual| usual.in_words),
        &mut out,
    );
    page.terms(&matches, terms, &mut out);
    out.sort_by_key(|d| {
        let at = d.named.unwrap_or(d.original);
        (at.start, at.end)
    });
    out
}

/// A page and its translation, cut into passages.
struct Page<'a> {
    original: &'a str,
    translation: &'a str,
    from: &'a [Passage<'a>],
    to: &'a [Passage<'a>],
}

impl Page<'_> {
    /// What is told of a passage of the original, from byte to byte, and of the one that stands
    /// for it: of the words `named` in it, for a number or a term.
    fn doubt(
        &self,
        about: TranslationDoubtAbout,
        original: Range<usize>,
        named: Option<Range<usize>>,
        translation: Range<usize>,
    ) -> TranslationDoubt {
        let of = match &about {
            TranslationDoubtAbout::Number { written, .. } => written.as_str(),
            TranslationDoubtAbout::Term { translation, .. } => translation.as_str(),
            _ => "",
        };
        let passages = [
            &self.original[original.clone()],
            &self.translation[translation.clone()],
        ];
        let said = [about.kind(), of, passages[0], passages[1]]
            .map(tidy)
            .join("\0");
        TranslationDoubt {
            original: span(self.original, original),
            named: named.map(|named| span(self.original, named)),
            translation: span(self.translation, translation),
            key: sha256_hex(said.as_bytes())[..16].to_string(),
            accepted: false,
            about,
        }
    }

    /// The paragraphs that nothing stands for, those one after the other told together.
    fn missed(&self, matches: &[matched::Match], out: &mut Vec<TranslationDoubt>) {
        let mut at = 0;
        while at < matches.len() {
            let run = matches[at..]
                .iter()
                .take_while(|m| m.translation.is_empty())
                .count();
            if run == 0 {
                at += 1;
                continue;
            }
            let from = matches[at].original.start;
            let lost = &self.from[from..from + run];
            let place = matches[at].translation.start;
            at += run;
            let missed: Vec<&Passage<'_>> =
                lost.iter().filter(|p| p.chars >= MISSED_FROM).collect();
            let (Some(first), Some(last)) = (missed.first(), missed.last()) else {
                continue;
            };
            // Where it would stand: after the passage before.
            let place = match place.checked_sub(1).and_then(|before| self.to.get(before)) {
                Some(before) => before.at + before.words.len(),
                None => 0,
            };
            out.push(self.doubt(
                TranslationDoubtAbout::Paragraphs {
                    count: missed.len() as u32,
                },
                first.at..last.at + last.words.len(),
                None,
                place..place,
            ));
        }
    }

    /// Where the passages of a range stand in a text, from the first to the last.
    fn stretch(passages: &[Passage<'_>]) -> Range<usize> {
        match (passages.first(), passages.last()) {
            (Some(first), Some(last)) => first.at..last.at + last.words.len(),
            _ => 0..0,
        }
    }

    /// The numbers that the passage translating theirs does not hold; `in_words`, only those that
    /// another number stands for.
    fn numbers(&self, matches: &[matched::Match], in_words: bool, out: &mut Vec<TranslationDoubt>) {
        let all: Vec<&Number<'_>> = self.from.iter().flat_map(|p| &p.numbers).collect();
        let translated: Vec<&Number<'_>> = self.to.iter().flat_map(|p| &p.numbers).collect();
        for m in matches.iter().filter(|m| !m.translation.is_empty()) {
            let (from, to) = (
                &self.from[m.original.clone()],
                &self.to[m.translation.clone()],
            );
            let translation = Self::stretch(to);
            let theirs: Vec<&Number<'_>> = to.iter().flat_map(|p| &p.numbers).collect();
            let words = &self.translation[translation.clone()];
            let held = Held::of(words, theirs.iter().copied());
            let mut told: Vec<&Number<'_>> = Vec::new();
            for passage in from {
                for number in passage.numbers.iter().filter(|n| n.told()) {
                    if held.has(number) || told.iter().any(|t| t.same(number)) {
                        continue;
                    }
                    // Elsewhere in the page as often as the original has it: the passages were
                    // matched otherwise than they were translated.
                    let times =
                        |numbers: &[&Number<'_>]| numbers.iter().filter(|n| n.same(number)).count();
                    if times(&translated) >= times(&all) {
                        continue;
                    }
                    let ours = Held::of("", from.iter().flat_map(|p| &p.numbers));
                    let instead = theirs.iter().filter(|n| n.told() && !ours.has(n));
                    let mut instead: Vec<String> = instead.map(|n| n.written.to_string()).collect();
                    let mut seen = HashSet::new();
                    instead.retain(|n| seen.insert(n.clone()));
                    if in_words && instead.is_empty() {
                        continue;
                    }
                    told.push(number);
                    let at = passage.at + number.at;
                    out.push(self.doubt(
                        TranslationDoubtAbout::Number {
                            written: number.written.to_string(),
                            instead,
                        },
                        passage.at..passage.at + passage.words.len(),
                        Some(at..at + number.written.len()),
                        translation.clone(),
                    ));
                }
            }
        }
    }

    fn terms(&self, matches: &[matched::Match], terms: &[Term], out: &mut Vec<TranslationDoubt>) {
        for term in terms {
            if terms::used(&term.translation, self.translation) {
                continue;
            }
            let found = term
                .written
                .iter()
                .find_map(|w| Some((self.original.find(w.as_str())?, w)));
            let written = found.map_or(&term.written[0], |(_, written)| written);
            let named = found.map(|(at, written)| at..at + written.len());
            let passage = named.as_ref().and_then(|named| {
                let holds = |p: &Passage<'_>| (p.at..p.at + p.words.len()).contains(&named.start);
                self.from.iter().position(holds)
            });
            // Cut at a line's end, it is not found as it is written: the page as a whole is given.
            let (original, translation) = match passage {
                Some(n) => {
                    let to = matches.iter().find(|m| m.original.contains(&n));
                    let to = to.map(|m| Self::stretch(&self.to[m.translation.clone()]));
                    (Self::stretch(&self.from[n..=n]), to.unwrap_or(0..0))
                }
                None => (0..self.original.len(), 0..self.translation.len()),
            };
            out.push(self.doubt(
                TranslationDoubtAbout::Term {
                    written: written.clone(),
                    translation: term.translation.clone(),
                },
                original,
                named,
                translation,
            ));
        }
    }

    fn length(&self, usual: Usual, length: usize, own: f32) -> Option<TranslationDoubt> {
        let part = own / usual.length;
        let told = length >= LENGTH_FROM && !(SHORT..=LONG).contains(&part);
        told.then(|| self.whole((part * 100.0).round() as u32))
    }

    /// The length of the whole page, which a correction of any part of it may change.
    fn whole(&self, percent: u32) -> TranslationDoubt {
        self.doubt(
            TranslationDoubtAbout::Length { percent },
            0..self.original.len(),
            None,
            0..self.translation.len(),
        )
    }
}

fn tidy(words: &str) -> String {
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Bytes of a text as the interface counts them.
fn span(text: &str, bytes: Range<usize>) -> TextSpan {
    let units = |text: &str| text.encode_utf16().count() as u32;
    let start = units(&text[..bytes.start]);
    TextSpan {
        start,
        end: start + units(&text[bytes]),
    }
}

#[cfg(test)]
mod tests;
