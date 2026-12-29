//! The works a publication cites, read one row per reference (#664): a records analysis
//! ([`crate::records`]) some of whose columns say which part of a reference they hold
//! ([`ReferencePart`]). What reads, reviews and exports a bibliography goes by those parts, never
//! by a prompt's name, so a researcher's own version of the prompt, its columns renamed, is one
//! still.
//!
//! - [`gathered`] makes a document's references from its pages' rows: an entry a page break cut,
//!   or that was read as two, is one reference; each has its key, its cells and what there is to
//!   check of it.
//! - [`edit`] makes one change to them, in the pages' corrected answers: the model's own rows are
//!   never changed.
//! - [`keys`] gives each row the citation key it keeps, whatever is corrected or left out.
//! - [`doubts`] says why a reference is to be checked against its page, from what the model said
//!   of it and from what its printed words do not hold.
//! - [`names`] reads who made a work: a name's parts, *et al.*, and the dash that stands for the
//!   authors of the reference before.
//! - [`DocumentReferences`] is what a document's files are made from, whatever their format.
//! - [`printed_at`] proposes the pages a document's bibliography is on, from their text.
//!
//! Nothing here looks a work up: a reference says what the publication prints and what the
//! researcher typed.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::records::{columns, is_records};
use crate::{AnalysisSchema, ExportFormat, Field, FieldKind, FieldValue, PieceRef};

pub mod doubts;
pub mod edit;
mod files;
pub mod gathered;
pub mod keys;
mod merged;
pub mod names;
mod printed_at;

pub use doubts::Doubt;
pub use edit::{ReferenceAt, ReferenceEdit, ReferenceEditError};
pub use files::{
    DocumentReferences, Listed, ProvenanceReference, ProvenanceReferences, ReferenceLosses,
    UnreadPage,
};
pub use gathered::{PageRows, gathered};
pub use printed_at::{PrintedAt, printed_at};

/// The part of a reference a column holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReferencePart {
    /// The reference exactly as printed: what every other part is checked against.
    Printed,
    /// What the work is: an article, a book, a chapter ([`WorkKind`]).
    Kind,
    /// Who wrote it, in order, each `Family, Given`; an organisation as it is named.
    Authors,
    Editors,
    Translators,
    /// Its title, with its subtitle.
    Title,
    /// The journal, book, newspaper or site it is in.
    Container,
    /// The series it belongs to.
    Series,
    /// Its date as printed.
    Date,
    Volume,
    Issue,
    /// The pages it is on in what contains it.
    Pages,
    Edition,
    /// Its publisher; a thesis's university, a report's institution.
    Publisher,
    Place,
    Doi,
    Isbn,
    Issn,
    Url,
    /// When its address was consulted, as printed.
    Accessed,
    /// The language it is in, when the reference says so.
    Language,
    /// What the model is unsure of, in its words; empty when nothing.
    Doubt,
}

impl ReferencePart {
    pub const ALL: [Self; 22] = [
        Self::Printed,
        Self::Kind,
        Self::Authors,
        Self::Editors,
        Self::Translators,
        Self::Title,
        Self::Container,
        Self::Series,
        Self::Date,
        Self::Volume,
        Self::Issue,
        Self::Pages,
        Self::Edition,
        Self::Publisher,
        Self::Place,
        Self::Doi,
        Self::Isbn,
        Self::Issn,
        Self::Url,
        Self::Accessed,
        Self::Language,
        Self::Doubt,
    ];

    /// Its name in files and on the command line, as it is stored: `container`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Printed => "printed",
            Self::Kind => "kind",
            Self::Authors => "authors",
            Self::Editors => "editors",
            Self::Translators => "translators",
            Self::Title => "title",
            Self::Container => "container",
            Self::Series => "series",
            Self::Date => "date",
            Self::Volume => "volume",
            Self::Issue => "issue",
            Self::Pages => "pages",
            Self::Edition => "edition",
            Self::Publisher => "publisher",
            Self::Place => "place",
            Self::Doi => "doi",
            Self::Isbn => "isbn",
            Self::Issn => "issn",
            Self::Url => "url",
            Self::Accessed => "accessed",
            Self::Language => "language",
            Self::Doubt => "doubt",
        }
    }

    /// Whether it lists people or organisations.
    pub fn is_names(self) -> bool {
        matches!(self, Self::Authors | Self::Editors | Self::Translators)
    }

    /// Whether it is an identifier or an address, written without spaces.
    pub fn is_address(self) -> bool {
        matches!(self, Self::Doi | Self::Isbn | Self::Issn | Self::Url)
    }
}

/// The formats a bibliography starts with: the file reference managers read, and the table that
/// says where each reference was read.
pub const STARTING_FORMATS: [ExportFormat; 2] = [ExportFormat::Bibtex, ExportFormat::Xlsx];

