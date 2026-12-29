//! The reference a comparison made from finished work is scored against (#361): the earlier
//! job's corrected and reviewed pages, frozen when the comparison was made, so a correction
//! made there afterwards never changes the comparison's scores.
//!
//! It is a [`Snapshot`] of the earlier job's result, holding only the pieces that are a
//! reference: a piece the researcher corrected, or else marked as reviewed as it stood. When
//! the earlier job compared several set-ups, a document's reference may come from more than
//! one of them; each set-up's pieces are then a snapshot of their own, so every snapshot still
//! names the one result it was taken from. `missing` lists the document's pieces that are no
//! reference (numbered from 1), the same in each of its snapshots.
//!
//! No job reads it as a source, so its text is kept in the job database beside the link,
//! rather than as a file in the snapshots folder: a project file carries it as a row.

use super::Spans;
use crate::{JobId, PieceRef, Snapshot, SnapshotPart, SourceId};

/// One snapshot of a comparison's reference, with its text.
#[derive(Debug, Clone, PartialEq)]
pub struct FrozenReference {
    /// The comparison it is the reference of.
    pub job_id: JobId,
    /// The document, as the comparison and the earlier job both name it.
    pub source_id: SourceId,
    /// Where it was taken from (the earlier job, set-up and document), when, its parts and
    /// its fingerprint.
    pub snapshot: Snapshot,
    pub text: String,
}

impl FrozenReference {
    /// Each piece of the reference with its text, in order.
    pub fn pieces(&self) -> impl Iterator<Item = (&PieceRef, &str)> {
        let spans = Spans::of(&self.text);
        let text_of = move |part: &SnapshotPart| spans.slice(part.start, part.end);
        let parts = self.snapshot.parts.iter();
        parts.filter_map(move |part| Some((&part.piece, text_of(part)?)))
    }

    /// Whether every piece of the document is in the reference: none is missing.
    pub fn whole(&self) -> bool {
        self.snapshot.missing.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot::{PartText, build};
    use crate::{SetupId, Task, Timestamp};

    #[test]
    fn each_piece_is_read_back_from_the_text() {
        let pages = [PieceRef::page(1), PieceRef::page(3)];
        let (text, parts) = build(&[
            PartText {
                piece: &pages[0],
                text: "Lettre de l'imam à Ségou",
                reviewed: true,
                corrected: true,
                failed: false,
            },
            PartText {
                piece: &pages[1],
                text: "قال الإمام: السلام عليكم",
                reviewed: true,
                corrected: false,
                failed: false,
            },
        ]);
        let reference = FrozenReference {
            job_id: JobId::new(),
            source_id: SourceId::new(),
            snapshot: Snapshot {
                id: Snapshot::new_id(),
                job_id: JobId::new(),
                setup_id: SetupId::new(),
                source_id: SourceId::new(),
                task: Task::TextExtraction,
                original_path: "lettre.pdf".into(),
                sha256: crate::fingerprint::sha256_hex(text.as_bytes()),
                parts,
                missing: vec![2],
                created_at: Timestamp::now(),
                lines: Vec::new(),
                turns: Vec::new(),
                speaker_roles: Default::default(),
                page_regions: Vec::new(),
                original_source: None,
            },
            text,
        };
        let read: Vec<(&PieceRef, &str)> = reference.pieces().collect();
        assert_eq!(
            read,
            [
                (&pages[0], "Lettre de l'imam à Ségou"),
                (&pages[1], "قال الإمام: السلام عليكم")
            ]
        );
        assert!(!reference.whole(), "page 2 is no reference");
    }
}
