//! The researcher's decision on a document, Keep or Set aside, kept as one of two tags so no
//! model's answer is ever changed: given by hand after a screening or a quick decision, or to
//! many documents at once when a quick decision is applied at a threshold. One rule for both
//! shells, moved here from the interface (#51, #494).
//!
//! The tags' words are the interface's, in every language it ships: a decision given in French
//! is read in English, since a project file passes between colleagues and the language
//! changes. This crate knows no language; the shell hands the words in ([`DecisionWords`]).

use kalamu_core::{Document, DocumentId, ProjectError, ProjectId, tag_name};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ProjectView, Projects};

/// The decision a document's tags carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TagDecision {
    Keep,
    SetAside,
    /// Both, given in two languages or by two people: a conflict to settle, read the same in
    /// every language.
    Both,
}

/// A decision asked for documents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Decide {
    Keep,
    SetAside,
    /// Every decision tag taken off.
    Clear,
}

/// The words Keep and Set aside are tagged with: `keep` and `set_aside` in the language a
/// decision is given in, and every language's, by which a decision is read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DecisionWords {
    pub keep: String,
    pub set_aside: String,
    pub every_keep: Vec<String>,
    pub every_set_aside: Vec<String>,
}

impl DecisionWords {
    /// `given` is the language decisions are given in, (Keep, Set aside); `every` each
    /// language's, `given` among them or not.
    pub fn new(given: (&str, &str), every: &[(&str, &str)]) -> Self {
        let mut words = Self {
            keep: given.0.to_string(),
            set_aside: given.1.to_string(),
            every_keep: vec![given.0.to_string()],
            every_set_aside: vec![given.1.to_string()],
        };
        for (keep, aside) in every {
            words.every_keep.push((*keep).to_string());
            words.every_set_aside.push((*aside).to_string());
        }
        words
    }

    fn is_keep(&self, tag: &str) -> bool {
        let k = key(tag);
        self.every_keep.iter().any(|w| key(w) == k)
    }

    fn is_set_aside(&self, tag: &str) -> bool {
        let k = key(tag);
        self.every_set_aside.iter().any(|w| key(w) == k)
    }

    fn is_decision(&self, tag: &str) -> bool {
        self.is_keep(tag) || self.is_set_aside(tag)
    }
}

/// Two tags are one when they differ only in capitals and spaces, as `tag_documents` takes
/// them (`tag_name`, then `same_tag`).
pub(crate) fn key(tag: &str) -> String {
    tag_name(tag).unwrap_or_default().to_lowercase()
}

/// How the project's documents already spell `word`, if one carries it: one label is never
/// split in two by its capitals, as `tag_documents` keeps it.
pub(crate) fn spelled_in(documents: &[Document], word: &str) -> Option<String> {
    documents
        .iter()
        .flat_map(|d| &d.tags)
        .find(|t| key(t) == key(word))
        .cloned()
}

/// The decision `tags` carry, in whatever language it was given.
pub fn decision_of(tags: &[String], words: &DecisionWords) -> Option<TagDecision> {
    let kept = tags.iter().any(|t| words.is_keep(t));
    let aside = tags.iter().any(|t| words.is_set_aside(t));
    match (kept, aside) {
        (true, true) => Some(TagDecision::Both),
        (true, false) => Some(TagDecision::Keep),
        (false, true) => Some(TagDecision::SetAside),
        (false, false) => None,
    }
}

/// The decision tags among `tags`, as they are spelled there.
pub fn decision_tags_of(tags: &[String], words: &DecisionWords) -> Vec<String> {
    tags.iter()
        .filter(|t| words.is_decision(t))
        .cloned()
        .collect()
}

/// What a decision does to a document's tags: the tag given (none to clear), and the tags
/// taken off: every other decision tag, the opposite in any language and the same given in
/// another, so that one decision tag is left.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagChange {
    pub add: Option<String>,
    pub remove: Vec<String>,
}

/// [`TagChange`] of `decide` on a document carrying `carried`.
pub fn decision_tags(decide: Decide, carried: &[String], words: &DecisionWords) -> TagChange {
    let add = match decide {
        Decide::Keep => Some(words.keep.clone()),
        Decide::SetAside => Some(words.set_aside.clone()),
        Decide::Clear => None,
    };
    let mut remove: Vec<String> = Vec::new();
    for tag in decision_tags_of(carried, words) {
        let same = add.as_deref().is_some_and(|a| key(a) == key(&tag));
        if !same && !remove.iter().any(|r| key(r) == key(&tag)) {
            remove.push(tag);
        }
    }
    TagChange { add, remove }
}

/// What deciding did, for the toast that says it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Decided {
    /// The tag given, as the project spells it; none when decisions were taken off.
    pub given: Option<String>,
    /// The decision tags taken off, each once.
    pub taken_off: Vec<String>,
    /// The documents whose tags changed.
    pub changed: u32,
}

