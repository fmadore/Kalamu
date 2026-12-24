//! Pseudonymisation by the project dictionary (#214): the names the researcher gave a
//! replacement, found in a text and replaced, every replacement placed and listed so each can be
//! checked or left as written.
//!
//! This is replacement, not anonymisation. Only the spellings an entry holds are found (its
//! forms and its label), with capitals, accents, curly or straight apostrophes and the spaces
//! between words set aside, and what a page does to a name: a hyphen where its line ends, a
//! note's number beside it, characters nobody sees. A name spelt another way, a name the
//! dictionary does not hold, and every detail that points to someone without naming them stay as
//! they were written. The interface says so wherever the copy is shown, and lists the words of
//! a replaced name that are still there on their own ([`remains`]).
//!
//! The text is read once, left to right: a match starts and ends where neither side is of the
//! same word, the longest spelling wins where two start at one place, and a spelling two entries
//! hold is replaced by the entry made first. Nothing here reads or writes anything.

use std::collections::{BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Entry, EntryId};
use matching::{Look, Sought, ends, folded, starts};

mod matching;
mod remains;
#[cfg(test)]
mod tests;

pub use remains::{PartOf, Remain, copied_title, remains};

/// An entry the researcher gave a replacement: every spelling of it, replaced by one text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub entry: EntryId,
    pub namespace: String,
    /// The entry's forms and its label, each once.
    pub spellings: Vec<String>,
    pub replacement: String,
}

/// The rules of a project: each entry with a replacement, in the order the entries were made,
/// so a spelling two entries hold goes to the one made first.
pub fn rules(entries: &[Entry], replacements: &[(EntryId, String)]) -> Vec<Rule> {
    let by_entry: HashMap<EntryId, &String> = replacements.iter().map(|(e, r)| (*e, r)).collect();
    entries
        .iter()
        .filter_map(|e| {
            let replacement = by_entry.get(&e.id)?;
            let mut spellings: Vec<String> = Vec::new();
            for s in e.forms.iter().chain(std::iter::once(&e.label)) {
                if !spellings.contains(s) {
                    spellings.push(s.clone());
                }
            }
            Some(Rule {
                entry: e.id,
                namespace: e.namespace.clone(),
                spellings,
                replacement: (*replacement).clone(),
            })
        })
        .collect()
}

/// A stretch of the copy: text as written, or a name found, replaced unless the researcher
/// left it as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum Piece {
    Text {
        text: String,
    },
    /// A word of a replaced name still there on its own ([`remains`]), as the text writes it.
    Part {
        written: String,
    },
    Name {
        /// Numbered from 0 in the text's order.
        occurrence: u32,
        /// The byte where the name starts in the text the copy was made from: with the entry
        /// and the spelling, where a name left as written is kept ([`LeftAsWritten`]).
        at: u32,
        /// As the text writes it.
        written: String,
        replacement: String,
        entry: EntryId,
        /// Left as written by the researcher: the copy keeps `written`.
        kept: bool,
    },
}

/// An entry found in the text: the spellings found, and how many times each was replaced or
/// left as written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Found {
    pub entry: EntryId,
    pub namespace: String,
    pub replacement: String,
    /// The spellings found, as the text writes them, each once, in the order first found.
    pub written: Vec<String>,
    pub replaced: u32,
    pub kept: u32,
}

/// A text with the rules applied.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Applied {
    pub pieces: Vec<Piece>,
    /// The entries found, in the order of the rules.
    pub found: Vec<Found>,
}

impl Applied {
    /// The copy's text: each name replaced, or as written where the researcher left it.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Text { text } => out.push_str(text),
                Piece::Part { written } => out.push_str(written),
                Piece::Name {
                    written,
                    replacement,
                    kept,
                    ..
                } => out.push_str(if *kept { written } else { replacement }),
            }
        }
        out
    }

    /// How many names were found, replaced or left as written.
    pub fn names(&self) -> u32 {
        self.found.iter().map(|f| f.replaced + f.kept).sum()
    }
}

/// A name the researcher left as written in a document's pseudonymised copy, kept where it
/// stands: in the text whose fingerprint is `sha256`, at the byte `at`, found as `entry` and
/// written `written`. It applies only while all four are true of the copy made now, so a choice
/// made on one text never leaves a name in place on another, nor on a name the dictionary now
/// reads differently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftAsWritten {
    pub sha256: String,
    pub at: u32,
    pub entry: EntryId,
    pub written: String,
}

