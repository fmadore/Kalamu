//! Pseudonyms (#214): a replacement set on an entry, and a text's pseudonymised copy made from
//! them each time it is asked for, every replacement placed and listed.
//!
//! Replacement is not anonymisation: only the spellings an entry holds are found
//! ([`kalamu_core::pseudonym`]), what is left of them is listed, and the interface says what is
//! not found. The replacements are kept by
//! the [`DictionaryStore`](kalamu_core::DictionaryStore) apart from the entries, so no export of
//! the dictionary and no project file carries them; [`Dictionary::replacement_table`] writes
//! them out only when asked. Nothing here changes a result or calls a model.

use std::collections::BTreeSet;

use kalamu_core::dictionary::form_of;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::pseudonym::{self, Applied, Found, LeftAsWritten, Piece, Remain, Rule};
use kalamu_core::{CsvCells, DictionaryError, DocumentId, EntryId, ProjectId, Table, Timestamp};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Dictionary, Item};

/// A text's pseudonymised copy as the researcher checks it: the text in pieces, each name found
/// marked where it stands, and what was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PseudonymisedCopy {
    /// The document's title as the copy carries it, to name the file exported: no part of a
    /// replaced name stands in it.
    pub title: String,
    pub pieces: Vec<Piece>,
    /// The entries found, each with the spellings found and how many were replaced.
    pub found: Vec<Found>,
    /// The words still in the copy that are part of a replaced name (a surname on its own), the
    /// most frequent first, marked in `pieces`: for the researcher to replace too, or leave.
    pub remains: Vec<Remain>,
    /// The fingerprint of the text the copy was made from, so an export made from what was
    /// shown is refused once the text has changed.
    pub sha256: String,
    /// The fingerprint of what made the copy from that text: the dictionary's replacements and
    /// the names left as written. An export is refused once it differs.
    pub made_with: String,
    /// Entries of the project with a replacement, found here or not.
    pub replacements: u32,
    /// Names left as written for this document earlier that no longer apply, because its text or
    /// the dictionary changed since: they are replaced again, and the screen says so.
    pub set_aside: u32,
}

/// A copy as made now, with what it was made from.
struct Made {
    applied: Applied,
    rules: Vec<Rule>,
    sha256: String,
    made_with: String,
    stored: Vec<LeftAsWritten>,
    set_aside: u32,
}

impl Dictionary {
    /// The project's rules: each entry with a replacement, in the order the entries were made.
    fn rules(&self, project: ProjectId) -> Result<Vec<Rule>, DictionaryError> {
        self.check_project(project)?;
        let entries = self.store.entries(project)?;
        Ok(pseudonym::rules(
            &entries,
            &self.store.replacements(project)?,
        ))
    }

    /// Gives a row of the dictionary a replacement, or takes it away with `None`. A form no entry
    /// holds becomes an entry of its own to carry it. Refused when blank, or when it is one of
    /// the spellings it would replace.
    pub fn set_replacement(
        &self,
        project: ProjectId,
        namespace: &str,
        item: &Item,
        replacement: Option<&str>,
    ) -> Result<(), DictionaryError> {
        self.check_project(project)?;
        let Some(typed) = replacement else {
            let entry = match item {
                Item::Entry { id } => Some(*id),
                Item::Form { form } => {
                    let entries = self.store.entries(project)?;
                    crate::inventory::holder(&entries, namespace, form).map(|e| e.id)
                }
            };
            if let Some(id) = entry {
                self.store.set_replacement(project, id, None)?;
            }
            return Ok(());
        };
        let text = form_of(typed).ok_or(DictionaryError::NoReplacement)?;
        if let Item::Form { form } = item
            && pseudonym::same_spelling(form, &text)
        {
            return Err(DictionaryError::ReplacementIsAName);
        }
        let entry = self.materialise(project, namespace, item)?;
        if entry
            .forms
            .iter()
            .chain(std::iter::once(&entry.label))
            .any(|s| pseudonym::same_spelling(s, &text))
        {
            return Err(DictionaryError::ReplacementIsAName);
        }
        self.store.set_replacement(project, entry.id, Some(&text))?;
        Ok(())
    }

