//! Document units (#50): the articles, letters or items a table of contents found in one
//! source, each a set of the source's pages in reading order, kept as a layer of its own over
//! the scan and the table of contents, which never change.
//!
//! A unit starts from a reviewed entry (its title, its pages, the researcher's fields) or is
//! made by hand, and can be renamed, given other pages, joined to another or split in two. Its
//! pages are the source's own, numbered as the job's pieces are (the file's pages, not the
//! numbers printed on them), so a unit's precision is the whole page: two articles that share
//! a page share it whole, and the units say so rather than pretend to cut it.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{FieldAnswer, JobId, PageHalf, PieceRef, SetupId, SourceId, Timestamp, UnitId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentUnit {
    pub id: UnitId,
    /// The table of contents it belongs to: one source under one set-up.
    pub job_id: JobId,
    pub setup_id: SetupId,
    pub source_id: SourceId,
    /// Its place in the list: the entries' order, then the researcher's.
    pub position: u32,
    pub title: String,
    /// The entry's other fields (authors, a date, a summary) as the researcher left them.
    pub fields: Vec<FieldAnswer>,
    /// The pages in reading order, as the job's pieces number them.
    pub pages: Vec<PieceRef>,
    /// The entry it was made from, numbered from 1; none for a unit made by hand.
    pub entry: Option<u32>,
    /// Raised by every change, so a frozen copy says which version it read.
    pub revision: u32,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl DocumentUnit {
    pub fn new(job_id: JobId, setup_id: SetupId, source_id: SourceId, position: u32) -> Self {
        let now = Timestamp::now();
        Self {
            id: UnitId::new(),
            job_id,
            setup_id,
            source_id,
            position,
            title: String::new(),
            fields: Vec::new(),
            pages: Vec::new(),
            entry: None,
            revision: 1,
            created_at: now,
            updated_at: now,
        }
    }

    /// The pages as `(number, half)`, for cutting them out of the file.
    pub fn page_numbers(&self) -> Vec<(u32, Option<PageHalf>)> {
        self.pages
            .iter()
            .filter_map(|p| match p {
                PieceRef::Page { number, half } => Some((*number, *half)),
                _ => None,
            })
            .collect()
    }
}

/// What is wrong with a list of pages; the interface words it, the message is the detail.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum PagesError {
    #[error("no pages")]
    Empty,
    #[error("“{0}”")]
    Unreadable(String),
    #[error("page {0}")]
    NoSuchPage(String),
}

impl PagesError {
    /// What was written of the pages refused, for the sentence that names it.
    pub fn written(&self) -> &str {
        match self {
            Self::Empty => "",
            Self::Unreadable(written) | Self::NoSuchPage(written) => written,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UnitError {
    #[error(transparent)]
    Pages(#[from] PagesError),
    #[error("not a table of contents")]
    NotContents,
    #[error("units were already made from these entries")]
    AlreadyMade,
    /// A unit without pages, named by its title, cannot be read on its own.
    #[error("{0}")]
    NoPages(String),
    /// Only a PDF's pages are cut out for now; the file's name.
    #[error("{0}")]
    NotPdf(String),
    /// A unit joined to itself, or to a unit of another reading or document.
    #[error("only two different items of the same table of contents can be joined")]
    NotJoinable,
    /// A unit edited as if it belonged to another reading or document.
    #[error("this item belongs to another table of contents")]
    OtherResult,
    /// A split at a page the unit does not have, or before its first.
    #[error("an item is split between two of its pages")]
    BadSplit,
    #[error("no item chosen")]
    NoneChosen,
}

impl UnitError {
    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Pages(PagesError::Empty) => "unit.pages_empty",
            Self::Pages(PagesError::Unreadable(_)) => "unit.pages_unreadable",
            Self::Pages(PagesError::NoSuchPage(_)) => "unit.no_such_page",
            Self::NotContents => "unit.not_contents",
            Self::AlreadyMade => "unit.already_made",
            Self::NoPages(_) => "unit.no_pages",
            Self::NotPdf(_) => "unit.not_pdf",
            Self::NotJoinable => "unit.not_joinable",
            Self::OtherResult => "unit.other_result",
            Self::BadSplit => "unit.bad_split",
            Self::NoneChosen => "unit.none_chosen",
        }
    }
}

/// A unit as a later job read it: kept with that job's source, so a change to the unit
/// afterwards marks the job out of date without changing what it read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FrozenUnit {
    pub id: UnitId,
    pub title: String,
    pub revision: u32,
    pub pages: Vec<PieceRef>,
}

impl From<&DocumentUnit> for FrozenUnit {
    fn from(unit: &DocumentUnit) -> Self {
        Self {
            id: unit.id,
            title: unit.title.clone(),
            revision: unit.revision,
            pages: unit.pages.clone(),
        }
    }
}

/// What could not be taken from an entry when units were made from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SeedProblem {
    /// The entry, numbered from 1.
    pub entry: u32,
    /// Its pages as the table of contents gives them.
    pub pages: String,
    /// Pages it names that the document does not have; empty when none could be read.
    pub unknown: Vec<String>,
}

/// A page a unit shares with others: the precision of a whole-page cut, said outright.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SharedPage {
    pub page: PieceRef,
    /// The other units on it.
    pub with: Vec<UnitId>,
}
