//! The translations the researcher wants for the dictionary's entries (#167), and the glossary
//! they make for a translation into one language. Kept with the entries, so they are in the
//! dictionary's export and in a project file; nothing here is sent anywhere.

use kalamu_core::dictionary::form_of;
use kalamu_core::glossary::{self, Term};
use kalamu_core::{DictionaryError, ProjectId, Timestamp};

use crate::{Dictionary, Item};

impl Dictionary {
    /// Gives a row its translation into `language` (a code), or takes it away with `None` or a
    /// blank one. A form no entry holds becomes an entry of its own to carry it.
    pub fn set_translation(
        &self,
        project: ProjectId,
        namespace: &str,
        item: &Item,
        language: &str,
        translation: Option<&str>,
    ) -> Result<(), DictionaryError> {
        self.check_project(project)?;
        let translation = translation.and_then(form_of);
        if translation.is_none()
            && let Item::Form { form } = item
            && crate::inventory::holder(&self.store.entries(project)?, namespace, form).is_none()
        {
            return Ok(());
        }
        let mut entry = self.materialise(project, namespace, item)?;
        match translation {
            Some(text) => entry.translations.insert(language.to_string(), text),
            None => entry.translations.remove(language),
        };
        entry.updated_at = Timestamp::now();
        self.store.put_entry(&entry)?;
        Ok(())
    }

    /// The project's glossary into `language`, as a translation's set-up takes it
    /// ([`kalamu_core::glossary`]): each entry with a translation, its label and every form; empty
    /// when no entry has one.
    pub fn glossary(&self, project: ProjectId, language: &str) -> Result<String, DictionaryError> {
        self.check_project(project)?;
        let terms: Vec<Term> = self
            .store
            .entries(project)?
            .into_iter()
            .filter_map(|e| {
                let translation = e.translations.get(language)?.clone();
                let mut written = vec![e.label];
                for form in e.forms {
                    if !written.contains(&form) {
                        written.push(form);
                    }
                }
                Some(Term {
                    written,
                    translation,
                })
            })
            .collect();
        // Read back once, so two entries that share a spelling give it one translation.
        Ok(glossary::settled(&glossary::write(&terms)).unwrap_or_default())
    }
}