    /// Replaces a word of a name too, wherever a text of the project holds it on its own (one
    /// of the words a copy still holds, [`PseudonymisedCopy::remains`]): it becomes a spelling
    /// of the entry. One that is an entry of its own keeps what was decided about it, and takes
    /// the same replacement. Refused for an entry with no replacement.
    pub fn replace_too(
        &self,
        project: ProjectId,
        id: EntryId,
        word: &str,
    ) -> Result<(), DictionaryError> {
        let mut entry = self.entry(project, id)?;
        let word = form_of(word).ok_or(DictionaryError::NoLabel)?;
        let replacements = self.store.replacements(project)?;
        let replacement = replacements
            .iter()
            .find_map(|(e, r)| (*e == id).then_some(r))
            .ok_or(DictionaryError::NoReplacement)?;
        if pseudonym::same_spelling(&word, replacement) {
            return Err(DictionaryError::ReplacementIsAName);
        }
        let entries = self.store.entries(project)?;
        match crate::inventory::holder(&entries, &entry.namespace, &word) {
            Some(own) if own.id != id => {
                self.store
                    .set_replacement(project, own.id, Some(replacement))?;
            }
            Some(_) => {}
            None => {
                entry.forms.push(word);
                entry.updated_at = Timestamp::now();
                self.store.put_entry(&entry)?;
            }
        }
        Ok(())
    }

    /// How many entries of the project have a replacement.
    pub fn replacement_count(&self, project: ProjectId) -> Result<u32, DictionaryError> {
        self.check_project(project)?;
        Ok(self.store.replacements(project)?.len() as u32)
    }

    /// A replacement proposed by rule: `kind` (*Person*, *Place*) and the next number no
    /// replacement of the project uses with it. Never sent anywhere; the researcher edits it.
    pub fn suggest_replacement(
        &self,
        project: ProjectId,
        kind: &str,
    ) -> Result<String, DictionaryError> {
        self.check_project(project)?;
        let kind = form_of(kind).ok_or(DictionaryError::NoReplacement)?;
        let prefix = pseudonym::spelling_key(&kind);
        let used = self
            .store
            .replacements(project)?
            .iter()
            .filter_map(|(_, r)| {
                let key = pseudonym::spelling_key(r);
                let rest = key.strip_prefix(&prefix)?.strip_prefix(' ')?;
                rest.parse::<u32>().ok()
            })
            .max()
            .unwrap_or(0);
        Ok(format!("{kind} {}", used.saturating_add(1)))
    }

    /// The rules applied to a document's text, the names the researcher left as written on this
    /// very text kept as written; with the rules, the occurrences kept, and how many choices kept
    /// for the document no longer apply (made on another text, or on a name the dictionary now
    /// reads otherwise).
    fn applied(
        &self,
        project: ProjectId,
        document: DocumentId,
        text: &str,
    ) -> Result<Made, DictionaryError> {
        let rules = self.rules(project)?;
        let sha256 = sha256_hex(text.as_bytes());
        let plain = pseudonym::apply(text, &rules, &BTreeSet::new());
        let stored = self.store.left_as_written(project, document)?;
        let mut kept = BTreeSet::new();
        let mut set_aside = 0u32;
        for left in &stored {
            match plain.pieces.iter().find(|p| left.is(&sha256, p)) {
                Some(Piece::Name { occurrence, .. }) => {
                    kept.insert(*occurrence);
                }
                _ => set_aside += 1,
            }
        }
        let applied = if kept.is_empty() {
            plain
        } else {
            pseudonym::apply(text, &rules, &kept)
        };
        Ok(Made {
            made_with: pseudonym::fingerprint(&rules, &kept),
            applied,
            rules,
            sha256,
            stored,
            set_aside,
        })
    }

    /// A document's pseudonymised copy, for the researcher to check: made from its text and the
    /// dictionary as they stand, never stored, the names they left as written on this text kept
    /// as written.
    pub fn pseudonymise(
        &self,
        project: ProjectId,
        document: DocumentId,
        title: &str,
        text: &str,
    ) -> Result<PseudonymisedCopy, DictionaryError> {
        let mut made = self.applied(project, document, text)?;
        let remains = pseudonym::remains(&mut made.applied, &made.rules);
        Ok(PseudonymisedCopy {
            title: pseudonym::copied_title(title, &made.rules),
            pieces: made.applied.pieces,
            found: made.applied.found,
            remains,
            sha256: made.sha256,
            made_with: made.made_with,
            replacements: made.rules.len() as u32,
            set_aside: made.set_aside,
        })
    }

