//! What a draft cites with a quotation, set against where the quotation was found.

use std::collections::{HashMap, HashSet};

use kalamu_core::{DescriptionField, DocumentId, PieceRef};

use super::aligned::Lettered;
use super::draft::pages;
use super::{CheckedQuotation, PageCheck, plain};
use crate::texts::Texts;

/// Whether what the draft cites names a document: its author's name, or most of the long words
/// of its title.
pub(super) fn named(texts: &Texts, document: usize, cited: &str) -> bool {
    let long = |text: &str| -> HashSet<Vec<char>> {
        plain(&Lettered::new(text))
            .into_iter()
            .filter(|w| w.len() >= 4)
            .collect()
    };
    let cited = long(cited);
    if cited.is_empty() {
        return false;
    }
    let document = &texts.documents[document];
    let creator = document.source_description.get(&DescriptionField::Creator);
    if creator.is_some_and(|c| !long(c).is_disjoint(&cited)) {
        return true;
    }
    let title = long(&document.title);
    !title.is_empty() && title.intersection(&cited).count() * 2 > title.len()
}

/// Compares the pages cited with those found. A file's pages are numbered from 1, a journal's
/// often are not: a document's quotations off by the same count agree with each other.
pub(super) fn check_pages(checked: &mut [CheckedQuotation]) {
    let page = |q: &CheckedQuotation| -> Option<(DocumentId, i64, i64, i64)> {
        let found = q.found.as_ref()?;
        let PieceRef::Page { number, .. } = found.piece else {
            return None;
        };
        let (a, b) = pages(q.cited.as_deref()?)?;
        Some((found.document_id, i64::from(number), a.into(), b.into()))
    };
    // How many of each document's quotations are off by each count.
    let mut off: HashMap<DocumentId, HashMap<i64, u32>> = HashMap::new();
    for (document, number, a, _) in checked.iter().filter_map(page) {
        *off.entry(document)
            .or_default()
            .entry(a - number)
            .or_default() += 1;
    }
    for q in checked {
        let Some((document, number, a, b)) = page(q) else {
            continue;
        };
        let off = &off[&document];
        let all: u32 = off.values().sum();
        let usual = off
            .iter()
            .find(|(_, n)| **n >= 2 && **n * 2 > all)
            .map(|(by, _)| *by);
        let check = match usual {
            _ if (a..=b).contains(&number) => PageCheck::Agrees,
            Some(by) if (a..=b).contains(&(number + by)) => PageCheck::Shifted,
            Some(_) => PageCheck::Differs,
            None => PageCheck::Unsure,
        };
        if let Some(found) = &mut q.found {
            found.page = Some(check);
        }
    }
}
