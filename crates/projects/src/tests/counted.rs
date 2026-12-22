//! The screening table reads each job a project's links name once, whatever the number of
//! documents linked to it (#244): a job database that counts the jobs it is asked for.

use std::sync::atomic::{AtomicUsize, Ordering};

use kalamu_core::test_support::WatchedStore;

use super::*;

/// The fixture's database, counting every job read.
fn counting(store: &Arc<SqliteStore>) -> (Arc<WatchedStore>, Arc<AtomicUsize>) {
    let reads = Arc::new(AtomicUsize::new(0));
    let counted = reads.clone();
    let store = WatchedStore::new(store.clone(), move |call| {
        if call == "job" {
            counted.fetch_add(1, Ordering::SeqCst);
        }
        Ok(())
    });
    (Arc::new(store), reads)
}

#[test]
fn the_table_reads_each_linked_job_once_whatever_the_links() {
    let f = fixture();
    let p = f.projects.create("Market", "").unwrap();
    let files: Vec<SourceFile> = (0..20)
        .map(|n| f.file(&format!("{n}.pdf"), &n.to_string()))
        .collect();
    f.projects.add_documents(p.id, files.clone(), None).unwrap();
    // Twenty documents linked to one extraction and to one screening: two jobs.
    let extraction = f.job(Task::TextExtraction, files.clone());
    let screening = f.screening(files, &["Relevant"; 20]);
    f.projects
        .link_jobs(p.id, &[extraction.id, screening.id], None)
        .unwrap();

    let (store, reads) = counting(&f.store);
    let projects = Projects::new(f.store.clone(), store);
    let table = projects
        .answers_table(p.id, screening.id, screening.setups[0].id)
        .unwrap();
    assert_eq!(table.rows.len(), 20);
    assert_eq!(
        reads.load(Ordering::SeqCst),
        2,
        "one read per distinct job, not one per link"
    );
}

/// The project's screens say the same whether the job database counts and reads together
/// where its rows are kept (the app's) or only gives its plain reads, every piece and every
/// answer one by one, as the screens read them before (`WatchedStore` adds nothing of its own to
/// the plain reads): the table of documents, each document's page, an analysis's table.
#[test]
fn the_screens_say_what_reading_every_piece_said() {
    let f = fixture();
    let p = f.projects.create("Market", "").unwrap();
    let letters = f.projects.create_collection(p.id, "Letters").unwrap();
    // Twelve documents, two of them with the same content, some in a collection.
    let mut files: Vec<SourceFile> = (0..11)
        .map(|n| f.file(&format!("{n}.pdf"), &n.to_string()))
        .collect();
    files.push(f.file("copy.pdf", "3"));
    let docs = f.projects.add_documents(p.id, files.clone(), None).unwrap();
    f.projects
        .add_to_collection(p.id, letters.id, &docs[..5])
        .unwrap();

    // Read twice, the second time in part; asked a question, then asked it again of some.
    let first = f.job(Task::TextExtraction, files.clone());
    let second = f.job(Task::TextExtraction, files[..4].to_vec());
    let screening = f.screening(files[..8].to_vec(), &["Relevant"; 8]);
    let again = f.screening(files[6..].to_vec(), &["Not relevant"; 6]);
    let gone = f.job(Task::AudioTranscription, files[..2].to_vec());
    f.projects
        .link_jobs(
            p.id,
            &[first.id, second.id, screening.id, again.id, gone.id],
            None,
        )
        .unwrap();

    // What makes a result differ from its neighbours: a page that failed, one taken from the
    // cache, a page corrected and one only reviewed, a long text's part behind its whole, an
    // answer the researcher corrected, an answer no longer stored.
    let piece = |job: &Job, source: usize, index: u32, status: PieceStatus| PieceState {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[source].id,
        index,
        piece: PieceRef::page(index + 1),
        status,
        cache_key: Some(format!("{}-{}-{index}", job.id, job.sources[source].id)),
        error: None,
        reason: None,
        attempts: 1,
        updated_at: Timestamp::now(),
        alone: false,
    };
    f.store
        .upsert_pieces(&[
            piece(&first, 1, 1, PieceStatus::Failed),
            piece(&first, 2, 0, PieceStatus::Cached),
            piece(&second, 0, 2, PieceStatus::Pending),
            PieceState {
                piece: PieceRef::Turns {
                    number: 1,
                    first: 1,
                    last: 30,
                },
                ..piece(&screening, 2, 7, PieceStatus::Done)
            },
        ])
        .unwrap();
    let fix = |job: &Job, source: usize, index: u32| Correction {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[source].id,
        index,
        text: None,
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    };
    f.store
        .put_corrections(&[
            Correction {
                text: Some("Corrected".into()),
                ..fix(&first, 0, 1)
            },
            fix(&first, 4, 1),
            Correction {
                fields: Some(vec![kalamu_core::FieldAnswer::new(
                    "relevance",
                    kalamu_core::FieldValue::Text("Unsure".into()),
                )]),
                reviewed: false,
                ..fix(&screening, 1, 0)
            },
            fix(&screening, 3, 0),
        ])
        .unwrap();
    let answer = format!("{}-{}", screening.id, screening.sources[5].id);
    f.store
        .upsert_piece(&PieceState {
            cache_key: Some(format!("{answer}-pruned")),
            index: 0,
            piece: PieceRef::Whole,
            ..piece(&screening, 5, 0, PieceStatus::Done)
        })
        .unwrap();
    // A job deleted since it was tied.
    f.store.delete_job(gone.id).unwrap();

    let plain = Projects::new(f.store.clone(), counting(&f.store).0);
    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view, plain.view(p.id).unwrap());
    // And they say something: results counted, answers read.
    assert_eq!(view.documents.len(), 12);
    assert_eq!(
        view.documents
            .iter()
            .filter(|d| d.same_content == 1)
            .count(),
        2
    );
    assert!(view.documents.iter().all(|d| !d.tasks.is_empty()));
    assert!(
        view.choices
            .iter()
            .any(|c| c.answers.iter().any(|a| a.value == "Unsure")),
        "{:?}",
        view.choices
    );
    for id in &docs {
        let detail = f.projects.document(p.id, *id).unwrap();
        assert_eq!(detail, plain.document(p.id, *id).unwrap());
        assert!(detail.results.iter().any(|r| r.cost_usd.is_some()));
    }
    for job in [&screening, &again] {
        let table = f
            .projects
            .answers_table(p.id, job.id, job.setups[0].id)
            .unwrap();
        assert_eq!(
            table,
            plain.answers_table(p.id, job.id, job.setups[0].id).unwrap()
        );
        assert!(!table.rows.is_empty());
    }
}
