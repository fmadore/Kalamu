//! The vector index and the record of the search by meaning: stamps and contents, spaces kept
//! apart, removal with a job or a space, and each project's model, consent, questions and runs.

#![allow(clippy::unwrap_used)]

use kalamu_core::{
    ChunkVector, EmbeddingLog, EmbeddingRun, EmbeddingRunState, EmbeddingSpace, PassageKey,
    Project, ProjectId, ProjectStore, VectorIndex,
};

use super::*;
use crate::SqliteVectors;
use crate::vectors::{from_blob, to_blob};

fn space(model: &str, dimensions: u32) -> EmbeddingSpace {
    EmbeddingSpace {
        provider: ProviderId::new("gemini"),
        model: model.into(),
        dimensions,
    }
}

fn key(job: JobId, index: u32) -> PassageKey {
    PassageKey {
        job_id: job,
        setup_id: SetupId::new(),
        source_id: SourceId::new(),
        index,
    }
}

fn chunk(key: PassageKey, chunk: u32, of: u32, content: &str, vector: Vec<f32>) -> ChunkVector {
    ChunkVector {
        key,
        chunk,
        of,
        stamp: format!("stamp-{content}"),
        content: content.into(),
        start: chunk * 10,
        end: chunk * 10 + 12,
        vector,
    }
}

#[test]
fn vectors_round_trip_as_little_endian_floats() {
    let v = vec![0.5f32, -1.25, 3.0e-7];
    let blob = to_blob(&v);
    assert_eq!(blob.len(), 12);
    assert_eq!(&blob[..4], &0.5f32.to_le_bytes());
    assert_eq!(from_blob(&blob).unwrap(), v);
    assert!(from_blob(&[1, 2, 3]).is_err());
}

#[test]
fn a_new_text_replaces_a_passages_chunks_and_the_same_text_keeps_them() {
    let index = SqliteVectors::in_memory().unwrap();
    let s = space("embed", 3);
    let job = JobId::new();
    let k = key(job, 0);
    let before = index.generation();
    index
        .put(
            &s,
            &[
                chunk(k, 0, 2, "a", vec![1.0, 0.0, 0.0]),
                chunk(k, 1, 2, "a", vec![0.0, 1.0, 0.0]),
            ],
        )
        .unwrap();
    assert!(index.generation() > before);
    assert_eq!(index.stamps(&s, job).unwrap().len(), 2);

    // Marked reviewed: a new stamp, the same text, kept.
    index.restamp(&s, &k, "a", "stamp-reviewed").unwrap();
    let stamps = index.stamps(&s, job).unwrap();
    assert!(stamps.iter().all(|c| c.stamp == "stamp-reviewed"));

    // Corrected: one chunk of the new text, the old ones gone.
    index
        .put(&s, &[chunk(k, 0, 1, "b", vec![0.0, 0.0, 1.0])])
        .unwrap();
    let vectors = index.vectors(&s, &[job]).unwrap();
    assert_eq!(vectors.len(), 1);
    assert_eq!(vectors[0].content, "b");
    assert_eq!(vectors[0].vector, vec![0.0, 0.0, 1.0]);
}

#[test]
fn spaces_are_kept_apart_and_removed_one_at_a_time() {
    let index = SqliteVectors::in_memory().unwrap();
    let small = space("embed", 2);
    let large = space("embed", 4);
    let job = JobId::new();
    let other = JobId::new();
    let k = key(job, 0);
    index
        .put(&small, &[chunk(k, 0, 1, "a", vec![1.0, 0.0])])
        .unwrap();
    index
        .put(&large, &[chunk(k, 0, 1, "a", vec![0.0, 1.0, 0.0, 0.0])])
        .unwrap();
    index
        .put(&large, &[chunk(key(other, 0), 0, 1, "c", vec![1.0; 4])])
        .unwrap();
    // A passage with nothing worth embedding: kept, but neither a vector nor counted.
    index
        .put(&small, &[chunk(key(job, 1), 0, 0, "blank", Vec::new())])
        .unwrap();
    assert_eq!(index.vectors(&small, &[job]).unwrap().len(), 1);
    assert_eq!(index.vectors(&large, &[job]).unwrap()[0].vector.len(), 4);
    assert_eq!(index.stamps(&small, job).unwrap().len(), 2);

    let sizes = index.spaces(&[job]).unwrap();
    assert_eq!(sizes.len(), 2);
    assert_eq!(sizes[0].space, small);
    assert_eq!((sizes[0].chunks, sizes[0].bytes), (1, 8));
    assert_eq!((sizes[1].chunks, sizes[1].bytes), (1, 16));

    index.remove_space(&small, &[job]).unwrap();
    assert!(index.stamps(&small, job).unwrap().is_empty());
    assert_eq!(index.vectors(&large, &[job, other]).unwrap().len(), 2);

    index.forget_job(job).unwrap();
    assert_eq!(index.indexed_jobs().unwrap(), vec![other]);
    index.remove_passages(&[key(other, 0)]).unwrap();
    // Another key of the same job: the source and set-up differ, nothing removed.
    assert_eq!(index.indexed_jobs().unwrap(), vec![other]);
}

