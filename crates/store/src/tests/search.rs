//! The search index: passages found by their folded text, replaced, removed and forgotten, and
//! a damaged file made again.

#![allow(clippy::unwrap_used)]

use kalamu_core::{
    JobId, Passage, PassageKey, PassagePart, PieceRef, SearchIndex, SetupId, SourceId,
};

use crate::SqliteIndex;

fn passage(job: JobId, index: u32, text: &str) -> (Passage, String) {
    let passage = Passage {
        key: PassageKey {
            job_id: job,
            setup_id: SetupId::new(),
            source_id: SourceId::new(),
            index,
        },
        stamp: format!("v{index}"),
        piece: PieceRef::page(index + 1),
        reviewed: false,
        corrected: false,
        words: 0,
        parts: vec![PassagePart {
            field: None,
            entry: None,
            entry_number: None,
            reason: false,
            text: text.into(),
            lines: Vec::new(),
            by_hand: Vec::new(),
        }],
    };
    // The search crate folds; here the text is already plain.
    (passage, text.to_lowercase())
}

/// Each word required.
fn terms(words: &[&str]) -> Vec<Vec<String>> {
    words.iter().map(|w| vec![w.to_string()]).collect()
}

/// Groups of alternatives, a term of each required.
fn groups(groups: &[&[&str]]) -> Vec<Vec<String>> {
    groups
        .iter()
        .map(|g| g.iter().map(|w| w.to_string()).collect())
        .collect()
}

#[test]
fn a_term_of_each_group_is_required() {
    let index = SqliteIndex::in_memory().unwrap();
    let job = JobId::new();
    let (a, b, c) = (
        passage(job, 0, "La mission catholique de Ouagadougou"),
        passage(job, 1, "La mission protestante de Bobo"),
        passage(job, 2, "Le marché de Bobo"),
    );
    index.put_passages(&[a.clone(), b.clone(), c]).unwrap();
    let mut found = every(&index, &groups(&[&["catholique", "protestante"]])).unwrap();
    found.sort_by_key(|p| p.key.index);
    assert_eq!(found, vec![a.0.clone(), b.0.clone()]);
    assert_eq!(
        every(
            &index,
            &groups(&[&["catholique", "protestante"], &["bobo"]])
        )
        .unwrap(),
        vec![b.0]
    );
    // A group with nothing in it, or a term too short, finds nothing.
    assert!(
        every(&index, &groups(&[&["mission"], &[]]))
            .unwrap()
            .is_empty()
    );
    assert!(
        every(&index, &groups(&[&["mission", "de"]]))
            .unwrap()
            .is_empty()
    );
    // Quotes and the words of FTS5's syntax are text, not operators.
    assert!(every(&index, &groups(&[&["\" or \""]])).unwrap().is_empty());
    assert!(
        every(&index, &groups(&[&["NOT", "AND"]]))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_phrase_is_found_anywhere_in_the_text() {
    let index = SqliteIndex::in_memory().unwrap();
    let job = JobId::new();
    let (a, b) = (
        passage(job, 0, "La mission catholique de Ouagadougou"),
        passage(job, 1, "Rien ici"),
    );
    index.put_passages(&[a.clone(), b]).unwrap();
    assert_eq!(
        every(&index, &terms(&["mission cath"])).unwrap(),
        vec![a.0.clone()]
    );
    // Inside a word, as the review's search finds it.
    assert_eq!(every(&index, &terms(&["tholiq"])).unwrap(), vec![a.0]);
    assert!(
        every(&index, &terms(&["catholique mission"]))
            .unwrap()
            .is_empty()
    );
    // Two letters are too few for the index.
    assert!(every(&index, &terms(&["la"])).unwrap().is_empty());
    // Quotes in the words are words.
    assert!(every(&index, &terms(&["\"mission"])).unwrap().is_empty());
}

#[test]
fn several_terms_are_all_required_anywhere_in_the_passage() {
    let index = SqliteIndex::in_memory().unwrap();
    let job = JobId::new();
    let (a, b) = (
        passage(job, 0, "La mission catholique de Ouagadougou"),
        passage(job, 1, "Ouagadougou, la mosquée"),
    );
    index.put_passages(&[a.clone(), b]).unwrap();
    assert_eq!(
        every(&index, &terms(&["ouagadougou", "mission"])).unwrap(),
        vec![a.0.clone()]
    );
    // In any order, a phrase among them.
    assert_eq!(
        every(&index, &terms(&["catholique", "la mission"])).unwrap(),
        vec![a.0]
    );
    assert_eq!(every(&index, &terms(&["ouagadougou"])).unwrap().len(), 2);
    assert!(
        every(&index, &terms(&["mission", "mosquée"]))
            .unwrap()
            .is_empty()
    );
    // A term too short finds nothing rather than everything.
    assert!(
        every(&index, &terms(&["mission", "la"]))
            .unwrap()
            .is_empty()
    );
    // No term at all is every passage, as the quotations of a draft are looked for in.
    assert_eq!(every(&index, &[]).unwrap().len(), 2);
}

#[test]
fn passages_are_replaced_removed_and_forgotten() {
    let index = SqliteIndex::in_memory().unwrap();
    let job = JobId::new();
    let (mut first, _) = passage(job, 0, "Union culturelle musulmane");
    index
        .put_passages(&[(first.clone(), "union culturelle musulmane".into())])
        .unwrap();
    // A correction replaces the passage: the old words are no longer found.
    first.stamp = "v2".into();
    index
        .put_passages(&[(first.clone(), "union des musulmans".into())])
        .unwrap();
    assert!(every(&index, &terms(&["culturelle"])).unwrap().is_empty());
    assert_eq!(
        every(&index, &terms(&["des musulmans"])).unwrap(),
        vec![first.clone()]
    );
    assert_eq!(
        index.stamps(job).unwrap(),
        vec![(first.key, "v2".to_string())]
    );

    let other = JobId::new();
    let (second, folded) = passage(other, 0, "union des musulmans");
    index.put_passages(&[(second.clone(), folded)]).unwrap();
    let mut jobs = index.indexed_jobs().unwrap();
    jobs.sort();
    let mut expected = vec![job, other];
    expected.sort();
    assert_eq!(jobs, expected);

    index.remove_passages(&[first.key]).unwrap();
    assert_eq!(
        every(&index, &terms(&["musulmans"])).unwrap(),
        vec![second.clone()]
    );
    index.forget_job(other).unwrap();
    assert!(every(&index, &terms(&["musulmans"])).unwrap().is_empty());
    assert_eq!(index.size().unwrap().passages, 0);
}

#[test]
fn clearing_empties_the_index() {
    let index = SqliteIndex::in_memory().unwrap();
    index
        .put_passages(&[passage(JobId::new(), 0, "abc def")])
        .unwrap();
    index.clear().unwrap();
    assert!(every(&index, &terms(&["abc"])).unwrap().is_empty());
    assert_eq!(index.size().unwrap().passages, 0);
}

#[test]
fn a_damaged_file_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("search.sqlite");
    std::fs::write(
        &path,
        b"not a database at all, only bytes that look like nothing",
    )
    .unwrap();
    let index = SqliteIndex::open(&path).unwrap();
    index
        .put_passages(&[passage(JobId::new(), 0, "kept again")])
        .unwrap();
    assert_eq!(every(&index, &terms(&["kept"])).unwrap().len(), 1);
    drop(index);
    // Opened again, it keeps what it holds.
    let index = SqliteIndex::open(&path).unwrap();
    assert_eq!(index.size().unwrap().passages, 1);
}

#[test]
fn a_file_that_fails_to_open_for_another_reason_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("search.sqlite");
    {
        let index = SqliteIndex::open(&path).unwrap();
        index
            .put_passages(&[passage(JobId::new(), 0, "kept")])
            .unwrap();
    }
    let before = std::fs::read(&path).unwrap();
    // Its log cannot be opened: a passing fault, not a damaged index.
    let log = dir.path().join("search.sqlite-wal");
    let _ = std::fs::remove_file(&log);
    std::fs::create_dir(&log).unwrap();
    assert!(SqliteIndex::open(&path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), before);
    std::fs::remove_dir(&log).unwrap();
    assert_eq!(
        SqliteIndex::open(&path).unwrap().size().unwrap().passages,
        1
    );
}

