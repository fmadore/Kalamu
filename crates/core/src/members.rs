//! Which collections a project's documents are in, for what asks it of every document at once.

use std::collections::HashMap;

use crate::{CollectionId, DocumentId};

/// The collections each document of a project is in, grouped once from the pairs
/// [`crate::ProjectStore::members`] gives. Gone through again for every document, the pairs took
/// longer than all the rest of a list of ten thousand documents.
#[derive(Debug, Clone, Default)]
pub struct Memberships {
    of: HashMap<DocumentId, Vec<CollectionId>>,
}

impl Memberships {
    pub fn new(members: &[(CollectionId, DocumentId)]) -> Self {
        let mut of: HashMap<DocumentId, Vec<CollectionId>> = HashMap::new();
        for &(collection, document) in members {
            of.entry(document).or_default().push(collection);
        }
        Self { of }
    }

    /// The collections `document` is in, in the pairs' order.
    pub fn of(&self, document: DocumentId) -> &[CollectionId] {
        self.of.get(&document).map_or(&[], Vec::as_slice)
    }

    /// Whether `collection` holds `document`.
    pub fn holds(&self, collection: CollectionId, document: DocumentId) -> bool {
        self.of(document).contains(&collection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_is_in_each_of_its_collections_and_in_no_other() {
        let [letters, sermons, empty] = [(); 3].map(|()| CollectionId::new());
        let [both, one, none] = [(); 3].map(|()| DocumentId::new());
        let members = Memberships::new(&[(sermons, both), (letters, one), (letters, both)]);
        assert_eq!(members.of(both), [sermons, letters], "in the pairs' order");
        assert_eq!(members.of(one), [letters]);
        assert!(members.of(none).is_empty());
        for (collection, holds) in [(letters, [true, true, false]), (empty, [false; 3])] {
            let held = [both, one, none].map(|d| members.holds(collection, d));
            assert_eq!(held, holds);
        }
    }
}
