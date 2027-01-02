//! The counts, the cost and the answers the store reads for a project's screens say what its
//! plain reads say: every piece and correction read and counted by hand, every answer read
//! whole.

use std::collections::HashMap;
use std::sync::Arc;

use kalamu_core::analysis::PageContext;
use kalamu_core::records::context::Before;
use kalamu_core::test_support::WatchedStore;
use kalamu_core::{JobReading, PageHalf, ResultCounts, Snapshot};

use super::*;

/// One piece of each kind, by a match that stops compiling when a kind is added, so the kind
/// is tried against the store's own test of a long text's part.
fn one_of_each() -> Vec<PieceRef> {
    let kinds = [
        PieceRef::page(3),
        PieceRef::Page {
            number: 3,
            half: Some(PageHalf::Left),
        },
        PieceRef::Segment {
            index: 1,
            start_ms: 0,
            end_ms: 1000,
        },
        PieceRef::Whole,
        PieceRef::Passage { number: 2 },
        PieceRef::chapter(1, Some("Introduction".into())),
        PieceRef::Turns {
            number: 1,
            first: 1,
            last: 40,
        },
    ];
    for kind in &kinds {
        match kind {
            PieceRef::Page { .. }
            | PieceRef::Segment { .. }
            | PieceRef::Whole
            | PieceRef::Passage { .. }
            | PieceRef::Chapter { .. }
            | PieceRef::Turns { .. } => {}
        }
    }
    kinds.to_vec()
}

/// The store tells a long text's part as `PieceRef::is_window` does, for every kind of piece.
#[test]
fn the_store_tells_a_long_text_s_parts_as_the_pieces_do() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = job();
    store.create_job(&job)?;
    let kinds = one_of_each();
    let pieces: Vec<PieceState> = kinds
        .iter()
        .enumerate()
        .map(|(i, kind)| PieceState {
            piece: kind.clone(),
            ..piece(&job, i as u32, PieceStatus::Done)
        })
        .collect();
    store.upsert_pieces(&pieces)?;
    let counted = store.result_counts(job.id, None)?;
    let standing = kinds.iter().filter(|k| !k.is_window()).count() as u32;
    assert!(standing < kinds.len() as u32, "a part is among them");
    assert_eq!(
        counted[&(job.setups[0].id, job.sources[0].id)].pieces,
        standing
    );
    Ok(())
}

