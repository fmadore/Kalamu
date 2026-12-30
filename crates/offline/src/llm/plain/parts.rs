//! The parts a text to translate is given in, and their translations put back together: a text's
//! paragraphs, or a transcript's sentences, each with the lines it was said in.

use kalamu_core::{
    correction, numbered,
    timed::{append, ends_sentence},
};
use serde_json::{Value, json};

/// A part this long, in bytes, ends with its line whatever the line ends with: a list or an
/// index has no sentence to end with.
const LONG: usize = 2_000;
/// The same for a transcript, some speech engines writing no full stop: its translation is
/// shared out over its lines, and over many would drift from what each says.
pub(super) const LONG_SENTENCE: usize = 600;

/// What a printer or a typist fills a line with, before a page's number or for an answer.
const FILLERS: [char; 12] = ['.', '_', '-', '*', '=', '~', '·', '•', '…', '–', '—', '―'];

/// Some of the text, which must come back.
#[derive(Debug)]
pub(super) struct Part {
    /// What is given of it.
    pub text: String,
    /// It stops in the middle of a sentence, as the last of a page does: an ellipsis is given
    /// after it and taken off its translation. Without one the model went on by itself, "about
    /// 10 people" for "about".
    pub open: bool,
}

impl Part {
    fn new(text: &str, stops: bool) -> Self {
        let mut text = shortened(text);
        let open = stops && says(&text) && !ends_sentence(&text);
        if open {
            text.push_str(" …");
        }
        Self { text, open }
    }

    /// Its translation in what was answered; `None` when nothing was, though it says something.
    pub fn translated(&self, answer: &str) -> Option<String> {
        let mut translation = answer.trim_end();
        if self.open {
            let marks = ["[…]", "[...]", "…", "..."];
            let before = marks.iter().find_map(|mark| translation.strip_suffix(mark));
            translation = before.unwrap_or(translation).trim_end();
        }
        match translation {
            "" if says(&self.text) => None,
            // A row of stars or a page's number has nothing to translate.
            "" => Some(self.text.clone()),
            _ => Some(translation.to_owned()),
        }
    }
}

/// Whether there is a word in it.
fn says(text: &str) -> bool {
    text.contains(char::is_alphabetic)
}

/// What the parts are of, and what puts their translations back together.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Form {
    /// A text, each part with what stood before it: nothing, the end of a line or a blank line.
    Text(Vec<&'static str>),
    /// A transcript, each part with the lines it was said in.
    Lines(Vec<Vec<Line>>),
}

/// A line of a transcript: its number, and how many characters it has.
type Line = (usize, usize);

impl Form {
    /// A text's paragraphs.
    pub fn of_text(text: &str) -> (Self, Vec<Part>) {
        let paragraphs = cut(text);
        // What a page's last paragraph says goes on with the next page, a number after it or not.
        let last = paragraphs.iter().rposition(|part| says(&part.text));
        let parts = paragraphs.iter().enumerate();
        let parts = parts.map(|(i, part)| Part::new(&part.text, part.long || last == Some(i)));
        let parts = parts.collect();
        let before = paragraphs.iter().map(|part| part.before).collect();
        (Self::Text(before), parts)
    }

    /// The sentences of a transcript's lines, as [`kalamu_core::aligned::units`] writes them.
    pub fn of_lines(text: &str) -> (Self, Vec<Part>) {
        let sentences = sentences(text).into_iter();
        let (lines, parts) = sentences
            .map(|(lines, sentence)| (lines, Part::new(&sentence, true)))
            .unzip();
        (Self::Lines(lines), parts)
    }

    /// The field that was asked for, made of the translation of each part.
    pub fn put_back(&self, given: &[String]) -> Value {
        match self {
            Self::Text(before) => {
                let parts = before.iter().zip(given);
                let text: String = parts.flat_map(|(gap, part)| [gap, part.as_str()]).collect();
                json!({ (correction::TEXT): text })
            }
            Self::Lines(lines) => {
                let lines = lines.iter().zip(given).flat_map(|(lines, sentence)| {
                    let lengths: Vec<usize> = lines.iter().map(|(_, length)| *length).collect();
                    let words = spread(sentence, &lengths);
                    lines.iter().zip(words).map(|((number, _), words)| {
                        json!({ (numbered::ID): number.to_string(), (numbered::TEXT): words })
                    })
                });
                json!({ (numbered::LINES): lines.collect::<Vec<_>>() })
            }
        }
    }

    /// Which part of the text something is said of: nothing for a text in one part.
    pub fn place(&self, part: usize) -> String {
        match self {
            Self::Lines(lines) => match lines[part].as_slice() {
                [(first, _), .., (last, _)] => format!(" for lines {first} to {last}"),
                [(only, _)] => format!(" for line {only}"),
                [] => String::new(),
            },
            Self::Text(all) if all.len() == 1 => String::new(),
            Self::Text(all) => format!(" for part {} of {}", part + 1, all.len()),
        }
    }
}

/// A paragraph of a text.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Paragraph {
    /// What stood before it.
    pub before: &'static str,
    pub text: String,
    /// It was ended because it was [`LONG`].
    pub long: bool,
}

