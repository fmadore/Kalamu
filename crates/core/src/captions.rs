//! Subtitles made outside Kalamu, read as the timed lines of a transcript (#674): SRT and
//! WebVTT, the two formats Kalamu writes itself.
//!
//! What is read is what the file says: each cue's own times, its words with their line breaks,
//! its number or name, and who speaks where the file names them. Nothing is moved, joined or
//! left out without being told ([`CaptionNote`]), and a file with a cue that cannot be read is
//! refused with the line to put right ([`CaptionFault`]) rather than read without it.
//!
//! - [`file`] cuts the file into its cues, and [`times`] reads a cue's line of times;
//! - [`words`] takes the formatting out of a cue's words, and reads its voices;
//! - [`names`] finds the speakers a file names in the words themselves;
//! - [`lines`] sets the cues out as a transcript's parts, and keeps their times when the
//!   researcher corrects them;
//! - [`told`] gathers what the researcher is told.

mod file;
pub mod lines;
mod names;
mod times;
mod told;
mod words;

use std::fmt;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::text_reading::{self, TextReading};
use crate::{LanguageCode, Timestamp};
use file::File;
use told::Notes;

/// The faults listed of a refused file, the first ones; the rest are counted.
const LISTED: usize = 20;
/// The cues shown from the start of a file, and from its end, before it is imported.
const SHOWN: usize = 3;
/// The two kinds of subtitle files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CaptionFormat {
    Srt,
    Vtt,
}

impl CaptionFormat {
    /// The name the format goes by.
    pub fn name(self) -> &'static str {
        match self {
            Self::Srt => "SRT",
            Self::Vtt => "WebVTT",
        }
    }
}

/// A subtitle file as it is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Captions {
    pub format: CaptionFormat,
    pub read_as: TextReading,
    /// The language a WebVTT file says it is in.
    pub language: Option<LanguageCode>,
    /// Every cue with words, in the file's order.
    pub cues: Vec<Cue>,
    pub notes: Vec<CaptionNote>,
}

/// One subtitle: words shown from one time to another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct Cue {
    /// Its place among the file's cues, from 1.
    pub number: u32,
    /// What the file calls it: an SRT file's number, a WebVTT file's name.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub id: Option<String>,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    /// Who speaks, where the file names one voice.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub speaker: Option<String>,
    /// Its words, their line breaks kept.
    pub text: String,
    /// The line of the file its times are on, from 1.
    pub line: u32,
}

/// Something a researcher is told of a subtitle file before it is imported. It never keeps the
/// file from being imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CaptionNote {
    pub about: CaptionMatter,
    /// How many cues it is true of; comments and styles are counted themselves.
    pub count: u32,
    /// The first of those cues.
    pub first: Vec<CueAt>,
}

/// Where a cue is to be found: its place, its line in the file and when it is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CueAt {
    pub number: u32,
    pub line: u32,
    #[ts(type = "number")]
    pub start_ms: u64,
}

/// What a [`CaptionNote`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CaptionMatter {
    /// Begins before an earlier cue has ended, as when people speak over each other. Both keep
    /// their times.
    Overlap,
    /// Begins before the cue above it in the file does. The file's order is kept.
    OutOfOrder,
    /// Ends when it begins.
    NoLength,
    /// Has no words: left out.
    NoWords,
    /// Has words after an empty line, where a player would stop reading. They are kept with it.
    EmptyLine,
    /// Several people speak in it. Their names are written among its words.
    SeveralVoices,
    /// Has italics, colours or the time of each word, which are not kept.
    Formatting,
    /// Says where it stands on the screen, which is not kept.
    Position,
    /// Words of the file that belong to no cue: a title, comments. Not kept.
    Comments,
    /// Styles and regions of the screen a WebVTT file defines. Not kept.
    Styles,
    /// Has a time with one or two digits after the comma, read as tenths or hundredths.
    ShortFraction,
    /// Begins with the words the cue before ended on, as subtitles made by a machine as the
    /// recording plays do: those words are there more than once.
    Rolling,
}

