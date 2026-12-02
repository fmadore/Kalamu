//! Pseudonyms (#214): a replacement set on an entry, and a text's pseudonymised copy made from
//! them each time it is asked for, every replacement placed and listed.
//!
//! Replacement is not anonymisation: only the spellings an entry holds are found
//! ([`kalamu_core::pseudonym`]), and the interface says what is not. The replacements are kept by
//! the [`DictionaryStore`](kalamu_core::DictionaryStore) apart from the entries, so no export of
//! the dictionary and no project file carries them; [`Dictionary::replacement_table`] writes
//! them out only when asked. Nothing here changes a result or calls a model.

use std::collections::BTreeSet;

use kalamu_core::dictionary::form_of;
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::pseudonym::{self, Applied, Found, Piece, Rule};
use kalamu_core::{CsvCells, DictionaryError, EntryId, ProjectId, Table};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Dictionary, Item};

/// A text's pseudonymised copy as the researcher checks it: the text in pieces, each name found
/// marked where it stands, and what was found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PseudonymisedCopy {
    /// The document's title with the replacements applied, to name the file exported.
    pub title: String,
    pub pieces: Vec<Piece>,
    /// The entries found, each with the spellings found and how many were replaced.
    pub found: Vec<Found>,
    /// The fingerprint of the text the copy was made from, so an export made from what was
    /// shown is refused once the text has changed.
    pub sha256: String,
    /// Entries of the project with a replacement, found here or not.
    pub replacements: u32,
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

    /// The rules applied to a text, the occurrences in `kept` left as written.
    fn applied(
        &self,
        project: ProjectId,
        text: &str,
        kept: &[u32],
    ) -> Result<(Applied, Vec<Rule>), DictionaryError> {
        let rules = self.rules(project)?;
        let kept: BTreeSet<u32> = kept.iter().copied().collect();
        Ok((pseudonym::apply(text, &rules, &kept), rules))
    }

    /// The pseudonymised copy of a text, for the researcher to check: made from the text and
    /// the dictionary as they stand, never stored.
    pub fn pseudonymise(
        &self,
        project: ProjectId,
        title: &str,
        text: &str,
        kept: &[u32],
    ) -> Result<PseudonymisedCopy, DictionaryError> {
        let (applied, rules) = self.applied(project, text, kept)?;
        let title = pseudonym::apply(title, &rules, &BTreeSet::new()).text();
        Ok(PseudonymisedCopy {
            title,
            pieces: applied.pieces,
            found: applied.found,
            sha256: sha256_hex(text.as_bytes()),
            replacements: rules.len() as u32,
        })
    }

    /// The copy's text to export, as the researcher was shown it: refused when the text is no
    /// longer the one whose fingerprint they saw, so a name left as written cannot land on
    /// other words.
    pub fn pseudonymised_text(
        &self,
        project: ProjectId,
        text: &str,
        kept: &[u32],
        shown: &str,
    ) -> Result<String, DictionaryError> {
        if sha256_hex(text.as_bytes()) != shown {
            return Err(DictionaryError::CopyChanged);
        }
        Ok(self.applied(project, text, kept)?.0.text())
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
