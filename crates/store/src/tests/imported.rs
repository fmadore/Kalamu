//! A transcript imported from a subtitle file (#674): a job written finished, whole or not at
//! all, and the recording paired with it, in the job and in the documents tied to it alike.

use kalamu_core::captions::{self, lines};
use kalamu_core::{Document, DocumentId, DocumentLink, ImportedTranscript, ProjectStore};

use super::projects::project;
use super::*;

const VTT: &str = "WEBVTT\n\n00:01.000 --> 00:03.000\n<v Fatou>Où êtes-vous né ?\n\n\
                   00:03.000 --> 00:04.000\n<v Oumar>À Gao.\n";

fn subtitles() -> SourceFile {
    let read = captions::read(VTT.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    SourceFile {
        id: SourceId::new(),
        path: "/archive/entretien.vtt".into(),
        file_name: "entretien.vtt".into(),
        sha256: "5e".repeat(32),
        kind: InputKind::Captions,
        page_count: None,
        duration_ms: Some(4_000),
        imported: Some(Box::new(ImportedTranscript {
            captions: read.imported(Timestamp(7), &[]),
            recording: None,
        })),
        ..job().sources[0].clone()
    }
}

fn recording() -> SourceFile {
    SourceFile {
        id: SourceId::new(),
        path: "/archive/cassette.mp3".into(),
        file_name: "cassette.mp3".into(),
        sha256: "ca".repeat(32),
        kind: InputKind::Audio,
        page_count: None,
        duration_ms: Some(5_000),
        ..job().sources[0].clone()
    }
}

/// The import of [`subtitles`]: its job, its piece and what the piece holds.
fn import() -> (Job, PieceState, StoredResult) {
    let mut job = job();
    job.id = JobId::new();
    job.task = Task::AudioTranscription;
    job.status = JobStatus::Completed;
    job.sources = vec![subtitles()];
    job.setups = vec![kalamu_core::Setup::imported()];
    let read = captions::read(VTT.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    let part = lines::parts(&read.cues).remove(0);
    let key = kalamu_core::CacheKey::imported(job.id, job.sources[0].id, &part.piece).0;
    let state = PieceState {
        piece: part.piece,
        cache_key: Some(key.clone()),
        ..piece(&job, 0, PieceStatus::Done)
    };
    let result = StoredResult {
        cache_key: key,
        provider: job.setups[0].provider.clone(),
        model: String::new(),
        output: ProcessOutput {
            text: part.text,
            segments: part.lines,
            ..ProcessOutput::default()
        },
        request: Vec::new(),
        cost_usd: None,
        duration_ms: 0,
        created_at: Timestamp(7),
        read_on: None,
    };
    (job, state, result)
}

#[test]
fn an_import_is_written_finished_or_not_at_all() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (job, state, result) = import();
    store.create_finished_job(
        &job,
        std::slice::from_ref(&state),
        std::slice::from_ref(&result),
    )?;
    assert_eq!(store.job(job.id)?, job);
    assert_eq!(store.pieces(job.id)?, std::slice::from_ref(&state));
    let kept = store.finished_result(&state)?.map(|r| r.output);
    assert_eq!(kept, Some(result.output.clone()));
    let listed = store.list_jobs()?;
    assert!(listed[0].imported && listed[0].models.is_empty());
    assert_eq!((listed[0].pieces_total, listed[0].pieces_finished), (1, 1));

    // A piece of a job that is not there: the job it came with is not either.
    let (other, ..) = import();
    let stray = PieceState {
        job_id: JobId::new(),
        ..state
    };
    assert!(
        store
            .create_finished_job(&other, &[stray], &[result])
            .is_err()
    );
    assert!(matches!(store.job(other.id), Err(StoreError::NotFound)));
    Ok(())
}

#[test]
fn a_recording_is_paired_in_the_job_and_in_the_documents_tied_to_it() -> Result<(), StoreError> {
    let store = SqliteStore::in_memory()?;
    let (job, state, result) = import();
    store.create_finished_job(&job, &[state], &[result])?;
    let source = &job.sources[0];
    let project = project("Entretiens");
    store.put_project(&project)?;
    let document = Document {
        id: DocumentId::new(),
        project_id: project.id,
        title: "Entretien".into(),
        source: source.clone(),
        created_at: Timestamp(3),
        tags: Vec::new(),
        source_description: Default::default(),
        reference: None,
    };
    let link = DocumentLink {
        document_id: document.id,
        job_id: job.id,
        source_id: source.id,
        linked_at: Timestamp(3),
    };
    store.put_document(&document)?;
    store.put_link(&link)?;

    let paired = |store: &SqliteStore| -> Result<[Option<String>; 2], StoreError> {
        let name = |s: &SourceFile| s.recording().map(|r| r.file_name.clone());
        let job = store.job(job.id)?;
        let document = store.document(document.id)?;
        Ok([name(&job.sources[0]), name(&document.source)])
    };
    assert_eq!(paired(&store)?, [None, None]);
    store.set_recording(job.id, source.id, Some(&recording()))?;
    let name = Some("cassette.mp3".to_string());
    assert_eq!(paired(&store)?, [name.clone(), name]);
    store.set_recording(job.id, source.id, None)?;
    assert_eq!(paired(&store)?, [None, None]);

    // Nothing but an imported transcript is paired, and nothing else is changed.
    let read = super::job();
    store.create_job(&read)?;
    let refused = store.set_recording(read.id, read.sources[0].id, Some(&recording()));
    assert!(matches!(refused, Err(StoreError::NotFound)), "{refused:?}");
    assert_eq!(store.job(read.id)?, read);
    Ok(())
}
