//! What a bibliography's files are made from and what is said of them: a document's references
//! beside the pages that could not be read, what a format cannot hold of them, and the record of
//! where each was read.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{CitedReference, ReferenceCounts};
use crate::{PieceRef, SourceFile};

/// A document and the references read from it, as the researcher left them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentReferences {
    pub source: SourceFile,
    /// The key of the document's own description in its project's bibliography, which ties the
    /// works it cites to it; `None` when it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    /// In the order printed, those left out among them.
    pub references: Vec<CitedReference>,
    /// The pages that could not be read, or are not yet, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<UnreadPage>>")]
    pub unread: Vec<UnreadPage>,
    pub counts: ReferenceCounts,
}

/// A page that could not be read, or is not read yet: what it cites is not known.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct UnreadPage {
    /// Its place among the document's pieces.
    pub index: u32,
    pub piece: PieceRef,
    /// Why, in words; none for one the job has still to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reason: Option<String>,
}

/// What stands in a document where its references are printed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Listed<'a> {
    Reference(&'a CitedReference),
    Unread(&'a UnreadPage),
}

impl DocumentReferences {
    /// Its references with the pages that could not be read in their places among them.
    pub fn in_order(&self) -> Vec<Listed<'_>> {
        let mut unread = self.unread.iter().peekable();
        let mut out = Vec::with_capacity(self.references.len() + self.unread.len());
        for reference in &self.references {
            let at = reference.rows.first().map_or(0, |r| r.index);
            while let Some(page) = unread.next_if(|p| p.index < at) {
                out.push(Listed::Unread(page));
            }
            out.push(Listed::Reference(reference));
        }
        out.extend(unread.map(Listed::Unread));
        out
    }
}

/// What a file could not hold of the references written to it, each a number of references. The
/// table beside it, or the one its documents have, holds them whole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReferenceLosses {
    /// Of no kind of work the format tells apart: written as its most general one.
    pub unclassified: u32,
    /// A dash stands for their authors and nothing says who they are: written without them.
    pub unknown_authors: u32,
    /// Without a title: their printed words are in their note, so the entry is not empty.
    pub untitled: u32,
    /// The letter after their year (`2019a`), which tells works apart in the list that cites
    /// them and is no part of their date.
    pub year_letters: u32,
    /// The date their address was consulted, in words the format's field does not take.
    pub access_dates: u32,
    /// An organisation, or a name that cannot be divided, that holds a comma: a program reads it
    /// as a person's.
    pub names_with_comma: u32,
    /// What the researcher's own columns hold, which are no part of a reference.
    pub own_columns: u32,
}

impl ReferenceLosses {
    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

/// A document's references in its provenance: how many of each, and where each was read, by the
/// key it has in every file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceReferences {
    pub counts: ReferenceCounts,
    pub read: Vec<ProvenanceReference>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceReference {
    pub key: String,
    /// The page each of its rows is on, as the files name it.
    pub pages: Vec<String>,
    /// The place of each on its page, from 1.
    pub positions: Vec<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub corrected: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub checked: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub left_out: bool,
}

impl ProvenanceReferences {
    pub fn of(document: &DocumentReferences) -> Self {
        Self {
            counts: document.counts,
            read: document
                .references
                .iter()
                .map(|r| ProvenanceReference {
                    key: r.key.clone(),
                    pages: r.pages(),
                    positions: r.positions(),
                    corrected: r.corrected(),
                    checked: r.checked,
                    left_out: r.left_out,
                })
                .collect(),
        }
    }
}