    /// A document's title as its pseudonymised copy carries it, to a model and in the names of
    /// the files written from it: no part of a replaced name stands in it.
    pub fn copied_title(&self, project: ProjectId, title: &str) -> Result<String, DictionaryError> {
        Ok(pseudonym::copied_title(title, &self.rules(project)?))
    }

    /// Short labels (a speaker's name) with the project's replacements applied, in the order
    /// given: the dictionary read once for all of them. No name is left as written in a label,
    /// those choices being kept for a document's text.
    pub fn pseudonymise_labels<'a>(
        &self,
        project: ProjectId,
        labels: impl IntoIterator<Item = &'a str>,
    ) -> Result<Vec<String>, DictionaryError> {
        let rules = self.rules(project)?;
        let none = BTreeSet::new();
        Ok(labels
            .into_iter()
            .map(|label| pseudonym::apply(label, &rules, &none).text())
            .collect())
    }

    /// Leaves the name at the byte `at` of a document's copy as written (`leave`), or replaces it
    /// again, and keeps the choice for the next time the copy is shown. Refused when the text is
    /// no longer the one shown (`shown`, its fingerprint) or no longer holds that name there.
    /// Choices that no longer apply to the document are forgotten at the same time, so what is
    /// kept is what the researcher sees.
    pub fn leave_as_written(
        &self,
        project: ProjectId,
        document: DocumentId,
        text: &str,
        shown: &str,
        name: (u32, EntryId, &str),
        leave: bool,
    ) -> Result<(), DictionaryError> {
        let made = self.applied(project, document, text)?;
        if made.sha256 != shown {
            return Err(DictionaryError::CopyChanged);
        }
        let (at, entry, written) = name;
        let left = LeftAsWritten {
            sha256: made.sha256.clone(),
            at,
            entry,
            written: written.to_string(),
        };
        if !made.applied.pieces.iter().any(|p| left.is(&made.sha256, p)) {
            return Err(DictionaryError::DictionaryChanged);
        }
        for stale in made
            .stored
            .iter()
            .filter(|l| !made.applied.pieces.iter().any(|p| l.is(&made.sha256, p)))
        {
            self.store
                .remove_left_as_written(project, document, stale)?;
        }
        if leave {
            self.store.put_left_as_written(project, document, &left)?;
        } else {
            self.store
                .remove_left_as_written(project, document, &left)?;
        }
        Ok(())
    }

    /// The copy's text to export, as the researcher was shown it: refused when the text is no
    /// longer the one whose fingerprint they saw (`shown`), or when the dictionary or the names
    /// left as written no longer make the copy they read (`made_with`), so the file written is
    /// the copy checked and no choice lands on other words.
    pub fn pseudonymised_text(
        &self,
        project: ProjectId,
        document: DocumentId,
        text: &str,
        shown: &str,
        made_with: &str,
    ) -> Result<String, DictionaryError> {
        let made = self.applied(project, document, text)?;
        if made.sha256 != shown {
            return Err(DictionaryError::CopyChanged);
        }
        if made.made_with != made_with {
            return Err(DictionaryError::DictionaryChanged);
        }
        Ok(made.applied.text())
    }

    /// The replacement table, written out only when asked: each entry with a replacement, its
    /// field, label, forms and replacement. It links every pseudonym to the name, so the
    /// interface says to keep it apart from the copies.
    pub fn replacement_table(&self, project: ProjectId) -> Result<Table, DictionaryError> {
        self.check_project(project)?;
        let entries = self.store.entries(project)?;
        let rows = self
            .store
            .replacements(project)?
            .into_iter()
            .filter_map(|(id, replacement): (EntryId, String)| {
                let entry = entries.iter().find(|e| e.id == id)?;
                Some(vec![
                    entry.namespace.clone(),
                    entry.label.clone(),
                    entry.forms.join(" | "),
                    replacement,
                ])
            })
            .collect();
        Ok(Table {
            headings: ["field", "label", "forms", "replacement"]
                .map(str::to_string)
                .to_vec(),
            rows,
            // Names read off documents by a model: guarded for a spreadsheet.
            cells: CsvCells::Guarded,
        })
    }
}
