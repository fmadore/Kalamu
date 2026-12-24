//! References from a bibliography file (#217)
//! ([decision](../../../docs/decisions/2026-12-02-references-from-a-bibliography-file.md)).
//!
//! - **Reading** ([`read`]): CSL JSON ([`csl`]), BibTeX or BibLaTeX ([`bibtex`]) and RIS
//!   ([`ris`]), as Zotero exports them, from the bytes handed over: no I/O. An entry that cannot be read is set aside
//!   alone, with its place and why; the others are read.
//! - **Matching** ([`matched`]): each document of a project to the reference whose attachment
//!   has its file name, else whose title is its title, never on a likeness short of equal.
//! - **What a reference offers** ([`described`]): the parts of a source's description it fills.
//!
//! Writing the description is `kalamu-projects`', which knows nothing of references.

pub mod bibtex;
pub mod csl;
pub mod described;
mod item;
mod latex;
pub mod matched;
mod paths;
pub mod ris;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

pub use described::{citation, description};
pub use matched::{MatchedBy, Matching, ReferenceFit, SeveralFit, matched};
pub use paths::file_name_of;

/// The largest file read: a bibliography of tens of thousands of references is far smaller.
pub const MAX_BYTES: u64 = 50 * 1024 * 1024;

/// The most references a file may hold.
pub const MAX_REFERENCES: usize = 20_000;

/// The formats read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum BibliographyFormat {
    CslJson,
    /// BibTeX or BibLaTeX: one parser reads both.
    Bibtex,
    /// RIS, as Zotero, EndNote and library catalogues write it.
    Ris,
}

/// A person's name, or one written whole (a corporate author, an institution).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name {
    /// The family name, particles included, or the whole name when it has no given name.
    pub family: String,
    pub given: Option<String>,
}

impl Name {
    pub fn person(family: &str, given: &str) -> Self {
        let given = given.trim();
        Self {
            family: family.trim().to_string(),
            given: (!given.is_empty()).then(|| given.to_string()),
        }
    }

    pub fn whole(name: &str) -> Self {
        Self {
            family: name.trim().to_string(),
            given: None,
        }
    }

    /// The names a list ends without giving, BibTeX's `and others`. It is kept as a name of that
    /// word, as a CSL JSON item made from BibTeX has it, and written *et al.*.
    fn is_the_others(&self) -> bool {
        self.given.is_none() && self.family == "others"
    }

    /// `Family, Given`, or the name written whole.
    pub fn written(&self) -> String {
        match &self.given {
            Some(given) => format!("{}, {given}", self.family),
            None if self.is_the_others() => "et al.".to_string(),
            None => self.family.clone(),
        }
    }
}

/// One reference as the file gives it, its values plain text (LaTeX taken out).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reference {
    /// Its place among the file's entries, from 1.
    pub place: u32,
    /// Its citation key, as Zotero or Better BibTeX gives it.
    pub key: Option<String>,
    /// Its type as the file names it (`article-journal`, `article`, `book`…).
    pub kind: String,
    pub title: Option<String>,
    /// Its short title (CSL JSON's `title-short`, BibTeX's `shorttitle`), which Zotero keeps
    /// for a title with a subtitle: matched as its title is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    pub authors: Vec<Name>,
    pub editors: Vec<Name>,
    /// Its date as given: `2019`, `2019-03`, `2019-03-05`, or the text given.
    pub date: Option<String>,
    /// The journal, book or website it is in.
    pub container: Option<String>,
    pub volume: Option<String>,
    pub issue: Option<String>,
    pub pages: Option<String>,
    pub publisher: Option<String>,
    pub publisher_place: Option<String>,
    /// Its DOI, without `https://doi.org/` or `doi:`.
    pub doi: Option<String>,
    pub url: Option<String>,
    /// The archive that holds it, and where in it.
    pub archive: Option<String>,
    pub archive_location: Option<String>,
    pub call_number: Option<String>,
    /// Its attachments' file names, never their paths, which name the researcher's folders.
    pub files: Vec<String>,
    /// The item itself when the file was CSL JSON, less its attachments' places.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<serde_json::Map<String, serde_json::Value>>,
}

impl Reference {
    /// Its year: the first four digits written together in its date, so that the day of
    /// "3 mai 1957" is not read as the start of one.
    pub fn year(&self) -> Option<String> {
        self.date
            .as_deref()?
            .split(|c: char| !c.is_ascii_digit())
            .find_map(|digits| digits.get(..4))
            .map(str::to_string)
    }

