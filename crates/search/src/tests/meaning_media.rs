//! The search by meaning with media: images, pages, audio windows and video segments compared
//! beside the text, the closest three of each document kept as they are read.

use std::cell::Cell;
use std::collections::HashMap;

use kalamu_core::test_support::fake_vector;
use kalamu_core::{MediaKind, MediaVector, VectorIndex};

use super::meaning::{DIMENSIONS, MAX_CHARS, ask, space};
use super::*;
use crate::meaning::{MAX_DOCUMENTS, MAX_PASSAGES, dot};

/// A part listed: its kind, its place in the file, and how like the question it is.
type Listed = (MediaKind, u32, f32);

fn with_media() -> MeaningRequest {
    MeaningRequest {
        include_media: true,
        ..ask("a crowd in a courtyard")
    }
}

/// A part whose likeness to `towards(1.0)` is `likeness`.
fn part(
    document: DocumentId,
    sha256: &str,
    kind: MediaKind,
    part: u32,
    likeness: f32,
) -> MediaVector {
    MediaVector {
        document_id: document,
        sha256: sha256.into(),
        kind,
        part,
        of: 100,
        page: (kind == MediaKind::Image).then_some(part + 1),
        start_ms: (kind != MediaKind::Image).then_some(u64::from(part) * 60_000),
        end_ms: (kind != MediaKind::Image).then_some(u64::from(part + 1) * 60_000),
        vector: towards(likeness),
    }
}

/// A vector of length 1, `likeness` of the way towards the first axis.
fn towards(likeness: f32) -> Vec<f32> {
    let mut v = vec![0.0; DIMENSIONS as usize];
    v[0] = likeness;
    v[1] = (1.0 - likeness * likeness).max(0.0).sqrt();
    v
}

#[test]
fn multimodal_search_ranks_images_and_audio_when_requested_and_leaves_text_default_and_map_unchanged()
 {
    let f = Fixture::new();
    let letter = f.document("Letter on cotton", InputKind::Pdf);
    let photo = f.document("Mosque photograph", InputKind::Image);
    let recording = f.document("Friday sermon", InputKind::Audio);
    f.extraction(
        &letter,
        &["Cotton prices rose at the Koudougou market during the dry season."],
    );
    f.prepare();

    let query_vec = fake_vector("mosque crowd courtyard", DIMENSIONS as usize);
    let mut audio_vec = vec![0.0f32; DIMENSIONS as usize];
    audio_vec[0] = 1.0;

    f.vectors
        .put_media(
            &space(),
            &[
                MediaVector {
                    document_id: photo.0,
                    sha256: photo.1.sha256.clone(),
                    kind: MediaKind::Image,
                    part: 0,
                    of: 1,
                    page: Some(1),
                    start_ms: None,
                    end_ms: None,
                    vector: query_vec.clone(),
                },
                MediaVector {
                    document_id: recording.0,
                    sha256: recording.1.sha256.clone(),
                    kind: MediaKind::Audio,
                    part: 0,
                    of: 1,
                    page: None,
                    start_ms: Some(0),
                    end_ms: Some(60_000),
                    vector: audio_vec,
                },
            ],
        )
        .unwrap();

    // Default text-only search ignores media vectors completely.
    let text_only = f
        .search
        .meaning_search(
            f.project,
            &ask("mosque crowd courtyard"),
            &space(),
            MAX_CHARS,
            &query_vec,
            &never,
        )
        .unwrap();
    assert_eq!(text_only.documents.len(), 1);
    assert_eq!(text_only.documents[0].document_id, letter.0);
    assert!(text_only.documents[0].media.is_empty());
    assert_eq!(text_only.coverage.media_compared, 0);

    // Opt-in multimodal search finds the unread photo first with its modality & page tagged.
    let with_media = f
        .search
        .meaning_search(
            f.project,
            &MeaningRequest {
                include_media: true,
                ..ask("mosque crowd courtyard")
            },
            &space(),
            MAX_CHARS,
            &query_vec,
            &never,
        )
        .unwrap();
    assert_eq!(with_media.coverage.media_compared, 2);
    assert_eq!(with_media.documents[0].document_id, photo.0);
    assert!(with_media.documents[0].passages.is_empty());
    assert_eq!(with_media.documents[0].media.len(), 1);
    assert_eq!(with_media.documents[0].media[0].kind, MediaKind::Image);
    assert_eq!(with_media.documents[0].media[0].page, Some(1));
    assert!((with_media.documents[0].similarity - 1.0).abs() < 1e-4);

    // The document map stays text-only (does not silently absorb unread media documents).
    let map = f
        .search
        .meaning_map(f.project, &space(), MAX_CHARS, &never)
        .unwrap();
    assert!(map.points.iter().all(|p| p.document_id != photo.0));
}