impl Projects {
    /// Gives `decide` to documents of a project: the decision's tag added (spelled as the
    /// project already spells it, if it does), every other decision tag taken off; or, for
    /// [`Decide::Clear`], every decision tag taken off. Nothing else changes.
    pub fn decide(
        &self,
        project: ProjectId,
        ids: &[DocumentId],
        decide: Decide,
        words: &DecisionWords,
    ) -> Result<Decided, ProjectError> {
        let mut chosen = Vec::new();
        for id in ids {
            chosen.push(self.document_in(project, *id)?);
        }
        let given = match decide {
            Decide::Clear => None,
            _ => {
                let word = if decide == Decide::Keep {
                    &words.keep
                } else {
                    &words.set_aside
                };
                let word = tag_name(word).ok_or(ProjectError::NoTag)?;
                Some(spelled_in(&self.store.documents(project)?, &word).unwrap_or(word))
            }
        };
        let mut decided = Decided {
            given: given.clone(),
            ..Decided::default()
        };
        let mut written = Vec::new();
        for mut document in chosen {
            let change = decision_tags(decide, &document.tags, words);
            let mut changed = false;
            for tag in &change.remove {
                if document.untag(tag) {
                    changed = true;
                    if !decided.taken_off.iter().any(|t| key(t) == key(tag)) {
                        decided.taken_off.push(tag.clone());
                    }
                }
            }
            if let Some(tag) = &given {
                changed |= document.tag(tag);
            }
            if changed {
                written.push(document);
                decided.changed += 1;
            }
        }
        let records = match decide {
            Decide::Keep => self.confirmed_by_hand(project, ids, TagDecision::Keep)?,
            Decide::SetAside => self.confirmed_by_hand(project, ids, TagDecision::SetAside)?,
            Decide::Clear => Vec::new(),
        };
        if !(written.is_empty() && records.is_empty()) {
            self.store.put_decided(&written, &records)?;
        }
        if decided.changed > 0 {
            self.touch(project)?;
        }
        Ok(decided)
    }
}

impl Projects {
    /// The decision each of the project's documents carries, for those that carry one.
    pub fn document_decisions(
        &self,
        project: ProjectId,
        words: &DecisionWords,
    ) -> Result<std::collections::HashMap<DocumentId, TagDecision>, ProjectError> {
        Ok(self
            .store
            .documents(project)?
            .iter()
            .filter_map(|d| Some((d.id, decision_of(&d.tags, words)?)))
            .collect())
    }
}

impl ProjectView {
    /// Each document's decision, read from its tags in every language `words` holds.
    pub fn read_decisions(&mut self, words: &DecisionWords) {
        for row in &mut self.documents {
            row.decision = decision_of(&row.document.tags, words);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(english: bool) -> DecisionWords {
        let every = [("Kept", "Set aside"), ("Gardé", "Écarté")];
        DecisionWords::new(if english { every[0] } else { every[1] }, &every)
    }

    fn tags(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn a_decision_is_read_in_every_language_whatever_its_capitals_and_spaces() {
        let w = words(true);
        assert_eq!(
            decision_of(&tags(&["Kept", "letters"]), &w),
            Some(TagDecision::Keep)
        );
        assert_eq!(decision_of(&tags(&["Gardé"]), &w), Some(TagDecision::Keep));
        assert_eq!(
            decision_of(&tags(&["  set   ASIDE "]), &w),
            Some(TagDecision::SetAside)
        );
        assert_eq!(
            decision_of(&tags(&["écarté"]), &w),
            Some(TagDecision::SetAside)
        );
        assert_eq!(decision_of(&tags(&["letters"]), &w), None);
        assert_eq!(
            decision_of(&tags(&["Kept", "Écarté"]), &w),
            Some(TagDecision::Both)
        );
        assert_eq!(
            decision_tags_of(&tags(&["Écarté", "letters"]), &w),
            ["Écarté"]
        );
    }

    #[test]
    fn a_decision_given_leaves_one_decision_tag_in_the_language_it_is_given_in() {
        let (en, fr) = (words(true), words(false));
        assert_eq!(
            decision_tags(Decide::Keep, &tags(&["Set aside", "letters"]), &en),
            TagChange {
                add: Some("Kept".into()),
                remove: tags(&["Set aside"])
            }
        );
        assert_eq!(
            decision_tags(Decide::SetAside, &tags(&["Gardé"]), &fr),
            TagChange {
                add: Some("Écarté".into()),
                remove: tags(&["Gardé"])
            }
        );
        // The same given in another language goes; the same in this one stays.
        assert_eq!(
            decision_tags(Decide::Keep, &tags(&["Gardé", "kept"]), &en),
            TagChange {
                add: Some("Kept".into()),
                remove: tags(&["Gardé"])
            }
        );
        // A conflict settles to one.
        assert_eq!(
            decision_tags(Decide::SetAside, &tags(&["Kept", "Écarté"]), &fr),
            TagChange {
                add: Some("Écarté".into()),
                remove: tags(&["Kept"])
            }
        );
        assert_eq!(
            decision_tags(Decide::Clear, &tags(&["Kept", "Écarté", "letters"]), &en),
            TagChange {
                add: None,
                remove: tags(&["Kept", "Écarté"])
            }
        );
    }
}
