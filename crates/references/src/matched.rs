//! Each document of a project matched to its reference: first by an attachment's file name,
//! then, when no file matched, by title (its whole title, its short title, or its title without
//! the subtitle after a colon). Names are compared folded (capitals, accents and
//! punctuation set aside, as [`kalamu_core::list_items::folded`] does), so the same name kept
//! with composed accents on Windows and decomposed ones on a Mac is the same; never on a
//! likeness short of equal. Every match is shown and confirmed by the researcher before
//! anything is written.

use std::collections::{BTreeSet, HashMap};

use kalamu_core::list_items::folded;
use kalamu_core::{Document, DocumentId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Reference;

/// How a document was found to fit a reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MatchedBy {
    /// One of the reference's attachments has the document's file name.
    FileName,
    /// The reference's title is the document's title or its file's name.
    Title,
}

/// A document and the one reference it fits; `reference` is its index in the list read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceFit {
    pub document: DocumentId,
    pub reference: usize,
    pub by: MatchedBy,
}

/// A document that fits several references found the same way: left for the researcher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeveralFit {
    pub document: DocumentId,
    pub references: Vec<usize>,
    pub by: MatchedBy,
}

/// The references matched to a project's documents.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Matching {
    /// In the documents' order.
    pub fits: Vec<ReferenceFit>,
    pub several: Vec<SeveralFit>,
    /// Documents no reference fits, in their order.
    pub documents_alone: Vec<DocumentId>,
    /// References that fit no document, by index in the file's order.
    pub references_alone: Vec<usize>,
}

/// Zotero cuts a title at this many characters when it names a PDF after it.
const ZOTERO_TITLE_CUT: usize = 100;

/// The documents matched to the references.
pub fn matched(references: &[Reference], documents: &[Document]) -> Matching {
    let mut by_file: HashMap<String, BTreeSet<usize>> = HashMap::new();
    let mut by_title: HashMap<String, BTreeSet<usize>> = HashMap::new();
    for (i, reference) in references.iter().enumerate() {
        for file in &reference.files {
            insert(&mut by_file, folded(file), i);
        }
        for title in reference.title.iter().chain(&reference.short_title) {
            insert(&mut by_title, folded(title), i);
            let cut: String = title.chars().take(ZOTERO_TITLE_CUT).collect();
            insert(&mut by_title, folded(&cut), i);
            // A title and its subtitle: the title alone, as a file is often named.
            if let Some((main, _)) = title.split_once(':') {
                insert(&mut by_title, folded(main), i);
            }
        }
    }
    let mut out = Matching::default();
    let mut used = BTreeSet::new();
    for document in documents {
        let file = by_file
            .get(&folded(&document.source.file_name))
            .filter(|found| !found.is_empty());
        let (found, by) = match file {
            Some(found) => (found.clone(), MatchedBy::FileName),
            None => (titled(&by_title, document), MatchedBy::Title),
        };
        used.extend(found.iter().copied());
        match found.len() {
            0 => out.documents_alone.push(document.id),
            1 => out
                .fits
                .extend(found.into_iter().map(|reference| ReferenceFit {
                    document: document.id,
                    reference,
                    by,
                })),
            _ => out.several.push(SeveralFit {
                document: document.id,
                references: found.into_iter().collect(),
                by,
            }),
        }
    }
    out.references_alone = (0..references.len())
        .filter(|i| !used.contains(i))
        .collect();
    out
}

fn insert(map: &mut HashMap<String, BTreeSet<usize>>, key: String, i: usize) {
    if !key.is_empty() {
        map.entry(key).or_default().insert(i);
    }
}

/// The references whose title is the document's title, its file's name without the
/// extension, or that name without the `Author - Year - ` Zotero puts before a title.
fn titled(by_title: &HashMap<String, BTreeSet<usize>>, document: &Document) -> BTreeSet<usize> {
    let name = &document.source.file_name;
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 && name.len() - dot <= 6 => &name[..dot],
        _ => name.as_str(),
    };
    let parts: Vec<&str> = stem.split(" - ").collect();
    let mut forms = vec![document.title.clone(), stem.to_string()];
    for skip in 1..parts.len().min(3) {
        forms.push(parts[skip..].join(" - "));
    }
    let mut found = BTreeSet::new();
    for form in forms {
        if let Some(references) = by_title.get(&folded(&form)) {
            found.extend(references.iter().copied());
        }
    }
    found
}
