//! Projects over a real job database: documents added without copies, jobs attached after the
//! matches are checked, results gathered by document, and deletions that never reach a job.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use kalamu_core::{
    Correction, DescriptionField, DocumentId, InputKind, Job, JobId, JobSettings, JobStatus,
    JobStore, MemoTarget, OutputSettings, PieceRef, PieceState, PieceStatus, ProcessOutput,
    PromptSnapshot, ProviderId, ReuseDecision, ReuseDecisionId, ReuseVerdict, ReusedText, Setup,
    SetupId, SetupOptions, SourceFile, SourceId, StoredResult, Task, Timestamp,
};
use kalamu_store::SqliteStore;

use super::*;

mod added;
mod asked_again;
mod counted;
mod decided;
mod described;
mod filled;
mod handed;
mod kept;
mod manifest;
mod matrix;
mod new_files;
mod profiled;
mod project_file;
mod queue;
mod scale;
mod screened;
mod tags;
mod timeline;

struct Fixture {
    projects: Projects,
    store: Arc<SqliteStore>,
    dir: tempfile::TempDir,
}

/// A CSV export's text after the byte-order mark it must start with.
/// A table as the app writes it, without the byte-order mark it must start with.
fn csv_body(table: kalamu_core::Table) -> String {
    let csv = kalamu_export::table_csv(&table).unwrap();
    csv.strip_prefix('\u{feff}')
        .unwrap_or_else(|| panic!("a CSV starts with a byte-order mark, for Excel"))
        .to_string()
}

fn fixture() -> Fixture {
    let store = Arc::new(SqliteStore::in_memory().unwrap());
    Fixture {
        projects: Projects::new(store.clone(), store.clone()),
        store,
        dir: tempfile::tempdir().unwrap(),
    }
}

impl Fixture {
    /// A file on disk, as New job would have inspected it.
    fn file(&self, name: &str, content: &str) -> SourceFile {
        let path = self.dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        SourceFile {
            id: SourceId::new(),
            path: path.display().to_string(),
            file_name: name.into(),
            sha256: kalamu_core::fingerprint::sha256_hex(content.as_bytes()),
            size_bytes: content.len() as u64,
            modified_ms: None,
            kind: InputKind::Pdf,
            page_count: Some(2),
            duration_ms: None,
            split_spreads: false,
            even_out_volume: false,
            dense_pages: None,
            title: None,
            derived_from: None,
            pages: Vec::new(),
            prepared: Vec::new(),
            origin_sha256: None,
            origin_path: None,
            chosen_pages: Vec::new(),
            imported: None,
            imported_ocr: None,
            read_as: None,
        }
    }

    /// A job of `task` over `sources` with one set-up, both pages of each read, the first
    /// reviewed, at $0.01 a page.
    fn job(&self, task: Task, sources: Vec<SourceFile>) -> Job {
        let job = Job {
            id: JobId::new(),
            name: format!("{} job", task.as_str()),
            task,
            created_at: Timestamp::now(),
            sources,
            setups: vec![Setup {
                id: SetupId::new(),
                label: "gemini-3.8-flash".into(),
                provider: ProviderId::new("gemini"),
                model: "gemini-3.8-flash".into(),
                prompt: PromptSnapshot {
                    preset_id: None,
                    preset_name: "Printed".into(),
                    template: String::new(),
                    text: String::new(),
                    user_prompt: String::new(),
                    schema: None,
                },
                options: SetupOptions::default(),
                merge: None,
                pages_cap: None,
                windows: None,
            }],
            settings: JobSettings::default(),
            output: OutputSettings::default(),
            status: JobStatus::Completed,
        };
        self.store.create_job(&job).unwrap();
        for source in &job.sources {
            for index in 0..2 {
                let key = format!("{}-{}-{index}", job.id, source.id);
                self.store
                    .put_result(&StoredResult {
                        cache_key: key.clone(),
                        provider: ProviderId::new("gemini"),
                        model: "gemini-3.8-flash".into(),
                        output: ProcessOutput::default(),
                        request: Vec::new(),
                        cost_usd: Some(0.01),
                        duration_ms: 1,
                        created_at: Timestamp::now(),
                        read_on: None,
                    })
                    .unwrap();
                self.store
                    .upsert_piece(&PieceState {
                        job_id: job.id,
                        setup_id: job.setups[0].id,
                        source_id: source.id,
                        index,
                        piece: PieceRef::page(index + 1),
                        status: PieceStatus::Done,
                        cache_key: Some(key),
                        error: None,
                        reason: None,
                        attempts: 1,
                        updated_at: Timestamp::now(),
                        alone: false,
                    })
                    .unwrap();
            }
            self.store
                .put_correction(&Correction {
                    job_id: job.id,
                    setup_id: job.setups[0].id,
                    source_id: source.id,
                    index: 0,
                    text: None,
                    fields: None,
                    reviewed: true,
                    updated_at: Timestamp::now(),
                })
                .unwrap();
        }
        job
    }
}

