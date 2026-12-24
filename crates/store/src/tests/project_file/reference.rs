//! A comparison's frozen reference (#361) travels in a project file: its snapshot and its text
//! come back, its identifiers new, pointing at the earlier job opened beside it; and deleting
//! that earlier job, here or there, loses none of it.

use kalamu_core::FrozenReference;
use kalamu_core::snapshot::{PartText, build};

use super::*;

const LETTRE: &str = "Mon très cher Père, je vous écris de Ségou.";
const ARABE: &str = "قال الإمام: السلام عليكم";

/// A comparison of the fixture's job on its letter, with the letter's corrected pages frozen
/// as its reference.
pub(super) fn compared(f: &Fixture) -> Result<(Job, FrozenReference), StoreError> {
    let mut comparison = job();
    comparison.name = "Two models".into();
    comparison.sources = vec![f.job.sources[0].clone()];
    f.store.create_job(&comparison)?;
    f.store.put_link(&DocumentLink {
        document_id: f.store.documents(f.project)?[0].id,
        job_id: comparison.id,
        source_id: comparison.sources[0].id,
        linked_at: Timestamp(15),
    })?;
    let pages = [PieceRef::page(1), PieceRef::page(2)];
    let (text, parts) = build(&[
        PartText {
            piece: &pages[0],
            text: LETTRE,
            reviewed: true,
            corrected: true,
            failed: false,
        },
        PartText {
            piece: &pages[1],
            text: ARABE,
            reviewed: true,
            corrected: false,
            failed: false,
        },
    ]);
    let reference = FrozenReference {
        job_id: comparison.id,
        source_id: comparison.sources[0].id,
        snapshot: Snapshot {
            id: Snapshot::new_id(),
            job_id: f.job.id,
            setup_id: f.job.setups[0].id,
            source_id: f.job.sources[0].id,
            task: Task::TextExtraction,
            original_path: f.job.sources[0].path.clone(),
            sha256: kalamu_core::fingerprint::sha256_hex(text.as_bytes()),
            parts,
            missing: vec![3],
            created_at: Timestamp(16),
            lines: Vec::new(),
            turns: Vec::new(),
            speaker_roles: Default::default(),
            page_regions: Vec::new(),
            original_source: None,
        },
        text,
    };
    f.store.put_reference(&reference)?;
    Ok((comparison, reference))
}

#[test]
fn a_comparison_s_reference_comes_back_with_the_project() -> Result<(), ProjectFileError> {
    let f = fixture()?;
    let (comparison, reference) = compared(&f)?;
    assert_eq!(
        f.store.references(comparison.id)?,
        std::slice::from_ref(&reference)
    );
    let path = f.saved(false)?;

    let there = SqliteStore::in_memory()?;
    let opened = opened(&f, &there, &path, "there")?;
    let links = there.links(opened.project_id)?;
    let jobs: Vec<Job> = links
        .iter()
        .map(|l| there.job(l.job_id))
        .collect::<Result<_, _>>()?;
    let mine = jobs
        .iter()
        .find(|j| j.name == "Two models")
        .unwrap_or_else(|| panic!("the comparison came back"));
    let earlier = jobs
        .iter()
        .find(|j| j.name == "Letters" && j.task == Task::TextExtraction)
        .unwrap_or_else(|| panic!("the earlier job came back"));
    assert_ne!(mine.id, comparison.id);

    let back = there.references(mine.id)?;
    assert_eq!(back.len(), 1);
    let back = &back[0];
    assert_eq!(back.text, reference.text, "French and Arabic as they were");
    assert_eq!(back.snapshot.sha256, reference.snapshot.sha256);
    assert_eq!(back.snapshot.parts, reference.snapshot.parts);
    assert_eq!(back.snapshot.missing, [3]);
    assert_ne!(back.snapshot.id, reference.snapshot.id, "a new identity");
    assert_eq!(
        back.snapshot.job_id, earlier.id,
        "the earlier job opened beside it"
    );
    assert_eq!(back.source_id, mine.sources[0].id);
    let pieces: Vec<&str> = back.pieces().map(|(_, t)| t).collect();
    assert_eq!(pieces, [LETTRE, ARABE]);

    // The earlier job deleted, there and here: the reference stays with the comparison.
    there.delete_job(earlier.id)?;
    assert_eq!(there.references(mine.id)?.len(), 1);
    f.store.delete_job(f.job.id)?;
    assert_eq!(f.store.references(comparison.id)?, [reference]);
    // The comparison deleted: its reference goes with it.
    there.delete_job(mine.id)?;
    assert!(there.references(mine.id)?.is_empty());
    assert!(matches!(
        there.snapshot(&back.snapshot.id),
        Err(StoreError::NotFound)
    ));
    Ok(())
}
