//! A job's pieces as the store recorded them, by what they were read from: those of a set-up on
//! a source, in order, or the one at a place among them. What goes over a job's sources asks
//! here, so that the pieces of thousands of documents are gone over once, not once for each.

use std::collections::{HashMap, HashSet};

use kalamu_core::{PieceState, SetupId, SourceId};

/// A job's pieces, by set-up and source.
#[derive(Debug, Default)]
pub(crate) struct Recorded(HashMap<(SetupId, SourceId), Vec<PieceState>>);

impl Recorded {
    pub(crate) fn new(pieces: Vec<PieceState>) -> Self {
        let mut held: HashMap<(SetupId, SourceId), Vec<PieceState>> = HashMap::new();
        for piece in pieces {
            let own = held.entry((piece.setup_id, piece.source_id));
            own.or_default().push(piece);
        }
        for own in held.values_mut() {
            own.sort_by_key(|p| p.index);
        }
        Self(held)
    }

    /// The pieces of `setup` on `source`, in order; none when it was not planned.
    pub(crate) fn of(&self, setup: SetupId, source: SourceId) -> &[PieceState] {
        self.0.get(&(setup, source)).map_or(&[], Vec::as_slice)
    }

    /// The piece of `setup` on `source` recorded at `index`.
    pub(crate) fn at(&self, setup: SetupId, source: SourceId, index: u32) -> Option<&PieceState> {
        let own = self.of(setup, source);
        let place = own.binary_search_by_key(&index, |p| p.index).ok()?;
        own.get(place)
    }

    /// Every piece, in no order.
    pub(crate) fn all(&self) -> impl Iterator<Item = &PieceState> {
        self.0.values().flatten()
    }

    /// The sources that have been planned.
    pub(crate) fn sources(&self) -> HashSet<SourceId> {
        self.0.keys().map(|(_, source)| *source).collect()
    }
}