#[test]
fn documents_are_added_once_and_grouped_without_copies() {
    let f = fixture();
    let p = f
        .projects
        .create("  Mission archives ", "Letters, 1890-1920")
        .unwrap();
    assert_eq!(p.name, "Mission archives");
    assert!(matches!(
        f.projects.create("  ", ""),
        Err(ProjectError::NoName)
    ));
    let letters = f.projects.create_collection(p.id, "Letters").unwrap();
    let dossier = f.projects.create_collection(p.id, "Dossier 3").unwrap();

    let a = f.file("letter-1915.pdf", "a");
    let copy = f.file("copy-of-letter.pdf", "a");
    let docs = f
        .projects
        .add_documents(p.id, vec![a.clone(), copy, a.clone()], Some(letters.id))
        .unwrap();
    // The same file twice is one document; the same bytes elsewhere is another, pointed out.
    assert_eq!(docs[0], docs[2]);
    assert_ne!(docs[0], docs[1]);
    f.projects
        .add_to_collection(p.id, dossier.id, &[docs[0]])
        .unwrap();

    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view.documents.len(), 2);
    let first = &view.documents[0];
    assert_eq!(first.document.title, "letter-1915");
    assert_eq!(first.collections.len(), 2, "in two collections, held once");
    assert_eq!(first.same_content, 1);
    assert!(!first.missing);
    let counts: Vec<(String, u32)> = view
        .collections
        .iter()
        .map(|c| (c.collection.name.clone(), c.documents))
        .collect();
    assert_eq!(
        counts,
        vec![("Dossier 3".to_string(), 1), ("Letters".to_string(), 2)]
    );

    // Typed through the folder above, as an earlier version kept it: the same file.
    let mut around = SourceFile {
        id: SourceId::new(),
        ..a.clone()
    };
    let above = f.dir.path().join("scripts").join("..").join(&a.file_name);
    around.path = above.display().to_string();
    let again = f.projects.add_documents(p.id, vec![around.clone()], None);
    assert_eq!(again.unwrap(), [docs[0]]);
    let read = f.job(Task::TextExtraction, vec![around.clone()]);
    assert_eq!(f.projects.link_job(p.id, read.id, None).unwrap(), [docs[0]]);
    f.projects
        .detach(p.id, docs[0], read.id, around.id)
        .unwrap();

    // Out of a collection, still in the project; a collection deleted, its documents stay.
    f.projects
        .remove_from_collection(p.id, letters.id, &[docs[1]])
        .unwrap();
    f.projects.delete_collection(p.id, letters.id).unwrap();
    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view.documents.len(), 2);
    assert_eq!(view.collections.len(), 1);

    // A file moved or deleted since is said to be missing; the document stays.
    std::fs::remove_file(&a.path).unwrap();
    assert!(f.projects.view(p.id).unwrap().documents[0].missing);
    // A folder in its place is not the file: new work handed it would read all it holds.
    std::fs::create_dir(&a.path).unwrap();
    let row = &f.projects.view(p.id).unwrap().documents[0];
    assert!(row.missing);
    assert_eq!(row.file_for_new_job(), None);
    assert_eq!(f.projects.missing_originals(p.id).unwrap().len(), 1);
}

