//! A subtitle file cut into its cues, line by line, and what is wrong with it.

use super::{CaptionFault, CaptionFormat, CueAt, times};
use crate::LanguageCode;

/// How much of a line a fault quotes.
const QUOTED: usize = 80;

/// A cue as its lines stand in the file, its words not read yet.
pub(super) struct Raw<'a> {
    pub(super) number: u32,
    pub(super) id: Option<&'a str>,
    pub(super) line: u32,
    pub(super) start_ms: u64,
    pub(super) end_ms: u64,
    pub(super) short: bool,
    pub(super) placed: bool,
    pub(super) words: Vec<&'a str>,
    /// An empty line stands among its words.
    pub(super) parted: bool,
}

impl Raw<'_> {
    pub(super) fn at(&self) -> CueAt {
        CueAt {
            number: self.number,
            line: self.line,
            start_ms: self.start_ms,
        }
    }
}

/// A file being cut into its cues, line by line.
pub(super) struct File<'l, 'a> {
    lines: &'l [&'a str],
    pub(super) format: CaptionFormat,
    pub(super) language: Option<LanguageCode>,
    pub(super) raw: Vec<Raw<'a>>,
    pub(super) faults: Vec<CaptionFault>,
    pub(super) comments: u32,
    pub(super) styles: u32,
    /// The cues met so far, those that cannot be read among them.
    number: u32,
    /// The number an SRT file gives the last of them.
    last: Option<u64>,
    /// Whether the last cue met could be read: words after one that could not are its own.
    open: bool,
}

/// What a WebVTT file's block is when it is no cue.
enum Block {
    Comment,
    Style,
}

