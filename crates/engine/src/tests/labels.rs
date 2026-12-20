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
/// one set-up takes its label as a comparison does. Settled when the job is recorded, from the
/// jobs kept rather than from the files there, and kept through a resume and a new export.
#[tokio::test]
async fn a_second_job_on_a_file_takes_its_label_and_the_first_keeps_its_names() {
    let f = fixture();
    let source = f.pdf("letters.pdf", 1);
    // The researcher's own file of the plain name claims nothing.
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