impl CaptionMatter {
    /// Whether what it is about was in the file and is not in what Kalamu keeps of it: what a
    /// transcript's provenance says was left out.
    pub fn left_out(self) -> bool {
        matches!(
            self,
            Self::NoWords | Self::Formatting | Self::Position | Self::Comments | Self::Styles
        )
    }
}

/// What keeps a subtitle file from being imported, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CaptionFault {
    /// No line of the file holds a cue's two times.
    NoCues,
    /// A cue's times cannot be read.
    Times {
        number: u32,
        line: u32,
        found: String,
    },
    /// A cue ends before it begins.
    EndsBefore {
        number: u32,
        line: u32,
        found: String,
    },
    /// A cue's number stands without times under it.
    NoTimes {
        number: u32,
        line: u32,
        found: String,
    },
}

impl fmt::Display for CaptionFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoCues => write!(f, "no line of the file holds a subtitle's times"),
            Self::Times {
                number,
                line,
                found,
            } => write!(
                f,
                "subtitle {number}, line {line}: its times cannot be read: {found}"
            ),
            Self::EndsBefore {
                number,
                line,
                found,
            } => write!(
                f,
                "subtitle {number}, line {line}: it ends before it begins: {found}"
            ),
            Self::NoTimes {
                number,
                line,
                found,
            } => write!(
                f,
                "subtitle {number}, line {line}: no times under its number: {found}"
            ),
        }
    }
}

/// A subtitle file that is not imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, thiserror::Error)]
#[error("{}", .faults.iter().map(ToString::to_string).collect::<Vec<_>>().join("; "))]
#[ts(export)]
pub struct CaptionsRefused {
    /// The first faults found, in the file's order.
    pub faults: Vec<CaptionFault>,
    /// How many there are in all.
    pub count: u32,
}

/// A name the file gives a speaker, and how many cues it opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct NameFound {
    pub name: String,
    pub cues: u32,
}

/// What a researcher sees of a subtitle file before it is imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CaptionsPreview {
    pub format: CaptionFormat,
    pub read_as: TextReading,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<LanguageCode>,
    pub cues: u32,
    /// The first cues and the last, none twice.
    pub first: Vec<Cue>,
    pub last: Vec<Cue>,
    /// When the first cue begins and the last ends.
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    /// The speakers the file names as such, in the order they speak.
    pub voices: Vec<NameFound>,
    /// The names written among the words, before a colon or in brackets: speakers if the
    /// researcher says so.
    pub names: Vec<NameFound>,
    pub notes: Vec<CaptionNote>,
}

/// How a transcript came from a subtitle file, for its provenance: written once, when it is
/// imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportedCaptions {
    pub format: CaptionFormat,
    pub imported_at: Timestamp,
    pub cues: u32,
    #[ts(type = "number")]
    pub start_ms: u64,
    #[ts(type = "number")]
    pub end_ms: u64,
    /// The language the file says it is in, or the researcher.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub language: Option<LanguageCode>,
    /// The names the researcher had read as speakers, that the file writes among the words.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub names_read_as_speakers: Vec<String>,
    /// What the file has and the transcript does not, and what was found odd in it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<CaptionCount>>")]
    pub notes: Vec<CaptionCount>,
}

/// A [`CaptionNote`] as it is kept: its matter and how often.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CaptionCount {
    pub about: CaptionMatter,
    pub count: u32,
}

