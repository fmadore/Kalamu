//! Selections handed on to a job: written with their job's links or not at all, listed without
//! their documents, and outliving the job.

use kalamu_core::{
    CannotReadWhy, DecidedBy, Document, DocumentLink, Handoff, HandoffDocument, HandoffId,
    HandoffPipeline, HandoffReads, HandoffSummary, Outcome, ProjectId, ProjectStore, TagDecision,
};

use super::projects::{document, project};
use super::*;

fn record(project: ProjectId, documents: &[Document], job: &Job, at: i64) -> Handoff {
    Handoff {
        id: HandoffId::new(),
        project_id: project,
        approved_at: Timestamp(at),
        job_id: job.id,
        job_name: job.name.clone(),
        collection: None,
        reads: HandoffReads::Texts,
        question: None,
        sorts: Vec::new(),
        pipeline: HandoffPipeline {
            id: "evidence".into(),
            name: "Evidence".into(),
            task: job.task,
            saved_at: Timestamp(1),
            version: "v1".into(),
            setups: Vec::new(),
        },
        earlier: None,
        named: false,
        documents: documents
            .iter()
            .map(|d| HandoffDocument {
                document_id: d.id,
                title: d.title.clone(),
                file_name: d.source.file_name.clone(),
                sha256: d.source.sha256.clone(),
                decision: Some(TagDecision::Keep),
                decided_by: Some(DecidedBy::Hand),
                asked: None,
                changed: false,
                outcome: Outcome::CannotRead {
                    why: CannotReadWhy::NoText,
                },
            })
            .collect(),
    }
}

#[test]
fn a_record_is_listed_without_its_documents_and_read_back_whole() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (first, second) = (job(), job());
    store.create_job(&first)?;
    store.create_job(&second)?;
    let (p, other) = (project("Mission archives"), project("Another"));
    store.put_project(&p)?;
    store.put_project(&other)?;
    let doc = document(&p, &first);
    store.put_document(&doc)?;
    let earlier = record(p.id, std::slice::from_ref(&doc), &first, 5);
    let later = record(p.id, std::slice::from_ref(&doc), &second, 9);
    let link = DocumentLink {
        document_id: doc.id,
        job_id: first.id,
        source_id: first.sources[0].id,
        linked_at: Timestamp(5),
    };
    store.put_handoff(&earlier, std::slice::from_ref(&link))?;
    store.put_handoff(&later, &[])?;
    store.put_handoff(&record(other.id, &[], &second, 7), &[])?;

    // Newest first, the project's own alone.
    let listed = store.handoffs(p.id)?;
    assert_eq!(listed, [later.summary(), earlier.summary()]);
    assert_eq!(listed[0].counts.cannot_read, 1);
    assert_eq!(store.handoff(earlier.id)?, earlier);
    assert_eq!(
        store.handoff_of_job(first.id)?.map(|s| s.id),
        Some(earlier.id)
    );
    assert_eq!(store.links(p.id)?, [link]);
    assert!(matches!(
        store.handoff(HandoffId::new()),
        Err(StoreError::NotFound)
    ));

    // Its job deleted, what was decided and handed on is still known.
    store.delete_job(first.id)?;
    assert_eq!(store.handoff(earlier.id)?, earlier);
    // It goes with its project.
    store.delete_project(p.id)?;
    assert_eq!(store.handoffs(p.id)?, Vec::<HandoffSummary>::new());
    assert_eq!(store.handoffs(other.id)?.len(), 1);
    Ok(())
}

/// A record whose job's sources could not be tied to their documents would say what the project
/// does not know: neither is written.
#[test]
fn a_record_is_not_written_when_a_link_is_refused() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let made = job();
    store.create_job(&made)?;
    let p = project("Mission archives");
    store.put_project(&p)?;
    let doc = document(&p, &made);
    store.put_document(&doc)?;
    let link = |job: JobId| DocumentLink {
        document_id: doc.id,
        job_id: job,
        source_id: made.sources[0].id,
        linked_at: Timestamp(5),
    };
    let refused = store.put_handoff(
        &record(p.id, std::slice::from_ref(&doc), &made, 5),
        &[link(made.id), link(JobId::new())],
    );
    assert!(refused.is_err(), "no such job");
    assert_eq!(store.handoffs(p.id)?, Vec::<HandoffSummary>::new());
    assert_eq!(store.links(p.id)?, Vec::<DocumentLink>::new());
    Ok(())
}