/// The passages of `jobs` that hold `terms`, in the order the index gives them.
fn found(
    index: &SqliteIndex,
    terms: &[Vec<String>],
    jobs: &[JobId],
) -> Result<Vec<Passage>, kalamu_core::StoreError> {
    let mut out = Vec::new();
    index.visit(terms, jobs, &mut |passage| {
        out.push(passage);
        true
    })?;
    Ok(out)
}

/// What every job's passages hold of `terms`: the search of a project that has them all.
fn every(
    index: &SqliteIndex,
    terms: &[Vec<String>],
) -> Result<Vec<Passage>, kalamu_core::StoreError> {
    found(index, terms, &index.indexed_jobs()?)
}

#[test]
fn only_the_jobs_asked_are_searched() {
    let index = SqliteIndex::in_memory().unwrap();
    let (mine, other) = (JobId::new(), JobId::new());
    let (a, b) = (
        passage(mine, 0, "La mission catholique"),
        passage(other, 0, "La mission protestante"),
    );
    index.put_passages(&[a.clone(), b.clone()]).unwrap();
    assert_eq!(
        found(&index, &terms(&["mission"]), &[mine]).unwrap(),
        vec![a.0.clone()]
    );
    assert_eq!(
        found(&index, &terms(&["mission"]), &[other]).unwrap(),
        vec![b.0]
    );
    // No job, nothing; a job with no passage beside one with, only the latter's.
    assert!(found(&index, &terms(&["mission"]), &[]).unwrap().is_empty());
    assert_eq!(
        found(&index, &terms(&["mission"]), &[JobId::new(), mine]).unwrap(),
        vec![a.0]
    );
    // More jobs than a statement takes arguments.
    let mut many: Vec<JobId> = (0..40_000).map(|_| JobId::new()).collect();
    many.push(other);
    assert_eq!(found(&index, &terms(&["mission"]), &many).unwrap().len(), 1);
}
