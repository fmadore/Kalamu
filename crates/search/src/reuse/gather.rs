//! The other documents read one after the other against the one asked about: what each shares
//! with it, kept with the pages it stands on, and how many share each of its words.

use std::cmp::Reverse;
use std::ops::Range;
use std::sync::Arc;

use kalamu_core::Passage;

use super::MAX_REUSED;
use super::chain::{Shared, Sought};
use super::reading::each_word;
use crate::texts::ResultKey;

/// How many passages are kept while the documents are read, by how many words they share,
/// before they are put in order.
const KEPT: usize = 2 * MAX_REUSED;

/// Another document's text while it is read: its words as the one asked about numbers them.
pub(super) struct Other {
    pub key: ResultKey,
    documents: Vec<usize>,
    pages: Vec<(Arc<Passage>, usize)>,
    words: Vec<u32>,
}

/// A shared passage, before it is set side by side.
pub(super) struct Found {
    /// The other document, by its place among those read.
    pub document: usize,
    pub shared: Shared,
    /// The other's pages it stands on and those around them, and the words before the first.
    pub pages: Vec<Arc<Passage>>,
    pub skipped: usize,
    pub of: usize,
}

/// What was found, and how many documents share each word of the one asked about.
pub(super) struct Gathered {
    pub found: Vec<Found>,
    pub count: u32,
    pub documents: u32,
    holders: Vec<u32>,
}

impl Gathered {
    /// Nothing yet, for a text of so many words.
    pub fn new(words: usize) -> Self {
        Self {
            found: Vec::new(),
            count: 0,
            documents: 0,
            holders: vec![0; words],
        }
    }

    /// Ends the reading of a document: keeps the passages it shares.
    pub fn close(&mut self, other: Other, sought: &Sought, least: usize) {
        let shared = sought.shared(&other.words, least);
        if shared.is_empty() {
            return;
        }
        for document in &other.documents {
            self.documents += 1;
            self.count += shared.len() as u32;
            let mut held: Vec<u32> = shared
                .iter()
                .flat_map(|s| s.pairs.iter().map(|p| p.0))
                .collect();
            held.sort_unstable();
            held.dedup();
            for word in held {
                self.holders[word as usize] += 1;
            }
            for passage in &shared {
                let (pages, skipped) = other.around(passage.there());
                self.found.push(Found {
                    document: *document,
                    shared: passage.clone(),
                    pages,
                    skipped,
                    of: other.words.len(),
                });
            }
        }
        // A newspaper's name on every issue of a large project is counted, not kept.
        if self.found.len() > 2 * KEPT {
            self.found.sort_by_key(|f| Reverse(f.shared.pairs.len()));
            self.found.truncate(KEPT);
        }
    }

    /// How telling a passage is: the words it shares, those many documents share counting less.
    pub fn weight(&self, found: &Found) -> f64 {
        let words = found.shared.pairs.iter();
        words
            .map(|(here, _)| 1.0 / f64::from(self.holders[*here as usize].max(1)).sqrt())
            .sum()
    }

    /// How many other documents share most of a passage's words.
    pub fn also_in(&self, found: &Found) -> u32 {
        let words = found.shared.pairs.iter();
        let mut holders: Vec<u32> = words.map(|p| self.holders[p.0 as usize]).collect();
        holders.sort_unstable();
        holders
            .get(holders.len() / 2)
            .map_or(0, |n| n.saturating_sub(1))
    }
}

impl Other {
    pub fn new(key: ResultKey, documents: Vec<usize>) -> Self {
        Self {
            key,
            documents,
            pages: Vec::new(),
            words: Vec::new(),
        }
    }

    pub fn push(&mut self, passage: Passage, sought: &Sought) {
        let from = self.words.len();
        for part in &passage.parts {
            each_word(&part.text, &mut |word| self.words.push(sought.id(word)));
        }
        self.pages.push((Arc::new(passage), from));
    }

    /// The pages some of its words stand on, with those before and after, and how many words
    /// come before them.
    fn around(&self, words: Range<usize>) -> (Vec<Arc<Passage>>, usize) {
        let page = |word: usize| self.pages.partition_point(|(_, from)| *from <= word);
        let first = page(words.start).saturating_sub(2);
        let last = (page(words.end) + 1).min(self.pages.len());
        let pages = self.pages[first..last].iter().map(|(p, _)| p.clone());
        (pages.collect(), self.pages[first].1)
    }
}