#[test]
fn an_existing_job_is_attached_as_the_researcher_chooses() {
    let f = fixture();
    let p = f.projects.create("Newspapers", "").unwrap();
    let issue = f.file("issue-12.pdf", "issue");
    let copy = f.file("issue-12 (copy).pdf", "issue");
    let other = f.file("issue-13.pdf", "other");
    let docs = f
        .projects
        .add_documents(p.id, vec![issue.clone(), copy], None)
        .unwrap();

    // A job run earlier, outside the project, on the same file re-inspected (a new source id)
    // and on a file the project does not hold.
    let mut again = issue.clone();
    again.id = SourceId::new();
    let job = f.job(Task::TextExtraction, vec![again.clone(), other.clone()]);
    let plan = f.projects.attach_plan(p.id, job.id).unwrap();
    assert_eq!(plan[0].proposed, Some(docs[0]), "same file, same place");
    assert_eq!(
        plan[0].same_content.len(),
        1,
        "the copy is offered, not chosen"
    );
    assert_eq!(plan[0].same_content[0].id, docs[1]);
    assert_eq!(plan[1].proposed, None, "a new document");
    assert!(plan.iter().all(|m| m.linked.is_none()));

    let dossier = f.projects.create_collection(p.id, "1958").unwrap();
    let choices: Vec<AttachChoice> = plan
        .iter()
        .map(|m| AttachChoice {
            source_id: m.source_id,
            document: m.proposed,
        })
        .collect();
    let attached = f
        .projects
        .attach(p.id, job.id, &choices, Some(dossier.id))
        .unwrap();
    assert_eq!(attached[0], docs[0]);
    let plan = f.projects.attach_plan(p.id, job.id).unwrap();
    assert_eq!(plan[0].linked, Some(docs[0]));

    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view.jobs, vec![job.id]);
    assert_eq!(view.documents.len(), 3, "the new file became a document");
    let new = view
        .documents
        .iter()
        .find(|d| d.document.source.path == other.path)
        .unwrap();
    assert_eq!(
        new.collections,
        vec![dossier.id],
        "and went to the chosen collection"
    );
    let row = &view.documents[0];
    assert_eq!(row.tasks.len(), 1);
    assert_eq!(
        (
            row.tasks[0].results,
            row.tasks[0].finished,
            row.tasks[0].reviewed
        ),
        (1, 1, 0),
        "read in full, one page of two reviewed"
    );

    // The document's page: the result with its counts, its cost, and how to open it.
    let detail = f.projects.document(p.id, docs[0]).unwrap();
    assert_eq!(detail.results.len(), 1);
    let result = &detail.results[0];
    assert_eq!(
        result.source_id, again.id,
        "the job's own source, for its review"
    );
    assert_eq!((result.pieces, result.finished, result.reviewed), (2, 2, 1));
    assert!(result.cost_usd.is_some_and(|c| (c - 0.02).abs() < 1e-12));
    assert!(!result.preferred);

    // A source not in the job, or a document of another project, is refused, with nothing
    // written.
    let elsewhere = f.projects.create("Other", "").unwrap();
    let theirs = f
        .projects
        .add_documents(elsewhere.id, vec![f.file("x.pdf", "x")], None)
        .unwrap();
    let wrong = [AttachChoice {
        source_id: plan[1].source_id,
        document: Some(theirs[0]),
    }];
    assert!(matches!(
        f.projects.attach(p.id, job.id, &wrong, None),
        Err(ProjectError::Elsewhere(_))
    ));
}

#[test]
fn a_job_started_in_the_project_is_linked_to_its_documents() {
    let f = fixture();
    let p = f.projects.create("Interviews", "").unwrap();
    let a = f.file("a.pdf", "a");
    let docs = f
        .projects
        .add_documents(p.id, vec![a.clone()], None)
        .unwrap();
    let documents = f.store.documents(p.id).unwrap();
    // New job was given the documents' sources, ids and all, and one more file.
    let b = f.file("b.pdf", "b");
    let job = f.job(Task::TextExtraction, vec![documents[0].source.clone(), b]);
    let linked = f.projects.link_job(p.id, job.id, None).unwrap();
    assert_eq!(linked[0], docs[0]);
    assert_eq!(f.store.documents(p.id).unwrap().len(), 2);
    // Linking again changes nothing.
    f.projects.link_job(p.id, job.id, None).unwrap();
    assert_eq!(f.store.links(p.id).unwrap().len(), 2);
    assert_eq!(f.store.documents(p.id).unwrap().len(), 2);
}

/// A document is titled by its file's name read as words, but by the name someone gave it as it
/// was given: a video's title, or that of pages grouped as one document.
#[test]
fn a_document_s_first_title_is_the_name_someone_gave_or_a_readable_one() {
    let f = fixture();
    let p = f.projects.create("Press", "").unwrap();
    let slug = "burkina-faso-une-attaque-a-djibo";
    let article = f.file(&format!("{slug}.pdf"), "article");
    let video = SourceFile {
        title: Some(slug.into()),
        ..f.file("video", "video")
    };
    let page = SourceFile {
        kind: InputKind::Image,
        ..f.file("page.png", "page")
    };
    let pages = SourceFile::image_document(slug, vec![kalamu_core::PageFile::of(&page).unwrap()]);
    f.projects
        .add_documents(p.id, vec![article, video, pages], None)
        .unwrap();
    let documents = f.store.documents(p.id).unwrap();
    let titles: Vec<&str> = documents.iter().map(|d| d.title.as_str()).collect();
    assert_eq!(titles, ["Burkina faso une attaque a djibo", slug, slug]);
}