#[test]
fn an_index_file_of_another_version_is_emptied() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vectors.sqlite");
    {
        let index = SqliteVectors::open(&path).unwrap();
        index
            .put(
                &space("m", 1),
                &[chunk(key(JobId::new(), 0), 0, 1, "a", vec![1.0])],
            )
            .unwrap();
    }
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.pragma_update(None, "user_version", 99).unwrap();
    }
    let index = SqliteVectors::open(&path).unwrap();
    assert!(index.indexed_jobs().unwrap().is_empty());
}

#[test]
fn an_index_file_that_is_no_database_is_set_aside_and_made_anew() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vectors.sqlite");
    let aside = dir.path().join("vectors.sqlite.unreadable");
    std::fs::write(&aside, b"set aside before").unwrap();
    let bytes = b"not a database at all, only bytes that look like nothing";
    std::fs::write(&path, bytes).unwrap();
    let index = SqliteVectors::open(&path).unwrap();
    assert!(index.indexed_jobs().unwrap().is_empty());
    index
        .put(
            &space("m", 1),
            &[chunk(key(JobId::new(), 0), 0, 1, "a", vec![1.0])],
        )
        .unwrap();
    drop(index);
    // The unreadable file is kept beside the new one, in place of the one set aside before.
    assert_eq!(std::fs::read(&aside).unwrap(), bytes);
    assert_eq!(
        SqliteVectors::open(&path)
            .unwrap()
            .indexed_jobs()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn an_index_file_that_fails_to_open_for_another_reason_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vectors.sqlite");
    {
        let index = SqliteVectors::open(&path).unwrap();
        index
            .put(
                &space("m", 1),
                &[chunk(key(JobId::new(), 0), 0, 1, "a", vec![1.0])],
            )
            .unwrap();
    }
    let before = std::fs::read(&path).unwrap();
    // Its log cannot be opened: a passing fault, not a damaged index.
    let log = dir.path().join("vectors.sqlite-wal");
    let _ = std::fs::remove_file(&log);
    std::fs::create_dir(&log).unwrap();
    assert!(SqliteVectors::open(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    assert!(!dir.path().join("vectors.sqlite.unreadable").exists());
    // Once the fault is gone, the vectors are there.
    std::fs::remove_dir(&log).unwrap();
    assert_eq!(
        SqliteVectors::open(&path)
            .unwrap()
            .indexed_jobs()
            .unwrap()
            .len(),
        1
    );
}

fn project(store: &SqliteStore) -> ProjectId {
    let project = Project {
        id: ProjectId::new(),
        name: "Presse".into(),
        description: String::new(),
        archived: false,
        source_defaults: Default::default(),
        kept_here: None,
        created_at: Timestamp(1),
        updated_at: Timestamp(1),
    };
    store.put_project(&project).unwrap();
    project.id
}

#[test]
fn a_projects_model_consent_questions_and_runs_are_recorded() {
    let store = SqliteStore::in_memory().unwrap();
    let p = project(&store);
    assert!(store.current_space(p).unwrap().is_none());
    let cloud = space("embed", 768);
    let local = EmbeddingSpace {
        provider: ProviderId::new("offline"),
        model: "gemma".into(),
        dimensions: 768,
    };

    // Consent needs the model chosen first.
    assert!(matches!(
        store.consent(p, &cloud, Timestamp(5)),
        Err(StoreError::NotFound)
    ));
    let chosen = store.choose_space(p, &cloud, Timestamp(10)).unwrap();
    assert_eq!(chosen.space, cloud);
    assert!(chosen.consented_at.is_none());
    store.consent(p, &cloud, Timestamp(11)).unwrap();
    store.add_query(p, &cloud, 7, Some(0.001)).unwrap();
    store.add_query(p, &cloud, 3, Some(0.0005)).unwrap();

    // Another model chosen in the same millisecond is the current one; going back keeps the
    // first one's consent and cost.
    assert_eq!(
        store.choose_space(p, &local, Timestamp(10)).unwrap().space,
        local
    );
    let back = store.choose_space(p, &cloud, Timestamp(10)).unwrap();
    assert_eq!(back.consented_at, Some(Timestamp(11)));
    assert_eq!((back.queries, back.query_tokens), (2, 10));
    assert!((back.query_cost_usd.unwrap() - 0.0015).abs() < 1e-12);

    let mut run = EmbeddingRun {
        id: 0,
        project_id: p,
        space: cloud.clone(),
        state: EmbeddingRunState::Running,
        chunks: 0,
        tokens: 0,
        cost_usd: None,
        started_at: Timestamp(20),
        ended_at: None,
        error: None,
        detail: None,
    };
    run.id = store.start_run(&run).unwrap();
    run.chunks = 40;
    run.tokens = 9000;
    run.cost_usd = Some(0.0135);
    store.update_run(&run).unwrap();
    let mut second = run.clone();
    second.id = store.start_run(&second).unwrap();
    assert_eq!(store.mark_running_runs_interrupted().unwrap(), 2);
    let runs = store.embedding_runs(p).unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].id, second.id);
    assert_eq!(runs[1].chunks, 40);
    assert_eq!(runs[1].tokens, 9000);
    assert!(
        runs.iter()
            .all(|r| r.state == EmbeddingRunState::Interrupted)
    );

    // Deleting the project deletes its record.
    store.delete_project(p).unwrap();
    assert!(store.embedding_runs(p).unwrap().is_empty());
    assert!(store.current_space(p).unwrap().is_none());
}

