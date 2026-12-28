//! A reference as the formats need it: its parts by name, its names divided, its dates read.

use kalamu_core::ReferencePart::{
    Accessed, Authors, Date, Doi, Editors, Kind, Printed, Title, Translators,
};
use kalamu_core::bibliography::{Doubt, ReferenceCell, ReferenceLosses, WorkKind, names};
use kalamu_core::reference::{Name, bare_doi, kept};
use kalamu_core::{CitedReference, ReferencePart};

use super::when::{self, When};

pub(super) struct Work<'a> {
    pub key: &'a str,
    pub kind: WorkKind,
    pub authors: Vec<Name>,
    pub editors: Vec<Name>,
    pub translators: Vec<Name>,
    pub date: Option<When>,
    /// The letter its list tells it apart with from another work of the same year.
    pub letter: Option<char>,
    pub accessed: Option<When>,
    pub doi: Option<String>,
    /// Its printed words, when it has no title: what says which work it is.
    pub note: Option<String>,
    reference: &'a CitedReference,
}

impl<'a> Work<'a> {
    pub fn of(reference: &'a CitedReference) -> Self {
        let list = |part| -> Vec<Name> {
            let names = reference.names(part);
            names.iter().map(|name| names::read(name)).collect()
        };
        let (date, letter) = when::read(&reference.text(Date)).unzip();
        Self {
            key: &reference.key,
            kind: WorkKind::read(&reference.text(Kind)),
            authors: list(Authors),
            editors: list(Editors),
            translators: list(Translators),
            date,
            letter: letter.flatten(),
            accessed: when::read(&reference.text(Accessed)).map(|(when, _)| when),
            doi: bare_doi(&reference.text(Doi)),
            note: match kept(&reference.text(Title)) {
                Some(_) => None,
                None => kept(&reference.printed()),
            },
            reference,
        }
    }

    /// A part's value on one line, when it has one.
    pub fn text(&self, part: ReferencePart) -> Option<String> {
        match part {
            Printed => kept(&self.reference.printed()),
            _ => kept(&self.reference.text(part)),
        }
    }

    /// Counts what no format holds of it.
    pub fn count(&self, lost: &mut ReferenceLosses) {
        let doubts = &self.reference.doubts;
        let unknown = |d: &Doubt| matches!(d, Doubt::Unresolved { .. });
        let own = |c: &ReferenceCell| c.part.is_none() && !c.value.joined().trim().is_empty();
        lost.unclassified += u32::from(doubts.contains(&Doubt::Unclassified));
        lost.unknown_authors += u32::from(doubts.iter().any(unknown));
        lost.untitled += u32::from(self.note.is_some());
        lost.own_columns += u32::from(self.reference.cells.iter().any(own));
    }
}
