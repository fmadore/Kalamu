//! What the researcher said of the passages two documents share (#672): kept with both wordings,
//! gone with either document, and standing when the job a text was read in is deleted.

use kalamu_core::{
    Document, ProjectId, ProjectStore, ReuseDecision, ReuseDecisionId, ReuseVerdict, ReusedText,
};

use super::projects::{document, project};
use super::*;

/// The passage `text` of a document, on its first page, as `job` read it.
pub(super) fn reused(document: &Document, job: &Job, text: &str) -> ReusedText {
    ReusedText {
        document_id: document.id,
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        piece: PieceRef::page(1),
        last_index: 0,
        last_piece: PieceRef::page(1),
        start: 0,
        end: text.chars().count() as u32,
        text: text.into(),
    }
}

pub(super) fn decision(
    project: ProjectId,
    (own, other): (ReusedText, ReusedText),
    verdict: ReuseVerdict,
    at: i64,
) -> ReuseDecision {
    ReuseDecision {
        id: ReuseDecisionId::new(),
        project_id: project,
        verdict,
        note: String::new(),
        task: None,
        own,
        other,
        shared: 4,
        near: 0,
        decided_at: Timestamp(at),
    }
}

#[test]
fn a_decision_goes_with_either_document_and_outlives_the_job() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let read = job();
    store.create_job(&read)?;
    let (p, elsewhere) = (project("Presse"), project("Another"));
    store.put_project(&p)?;
    store.put_project(&elsewhere)?;
    let documents = [(); 3].map(|()| document(&p, &read));
    for document in &documents {
        store.put_document(document)?;
    }
    let [a, b, c] = &documents;
    let text = |d: &Document| reused(d, &read, "Avis aux « fidèles » de Bobo");
    let first = decision(p.id, (text(a), text(b)), ReuseVerdict::LikelyReuse, 9);
    let second = decision(p.id, (text(c), text(a)), ReuseVerdict::Boilerplate, 5);
    let third = decision(p.id, (text(b), text(c)), ReuseVerdict::Undecided, 7);
    for decision in [&first, &second, &third] {
        store.put_reuse_decision(decision)?;
    }
    assert_eq!(
        store.reuse_decisions(p.id)?,
        [second.clone(), third.clone(), first.clone()],
        "in the order decided"
    );
    assert_eq!(store.reuse_decisions(elsewhere.id)?, []);

    // Decided again: in the place of what was.
    let again = ReuseDecision {
        verdict: ReuseVerdict::Unrelated,
        note: "the same prayer".into(),
        decided_at: Timestamp(12),
        ..first.clone()
    };
    store.put_reuse_decision(&again)?;
    assert_eq!(
        store.reuse_decisions(p.id)?,
        [second.clone(), third.clone(), again.clone()]
    );
    store.delete_reuse_decision(third.id)?;
    assert!(matches!(
        store.delete_reuse_decision(third.id),
        Err(StoreError::NotFound)
    ));

    store.delete_job(read.id)?;
    assert_eq!(
        store.reuse_decisions(p.id)?,
        [second.clone(), again.clone()]
    );
    store.delete_document(b.id)?;
    assert_eq!(store.reuse_decisions(p.id)?, [second]);
    store.delete_project(p.id)?;
    assert_eq!(store.reuse_decisions(p.id)?, []);
    Ok(())
}