impl LeftAsWritten {
    /// Whether this choice is the name `piece` of a copy made from the text `sha256`.
    pub fn is(&self, sha256: &str, piece: &Piece) -> bool {
        match piece {
            Piece::Name {
                at, entry, written, ..
            } => {
                self.sha256 == sha256
                    && self.at == *at
                    && self.entry == *entry
                    && self.written == *written
            }
            Piece::Text { .. } | Piece::Part { .. } => false,
        }
    }
}

/// The fingerprint of what made a copy from its text: every rule (entry, field, spellings,
/// replacement, in the order they apply) and the names left as written. A copy exported is
/// refused when it differs from the copy shown's, so the file is the copy the researcher read.
pub fn fingerprint(rules: &[Rule], kept: &BTreeSet<u32>) -> String {
    let rules: Vec<serde_json::Value> = rules
        .iter()
        .map(|r| serde_json::json!([r.entry.to_string(), r.namespace, r.spellings, r.replacement]))
        .collect();
    let material = serde_json::json!({ "rules": rules, "kept": kept });
    crate::fingerprint::sha256_hex(material.to_string().as_bytes())
}

/// A spelling as two are compared: folded, its spaces trimmed and made one.
pub fn spelling_key(spelling: &str) -> String {
    matching::key(spelling, Look::Terms)
}

/// Whether two spellings are the same once folded: a replacement that is one of its entry's
/// spellings would hide nothing.
pub fn same_spelling(a: &str, b: &str) -> bool {
    spelling_key(a) == spelling_key(b)
}

/// Applies the rules to a text. `kept` are the occurrences (numbered from 0 in the text's order)
/// the researcher left as written.
pub fn apply(text: &str, rules: &[Rule], kept: &BTreeSet<u32>) -> Applied {
    applied(text, rules, kept, Look::Names)
}

/// The rules whose spellings a text holds, as a glossary looks for its terms.
pub(crate) fn terms_found(text: &str, rules: &[Rule]) -> Vec<Found> {
    applied(text, rules, &BTreeSet::new(), Look::Terms).found
}

/// Adds text as written to the pieces, to the last one when it is text too.
fn push_text(pieces: &mut Vec<Piece>, more: &str) {
    if more.is_empty() {
        return;
    }
    if let Some(Piece::Text { text }) = pieces.last_mut() {
        text.push_str(more);
    } else {
        pieces.push(Piece::Text { text: more.into() });
    }
}

fn applied(text: &str, rules: &[Rule], kept: &BTreeSet<u32>, look: Look) -> Applied {
    let spellings = rules
        .iter()
        .enumerate()
        .flat_map(|(rule, r)| r.spellings.iter().map(move |s| (rule, s.as_str())));
    let sought = Sought::of(spellings, look);
    let f = folded(text, look);
    let mut pieces: Vec<Piece> = Vec::new();
    let mut found: Vec<Option<Found>> = vec![None; rules.len()];
    let mut written_to = 0usize;
    let mut occurrence = 0u32;
    let mut i = 0usize;
    while i < f.len() {
        let matched = starts(&f, i, look)
            .then(|| sought.at(&f, i).find(|m| ends(&f, m.end, look)))
            .flatten();
        let Some(m) = matched else {
            i += 1;
            continue;
        };
        let (start_byte, end_byte) = (f[i].start, f[m.end - 1].end);
        push_text(&mut pieces, &text[written_to..start_byte]);
        let rule = &rules[m.number];
        let written = text[start_byte..end_byte].to_string();
        let left = kept.contains(&occurrence);
        let entry = found[m.number].get_or_insert_with(|| Found {
            entry: rule.entry,
            namespace: rule.namespace.clone(),
            replacement: rule.replacement.clone(),
            written: Vec::new(),
            replaced: 0,
            kept: 0,
        });
        if !entry.written.contains(&written) {
            entry.written.push(written.clone());
        }
        if left {
            entry.kept += 1;
        } else {
            entry.replaced += 1;
        }
        pieces.push(Piece::Name {
            occurrence,
            at: u32::try_from(start_byte).unwrap_or(u32::MAX),
            written,
            replacement: rule.replacement.clone(),
            entry: rule.entry,
            kept: left,
        });
        // A note's 12 right after "Person 1" would make it another person's: a space parts them.
        let figure = |c: char| c.is_ascii_digit();
        if !left && rule.replacement.ends_with(figure) && text[end_byte..].starts_with(figure) {
            push_text(&mut pieces, " ");
        }
        occurrence += 1;
        written_to = end_byte;
        i = m.end;
    }
    push_text(&mut pieces, &text[written_to..]);
    Applied {
        pieces,
        found: found.into_iter().flatten().collect(),
    }
}