impl<'l, 'a> File<'l, 'a> {
    pub(super) fn new(lines: &'l [&'a str]) -> Self {
        let first = lines.iter().find(|l| !l.trim().is_empty());
        let vtt = first.is_some_and(|l| title(l).is_some());
        Self {
            lines,
            format: if vtt {
                CaptionFormat::Vtt
            } else {
                CaptionFormat::Srt
            },
            language: None,
            raw: Vec::new(),
            faults: Vec::new(),
            comments: 0,
            styles: 0,
            number: 0,
            last: None,
            open: false,
        }
    }

    /// Goes through the file. A cue begins on its line of times, or on the line right above it
    /// that names it; every other line is the words of the cue before.
    pub(super) fn cut(&mut self) {
        let mut at = if self.format == CaptionFormat::Vtt {
            self.header()
        } else {
            0
        };
        // Whether the line above is empty, or there is none.
        let mut after_empty = true;
        while let Some(&line) = self.lines.get(at) {
            if line.trim().is_empty() {
                after_empty = true;
                at += 1;
                continue;
            }
            let named = times::read(line).is_none()
                && self.timed(at + 1)
                && (after_empty || self.is_next_number(line));
            let on = at + usize::from(named);
            if let Some(read) = self.lines.get(on).and_then(|l| times::read(l)) {
                self.begin(named.then(|| line.trim()), on, read);
                at = on + 1;
            } else if after_empty && let Some(block) = self.block(line) {
                at = self.pass(at, &block);
            } else if after_empty && self.is_next_number(line) {
                self.number_alone(at);
                at += 1;
            } else {
                self.say(line, after_empty);
                at += 1;
            }
            after_empty = false;
        }
    }

    fn timed(&self, at: usize) -> bool {
        self.lines.get(at).is_some_and(|l| times::read(l).is_some())
    }

    /// The lines above a WebVTT file's first cue: its title and settings, up to an empty line.
    fn header(&mut self) -> usize {
        let start = self.lines.iter().position(|l| !l.trim().is_empty());
        let mut at = start.unwrap_or_default();
        if self.lines.get(at).and_then(|l| title(l)) != Some("") {
            self.comments += 1;
        }
        at += 1;
        while let Some(line) = self.lines.get(at) {
            if line.trim().is_empty() || self.timed(at) || self.timed(at + 1) {
                break;
            }
            if !self.setting(line) {
                self.comments += 1;
            }
            at += 1;
        }
        at
    }

    /// Whether a line says what the file is rather than comment on it: `Kind: captions`, or
    /// `Language: fr`, which is kept.
    fn setting(&mut self, line: &str) -> bool {
        let Some((key, value)) = line.split_once(':') else {
            return false;
        };
        let (key, value) = (key.trim(), value.trim());
        if key.eq_ignore_ascii_case("language") {
            self.language = language(value).or(self.language.take());
            return true;
        }
        key.eq_ignore_ascii_case("kind")
    }

    /// What a WebVTT file's block that begins so is, when it is no cue.
    fn block(&self, line: &str) -> Option<Block> {
        if self.format != CaptionFormat::Vtt {
            return None;
        }
        let word = line.split_whitespace().next()?;
        match word {
            "NOTE" => Some(Block::Comment),
            "STYLE" | "REGION" if line.trim() == word => Some(Block::Style),
            _ => None,
        }
    }

    /// Past a comment or a style, up to the empty line that ends it.
    fn pass(&mut self, from: usize, block: &Block) -> usize {
        let mut said = false;
        let mut at = from;
        while let Some(line) = self.lines.get(at) {
            if line.trim().is_empty() {
                break;
            }
            let line = line.strip_prefix("NOTE").unwrap_or(line);
            said |= matches!(block, Block::Comment) && self.setting(line);
            at += 1;
        }
        match block {
            Block::Comment => self.comments += u32::from(!said),
            Block::Style => self.styles += 1,
        }
        at
    }

    /// Whether an SRT file's line is the number after the last cue's.
    fn is_next_number(&self, line: &str) -> bool {
        self.format == CaptionFormat::Srt
            && self.last.is_some_and(|last| number(line) == Some(last + 1))
    }

    /// A cue's number with no times under it: a fault, unless the file ends on it.
    fn number_alone(&mut self, at: usize) {
        let rest = &self.lines[at + 1..];
        if rest.iter().all(|l| l.trim().is_empty()) {
            self.comments += 1;
            return;
        }
        self.number += 1;
        self.last = number(self.lines[at]);
        self.open = false;
        self.faults.push(CaptionFault::NoTimes {
            number: self.number,
            line: at as u32 + 1,
            found: quoted(self.lines[at]),
        });
    }

    fn begin(&mut self, id: Option<&'a str>, on: usize, read: Result<times::Times<'a>, ()>) {
        self.number += 1;
        self.last = id.and_then(number);
        self.open = false;
        let (number, line) = (self.number, on as u32 + 1);
        let found = || quoted(self.lines[on]);
        let fault = match &read {
            Err(()) => CaptionFault::Times {
                number,
                line,
                found: found(),
            },
            Ok(times) if times.end_ms < times.start_ms => CaptionFault::EndsBefore {
                number,
                line,
                found: found(),
            },
            Ok(times) => {
                self.open = true;
                self.raw.push(Raw {
                    number,
                    id,
                    line,
                    start_ms: times.start_ms,
                    end_ms: times.end_ms,
                    short: times.short,
                    placed: times.placed,
                    words: Vec::from_iter((!times.rest.is_empty()).then_some(times.rest)),
                    parted: false,
                });
                return;
            }
        };
        self.faults.push(fault);
    }

    /// A line of words: the last cue's, or, before the first, no cue's.
    fn say(&mut self, line: &'a str, after_empty: bool) {
        match self.raw.last_mut() {
            Some(cue) if self.open => {
                cue.parted |= after_empty && !cue.words.is_empty();
                cue.words.push(line);
            }
            _ if self.number == 0 => self.comments += 1,
            _ => {}
        }
    }
}

/// The number a line is, and nothing else.
fn number(line: &str) -> Option<u64> {
    line.trim().parse().ok()
}

/// What follows `WEBVTT` on a WebVTT file's first line; none for any other file's.
fn title(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("WEBVTT")?;
    (rest.is_empty() || rest.starts_with([' ', '\t'])).then(|| rest.trim())
}

/// The language a file names, by its code: `fr` of `fr-FR`. None for a language's name in full.
fn language(value: &str) -> Option<LanguageCode> {
    let code = value.split(['-', '_']).next()?.trim();
    ((2..=3).contains(&code.len()) && code.chars().all(|c| c.is_ascii_alphabetic()))
        .then(|| LanguageCode::new(code))
}

/// A line of the file as a fault quotes it.
fn quoted(line: &str) -> String {
    let line = line.trim();
    match line.char_indices().nth(QUOTED) {
        Some((end, _)) => format!("{}…", &line[..end]),
        None => line.to_string(),
    }
}