#[test]
fn several_jobs_are_linked_together_or_not_at_all() {
    let f = fixture();
    let p = f.projects.create("Interviews", "").unwrap();
    let c = f.projects.create_collection(p.id, "Added").unwrap();
    let (a, b) = (f.file("a.pdf", "a"), f.file("b.pdf", "b"));
    let first = f.job(Task::TextExtraction, vec![a.clone()]);
    // The same file read again by a second job, and another file.
    let second = f.job(Task::Analysis, vec![a, b]);

    // A job that does not exist stops the whole selection before anything is written.
    let missing = JobId::new();
    assert!(
        f.projects
            .link_jobs(p.id, &[first.id, missing], Some(c.id))
            .is_err()
    );
    assert!(f.store.documents(p.id).unwrap().is_empty());
    assert!(f.store.links(p.id).unwrap().is_empty());

    let linked = f
        .projects
        .link_jobs(p.id, &[first.id, second.id], Some(c.id))
        .unwrap();
    assert_eq!(linked.len(), 3);
    assert_eq!(linked[0], linked[1], "the same file is one document");
    assert_eq!(f.store.documents(p.id).unwrap().len(), 2);
    assert_eq!(f.store.links(p.id).unwrap().len(), 3);
    assert_eq!(f.store.members(p.id).unwrap().len(), 2);

    // Made again for another collection: the documents the project had already go there too.
    let other = f.projects.create_collection(p.id, "June").unwrap();
    let again = f
        .projects
        .link_jobs(p.id, &[first.id, second.id], Some(other.id))
        .unwrap();
    assert_eq!(again, linked);
    let members = f.store.members(p.id).unwrap();
    let in_other: Vec<_> = members.iter().filter(|(c, _)| *c == other.id).collect();
    assert_eq!((members.len(), in_other.len()), (4, 2));
}

/// The same subtitle file imported twice is one document, which has the recording that came with
/// either import; one that has its recording keeps it.
#[test]
fn a_document_takes_the_recording_that_came_with_another_import_of_its_subtitles() {
    const SRT: &str = "1\n00:00:01,000 --> 00:00:03,000\nOù êtes-vous né ?\n";
    let read = kalamu_core::captions::read(SRT.as_bytes()).unwrap();
    let f = fixture();
    let (tape, copy) = (f.file("tape.mp3", "tape"), f.file("copy.mp3", "copy"));
    let import = |recording: Option<&SourceFile>| {
        let subtitles = SourceFile {
            kind: InputKind::Captions,
            imported: Some(Box::new(kalamu_core::ImportedTranscript {
                captions: read.imported(Timestamp(7), &[]),
                recording: recording.cloned().map(Box::new),
            })),
            ..f.file("interview.srt", SRT)
        };
        f.job(Task::AudioTranscription, vec![subtitles]).id
    };
    let (without, with, other) = (import(None), import(Some(&tape)), import(Some(&copy)));
    let recorded = |project| {
        let documents = f.store.documents(project).unwrap();
        assert_eq!(documents.len(), 1);
        documents[0].source.recording().map(|r| r.file_name.clone())
    };
    let together = f.projects.create("Together", "").unwrap().id;
    let linked = f
        .projects
        .link_jobs(together, &[without, with, other], None);
    assert_eq!(linked.unwrap().len(), 3);
    assert_eq!(recorded(together).as_deref(), Some("tape.mp3"));

    let later = f.projects.create("One by one", "").unwrap().id;
    for (job, known) in [
        (without, None),
        (with, Some("tape.mp3")),
        (other, Some("tape.mp3")),
    ] {
        f.projects.link_job(later, job, None).unwrap();
        assert_eq!(recorded(later).as_deref(), known);
    }
    assert_eq!(f.store.links(later).unwrap().len(), 3);
}

#[test]
fn an_analysis_of_frozen_text_joins_the_document_it_was_read_from() {
    let f = fixture();
    let p = f.projects.create("Letters", "").unwrap();
    let docs = f
        .projects
        .add_documents(p.id, vec![f.file("a.pdf", "a")], None)
        .unwrap();
    let source = f.store.documents(p.id).unwrap()[0].source.clone();
    let extraction = f.job(Task::TextExtraction, vec![source.clone()]);
    f.projects.link_job(p.id, extraction.id, None).unwrap();
    // The analysis read a text frozen in the app's data folder, not the scan.
    let mut frozen = f.file("snapshot.txt", "frozen");
    frozen.kind = InputKind::Text;
    frozen.derived_from = Some(kalamu_core::DerivedFrom {
        snapshot_id: "s1".into(),
        job_id: extraction.id,
        setup_id: extraction.setups[0].id,
        source_id: source.id,
        original_path: source.path.clone(),
        unit: None,
        timed: false,
        pseudonymised: false,
        made_with: None,
        upstream_sha256: None,
        made_from: None,
        placed: false,
        has_pages: false,
    });
    let analysis = f.job(Task::Analysis, vec![frozen]);
    let linked = f.projects.link_job(p.id, analysis.id, None).unwrap();
    assert_eq!(linked, docs, "the same document, not a new one");
    let detail = f.projects.document(p.id, docs[0]).unwrap();
    let tasks: Vec<Task> = detail.results.iter().map(|r| r.task).collect();
    assert!(tasks.contains(&Task::Analysis) && tasks.contains(&Task::TextExtraction));
}