/// Whether an analysis of these fields reads a bibliography: one row per entry, some of its
/// columns the parts of a reference.
pub fn is_bibliography(schema: &AnalysisSchema) -> bool {
    is_records(schema) && columns(schema).iter().any(|c| c.part.is_some())
}

/// Whether what a page is asked ends with its references, as every page of a bibliography is
/// ([`crate::records::context::asked`]).
pub fn asks_references(asked: &AnalysisSchema) -> bool {
    let of_references = |field: &Field| match &field.kind {
        FieldKind::Entries { fields } => fields.iter().any(|c| c.part.is_some()),
        _ => false,
    };
    asked.fields.last().is_some_and(of_references)
}

/// What an answer the model stopped writing at its output limit holds of a bibliography: the
/// references written whole before it, so a long list loses its end and not its page. `None`
/// when it holds none, or these fields ask for anything else.
pub fn before_the_cut(asked: &AnalysisSchema, answer: &str) -> Option<serde_json::Value> {
    if !asks_references(asked) {
        return None;
    }
    let (mut depth, mut quoted, mut escaped, mut whole) = (0_u32, false, false, None);
    for (at, c) in answer.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            _ if quoted => {}
            '{' | '[' => depth += 1,
            '}' | ']' => {
                depth = depth.checked_sub(1)?;
                // A reference closed, in the list the answer holds.
                if c == '}' && depth == 2 {
                    whole = Some(at + 1);
                }
            }
            _ => {}
        }
    }
    serde_json::from_str(&format!("{}]}}", answer.get(..whole?)?)).ok()
}

/// The column that holds a part, when there is one.
pub fn column(schema: &AnalysisSchema, part: ReferencePart) -> Option<&Field> {
    columns(schema).iter().find(|c| c.part == Some(part))
}

/// What a part is called in this analysis: its column's label, or Kalamu's name for it where
/// there is no column.
pub fn label(schema: &AnalysisSchema, part: ReferencePart) -> String {
    column(schema, part).map_or(part.as_str().to_string(), |c| c.label.trim().to_string())
}

/// What a work is, as the formats that name works tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    JournalArticle,
    NewspaperArticle,
    MagazineArticle,
    Book,
    Chapter,
    Thesis,
    Report,
    ConferencePaper,
    WebPage,
    Manuscript,
    /// None of them, or not said.
    Other,
}

impl WorkKind {
    /// The kind a column's value names: the ready-made prompt's, or a researcher's own words for
    /// it in the languages Kalamu's interface is written for. The narrower word decides: a
    /// *book chapter* is a chapter, a *newspaper article* no journal's.
    pub fn read(value: &str) -> Self {
        let value = value.to_lowercase();
        let any = |words: &[&str]| words.iter().any(|w| value.contains(w));
        if any(&["newspaper", "presse", "zeitung", "article de journal"]) {
            Self::NewspaperArticle
        } else if any(&["magazine", "magazin"]) {
            Self::MagazineArticle
        } else if any(&["chapter", "chapitre", "kapitel"]) {
            Self::Chapter
        } else if any(&["thesis", "dissertation", "thèse", "mémoire", "habilitation"]) {
            Self::Thesis
        } else if any(&["report", "rapport", "bericht"]) {
            Self::Report
        } else if any(&[
            "conference",
            "proceedings",
            "conférence",
            "colloque",
            "communication",
            "tagung",
        ]) {
            Self::ConferencePaper
        } else if any(&["web", "site", "online"]) {
            Self::WebPage
        } else if any(&["manuscript", "manuscrit", "archiv", "handschrift"]) {
            Self::Manuscript
        } else if any(&["article", "journal", "revue", "artikel", "aufsatz"]) {
            Self::JournalArticle
        } else if any(&["book", "livre", "ouvrage", "buch", "monogra"]) {
            Self::Book
        } else {
            Self::Other
        }
    }
}

/// One reference of a document, as its rows were read and the researcher left it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CitedReference {
    /// Its citation key ([`keys`]), in every file it is written to.
    pub key: String,
    /// The rows it is read from, in reading order: one, or several where a page break cut it or
    /// it was read as more than one.
    pub rows: Vec<ReferenceRow>,
    /// Its values, one per column but the printed words', in the columns' order.
    pub cells: Vec<ReferenceCell>,
    /// The names a dash stands for in it, when the reference before gives them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<RepeatedNames>>")]
    pub repeated: Vec<RepeatedNames>,
    /// Why it should be read against its page; empty when nothing says so.
    pub doubts: Vec<Doubt>,
    /// The researcher read it against its page.
    pub checked: bool,
    /// Kept out of the files by the researcher: a note, a running head, no reference at all.
    pub left_out: bool,
    /// It has a doubt, and nobody has checked it, nor its page, nor left it out.
    pub to_check: bool,
}

impl CitedReference {
    pub fn cell(&self, part: ReferencePart) -> Option<&ReferenceCell> {
        self.cells.iter().find(|c| c.part == Some(part))
    }