/// The subtitles these bytes hold. The file's first words say which of the two formats it is
/// in, whatever its name.
pub fn read(bytes: &[u8]) -> Result<Captions, CaptionsRefused> {
    let read_as = text_reading::reading(bytes);
    let text = text_reading::read_as(bytes, read_as)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let mut file = File::new(&lines);
    file.cut();
    let File {
        format,
        language,
        raw,
        faults,
        comments,
        styles,
        ..
    } = file;
    if raw.is_empty() && faults.is_empty() {
        return Err(refused(vec![CaptionFault::NoCues]));
    }
    if !faults.is_empty() {
        return Err(refused(faults));
    }
    let mut notes = Notes::default();
    let mut cues: Vec<Cue> = Vec::with_capacity(raw.len());
    for cue in raw {
        let at = cue.at();
        let said = words::read(&cue.words, format);
        notes.add(CaptionMatter::NoLength, at, cue.end_ms == cue.start_ms);
        notes.add(CaptionMatter::ShortFraction, at, cue.short);
        notes.add(CaptionMatter::Position, at, cue.placed || said.placed);
        notes.add(CaptionMatter::Formatting, at, said.formatted);
        if said.text.is_empty() {
            notes.add(CaptionMatter::NoWords, at, true);
            continue;
        }
        notes.add(CaptionMatter::EmptyLine, at, cue.parted);
        notes.add(CaptionMatter::SeveralVoices, at, said.several);
        cues.push(Cue {
            number: cue.number,
            id: cue.id.map(str::to_string),
            start_ms: cue.start_ms,
            end_ms: cue.end_ms,
            speaker: said.speaker,
            text: said.text,
            line: cue.line,
        });
    }
    if cues.is_empty() {
        return Err(refused(vec![CaptionFault::NoCues]));
    }
    notes.of_the_order(&cues);
    notes.count(CaptionMatter::Comments, comments);
    notes.count(CaptionMatter::Styles, styles);
    Ok(Captions {
        format,
        read_as,
        language,
        cues,
        notes: notes.0,
    })
}

fn refused(mut faults: Vec<CaptionFault>) -> CaptionsRefused {
    let count = faults.len() as u32;
    faults.truncate(LISTED);
    CaptionsRefused { faults, count }
}

impl Captions {
    /// When the first cue begins and the last to end does.
    pub fn span(&self) -> (u64, u64) {
        let start = self.cues.iter().map(|c| c.start_ms).min();
        let end = self.cues.iter().map(|c| c.end_ms).max();
        (start.unwrap_or_default(), end.unwrap_or_default())
    }

    /// The speakers the file names as such, in the order they speak.
    pub fn voices(&self) -> Vec<NameFound> {
        names::counted(self.cues.iter().filter_map(|c| c.speaker.as_deref()))
    }

    /// What a researcher is shown before importing it.
    pub fn preview(&self) -> CaptionsPreview {
        let (start_ms, end_ms) = self.span();
        let first = self.cues.len().min(SHOWN);
        let last = self.cues.len().saturating_sub(SHOWN).max(first);
        CaptionsPreview {
            format: self.format,
            read_as: self.read_as,
            language: self.language.clone(),
            cues: self.cues.len() as u32,
            first: self.cues[..first].to_vec(),
            last: self.cues[last..].to_vec(),
            start_ms,
            end_ms,
            voices: self.voices(),
            names: names::found(&self.cues),
            notes: self.notes.clone(),
        }
    }

    /// The same subtitles with these names, written among the words, read as the speakers they
    /// open for. A cue where two of them speak keeps both in its words, and is counted with
    /// those where several people do.
    pub fn with_speakers(mut self, names: &[String]) -> Self {
        let mut notes = Notes(std::mem::take(&mut self.notes));
        for cue in &mut self.cues {
            let at = CueAt {
                number: cue.number,
                line: cue.line,
                start_ms: cue.start_ms,
            };
            match names::speaker_of(cue, names) {
                names::Named::One { speaker, text } => {
                    cue.speaker = Some(speaker);
                    cue.text = text;
                }
                names::Named::Several => notes.add(CaptionMatter::SeveralVoices, at, true),
                names::Named::No => {}
            }
        }
        self.notes = notes.0;
        self
    }

    /// What its provenance keeps of it. `names` are those [`Captions::with_speakers`] was given
    /// and `language` the researcher's word on it, before the file's.
    pub fn imported(
        &self,
        at: Timestamp,
        names: &[String],
        language: Option<LanguageCode>,
    ) -> ImportedCaptions {
        let (start_ms, end_ms) = self.span();
        ImportedCaptions {
            format: self.format,
            imported_at: at,
            cues: self.cues.len() as u32,
            start_ms,
            end_ms,
            language: language.or_else(|| self.language.clone()),
            names_read_as_speakers: names.to_vec(),
            notes: self
                .notes
                .iter()
                .map(|n| CaptionCount {
                    about: n.about,
                    count: n.count,
                })
                .collect(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