/// A job of two set-ups over two sources, with pieces of every status, a long text's parts,
/// corrections of every kind (one of a piece that is no longer there, one under a result with
/// no piece), priced and unpriced answers, and an answer shared with the cache.
fn busy(store: &SqliteStore) -> Result<Job, StoreError> {
    let mut job = job();
    job.task = Task::Analysis;
    let mut second = job.sources[0].clone();
    second.id = SourceId::new();
    job.sources.push(second);
    let mut other = job.setups[0].clone();
    other.id = SetupId::new();
    job.setups.push(other);
    store.create_job(&job)?;

    let at = |setup: usize, source: usize, index: u32, status: PieceStatus| PieceState {
        setup_id: job.setups[setup].id,
        source_id: job.sources[source].id,
        cache_key: Some(format!("key-{setup}-{source}-{index}")),
        ..piece(&job, index, status)
    };
    let turns = |number: u32| PieceRef::Turns {
        number,
        first: number * 10,
        last: number * 10 + 9,
    };
    store.upsert_pieces(&[
        at(0, 0, 0, PieceStatus::Done),
        at(0, 0, 1, PieceStatus::Cached),
        at(0, 0, 2, PieceStatus::Failed),
        at(0, 0, 3, PieceStatus::Pending),
        // A long text read in two parts, then whole.
        PieceState {
            piece: turns(1),
            ..at(0, 1, 0, PieceStatus::Done)
        },
        PieceState {
            piece: turns(2),
            ..at(0, 1, 1, PieceStatus::Done)
        },
        PieceState {
            piece: PieceRef::Whole,
            ..at(0, 1, 2, PieceStatus::Done)
        },
        at(1, 0, 0, PieceStatus::Done),
        PieceState {
            cache_key: None,
            ..at(1, 0, 1, PieceStatus::Submitted)
        },
    ])?;
    let fields = |value: &str| {
        vec![
            FieldAnswer {
                reason: Some("It says so".into()),
                ..FieldAnswer::new("tone", FieldValue::Text(value.into()))
            },
            FieldAnswer::new(
                "places",
                FieldValue::List(vec!["Ségou".into(), "Kayes \"la rouge\"".into()]),
            ),
        ]
    };
    for (key, cost, answers) in [
        ("key-0-0-0", Some(0.1), fields("warm")),
        ("key-0-0-1", Some(0.7), fields("cached, not this job's")),
        ("key-0-0-2", Some(0.9), fields("failed, never counted")),
        ("key-0-1-0", Some(0.2), fields("first part")),
        ("key-0-1-1", None, fields("second part")),
        ("key-0-1-2", Some(0.3), fields("whole")),
        ("key-1-0-0", None, Vec::new()),
    ] {
        store.put_result(&StoredResult {
            cache_key: key.into(),
            provider: ProviderId::new("gemini"),
            model: "gemini-3.8-flash".into(),
            output: ProcessOutput {
                text: "Bamako, le 3 mai 1957. ".repeat(50),
                fields: answers,
                ..ProcessOutput::default()
            },
            request: vec![RequestSetting {
                name: "effort".into(),
                value: "low".into(),
            }],
            cost_usd: cost,
            duration_ms: 10,
            created_at: Timestamp::now(),
            read_on: None,
        })?;
    }
    let fix =
        |setup: usize, source: usize, index: u32, text: Option<&str>, reviewed: bool| Correction {
            job_id: job.id,
            setup_id: job.setups[setup].id,
            source_id: job.sources[source].id,
            index,
            text: text.map(String::from),
            fields: None,
            reviewed,
            updated_at: Timestamp::now(),
        };
    let references = |only_checked: bool| {
        vec![FieldAnswer {
            context: Some(Box::new(PageContext {
                before: Before::First,
                continues: false,
                left_out: 0,
                rows: Vec::new(),
                only_checked,
            })),
            ..FieldAnswer::new("references", FieldValue::Entries(Vec::new()))
        }]
    };
    store.put_corrections(&[
        fix(0, 0, 0, None, true),
        fix(0, 0, 1, Some("Corrected"), true),
        fix(0, 0, 9, Some("Of a piece no longer there"), false),
        Correction {
            fields: Some(fields("as the researcher left it")),
            ..fix(0, 1, 2, None, false)
        },
        // Under a result with no piece.
        fix(1, 1, 0, None, true),
        // A bibliography's page whose references were only checked, and one whose were changed.
        Correction {
            fields: Some(references(true)),
            ..fix(1, 0, 0, None, false)
        },
        Correction {
            fields: Some(references(false)),
            ..fix(1, 0, 1, None, false)
        },
    ])?;
    Ok(job)
}

#[test]
fn results_are_counted_as_reading_every_piece_counts_them() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = busy(&store)?;
    let counted = store.result_counts(job.id, None)?;
    assert_eq!(counted, JobReading::read(&store, job.id)?.counts());

    let of = |setup: usize, source: usize| {
        counted
            .get(&(job.setups[setup].id, job.sources[source].id))
            .copied()
    };
    assert_eq!(
        of(0, 0),
        Some(ResultCounts {
            pieces: 4,
            finished: 2,
            failed: 1,
            reviewed: 2,
            corrected: 2
        })
    );
    assert_eq!(
        of(0, 1),
        Some(ResultCounts {
            pieces: 1,
            finished: 1,
            failed: 0,
            reviewed: 0,
            corrected: 1
        }),
        "the whole alone, not the parts it was read in"
    );
    assert_eq!(
        of(1, 1),
        Some(ResultCounts {
            reviewed: 1,
            ..ResultCounts::default()
        })
    );
    assert_eq!(
        of(1, 0).map(|c| c.corrected),
        Some(1),
        "a reference checked is no page corrected"
    );
    assert_eq!(counted.len(), 4);
    assert!(store.result_counts(JobId::new(), None)?.is_empty());

    // One source's alone are its lines of the whole count.
    for source in &job.sources {
        let mut own = counted.clone();
        own.retain(|(_, s), _| *s == source.id);
        assert_eq!(own.len(), 2);
        assert_eq!(store.result_counts(job.id, Some(source.id))?, own);
    }
    let elsewhere = store.result_counts(job.id, Some(SourceId::new()))?;
    assert!(elsewhere.is_empty());
    Ok(())
}

