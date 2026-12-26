//! A question compared with a project's media (#475): the images, pages, audio windows and video
//! segments embedded in the same space as its text, read one at a time, the closest few of each
//! document kept.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::ops::ControlFlow;

use kalamu_core::{DocumentId, EmbeddingSpace};

use super::cache::dot;
use super::rank::by_score;
use super::scope::Scope;
use super::{MAX_PASSAGES, MeaningMediaHit};
use crate::{Search, SearchError};

/// What comparing the documents' media found.
#[derive(Default)]
pub(super) struct ClosestMedia {
    /// Each document's closest parts, closest first, at most [`MAX_PASSAGES`].
    pub by_document: HashMap<DocumentId, Vec<MeaningMediaHit>>,
    /// Every part compared, kept or not.
    pub compared: u32,
}

/// The closest first; those as close by their kind, then by their place in the file.
fn closer(a: &MeaningMediaHit, b: &MeaningMediaHit) -> Ordering {
    by_score(a.similarity, b.similarity)
        .then(a.kind.cmp(&b.kind))
        .then(a.part.cmp(&b.part))
}

/// Puts a part at its place among a document's closest, or leaves it out.
fn keep(closest: &mut Vec<MeaningMediaHit>, hit: MeaningMediaHit) {
    let place = closest.partition_point(|kept| closer(kept, &hit).is_lt());
    if place < MAX_PASSAGES {
        closest.insert(place, hit);
        closest.truncate(MAX_PASSAGES);
    }
}

impl Search {
    /// The parts of `scope`'s documents closest to the question whose vector is `query`. A part
    /// embedded from a file since changed is left out; `stop` is asked before each part.
    pub(super) fn closest_media(
        &self,
        space: &EmbeddingSpace,
        scope: &Scope,
        query: &[f32],
        stop: &dyn Fn() -> bool,
    ) -> Result<ClosestMedia, SearchError> {
        let files: HashMap<DocumentId, &str> = scope
            .documents
            .iter()
            .map(|d| (d.id, d.source.sha256.as_str()))
            .collect();
        let documents: Vec<DocumentId> = scope.documents.iter().map(|d| d.id).collect();
        let mut out = ClosestMedia::default();
        let mut stopped = false;
        self.vector_index()?
            .each_media(space, &documents, &mut |part, vector| {
                if stop() {
                    stopped = true;
                    return ControlFlow::Break(());
                }
                let current = files.get(&part.document_id) == Some(&part.sha256);
                if current && vector.len() == query.len() {
                    out.compared += 1;
                    keep(
                        out.by_document.entry(part.document_id).or_default(),
                        MeaningMediaHit {
                            kind: part.kind,
                            part: part.part,
                            page: part.page,
                            start_ms: part.start_ms,
                            end_ms: part.end_ms,
                            similarity: dot(query, vector),
                        },
                    );
                }
                ControlFlow::Continue(())
            })?;
        if stopped {
            return Err(SearchError::Stopped);
        }
        Ok(out)
    }
}