/// More documents than one reading of the index takes, whose parts are alike more often than
/// not, over several modalities, beside parts of files changed since: what is kept as the parts
/// are read is what sorting every one of them would keep.
#[test]
fn the_parts_kept_as_they_are_read_are_those_a_whole_sort_would_keep() {
    let f = Fixture::new();
    let query = towards(1.0);
    let steps = [0.2f32, 0.9, 0.5, 0.9, -0.4, 0.7, 0.2, 0.9];
    let mut made = Vec::new();
    let mut current = HashMap::new();
    for i in 0..620usize {
        let (id, file) = f.document(&format!("Item {i:03}"), InputKind::Video);
        current.insert(id, (format!("Item {i:03}"), file.sha256.clone()));
        let likeness = |n: usize| steps[(i * 7 + n * 3 + n * n) % steps.len()];
        // Written last part first, so that the order they are stored in is not the answer.
        for n in (0..1 + i % 6).rev() {
            made.push(part(
                id,
                &file.sha256,
                MediaKind::Video,
                n as u32,
                likeness(n),
            ));
            if i % 3 == 0 {
                made.push(part(
                    id,
                    &file.sha256,
                    MediaKind::Image,
                    n as u32,
                    likeness(n + 1),
                ));
            }
        }
        // The file as it was before: closest of all, and no longer the document's.
        if i % 5 == 0 {
            made.push(part(id, "an earlier file", MediaKind::Audio, 0, 1.0));
        }
    }
    // A document whose only parts are of the file it had before.
    let (changed, _) = f.document("Changed since", InputKind::Audio);
    made.push(part(changed, "an earlier file", MediaKind::Audio, 0, 1.0));
    f.vectors.put_media(&space(), &made).unwrap();

    let mut whole: HashMap<DocumentId, Vec<Listed>> = HashMap::new();
    let mut compared = 0;
    for m in &made {
        if current
            .get(&m.document_id)
            .is_some_and(|(_, sha)| *sha == m.sha256)
        {
            compared += 1;
            let likeness = dot(&query, &m.vector);
            whole
                .entry(m.document_id)
                .or_default()
                .push((m.kind, m.part, likeness));
        }
    }
    for parts in whole.values_mut() {
        parts.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
        parts.truncate(MAX_PASSAGES);
    }
    let mut listed: Vec<(DocumentId, Vec<Listed>)> = whole.into_iter().collect();
    listed.sort_by(|a, b| {
        b.1[0]
            .2
            .total_cmp(&a.1[0].2)
            .then_with(|| current[&a.0].0.cmp(&current[&b.0].0))
    });

    let view = f
        .search
        .meaning_search(
            f.project,
            &with_media(),
            &space(),
            MAX_CHARS,
            &query,
            &never,
        )
        .unwrap();
    assert_eq!(view.coverage.media_compared, compared);
    assert_eq!(view.compared, 620);
    let kept: Vec<(DocumentId, Vec<Listed>)> = view
        .documents
        .iter()
        .map(|d| {
            let parts = d.media.iter().map(|m| (m.kind, m.part, m.similarity));
            (d.document_id, parts.collect())
        })
        .collect();
    listed.truncate(MAX_DOCUMENTS);
    assert_eq!(kept, listed);
    // What each part is of comes with it.
    for media in view.documents.iter().flat_map(|d| &d.media) {
        let window = u64::from(media.part) * 60_000;
        match media.kind {
            MediaKind::Image => {
                assert_eq!((media.page, media.start_ms), (Some(media.part + 1), None))
            }
            _ => assert_eq!((media.page, media.start_ms), (None, Some(window))),
        }
    }
}

/// A search stopped while it goes through a large collection's pages stops there, rather than
/// after the last of them.
#[test]
fn a_search_stops_between_two_parts() {
    let f = Fixture::new();
    let (id, file) = f.document("Album", InputKind::Image);
    let parts: Vec<MediaVector> = (0..200)
        .map(|n| part(id, &file.sha256, MediaKind::Image, n, 0.5))
        .collect();
    f.vectors.put_media(&space(), &parts).unwrap();

    let asked = Cell::new(0);
    let stopped = f.search.meaning_search(
        f.project,
        &with_media(),
        &space(),
        MAX_CHARS,
        &towards(1.0),
        &|| {
            asked.set(asked.get() + 1);
            asked.get() == 3
        },
    );
    assert!(matches!(stopped, Err(SearchError::Stopped)));
    assert_eq!(asked.get(), 3);
}