/// A text's paragraphs. One ends at a blank line, at a line that ends a sentence (a Word file has
/// its paragraphs on a line each, and a scan its sentences over several), and at any line once it
/// is [`LONG`].
pub(super) fn cut(text: &str) -> Vec<Paragraph> {
    let mut paragraphs: Vec<Paragraph> = Vec::new();
    // What stands before the next one, once the one before it has ended.
    let mut ended = Some("");
    for line in text.lines().map(str::trim_end) {
        if line.is_empty() {
            ended = Some(if paragraphs.is_empty() { "" } else { "\n\n" });
            continue;
        }
        let paragraph = match (ended, paragraphs.pop()) {
            (None, Some(open)) => Paragraph {
                text: open.text + "\n" + line,
                ..open
            },
            (before, one_before) => {
                paragraphs.extend(one_before);
                Paragraph {
                    before: before.unwrap_or_default(),
                    text: line.to_owned(),
                    long: false,
                }
            }
        };
        let long = paragraph.text.len() > LONG;
        ended = (long || ends_sentence(line)).then_some("\n");
        paragraphs.push(Paragraph { long, ..paragraph });
    }
    paragraphs
}

/// A part with each row of dots, lines or stars cut to three of them, spaced or not. Given the
/// forty dots of a table of contents, the model could go on writing dots without end; given
/// three, it gave the whole table back.
pub(super) fn shortened(part: &str) -> String {
    let mut out = String::with_capacity(part.len());
    // The mark the row is of, how many times it has come, and the space after the last.
    let (mut row, mut times, mut space) = (None, 0, "");
    for c in part.chars() {
        if c == ' ' && row.is_some() && space.is_empty() {
            space = " ";
            continue;
        }
        times = if row == Some(c) { times + 1 } else { 1 };
        row = FILLERS.contains(&c).then_some(c);
        if row.is_none() || times <= 3 {
            out.push_str(space);
            out.push(c);
        }
        space = "";
    }
    out + space
}

/// The sentences of a transcript's lines as [`kalamu_core::aligned::units`] writes them, each with the lines
/// it was said in. One ends with a line that ends a sentence, at a blank line, and with any line
/// once it is [`LONG_SENTENCE`].
fn sentences(text: &str) -> Vec<(Vec<Line>, String)> {
    let mut sentences: Vec<(Vec<Line>, String)> = Vec::new();
    let mut ended = true;
    for line in text.lines() {
        let Some((number, words)) = numbered(line) else {
            // A blank line: another person speaks, or the speaker pauses and no full stop is
            // written.
            ended = true;
            continue;
        };
        let line = (number, words.chars().count());
        match sentences.last_mut().filter(|_| !ended) {
            Some((lines, sentence)) => {
                lines.push(line);
                append(sentence, words);
            }
            None => sentences.push((vec![line], words.to_owned())),
        }
        let long = sentences
            .last()
            .is_some_and(|(_, sentence)| sentence.len() > LONG_SENTENCE);
        ended = long || ends_sentence(words);
    }
    sentences
}

/// A line's number and its words, `[12] words`.
fn numbered(line: &str) -> Option<(usize, &str)> {
    let (number, words) = line.strip_prefix('[')?.split_once("] ")?;
    Some((number.parse().ok()?, words))
}

/// A sentence's translation shared out over the lines it was said in, `lengths` long: to each as
/// much of it as the line has of the sentence, cut between two words, after a comma when one is
/// near. A line for which no word is left holds an ellipsis.
pub(super) fn spread(sentence: &str, lengths: &[usize]) -> Vec<String> {
    let mut whole = 0;
    // Each word, and where it ends in the sentence.
    let words = sentence.split_whitespace().map(|word| {
        whole += word.chars().count() + 1;
        (word, whole)
    });
    let words: Vec<(&str, usize)> = words.collect();
    let said = lengths.iter().sum::<usize>().max(1);
    let near = whole / lengths.len().max(1) / 4;
    // How far from `at` a line ends that ends after `to` words, a comma counted nearer.
    let far = |to: usize, at: usize| {
        let (word, end) = words[to - 1];
        let comma = word.ends_with([',', ';', ':', '،', '؛', '፣', '፤', '፥']);
        end.abs_diff(at) + if comma { 0 } else { near }
    };
    let (mut from, mut read) = (0, 0);
    let line = |(i, length): (usize, &usize)| {
        read += length;
        // Each line that follows has a word, at least.
        let follow = lengths.len() - 1 - i;
        let ends = from + 1..=words.len().saturating_sub(follow);
        let to = if follow == 0 {
            words.len()
        } else {
            let nearest = ends.min_by_key(|to| far(*to, whole * read / said));
            nearest.unwrap_or(words.len().min(from + 1))
        };
        let line: Vec<&str> = words[from..to].iter().map(|(word, _)| *word).collect();
        from = to;
        if line.is_empty() {
            "…".to_owned()
        } else {
            line.join(" ")
        }
    };
    lengths.iter().enumerate().map(line).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