/// A pseudonymised copy of a text file no job had read (#214) is a text of its own: its
/// analysis is the document's all the same, of two files alike the one it was made from.
#[test]
fn an_analysis_of_a_text_files_pseudonymised_copy_joins_the_document_it_was_made_from() {
    let f = fixture();
    let p = f.projects.create("Letters", "").unwrap();
    let mut twin = f.file("copie.txt", "Moussa");
    let mut own = f.file("a.txt", "Moussa");
    (own.kind, twin.kind) = (InputKind::Text, InputKind::Text);
    assert_eq!(own.sha256, twin.sha256);
    let docs = f
        .projects
        .add_documents(p.id, vec![twin, own.clone()], None)
        .unwrap();
    let copy = |path: Option<String>| {
        let mut copy = f.file("Person 1-pseudonymised.txt", "Person 1");
        copy.kind = InputKind::Text;
        copy.origin_sha256 = Some(own.sha256.clone());
        copy.origin_path = path;
        copy
    };
    let analysis = f.job(Task::Analysis, vec![copy(Some(own.path.clone()))]);
    assert_eq!(
        f.projects.link_job(p.id, analysis.id, None).unwrap(),
        [docs[1]],
        "the document it was made from, not a new one"
    );
    // A copy frozen before Kalamu kept the file's place has its content alone to go by.
    let before = f.job(Task::Analysis, vec![copy(None)]);
    assert_eq!(
        f.projects.link_job(p.id, before.id, None).unwrap(),
        [docs[0]]
    );
    assert_eq!(f.store.documents(p.id).unwrap().len(), 2);
}

#[test]
fn a_preferred_result_is_the_researchers_and_survives_a_newer_run() {
    let f = fixture();
    let p = f.projects.create("Letters", "").unwrap();
    let a = f.file("a.pdf", "a");
    let docs = f.projects.add_documents(p.id, vec![a], None).unwrap();
    let source = f.store.documents(p.id).unwrap()[0].source.clone();
    let first = f.job(Task::TextExtraction, vec![source.clone()]);
    f.projects.link_job(p.id, first.id, None).unwrap();
    let choice = Some((first.id, first.setups[0].id));
    // Not for another task, nor from a job the document is not tied to.
    assert!(
        f.projects
            .set_preferred(p.id, docs[0], Task::Analysis, choice)
            .is_err()
    );
    let unrelated = f.job(Task::TextExtraction, vec![f.file("z.pdf", "z")]);
    assert!(
        f.projects
            .set_preferred(
                p.id,
                docs[0],
                Task::TextExtraction,
                Some((unrelated.id, unrelated.setups[0].id))
            )
            .is_err()
    );
    f.projects
        .set_preferred(p.id, docs[0], Task::TextExtraction, choice)
        .unwrap();

    // A newer run does not take its place.
    let second = f.job(Task::TextExtraction, vec![source]);
    f.projects.link_job(p.id, second.id, None).unwrap();
    let detail = f.projects.document(p.id, docs[0]).unwrap();
    assert_eq!(detail.results.len(), 2);
    let preferred: Vec<JobId> = detail
        .results
        .iter()
        .filter(|r| r.preferred)
        .map(|r| r.job_id)
        .collect();
    assert_eq!(preferred, vec![first.id]);
    assert!(f.projects.view(p.id).unwrap().documents[0].tasks[0].preferred);

    // Untied from the job, the choice goes with it.
    f.projects
        .detach(p.id, docs[0], first.id, detail.results[1].source_id)
        .unwrap();
    let detail = f.projects.document(p.id, docs[0]).unwrap();
    assert_eq!(detail.results.len(), 1);
    assert!(detail.results.iter().all(|r| !r.preferred));
}

/// What the researcher said of a passage two documents share.
fn shared(project: ProjectId, job: &Job, own: DocumentId, other: DocumentId) -> ReuseDecision {
    let side = |document_id| ReusedText {
        document_id,
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index: 0,
        piece: PieceRef::page(1),
        last_index: 0,
        last_piece: PieceRef::page(1),
        start: 0,
        end: 5,
        text: "words".into(),
    };
    ReuseDecision {
        id: ReuseDecisionId::new(),
        project_id: project,
        verdict: ReuseVerdict::LikelyReuse,
        note: String::new(),
        task: None,
        own: side(own),
        other: side(other),
        shared: 1,
        near: 0,
        decided_at: Timestamp(1),
    }
}