    /// What the preview shows of it.
    pub fn brief(&self) -> ReferenceBrief {
        let creators = if self.authors.is_empty() {
            &self.editors
        } else {
            &self.authors
        };
        ReferenceBrief {
            place: self.place,
            key: self.key.clone(),
            title: self.title.clone(),
            creator: described::names(creators),
            year: self.year(),
        }
    }
}

/// A reference as the preview names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceBrief {
    pub place: u32,
    pub key: Option<String>,
    pub title: Option<String>,
    pub creator: Option<String>,
    pub year: Option<String>,
}

/// Why an entry was set aside.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum SetAsideReason {
    /// A CSL JSON item that is not an object.
    NotAnItem,
    /// Neither a title nor a name.
    Empty,
    /// A field Kalamu reads, in a shape it cannot read.
    Field { field: String },
    /// A BibTeX entry whose braces or quotes never close.
    Unclosed,
    /// A BibTeX entry that cannot be read past some point, or RIS tags without their `TY` line.
    Unreadable,
}

/// An entry of the file not read, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetAside {
    /// Its place among the file's entries, from 1.
    pub place: u32,
    /// Its line in the file, from 1, for a BibTeX or RIS entry.
    pub line: Option<u32>,
    pub key: Option<String>,
    pub reason: SetAsideReason,
}

/// A bibliography file read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bibliography {
    pub format: BibliographyFormat,
    pub references: Vec<Reference>,
    pub set_aside: Vec<SetAside>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReferenceError {
    #[error("The file is empty")]
    Empty,
    #[error("The file is larger than {} MB", MAX_BYTES / 1024 / 1024)]
    TooLarge,
    #[error("The file holds more than {MAX_REFERENCES} references")]
    TooMany,
    /// Neither CSL JSON, BibTeX nor RIS.
    #[error("The file is neither CSL JSON, BibTeX nor RIS")]
    UnknownFormat,
    /// It starts as JSON but is not.
    #[error("The file is not valid JSON: {0}")]
    NotJson(String),
    /// JSON, but not a list of references.
    #[error("The JSON file is not a list of references")]
    NotCsl,
    /// Read, but not one entry could be.
    #[error("No reference in the file could be read")]
    NoReference,
}

impl ReferenceError {
    /// The id the interface words.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "references.empty",
            Self::TooLarge => "references.too_large",
            Self::TooMany => "references.too_many",
            Self::UnknownFormat => "references.unknown_format",
            Self::NotJson(_) => "references.not_json",
            Self::NotCsl => "references.not_csl",
            Self::NoReference => "references.none",
        }
    }

    /// The technical part only, for what the sentence cannot say: where the JSON broke.
    pub fn detail(&self) -> Option<String> {
        match self {
            Self::NotJson(detail) => Some(detail.clone()),
            _ => None,
        }
    }
}

/// A bibliography file's bytes read, its format told from them, not from its name.
pub fn read(bytes: &[u8]) -> Result<Bibliography, ReferenceError> {
    if bytes.len() as u64 > MAX_BYTES {
        return Err(ReferenceError::TooLarge);
    }
    let text = kalamu_core::text_reading::read(bytes);
    let text = text.as_str();
    let start = text.trim_start();
    if start.is_empty() {
        return Err(ReferenceError::Empty);
    }
    let read = if start.starts_with('[') || start.starts_with('{') {
        csl::read(start)?
    } else if ris::looks_like(text) {
        ris::read(text)
    } else if bibtex::looks_like(text) {
        bibtex::read(text)
    } else {
        return Err(ReferenceError::UnknownFormat);
    };
    if read.references.len() > MAX_REFERENCES {
        return Err(ReferenceError::TooMany);
    }
    if read.references.is_empty() && !read.set_aside.is_empty() {
        return Err(ReferenceError::NoReference);
    }
    Ok(read)
}

/// A value trimmed, `None` when nothing is left.
pub(crate) fn kept(value: &str) -> Option<String> {
    let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
    (!value.is_empty()).then_some(value)
}

/// A DOI without the address or prefix it may be written with.
pub(crate) fn bare_doi(doi: &str) -> Option<String> {
    let doi = doi.trim();
    let lower = doi.to_ascii_lowercase();
    let mut rest = doi;
    for prefix in [
        "https://doi.org/",
        "http://doi.org/",
        "https://dx.doi.org/",
        "http://dx.doi.org/",
        "doi:",
    ] {
        if lower.starts_with(prefix) {
            rest = &doi[prefix.len()..];
            break;
        }
    }
    kept(rest)
}