#[test]
fn a_servers_consent_is_withdrawn_for_every_project_and_its_versions_kept_apart() {
    let store = SqliteStore::in_memory().unwrap();
    let (first, second) = (project(&store), project(&store));
    let server = |model: &str| EmbeddingSpace {
        provider: ProviderId::new("own-0000abcd"),
        model: model.into(),
        dimensions: 768,
    };
    let (old, pulled) = (
        server("embeddinggemma:latest@85462619ee72"),
        server("embeddinggemma:latest@0123456789ab"),
    );
    let cloud = space("embed", 768);
    for (p, s) in [(first, &old), (second, &pulled), (second, &cloud)] {
        store.choose_space(p, s, Timestamp(10)).unwrap();
        store.consent(p, s, Timestamp(11)).unwrap();
    }
    // Two versions of one model are two spaces, each with its own record.
    let now = store.choose_space(first, &pulled, Timestamp(12)).unwrap();
    assert_eq!(now.space, pulled);
    assert!(now.consented_at.is_none());

    assert_eq!(
        store
            .withdraw_consent(&ProviderId::new("own-0000abcd"))
            .unwrap(),
        2
    );
    let back = store.choose_space(first, &old, Timestamp(13)).unwrap();
    assert!(back.consented_at.is_none());
    // Another provider's consent stands.
    let other = store.choose_space(second, &cloud, Timestamp(14)).unwrap();
    assert_eq!(other.consented_at, Some(Timestamp(11)));
}

#[test]
fn media_vectors_round_trip_replace_stale_sha_and_preserve_text_chunks() {
    use kalamu_core::{DocumentId, MediaKind, MediaVector};

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("vectors.sqlite");
    let s = space("embeddinggemma-2", 3);
    let job = JobId::new();
    let doc_img = DocumentId::new();
    let doc_audio = DocumentId::new();

    {
        let index = SqliteVectors::open(&path).unwrap();
        index
            .put(&s, &[chunk(key(job, 0), 0, 1, "text", vec![1.0, 0.0, 0.0])])
            .unwrap();
        index
            .put_media(
                &s,
                &[
                    MediaVector {
                        document_id: doc_img,
                        sha256: "sha-old".into(),
                        kind: MediaKind::Image,
                        part: 0,
                        of: 1,
                        page: Some(1),
                        start_ms: None,
                        end_ms: None,
                        vector: vec![0.0, 1.0, 0.0],
                    },
                    MediaVector {
                        document_id: doc_audio,
                        sha256: "sha-audio".into(),
                        kind: MediaKind::Audio,
                        part: 0,
                        of: 2,
                        page: None,
                        start_ms: Some(0),
                        end_ms: Some(240_000),
                        vector: vec![0.0, 0.0, 1.0],
                    },
                ],
            )
            .unwrap();
        // Updating the image file with a new sha256 drops the stale row.
        index
            .put_media(
                &s,
                &[MediaVector {
                    document_id: doc_img,
                    sha256: "sha-new".into(),
                    kind: MediaKind::Image,
                    part: 0,
                    of: 1,
                    page: Some(1),
                    start_ms: None,
                    end_ms: None,
                    vector: vec![0.6, 0.8, 0.0],
                }],
            )
            .unwrap();
    }

    // Reopen from disk: both text chunks and media vectors survive intact.
    let reopened = SqliteVectors::open(&path).unwrap();
    assert_eq!(reopened.vectors(&s, &[job]).unwrap().len(), 1);
    let media = reopened.media_vectors(&s, &[doc_img, doc_audio]).unwrap();
    assert_eq!(media.len(), 2);
    let img = media.iter().find(|m| m.document_id == doc_img).unwrap();
    assert_eq!(img.sha256, "sha-new");
    assert_eq!(img.page, Some(1));
    let audio = media.iter().find(|m| m.document_id == doc_audio).unwrap();
    assert_eq!((audio.start_ms, audio.end_ms), (Some(0), Some(240_000)));
    assert_eq!(
        reopened
            .media_space_count(&s, &[doc_img, doc_audio])
            .unwrap(),
        (2, 24)
    );

    // Each document is listed once, whatever it holds, and one removed leaves every space.
    let other = space("another-model", 3);
    let of_other = media.iter().map(|m| MediaVector {
        vector: vec![1.0, 0.0, 0.0],
        ..m.clone()
    });
    reopened
        .put_media(&other, &of_other.collect::<Vec<_>>())
        .unwrap();
    assert_eq!(reopened.media_documents().unwrap().len(), 2);
    reopened.remove_media_document(doc_audio).unwrap();
    assert_eq!(reopened.media_documents().unwrap(), [doc_img]);
    assert_eq!(
        reopened.media_space_count(&other, &[doc_audio]).unwrap().0,
        0
    );

    reopened
        .remove_media_space(&s, &[doc_img, doc_audio])
        .unwrap();
    assert!(
        reopened
            .media_stamps(&s, &[doc_img, doc_audio])
            .unwrap()
            .is_empty()
    );
    // Text chunks unaffected by removing media space alone.
    assert_eq!(reopened.vectors(&s, &[job]).unwrap().len(), 1);
}