#[test]
fn two_documents_found_to_be_one_are_merged_without_reading_again() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap();
    let c = f.projects.create_collection(p.id, "Box 4").unwrap();
    let docs = f
        .projects
        .add_documents(
            p.id,
            vec![f.file("scan.pdf", "same"), f.file("scan-copy.pdf", "same")],
            None,
        )
        .unwrap();
    f.projects
        .add_to_collection(p.id, c.id, &[docs[1]])
        .unwrap();
    let sources: Vec<SourceFile> = f
        .store
        .documents(p.id)
        .unwrap()
        .into_iter()
        .map(|d| d.source)
        .collect();
    let job = f.job(Task::TextExtraction, vec![sources[1].clone()]);
    f.projects.link_job(p.id, job.id, None).unwrap();
    let describe = |document, parts: &[(DescriptionField, &str)]| {
        let parts = parts.iter().map(|(f, v)| (*f, (*v).to_string())).collect();
        f.projects.describe_document(p.id, document, parts).unwrap();
    };
    describe(docs[0], &[(DescriptionField::Fonds, "19G")]);
    describe(
        docs[1],
        &[
            (DescriptionField::Fonds, "20G"),
            (DescriptionField::Citation, "ANS, 19G 1"),
        ],
    );
    let note = |document_id| MemoTarget::Document { document_id };
    f.projects
        .save_memo(p.id, note(docs[1]), "Setting", "At home", None)
        .unwrap();
    let other = f
        .projects
        .add_documents(p.id, vec![f.file("other.pdf", "other")], None)
        .unwrap()[0];
    let said = |own, other| {
        let decision = shared(p.id, &job, own, other);
        f.store.put_reuse_decision(&decision).unwrap();
        decision.id
    };
    let (kept_with, _) = (said(other, docs[1]), said(docs[0], docs[1]));

    f.projects.merge_documents(p.id, docs[1], docs[0]).unwrap();
    // What it shares with another document is the other's and the one kept's; what the two
    // shared is one text now.
    let decisions = f.store.reuse_decisions(p.id).unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].id, kept_with);
    assert_eq!(decisions[0].other.document_id, docs[0]);
    f.projects.delete_documents(p.id, &[other]).unwrap();
    let kept = f.store.document(docs[0]).unwrap().source_description;
    assert_eq!(kept[&DescriptionField::Fonds], "19G", "its own is kept");
    assert_eq!(kept[&DescriptionField::Citation], "ANS, 19G 1");
    let memos = f.projects.memos(p.id, Some(&note(docs[0]))).unwrap();
    assert_eq!(memos.len(), 1);
    assert_eq!(memos[0].body, "At home");
    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view.documents.len(), 1);
    assert_eq!(view.documents[0].document.id, docs[0]);
    assert_eq!(view.documents[0].collections, vec![c.id]);
    assert_eq!(view.documents[0].tasks[0].results, 1);
}

/// Two files of one job, their documents merged: two results of one set-up, each its own file's.
#[test]
fn a_document_two_files_of_one_job_were_merged_into_names_each_result_s_file() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap();
    let files = vec![f.file("recto.pdf", "front"), f.file("verso.pdf", "back")];
    let docs = f.projects.add_documents(p.id, files, None).unwrap();
    let sources: Vec<SourceFile> = f
        .store
        .documents(p.id)
        .unwrap()
        .into_iter()
        .map(|d| d.source)
        .collect();
    let job = f.job(Task::TextExtraction, sources.clone());
    f.projects.link_job(p.id, job.id, None).unwrap();
    f.projects.merge_documents(p.id, docs[1], docs[0]).unwrap();

    let detail = f.projects.document(p.id, docs[0]).unwrap();
    let read: Vec<_> = detail
        .results
        .iter()
        .map(|r| (r.job_id, r.setup_id, r.source_id, r.file_name.as_str()))
        .collect();
    let setup = job.setups[0].id;
    assert_eq!(
        read,
        [
            (job.id, setup, sources[0].id, "recto.pdf"),
            (job.id, setup, sources[1].id, "verso.pdf"),
        ]
    );
}

#[test]
fn deleting_a_document_or_a_project_leaves_the_jobs_and_their_results() {
    let f = fixture();
    let p = f.projects.create("Archives", "").unwrap();
    let docs = f
        .projects
        .add_documents(p.id, vec![f.file("a.pdf", "a")], None)
        .unwrap();
    let source = f.store.documents(p.id).unwrap()[0].source.clone();
    let job = f.job(Task::TextExtraction, vec![source.clone()]);
    f.projects.link_job(p.id, job.id, None).unwrap();

    f.projects.delete_documents(p.id, &docs).unwrap();
    assert!(f.store.job(job.id).is_ok());
    assert_eq!(f.store.pieces(job.id).unwrap().len(), 2);
    assert!(f.projects.view(p.id).unwrap().jobs.is_empty());

    // A deleted job leaves its document without that result.
    f.projects.add_documents(p.id, vec![source], None).unwrap();
    f.projects.link_job(p.id, job.id, None).unwrap();
    f.store.delete_job(job.id).unwrap();
    let view = f.projects.view(p.id).unwrap();
    assert_eq!(view.documents.len(), 1);
    assert!(view.documents[0].tasks.is_empty());

    let other = f.job(Task::TextExtraction, vec![f.file("b.pdf", "b")]);
    f.projects.link_job(p.id, other.id, None).unwrap();
    f.projects.delete(p.id).unwrap();
    assert!(f.store.job(other.id).is_ok());
    assert!(matches!(f.projects.view(p.id), Err(ProjectError::NotFound)));
}

