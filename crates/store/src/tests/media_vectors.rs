//! The vectors of images, pages, audio windows and video segments (#475): kept beside the
//! text's, replaced with their file, removed with their document or their model, and lent one at
//! a time to whoever compares them (#639).

#![allow(clippy::unwrap_used)]

use std::ops::ControlFlow;

use kalamu_core::{DocumentId, EmbeddingSpace, MediaKind, MediaVector, VectorIndex};

use super::meaning::{chunk, key, space};
use super::*;
use crate::SqliteVectors;

/// The image of page `part + 1`, or the minute `part` of a recording.
fn media(
    document: DocumentId,
    sha256: &str,
    kind: MediaKind,
    part: u32,
    v: [f32; 3],
) -> MediaVector {
    let timed = kind != MediaKind::Image;
    MediaVector {
        document_id: document,
        sha256: sha256.into(),
        kind,
        part,
        of: 2,
        page: (!timed).then_some(part + 1),
        start_ms: timed.then_some(u64::from(part) * 60_000),
        end_ms: timed.then_some(u64::from(part + 1) * 60_000),
        vector: v.to_vec(),
    }
}

/// What the index lends of `documents`, gathered; `of`, which it does not lend, as [`media`]
/// writes it.
fn lent(
    index: &SqliteVectors,
    space: &EmbeddingSpace,
    documents: &[DocumentId],
) -> Vec<MediaVector> {
    let mut out = Vec::new();
    index
        .each_media(space, documents, &mut |part, vector| {
            out.push(MediaVector {
                document_id: part.document_id,
                sha256: part.sha256.into(),
                kind: part.kind,
                part: part.part,
                of: 2,
                page: part.page,
                start_ms: part.start_ms,
                end_ms: part.end_ms,
                vector: vector.to_vec(),
            });
            ControlFlow::Continue(())
        })
        .unwrap();
    out.sort_by_key(|m| (m.document_id, m.kind, m.part));
    out
}

fn sorted(mut all: Vec<MediaVector>) -> Vec<MediaVector> {
    all.sort_by_key(|m| (m.document_id, m.kind, m.part));
    all
}

#[test]
fn media_vectors_round_trip_replace_stale_sha_and_preserve_text_chunks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vectors.sqlite");
    let s = space("embeddinggemma-2", 3);
    let job = JobId::new();
    let (photo, recording) = (DocumentId::new(), DocumentId::new());
    let image = |sha256, v| media(photo, sha256, MediaKind::Image, 0, v);
    let audio = media(recording, "sha-audio", MediaKind::Audio, 1, [0.0, 0.0, 1.0]);
    let held = vec![image("sha-new", [0.6, 0.8, 0.0]), audio.clone()];
    {
        let index = SqliteVectors::open(&path).unwrap();
        index
            .put(&s, &[chunk(key(job, 0), 0, 1, "text", vec![1.0, 0.0, 0.0])])
            .unwrap();
        index
            .put_media(&s, &[image("sha-old", [0.0, 1.0, 0.0]), audio])
            .unwrap();
        // Updating the image file with a new sha256 drops the stale row.
        index.put_media(&s, &held[..1]).unwrap();
    }

    // Reopen from disk: both text chunks and media vectors survive intact.
    let reopened = SqliteVectors::open(&path).unwrap();
    assert_eq!(reopened.vectors(&s, &[job]).unwrap().len(), 1);
    assert_eq!(
        lent(&reopened, &s, &[photo, recording]),
        sorted(held.clone())
    );
    assert_eq!(
        reopened.media_space_count(&s, &[photo, recording]).unwrap(),
        (2, 24)
    );

    // Each document is listed once, whatever it holds, and one removed leaves every space.
    let other = space("another-model", 3);
    reopened.put_media(&other, &held).unwrap();
    assert_eq!(reopened.media_documents().unwrap().len(), 2);
    reopened.remove_media_document(recording).unwrap();
    assert_eq!(reopened.media_documents().unwrap(), [photo]);
    assert_eq!(
        reopened.media_space_count(&other, &[recording]).unwrap().0,
        0
    );

    reopened
        .remove_media_space(&s, &[photo, recording])
        .unwrap();
    assert!(
        reopened
            .media_stamps(&s, &[photo, recording])
            .unwrap()
            .is_empty()
    );
    // Text chunks unaffected by removing media space alone.
    assert_eq!(reopened.vectors(&s, &[job]).unwrap().len(), 1);
}

/// Each part of each document asked, once, however many readings of the index they take; none
/// of another model or of a document not asked; and nothing after the reader has had enough.
#[test]
fn media_vectors_are_lent_one_at_a_time_until_told_to_stop() {
    let index = SqliteVectors::in_memory().unwrap();
    let s = space("embeddinggemma-2", 3);
    let made: Vec<MediaVector> = (0..130u16)
        .flat_map(|i| {
            let document = DocumentId::new();
            let parts = [
                (MediaKind::Image, 0),
                (MediaKind::Image, 1),
                (MediaKind::Video, 0),
            ];
            parts.map(|(kind, part)| media(document, "sha", kind, part, [f32::from(i), 1.0, 0.0]))
        })
        .collect();
    index.put_media(&s, &made).unwrap();
    let elsewhere = media(DocumentId::new(), "sha", MediaKind::Image, 0, [1.0; 3]);
    index.put_media(&s, &[elsewhere]).unwrap();
    index
        .put_media(&space("another-model", 3), &made[..3])
        .unwrap();

    let documents: Vec<DocumentId> = made.iter().step_by(3).map(|m| m.document_id).collect();
    assert_eq!(lent(&index, &s, &documents), sorted(made));
    assert!(lent(&index, &s, &[]).is_empty());

    let mut read = 0;
    index
        .each_media(&s, &documents, &mut |_, _| {
            read += 1;
            if read == 200 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
        .unwrap();
    assert_eq!(read, 200);
}