/// The vectors handed over one at a time are the vectors listed, in their order, with where
/// each stands; and the count asked first is at least as many.
#[test]
fn vectors_handed_one_at_a_time_are_the_vectors_listed() {
    let index = SqliteVectors::in_memory().unwrap();
    let s = space("embed", 3);
    let other_space = space("embed", 2);
    let (job, other, unasked) = (JobId::new(), JobId::new(), JobId::new());
    index
        .put(
            &s,
            &[
                chunk(key(job, 0), 0, 2, "a", vec![1.0, 0.0, 0.0]),
                chunk(key(job, 0), 1, 2, "a", vec![0.0, 1.0, 0.0]),
                chunk(key(job, 1), 0, 1, "b", vec![0.5, -0.5, 3.0e-7]),
                // Nothing worth embedding: kept without a vector, and not handed over.
                chunk(key(job, 2), 0, 0, "blank", Vec::new()),
                chunk(key(other, 0), 0, 1, "c", vec![0.0, 0.0, 1.0]),
                chunk(key(unasked, 0), 0, 1, "d", vec![1.0, 1.0, 1.0]),
            ],
        )
        .unwrap();
    index
        .put(
            &other_space,
            &[chunk(key(job, 0), 0, 1, "a", vec![1.0, 0.0])],
        )
        .unwrap();

    let listed = index.vectors(&s, &[job, other]).unwrap();
    assert_eq!(listed.len(), 4);
    let mut handed = Vec::new();
    index
        .each_vector(&s, &[job, other], &mut |place, vector| {
            handed.push((place, vector.to_vec()));
        })
        .unwrap();
    assert_eq!(handed.len(), listed.len());
    for ((place, vector), chunk) in handed.iter().zip(&listed) {
        assert_eq!(
            (place.key, &place.stamp, place.start, place.end),
            (chunk.key, &chunk.stamp, chunk.start, chunk.end)
        );
        assert_eq!(vector, &chunk.vector);
    }
    let most = index.vectors_at_most(&s, &[job, other]).unwrap();
    assert_eq!(most, 5, "the one without a vector counted too");
    assert!(most >= handed.len());
    assert_eq!(index.vectors_at_most(&s, &[]).unwrap(), 0);
    index
        .each_vector(&s, &[], &mut |_, _| panic!("no job, no vector"))
        .unwrap();
}

/// A stamp given again changes what a search holds in memory beside the vectors, so it is
/// read again; a stamp given to a passage that has no chunk of that text changes nothing, and
/// nothing is read again for it.
#[test]
fn a_stamp_that_changes_no_chunk_leaves_what_is_held_in_memory() {
    let index = SqliteVectors::in_memory().unwrap();
    let s = space("embed", 3);
    let job = JobId::new();
    let k = key(job, 0);
    index
        .put(&s, &[chunk(k, 0, 1, "a", vec![1.0, 0.0, 0.0])])
        .unwrap();
    let before = index.generation();
    index.restamp(&s, &k, "another text", "stamp-2").unwrap();
    index.restamp(&s, &key(job, 9), "a", "stamp-2").unwrap();
    assert_eq!(index.generation(), before);
    index.restamp(&s, &k, "a", "stamp-2").unwrap();
    assert!(index.generation() > before);
    assert_eq!(index.stamps(&s, job).unwrap()[0].stamp, "stamp-2");
}
