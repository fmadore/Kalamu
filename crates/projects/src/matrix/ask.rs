//! What a comparison table is asked for: which documents, by which analyses, in which columns,
//! and which of its rows are shown in what order. Kept by nobody: the interface remembers its
//! own, and the command line is told it.

use kalamu_core::{CollectionId, ProjectId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::MatrixState;

/// Which documents a table compares, by the decision they carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatrixDecision {
    Kept,
    SetAside,
    /// No decision, or two that contradict each other.
    Undecided,
    All,
}

/// Which documents are compared, by which analyses, in which columns, and what is shown of it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatrixAsk {
    pub project: ProjectId,
    /// The documents of this collection; the whole project's when none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub collection: Option<CollectionId>,
    /// Those that carry this tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tag: Option<String>,
    /// Those decided so. When it is not said: those kept if any is, else all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub decision: Option<MatrixDecision>,
    /// The analyses shown, by their ids ([`MatrixAnalysis::id`]). When none is named: the one
    /// that read the most of these documents.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub analyses: Vec<String>,
    /// Where an analysis read a document several times and none is preferred, the reading that
    /// stands, by its kind ([`MatrixKind::id`]): the first of these that read it. Without one
    /// the researcher is asked.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub stands: Vec<String>,
    #[serde(default)]
    #[ts(optional, as = "Option<MatrixColumns>")]
    pub columns: MatrixColumns,
    #[serde(default)]
    #[ts(optional, as = "Option<MatrixFilter>")]
    pub filter: MatrixFilter,
    #[serde(default)]
    #[ts(optional, as = "Option<MatrixOrder>")]
    pub order: MatrixOrder,
}

impl MatrixAsk {
    /// The table a project opens on.
    pub fn of(project: ProjectId) -> Self {
        Self {
            project,
            collection: None,
            tag: None,
            decision: None,
            analyses: Vec::new(),
            stands: Vec::new(),
            columns: MatrixColumns::default(),
            filter: MatrixFilter::default(),
            order: MatrixOrder::default(),
        }
    }
}

/// The columns shown among those of the analyses shown, by their ids ([`MatrixColumn::id`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum MatrixColumns {
    #[default]
    All,
    /// All but these, so that a field a later version adds is shown.
    But {
        columns: Vec<String>,
    },
    Only {
        columns: Vec<String>,
    },
}

/// What the documents shown have in common; nothing asked keeps them all.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatrixFilter {
    /// Words each found in what is shown of the document: its title, its authors, its key, its
    /// tags or an answer in a column shown. Accents and capitals are set aside.
    #[serde(default)]
    pub words: String,
    /// Any of these said of a reading shown.
    #[serde(default)]
    pub states: Vec<MatrixState>,
    /// Every one of these answers. Two on one field that cites its text are those of one entry:
    /// an archive *and* used by the authors, not an archive here and something used there.
    #[serde(default)]
    pub answers: Vec<MatrixAnswer>,
}

/// An answer looked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MatrixAnswer {
    /// A column, or a field of the entries of one that cites its text ([`MatrixValue::of`]).
    pub of: String,
    /// The value it holds; the documents it was asked of and that have no answer there when
    /// none is given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub value: Option<String>,
}

/// The order of the rows. What an order cannot place comes last, in the order of titles.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatrixOrder {
    #[default]
    Title,
    /// The first author's family name, then the year.
    Author,
    /// The oldest first.
    Year,
}