    /// A part's value on one line; empty when it has none.
    pub fn text(&self, part: ReferencePart) -> String {
        self.cell(part)
            .map(|c| c.value.joined())
            .unwrap_or_default()
    }

    /// The names a part lists, those a dash stands for in its place. A dash nothing explains is
    /// no name, and is left out.
    pub fn names(&self, part: ReferencePart) -> Vec<String> {
        if let Some(repeated) = self.repeated.iter().find(|r| r.part == part) {
            return repeated.names.clone();
        }
        self.written(part)
            .into_iter()
            .filter(|n| !n.trim().is_empty() && !names::is_dash(n))
            .collect()
    }

    /// The items a part lists as they are written; the names of a researcher's column of text
    /// are separated by semicolons.
    pub(crate) fn written(&self, part: ReferencePart) -> Vec<String> {
        match self.cell(part).map(|c| &c.value) {
            Some(FieldValue::List(items)) => items.clone(),
            Some(FieldValue::Text(text)) => text
                .split(';')
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty())
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The reference as printed, the parts a page break cut put after each other.
    pub fn printed(&self) -> String {
        let parts: Vec<&str> = self
            .rows
            .iter()
            .map(|r| r.printed.trim())
            .filter(|p| !p.is_empty())
            .collect();
        parts.join(" ")
    }

    /// The page each of its rows is on, as files name it (`24`).
    pub fn pages(&self) -> Vec<String> {
        self.rows.iter().map(|r| r.piece.label()).collect()
    }

    /// The place of each of its rows on its page, from 1.
    pub fn positions(&self) -> Vec<u32> {
        self.rows.iter().map(|r| r.row + 1).collect()
    }

    /// Why it should be read against its page, in words, its parts named as `schema` calls them.
    pub fn reasons(&self, schema: &AnalysisSchema) -> Vec<String> {
        let words = |doubt: &Doubt| doubt.words(|part| label(schema, part));
        self.doubts.iter().map(words).collect()
    }

    /// The researcher typed one of its values, or added it.
    pub fn corrected(&self) -> bool {
        self.cells.iter().any(|c| c.typed) || self.rows.iter().any(|r| r.added || r.typed)
    }
}

/// A row a reference is read from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceRow {
    /// Its page's place among the document's pieces, as a correction names it.
    pub index: u32,
    /// Its place on the page, from 0.
    pub row: u32,
    /// Its number on the page, which it keeps whatever is added before it.
    pub number: u32,
    pub piece: PieceRef,
    /// The words printed there.
    pub printed: String,
    /// The researcher typed them otherwise than the model read them.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub typed: bool,
    /// The researcher added it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub added: bool,
}

/// A value of a reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceCell {
    /// Its column.
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub part: Option<ReferencePart>,
    pub value: FieldValue,
    /// Typed by the researcher.
    pub typed: bool,
}

/// The names a repeated-author dash stands for: those of the reference before, never put in the
/// dash's place among what is printed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RepeatedNames {
    pub part: ReferencePart,
    pub names: Vec<String>,
    /// The key of the reference that gives them.
    pub from: String,
}

/// How many references a document, or a job, has, and what became of them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceCounts {
    pub found: u32,
    /// Written to the files: found, less those left out.
    pub included: u32,
    pub left_out: u32,
    /// Of those included, to be read against their page still.
    pub to_check: u32,
    pub corrected: u32,
    /// Pages read that hold no reference.
    pub pages_without: u32,
    /// Pages that could not be read, or are not read yet: what they cite is not known.
    pub pages_not_read: u32,
}

impl ReferenceCounts {
    /// Those of a document, from its pages and what was gathered from them.
    pub fn of(schema: &AnalysisSchema, pages: &[PageRows], references: &[CitedReference]) -> Self {
        let count = |keep: &dyn Fn(&CitedReference) -> bool| {
            references.iter().filter(|r| keep(r)).count() as u32
        };
        Self {
            found: references.len() as u32,
            included: count(&|r| !r.left_out),
            left_out: count(&|r| r.left_out),
            to_check: count(&|r| r.to_check),
            corrected: count(&|r| !r.left_out && r.corrected()),
            pages_without: pages
                .iter()
                .filter_map(|p| p.answers)
                .filter(|answers| crate::records::rows(schema, answers).is_empty())
                .count() as u32,
            pages_not_read: pages.iter().filter(|p| p.answers.is_none()).count() as u32,
        }
    }

    pub fn and(self, other: Self) -> Self {
        Self {
            found: self.found + other.found,
            included: self.included + other.included,
            left_out: self.left_out + other.left_out,
            to_check: self.to_check + other.to_check,
            corrected: self.corrected + other.corrected,
            pages_without: self.pages_without + other.pages_without,
            pages_not_read: self.pages_not_read + other.pages_not_read,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
