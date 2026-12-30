//! What was said of a passage two documents share (#672) follows the project, on its documents
//! and the job that read them as they are named there.

use kalamu_core::ReuseVerdict;

use super::*;
use crate::tests::reuse_decisions::{decision, reused};

#[test]
fn what_was_said_of_a_shared_passage_follows_the_project() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let letter = f.store.documents(f.project)?.remove(0);
    let copy = document(
        f.project,
        "Copy of the letter",
        file_source(
            &f.dir.path().join("Archives").join("copy.pdf"),
            b"%PDF copy",
        )?,
    );
    f.store.put_document(&copy)?;
    let made = decision(
        f.project,
        (
            reused(&letter, &f.job, "Mon très cher Père,"),
            reused(&copy, &f.job, "Mon cher Père"),
        ),
        ReuseVerdict::LikelyReuse,
        20,
    );
    f.store.put_reuse_decision(&made)?;
    let path = f.saved(false)?;

    let there = SqliteStore::in_memory()?;
    let p = opened(&f, &there, &path, "there")?.project_id;
    let read = there.reuse_decisions(p)?;
    assert_eq!(read.len(), 1);
    let read = &read[0];
    assert_ne!(read.id, made.id);
    assert_eq!(read.project_id, p);
    let documents = there.documents(p)?;
    let titled = |title: &str| documents.iter().find(|d| d.title == title).map(|d| d.id);
    assert_eq!(Some(read.own.document_id), titled("Letter of 1915"));
    assert_eq!(Some(read.other.document_id), titled("Copy of the letter"));
    assert!(there.links(p)?.iter().any(|l| l.job_id == read.own.job_id));
    assert_eq!(read.own.text, "Mon très cher Père,");
    assert_eq!(
        (read.verdict, read.decided_at),
        (made.verdict, made.decided_at)
    );
    Ok(())
}
