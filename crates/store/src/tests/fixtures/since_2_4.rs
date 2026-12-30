//! What 2.4.0 first kept (`fixtures/generator.rs`, `records_2_4`): read back from its database,
//! and from a project file this version makes of it, where every tie follows what it ties.

use kalamu_core::analysis::cited::CitedValue;
use kalamu_core::{CutReason, FieldAnswer, FieldValue, InputFrom, Outcome, ReuseVerdict};

use super::*;

/// The answers of the one field the analysis asked.
fn cited(fields: &[FieldAnswer]) -> &CitedValue {
    match fields {
        [
            FieldAnswer {
                value: FieldValue::Cited(cited),
                ..
            },
        ] => cited,
        other => panic!("{other:?}"),
    }
}

/// The records that go into a project's file, as `store` has them.
fn followed(store: &SqliteStore) -> Result<(), StoreError> {
    let named = |name: &str| -> Result<Job, StoreError> {
        let listed = store.list_jobs()?;
        let one = listed.iter().find(|j| j.name == name);
        store.job(one.ok_or(StoreError::NotFound)?.id)
    };
    let [read, interview, evidence] = ["Letters", "Interview", "Evidence"].map(named);
    let (read, interview, evidence) = (read?, interview?, evidence?);
    let project = store.projects()?[0].id;
    let documents = store.documents(project)?;
    let [letter, transcript] = documents.as_slice() else {
        panic!("{documents:?}");
    };

    // The interview: a finished job no model read, its recording beside it.
    assert!(interview.is_imported() && interview.models().is_empty());
    for source in [&interview.sources[0], &transcript.source] {
        let recording = source.recording().map(|r| r.file_name.as_str());
        assert_eq!(recording, Some("interview.mp3"));
    }
    let heard = store.finished_result(&store.pieces(interview.id)?[0])?;
    let lines = heard.ok_or(StoreError::NotFound)?.output.segments;
    let speakers: Vec<_> = lines.iter().map(|l| l.speaker.as_deref()).collect();
    assert_eq!(speakers, [Some("Fatou"), Some("Oumar")]);
    let cues: Vec<_> = lines
        .iter()
        .flat_map(|l| &l.cue)
        .map(|c| c.number)
        .collect();
    assert_eq!(cues, [1, 2]);

    // The analysis of the letter's text: its answers as the model gave them, and as the
    // researcher left them.
    let from = evidence.sources[0].derived_from.as_ref();
    let from = from.ok_or(StoreError::NotFound)?;
    assert_eq!((from.job_id, from.made_from.is_some()), (read.id, true));
    assert_eq!(store.snapshot(&from.snapshot_id)?.missing, [3]);
    let given = store.finished_result(&store.pieces(evidence.id)?[0])?;
    let given = given.ok_or(StoreError::NotFound)?;
    let given = cited(&given.output.fields);
    assert_eq!((given.left_out, given.dropped, given.numbered), (2, 1, 2));
    assert_eq!(given.unsupported[0].rejected, ["il pleut"]);
    assert_eq!(given.entries[0].evidence[0].quote, "la pluie manque");
    assert_eq!(given.entries[0].rejected, ["la pluie tarde"]);
    assert!(!given.entries[0].confirmed);
    let corrected = store.corrections(evidence.id)?.remove(0).fields;
    assert!(cited(&corrected.unwrap_or_default()).entries[0].confirmed);

    // What went forward to it, and what did not.
    let handed = store.handoff_of_job(evidence.id)?;
    let handed = store.handoff(handed.ok_or(StoreError::NotFound)?.id)?;
    let [kept, aside] = handed.documents.as_slice() else {
        panic!("{:?}", handed.documents);
    };
    assert_eq!(
        (kept.document_id, aside.document_id),
        (letter.id, transcript.id)
    );
    assert_eq!(aside.outcome, Outcome::SetAside);
    match &kept.outcome {
        Outcome::Reads { source_id, input } => {
            assert_eq!(*source_id, evidence.sources[0].id);
            assert!(
                matches!(input.from, InputFrom::Reading { job_id, .. } if job_id == read.id),
                "{input:?}"
            );
        }
        other => panic!("{other:?}"),
    }

    // What the researcher said of a translation, and of a passage two documents share.
    let right = store.accepted_doubts(read.id)?;
    assert_eq!(right[0].key, "a year written in words");
    let shared = store.reuse_decisions(project)?;
    assert_eq!(shared.len(), 1);
    assert_eq!(
        (shared[0].verdict, shared[0].note.as_str()),
        (ReuseVerdict::Unrelated, "a greeting")
    );
    assert_eq!(
        (shared[0].own.document_id, shared[0].other.document_id),
        (letter.id, transcript.id)
    );

    // What was asked again of the letter, with what wrote each answer.
    let source = read.sources[0].id;
    let passage = store
        .source_passages(read.id, read.setups[0].id, source)?
        .remove(0);
    let region = store.source_region_readings(read.id, source)?.remove(0);
    assert_eq!(region.cut_off, Some(CutReason::Filter));
    for written_by in [passage.written_by, region.written_by] {
        let version = written_by.and_then(|w| w.version);
        assert_eq!(version.as_deref(), Some("gemini-3.8-flash-001"));
    }
    Ok(())
}

#[test]
fn what_2_4_first_kept_is_read_back_and_follows_its_project() -> Result<(), ProjectFileError> {
    for &version in FIXTURES {
        if version_before(version, SELECTIONS_FROM) {
            continue;
        }
        let (dir, path) = copied(version)?;
        let store = SqliteStore::open(&path)?;
        followed(&store)?;
        let project = store.projects()?[0].id;
        // Paths of this computer, which no file carries.
        assert!(store.project_folders(project)?[0].looked_at.is_some());
        assert!(store.folder_files(project)?[0].left_out);

        with_a_fingerprint(&store)?;
        let file = dir.path().join("Mission archives.kalamu");
        let places = |name: &str| project_file::places(dir.path(), name);
        store.save_project_file(project, &file, false, &places("here"), &|_| {})?;
        let there = SqliteStore::in_memory()?;
        let opened = there.open_project_file(&file, &places("there"), &|_| {})?;
        followed(&there)?;
        assert!(there.project_folders(opened.project_id)?.is_empty());
    }
    Ok(())
}