#[test]
fn a_project_and_its_organisation_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jobs.sqlite");
    let file = dir.path().join("a.pdf");
    std::fs::write(&file, "a").unwrap();
    let source = SourceFile {
        id: SourceId::new(),
        path: file.display().to_string(),
        file_name: "a.pdf".into(),
        sha256: "a".into(),
        size_bytes: 1,
        modified_ms: None,
        kind: InputKind::Pdf,
        page_count: Some(1),
        duration_ms: None,
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: None,
    };
    let (project, collection) = {
        let store = Arc::new(SqliteStore::open(&path).unwrap());
        let projects = Projects::new(store.clone(), store);
        let p = projects.create("Kept", "").unwrap();
        let c = projects.create_collection(p.id, "Box 1").unwrap();
        projects
            .add_documents(p.id, vec![source], Some(c.id))
            .unwrap();
        projects.set_archived(p.id, true).unwrap();
        (p.id, c.id)
    };
    let store = Arc::new(SqliteStore::open(&path).unwrap());
    let projects = Projects::new(store.clone(), store);
    let listed = projects.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].project.archived);
    assert_eq!((listed[0].documents, listed[0].collections), (1, 1));
    let view = projects.view(project).unwrap();
    assert_eq!(view.documents[0].collections, vec![collection]);
}