#[test]
fn a_result_s_cost_is_what_its_own_answers_cost() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let job = busy(&store)?;
    for setup in &job.setups {
        for source in &job.sources {
            // By hand, as the document's page added it up: each piece's answer read whole.
            let mut by_hand: Option<f64> = None;
            for piece in store.source_pieces(job.id, setup.id, source.id)? {
                let (PieceStatus::Done, Some(key)) = (piece.status, piece.cache_key) else {
                    continue;
                };
                if let Some(cost) = store
                    .cached_result(&CacheKey(key))?
                    .and_then(|r| r.cost_usd)
                {
                    by_hand = Some(by_hand.unwrap_or(0.0) + cost);
                }
            }
            assert_eq!(store.result_cost(job.id, setup.id, source.id)?, by_hand);
        }
    }
    let cost = |setup: usize, source: usize| {
        store.result_cost(job.id, job.setups[setup].id, job.sources[source].id)
    };
    assert_eq!(cost(0, 0)?, Some(0.1), "not the cached one, nor the failed");
    assert_eq!(cost(0, 1)?, Some(0.2 + 0.3), "the parts were paid for too");
    assert_eq!(cost(1, 0)?, None, "an answer with no price");
    assert_eq!(cost(1, 1)?, None);
    Ok(())
}

#[test]
fn answers_read_together_are_the_answers_read_one_by_one() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    busy(&store)?;
    let keys: Vec<CacheKey> = ["key-0-0-0", "key-0-1-2", "key-1-0-0", "no such key"]
        .iter()
        .map(|k| CacheKey((*k).to_string()))
        .collect();
    let (mut one_by_one, mut given) = (HashMap::new(), HashMap::new());
    for key in &keys {
        if let Some(result) = store.cached_result(key)? {
            one_by_one.insert(key.0.clone(), result.output.fields);
            given.insert(key.0.clone(), result.created_at);
        }
    }
    let together = store.stored_fields(&keys)?;
    assert_eq!(together, one_by_one);
    assert_eq!(store.answered_at(&keys)?, given);
    assert_eq!(given.len(), 3);
    assert_eq!(together.len(), 3, "a key with nothing stored is left out");
    assert_eq!(
        together["key-1-0-0"],
        Vec::new(),
        "an answer with no fields"
    );
    assert_eq!(
        together["key-0-0-0"][0].reason.as_deref(),
        Some("It says so")
    );
    assert!(store.stored_fields(&[])?.is_empty());
    assert!(store.answered_at(&[])?.is_empty());
    Ok(())
}

/// What each result's answers cost is what reading every answer gives, without reading them.
#[test]
fn what_results_cost_is_read_from_the_index_of_costs() -> Result<(), StoreError> {
    let store = Arc::new(SqliteStore::in_memory()?);
    let job = busy(&store)?;
    // A recording's two parts beside the pages, one of them with no price.
    let recording = job.sources[1].id;
    for (index, from, to, key) in [
        (0, 0, 60_000, "key-0-0-1"),
        (1, 60_000, 95_000, "key-1-0-0"),
    ] {
        store.upsert_piece(&PieceState {
            setup_id: job.setups[1].id,
            source_id: recording,
            piece: PieceRef::Segment {
                index,
                start_ms: from,
                end_ms: to,
            },
            cache_key: Some(key.into()),
            ..piece(&job, index, PieceStatus::Cached)
        })?;
    }
    let read = store.result_prices(job.id)?;
    let plain = WatchedStore::new(store.clone(), |_| Ok(())).result_prices(job.id)?;
    assert_eq!(read.len(), plain.len());
    for (result, priced) in &read {
        let expected = plain[result];
        assert!(
            (priced.cost_usd - expected.cost_usd).abs() < 1e-9,
            "{result:?}"
        );
        assert_eq!(
            (priced.pieces, priced.ms),
            (expected.pieces, expected.ms),
            "{result:?}"
        );
    }
    let of = |setup: usize, source: usize| {
        read.get(&(job.setups[setup].id, job.sources[source].id))
            .copied()
    };
    assert_eq!(of(1, 1).map(|p| (p.pieces, p.ms)), Some((1, 60_000)));
    assert_eq!(of(0, 0).map(|p| (p.pieces, p.ms)), Some((2, 0)));
    assert_eq!(of(1, 0), None, "nothing priced");

    let conn = store.conn();
    let mut stmt = conn
        .prepare(&format!("EXPLAIN QUERY PLAN {}", crate::counted::PRICES))
        .map_err(db)?;
    let plan: Vec<String> = stmt
        .query_map(["j"], |row| row.get(3))
        .map_err(db)?
        .collect::<Result<_, _>>()
        .map_err(db)?;
    assert!(
        plan.iter()
            .any(|step| step.contains("COVERING INDEX results_costs")),
        "{plan:?}"
    );
    Ok(())
}

