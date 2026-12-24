//! The names of a job's files when two would meet: sources of the same name, and a second
//! job on a file.

use super::*;

#[tokio::test]
async fn sources_of_the_same_name_keep_their_files_apart() {
    let f = fixture();
    let mut sources = Vec::new();
    for (folder, pages) in [("janvier", 1), ("février", 2)] {
        let dir = f.dir.path().join(folder);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let path = dir.join("Scan.pdf");
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        sources.push(kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}")));
    }
    let out = f.dir.path().join("résultats");
    let job = f
        .engine
        .create_job(NewJob {
            name: "Scans".into(),
            task: Task::TextExtraction,
            sources,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::Folder(out.display().to_string()),
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let read = |name: &str| std::fs::read_to_string(out.join(name)).unwrap_or_default();
    assert!(!read("Scan.txt").contains("Page 2"), "the first, one page");
    assert!(
        read("Scan (2).txt").contains("--- Page 2 ---"),
        "the second, two pages"
    );
}

/// Two jobs on one file never write over each other's files (a Tesseract job then a
/// LightOnOCR-3 job in the 1.10.0 test pass): the first keeps its plain names, a later job of
/// one set-up takes its label as a comparison does. Settled when the job is recorded, before
/// the first job has written any file, and kept through a resume and a new export.
#[tokio::test]
async fn a_second_job_on_a_file_takes_its_label_and_the_first_keeps_its_names() {
    let f = fixture();
    let source = f.pdf("letters.pdf", 1);
    // A file of the researcher's in a format the job does not write is in nobody's way.
    std::fs::write(f.dir.path().join("letters.md"), "my notes").unwrap_or_else(|_| panic!());
    let first = f.new_job(vec![source.clone()], &["tesseract-like"]);
    assert!(!first.output.labelled);
    // Recorded before the first has written anything: the first still keeps the names.
    let second = f.new_job(vec![source.clone()], &["lighton-like"]);
    assert!(second.output.labelled);
    assert!(
        f.store.job(second.id).is_ok_and(|j| j.output.labelled),
        "kept with the job"
    );

    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    // The first job deleted, the second keeps the names it was given: a resume or a new
    // export never renames its files.
    f.store
        .delete_job(first.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(second.id).await, JobStatus::Completed);
    let read = |name: &str| {
        std::fs::read_to_string(f.dir.path().join(name))
            .unwrap_or_default()
            .trim()
            .to_string()
    };
    assert_eq!(read("letters.txt"), "tesseract-like page 1");
    assert_eq!(read("letters.lighton-like.txt"), "lighton-like page 1");
    assert!(
        f.dir
            .path()
            .join("letters.lighton-like.provenance.json")
            .is_file()
    );
    assert_eq!(read("letters.md"), "my notes");
    let written = f
        .engine
        .write_outputs(
            &f.store.job(second.id).unwrap_or_else(|e| panic!("{e}")),
            second.setups[0].id,
            source.id,
        )
        .unwrap_or_default();
    assert!(
        written.iter().all(|p| p.contains("letters.lighton-like.")),
        "{written:?}"
    );

    // With no other job kept, a new job takes the plain names again.
    f.store
        .delete_job(second.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let third = f.new_job(vec![source], &["tesseract-like"]);
    assert!(!third.output.labelled);
}

/// A job recorded before its files could carry a label reads as it was: plain names.
#[test]
fn a_job_recorded_before_the_label_keeps_its_plain_names() {
    let settings: OutputSettings =
        serde_json::from_str(r#"{"formats":["txt"],"destination":{"kind":"beside_sources"}}"#)
            .unwrap_or_else(|e| panic!("{e}"));
    assert!(!settings.labelled);
    // And a job that is not labelled writes the field as before: not at all.
    let written = serde_json::to_value(&settings).unwrap_or_default();
    assert!(written.get("labelled").is_none(), "{written}");
}

/// The jobs whose names could meet a new job's are found from their sources' names alone, and
/// only those are loaded: a comparison's labelled name is still met by a file whose own name is
/// that one, and a job on another file changes nothing.
#[tokio::test]
async fn a_name_met_through_another_job_s_label_is_still_found() {
    let f = fixture();
    // A comparison writes `letters.v2.*` and `letters.v3.*`.
    f.new_job(vec![f.pdf("letters.pdf", 1)], &["v2", "v3"]);
    // Unrelated: its names begin otherwise.
    f.new_job(vec![f.pdf("minutes.pdf", 1)], &["v2"]);
    let plain = f.new_job(vec![f.pdf("Letters.v2.pdf", 1)], &["other"]);
    assert!(plain.output.labelled, "its plain name is the comparison's");
    let apart = f.new_job(vec![f.pdf("lettersbook.pdf", 1)], &["v2"]);
    assert!(!apart.output.labelled);
}

/// The researcher's own files beside a source are never replaced: a job that would write one of
/// their names takes its label, then a number, as it does for another job's.
#[tokio::test]
async fn a_file_of_the_researcher_s_keeps_its_name() {
    let f = fixture();
    let own = |name: &str| {
        std::fs::write(f.dir.path().join(name), "my own transcription")
            .unwrap_or_else(|e| panic!("{e}"));
    };
    let read = |name: &str| {
        std::fs::read_to_string(f.dir.path().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    let source = f.pdf("letters.pdf", 1);
    own("Letters.TXT");
    let job = f.new_job(vec![source.clone()], &["fake-model"]);
    assert!(job.output.labelled);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(read("Letters.TXT"), "my own transcription");
    assert_eq!(read("letters.fake-model.txt").trim(), "fake-model page 1");

    // Of a format the job does not write, or of another name: no concern of it.
    let minutes = f.pdf("minutes.pdf", 1);
    own("minutes.docx");
    own("minutes 2.txt");
    own("minutes.notes.txt");
    assert!(!f.new_job(vec![minutes], &["fake-model"]).output.labelled);

    // The label's own name too, for a comparison as for a job of one set-up: a number.
    let register = f.pdf("register.pdf", 1);
    own("register.json");
    own("register.fake-model.txt");
    let single = f.new_job(vec![register.clone()], &["fake-model"]);
    assert_eq!(single.output.numbered, Some(2));
    let several = f.new_job(vec![register], &["fake-model", "priced-model"]);
    assert_eq!(several.output.numbered, Some(3), "two is the first job's");
    assert_eq!(f.run(several.id).await, JobStatus::Completed);
    assert_eq!(read("register.fake-model.txt"), "my own transcription");
    assert!(read("register.fake-model (3).txt").contains("fake-model page 1"));
}

/// What a job wrote is replaced by the next one on the same file once it is deleted, unless the
/// researcher changed it since: then it is theirs.
#[tokio::test]
async fn a_result_changed_by_hand_is_the_researcher_s() {
    let f = fixture();
    let source = f.pdf("letters.pdf", 1);
    let again = || {
        let job = f.new_job(vec![source.clone()], &["fake-model"]);
        let labelled = job.output.labelled;
        (job, labelled)
    };
    let gone = |id| f.store.delete_job(id).unwrap_or_else(|e| panic!("{e}"));
    let (first, _) = again();
    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    gone(first.id);
    let (second, labelled) = again();
    assert!(!labelled, "as the first one left them");
    gone(second.id);

    let text = f.dir.path().join("letters.txt");
    let changed = |later: u64| {
        let written = std::fs::metadata(f.dir.path().join("letters.provenance.json"))
            .and_then(|m| m.modified())
            .unwrap_or_else(|e| panic!("{e}"));
        std::fs::File::options()
            .write(true)
            .open(&text)
            .and_then(|file| file.set_modified(written + Duration::from_secs(later)))
            .unwrap_or_else(|e| panic!("{e}"));
    };
    // A disk that keeps the time to two seconds says one file is later than the other.
    changed(2);
    let (third, labelled) = again();
    assert!(!labelled);
    gone(third.id);
    changed(60);
    assert!(again().1, "corrected in a word processor since");
}

/// A job's results never go over another of its own sources, though a job wrote that file.
#[test]
fn a_source_of_the_job_keeps_its_name() {
    let f = fixture();
    let scan = f.pdf("scan.pdf", 1);
    let searchable = f.pdf("scan.searchable.pdf", 1);
    std::fs::write(f.dir.path().join("scan.provenance.json"), "{}")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut job = f.new_job(vec![scan.clone()], &["fake-model"]);
    let mut settled = |sources: Vec<SourceFile>, format: ExportFormat| {
        job.id = JobId::new();
        job.sources = sources;
        job.output.formats = vec![format];
        f.engine
            .settle_labels(&mut job, None)
            .unwrap_or_else(|e| panic!("{e}"));
        job.output.labelled
    };
    f.store
        .delete_jobs(
            &f.store
                .job_heads()
                .unwrap_or_default()
                .iter()
                .map(|j| j.id)
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    // Written by an earlier job beside the scan: a new job on the scan alone replaces it.
    assert!(!settled(vec![scan.clone()], ExportFormat::SearchablePdf));
    assert!(settled(
        vec![scan.clone(), searchable],
        ExportFormat::SearchablePdf
    ));
    // The source a result would be named as is no other file: its result goes beside it.
    let mut text = scan;
    text.path = f.dir.path().join("notes.txt").display().to_string();
    text.file_name = "notes.txt".into();
    std::fs::write(&text.path, "notes").unwrap_or_else(|e| panic!("{e}"));
    assert!(!settled(vec![text], ExportFormat::Txt));
}

/// The jobs a project file brings are settled against what is here, not among themselves: a
/// sample and the job that reads its rest share their names, as they did where they were made.
#[tokio::test]
async fn the_jobs_of_an_opened_project_take_names_that_are_free_here() {
    let f = fixture();
    let own = f.new_job(vec![f.pdf("letters.pdf", 1)], &["fake-model"]);
    assert_eq!(f.run(own.id).await, JobStatus::Completed);
    // As a project file puts them in the store: recorded, their names as they were.
    let brought = |source: SourceFile, models: &[&str]| {
        let mut job = f.new_job(vec![source], models);
        job.output.labelled = false;
        job.output.numbered = None;
        f.store
            .set_job_output(job.id, &job.output)
            .unwrap_or_else(|e| panic!("{e}"));
        job.id
    };
    let (sample, rest) = (
        brought(f.pdf("minutes.pdf", 3), &["fake-model"]),
        brought(f.pdf("minutes.pdf", 3), &["fake-model"]),
    );
    let again = brought(own.sources[0].clone(), &["fake-model"]);
    let compared = brought(own.sources[0].clone(), &["fake-model", "priced-model"]);
    std::fs::write(f.dir.path().join("plans.txt"), "mine").unwrap_or_else(|e| panic!("{e}"));
    let plans = brought(f.pdf("plans.pdf", 1), &["fake-model"]);
    f.engine
        .settle_opened(&[sample, rest, again, compared, plans])
        .unwrap_or_else(|e| panic!("{e}"));
    let named = |id: JobId| {
        let output = f.store.job(id).unwrap_or_else(|e| panic!("{e}")).output;
        (output.labelled, output.numbered)
    };
    assert_eq!(named(own.id), (false, None), "kept here: never renamed");
    assert_eq!((named(sample), named(rest)), ((false, None), (false, None)));
    // The comparison's names met nothing here, and still are its own.
    assert_eq!(named(compared), (false, None));
    assert_eq!(
        named(again),
        (true, Some(2)),
        "its label is the comparison's"
    );
    assert_eq!(named(plans), (true, None));
}