#[test]
fn theme_matrix_merges_reconciled_themes_and_exports_tables_and_memos() {
    use kalamu_core::analysis::cited::{CitedEntry, CitedValue, Evidence};
    use kalamu_core::{
        Anchor, FieldAnswer, FieldKind, FieldValue, PieceRef, PieceState, PieceStatus,
        ProcessOutput, StoredResult,
    };
    use std::collections::BTreeMap;

    let f = fixture();
    let p = f.projects.create("Land interviews", "").unwrap();
    let doc_a = f.file("awa.txt", "a");
    let doc_b = f.file("moussa.txt", "b");
    let doc_ids = f
        .projects
        .add_documents(p.id, vec![doc_a.clone(), doc_b.clone()], None)
        .unwrap();

    // Set fieldwork description fields on document A.
    f.projects
        .describe_document(
            p.id,
            doc_ids[0],
            BTreeMap::from([
                (DescriptionField::Interlocutor, "Awa".into()),
                (DescriptionField::Site, "Kankan".into()),
            ]),
        )
        .unwrap();

    let field = |key: &str, label: &str, kind: FieldKind| kalamu_core::Field {
        key: key.into(),
        label: label.into(),
        instructions: String::new(),
        kind,
        reason: false,
        no_dictionary: false,
        part: None,
    };
    let schema = kalamu_core::AnalysisSchema {
        fields: vec![
            field(
                "themes",
                "Themes",
                FieldKind::Cited {
                    fields: vec![
                        field("name", "Name", FieldKind::Text),
                        field("description", "Description", FieldKind::Text),
                        field(
                            "origin",
                            "Origin",
                            FieldKind::Choice {
                                values: vec![
                                    "The researcher's guide".into(),
                                    "The interview".into(),
                                ],
                            },
                        ),
                    ],
                    max: None,
                    answer: false,
                },
            ),
            field(
                "guide_themes_not_found",
                "Guide themes not found",
                FieldKind::List { max: None },
            ),
        ],
    };

    let mut job = f.job(Task::Analysis, vec![doc_a.clone(), doc_b.clone()]);
    job.setups[0].prompt.schema = Some(schema);
    f.store.delete_job(job.id).unwrap();
    f.store.create_job(&job).unwrap();
    f.projects.link_job(p.id, job.id, None).unwrap();

    let make_theme = |name: &str,
                      origin: &str,
                      turn: u32,
                      end_turn: Option<u32>,
                      quote: &str,
                      speakers: Vec<&str>| CitedEntry {
        answers: vec![
            FieldAnswer {
                key: "name".into(),
                value: FieldValue::Text(name.into()),
                reason: None,
                inferred: None,
                context: None,
            },
            FieldAnswer {
                key: "description".into(),
                value: FieldValue::Text(format!("About {name}")),
                reason: None,
                inferred: None,
                context: None,
            },
            FieldAnswer {
                key: "origin".into(),
                value: FieldValue::Text(origin.into()),
                reason: None,
                inferred: None,
                context: None,
            },
        ],
        evidence: vec![Evidence {
            anchor: Anchor {
                part: 0,
                start: 0,
                end: quote.len() as u32,
            },
            quote: quote.into(),
            turn,
            end_turn,
            speaker: speakers.first().map(|s| (*s).to_string()),
            speakers: speakers.into_iter().map(String::from).collect(),
            start_ms: Some(12_000),
            ..Evidence::default()
        }],
        ..CitedEntry::default()
    };

    let put = |source_id: SourceId, themes: Vec<CitedEntry>, absent: Vec<&str>| {
        let key = format!("{}-{}", job.id, source_id);
        f.store
            .put_result(&StoredResult {
                cache_key: key.clone(),
                provider: job.setups[0].provider.clone(),
                model: job.setups[0].model.clone(),
                output: ProcessOutput {
                    fields: vec![
                        FieldAnswer {
                            key: "themes".into(),
                            value: FieldValue::Cited(CitedValue {
                                entries: themes,
                                ..CitedValue::default()
                            }),
                            reason: None,
                            inferred: None,
                            context: None,
                        },
                        FieldAnswer {
                            key: "guide_themes_not_found".into(),
                            value: FieldValue::List(absent.into_iter().map(String::from).collect()),
                            reason: None,
                            inferred: None,
                            context: None,
                        },
                    ],
                    ..ProcessOutput::default()
                },
                request: Vec::new(),
                cost_usd: Some(0.01),
                duration_ms: 1,
                created_at: Timestamp::now(),
                read_on: None,
            })
            .unwrap();
        f.store
            .upsert_piece(&PieceState {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id,
                index: 0,
                piece: PieceRef::Whole,
                status: PieceStatus::Done,
                cache_key: Some(key),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            })
            .unwrap();
    };

    put(
        doc_a.id,
        vec![make_theme(
            "Land disputes",
            "The researcher's guide",
            2,
            Some(3),
            "We divided the plots.",
            vec!["Awa", "Interviewer"],
        )],
        vec![],
    );
    put(
        doc_b.id,
        vec![make_theme(
            "Plot conflicts",
            "The interview",
            5,
            None,
            "My uncle claimed the field.",
            vec!["Moussa"],
        )],
        vec!["Inheritance"],
    );

    let labels = BTreeMap::from([
        ("Land disputes".into(), "Land tenure".into()),
        ("Plot conflicts".into(), "Land tenure".into()),
    ]);
    let matrix = f.projects.theme_matrix(p.id, &labels).unwrap();
    assert_eq!(matrix.documents.len(), 2);
    assert_eq!(matrix.themes.len(), 1);
    assert_eq!(matrix.themes[0].name, "Land tenure");
    assert_eq!(matrix.themes[0].document_count, 2);
    assert_eq!(matrix.themes[0].quotation_count, 2);
    assert_eq!(
        matrix.absent_guide_themes.get("Inheritance"),
        Some(&vec![doc_ids[1]])
    );

    let m_table = crate::theme_matrix_table(&matrix);
    assert_eq!(m_table.rows.len(), 2);
    assert_eq!(
        m_table.headings.last().map(String::as_str),
        Some("Land tenure")
    );

    let q_table = crate::theme_quotations_table(&matrix, Some("Land tenure"));
    assert_eq!(q_table.rows.len(), 2);
    assert!(
        q_table
            .rows
            .iter()
            .any(|r| r[5] == "Awa, Interviewer" && r[6] == "2-3")
    );

    // Memo CRUD + Markdown export.
    let memo = f
        .projects
        .save_memo(
            p.id,
            MemoTarget::Theme {
                theme: "Land tenure".into(),
            },
            "Initial pattern",
            "Both interlocutors stress family arbitration.",
            None,
        )
        .unwrap();
    let listed = f
        .projects
        .memos(
            p.id,
            Some(&MemoTarget::Theme {
                theme: "Land tenure".into(),
            }),
        )
        .unwrap();
    assert_eq!(listed.len(), 1);
    let md = crate::memos_markdown("Land interviews", &listed, &Default::default());
    assert!(md.contains("Initial pattern (Theme: Land tenure)"));
    assert!(md.contains("family arbitration"));

    // The whole project as its REFI-QDA export reads it: each document's chosen analysis, the
    // source its column names, its description, and the memos.
    let chosen: Vec<_> = matrix.documents.iter().map(|d| d.source_id).collect();
    assert_eq!(chosen, [Some(doc_a.id), Some(doc_b.id)]);
    let qda_labels = BTreeMap::from([(
        ("themes".to_string(), "Land disputes".to_string()),
        "Land tenure".to_string(),
    )]);
    let input = f.projects.qda_input(p.id, qda_labels.clone()).unwrap();
    assert_eq!(input.name, "Land interviews");
    assert_eq!(input.labels, qda_labels);
    assert_eq!(input.memos.len(), 1);
    let read: Vec<_> = input
        .documents
        .iter()
        .map(|d| (d.title.as_str(), d.analysis))
        .collect();
    let setup = job.setups[0].id;
    assert_eq!(
        read,
        [
            ("awa", Some((job.id, setup, doc_a.id))),
            ("moussa", Some((job.id, setup, doc_b.id))),
        ]
    );
    assert_eq!(
        input.documents[0]
            .metadata
            .get(&DescriptionField::Interlocutor)
            .map(String::as_str),
        Some("Awa")
    );

    f.projects.delete_memo(p.id, memo.id).unwrap();
    assert!(f.projects.memos(p.id, None).unwrap().is_empty());
}