/// What several frozen texts lack is what each, read whole, says it lacks.
#[test]
fn what_frozen_texts_lack_is_read_without_them() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let frozen = |id: &str, missing: &[u32]| Snapshot {
        id: id.to_string(),
        job_id: JobId::new(),
        setup_id: SetupId::new(),
        source_id: SourceId::new(),
        task: Task::TextExtraction,
        original_path: "/scans/article.pdf".into(),
        sha256: id.repeat(8),
        parts: Vec::new(),
        missing: missing.to_vec(),
        created_at: Timestamp(1),
        lines: Vec::new(),
        turns: Vec::new(),
        speaker_roles: Default::default(),
        page_regions: Vec::new(),
        original_source: None,
    };
    for snapshot in [frozen("whole", &[]), frozen("torn", &[3, 12])] {
        store.put_snapshot(&snapshot)?;
    }
    let lack = store.snapshots_missing(&["whole", "torn", "gone"])?;
    assert_eq!(lack, HashMap::from([("torn".to_string(), vec![3, 12])]));
    assert_eq!(lack["torn"], store.snapshot("torn")?.missing);
    assert!(store.snapshots_missing(&[])?.is_empty());
    Ok(())
}

/// A result stored before answers had fields reads as one with none.
#[test]
fn an_answer_stored_without_fields_has_none() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    store
        .conn()
        .execute(
            "INSERT INTO results (cache_key, provider, model, output, duration_ms, created_at)
             VALUES ('old', 'gemini', 'm', '{\"text\":\"Bamako\",\"detected_language\":null,
                \"model_version\":null}', 1, 1)",
            [],
        )
        .map_err(db)?;
    let key = CacheKey("old".into());
    let whole = store.cached_result(&key)?.map(|r| r.output.fields);
    assert_eq!(whole, Some(Vec::new()));
    assert_eq!(store.stored_fields(&[key])?.get("old"), whole.as_ref());
    Ok(())
}

/// The counts and the cost are read where the rows are, by the job's key and the index of
/// costs: no table is read whole.
#[test]
fn the_counts_and_the_cost_seek_their_rows() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let conn = store.conn();
    for (query, args) in [
        (crate::counted::PIECES, 1),
        (crate::counted::PIECES_OF_ONE, 2),
        (crate::counted::CORRECTIONS, 1),
        (crate::counted::CORRECTIONS_OF_ONE, 2),
        (crate::counted::COSTS, 3),
        (crate::counted::FIELDS, 1),
        (crate::counted::ANSWERED_AT, 1),
        (crate::snapshots::MISSING, 1),
    ] {
        let mut stmt = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {query}"))
            .map_err(db)?;
        let plan: Vec<String> = stmt
            .query_map(rusqlite::params_from_iter(vec!["[]"; args]), |row| {
                row.get(3)
            })
            .map_err(db)?
            .collect::<Result<_, _>>()
            .map_err(db)?;
        for table in ["pieces", "p", "corrections", "results", "r", "snapshots"] {
            assert!(
                !plan.iter().any(|s| s.starts_with(&format!("SCAN {table}"))),
                "{query}: {plan:?}"
            );
        }
    }
    Ok(())
}
