//! The reference a document is in the researcher's library (#217), kept whole beside its
//! description: the item in CSL JSON, the exchange format Zotero and every citation tool read,
//! and its citation key, by which a table Kalamu writes joins back to the library. Supplied by a
//! bibliography file the researcher chose; no model reads or writes it.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A document's reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentReference {
    /// Its citation key, as Zotero or Better BibTeX gives it; none when the file gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub key: Option<String>,
    /// The item in CSL JSON: as the file gave it when it was CSL JSON, made from the fields
    /// Kalamu reads when it was BibTeX or RIS. Never a path of the researcher's computer.
    pub csl: serde_json::Value,
}
