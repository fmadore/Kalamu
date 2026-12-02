//! An interview analysis as a project for qualitative analysis software (#285): the transcript
//! read, each quotation the model found as a passage of it in code points, coded under the
//! analysis, the field and the theme; what the researcher checked said, and an answer read from
//! the cache exported as any.

use kalamu_core::qda::QdaProject;

use super::*;

fn exported(f: &Interviews, job: &Job) -> QdaProject {
    f.engine
        .qda_project(job.id, job.setups[0].id, "Kalamu test")
        .unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test]
async fn an_interview_analysis_is_a_project_of_coded_passages() {
    let f = interviews();
    let source = f.frozen().await;
    f.model.script(&[answer()]);
    let job = f
        .analysis(vec![source.clone()], Some("Le travail des femmes au port"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);

    let project = exported(&f, &job);
    assert_eq!(project.name, job.name);
    assert_eq!(project.origin, "Kalamu test");
    assert_eq!(project.documents.len(), 1);
    let document = &project.documents[0];
    let text = std::fs::read_to_string(&source.path).unwrap_or_default();
    assert_eq!(document.text, text);
    assert!(document.about.contains("not checked"), "{}", document.about);

    // Three quotations found: two themes' and one passage worth quoting.
    assert_eq!(document.passages.len(), 3);
    let chars: Vec<char> = document.text.chars().collect();
    let covered = |i: usize| -> String {
        let p = &document.passages[i];
        chars[p.start..p.end].iter().collect()
    };
    assert_eq!(covered(0), "J’ai commencé en 1998.");
    let analysis = format!("Kalamu: {}", job.setups[0].prompt.preset_name.trim());
    assert_eq!(document.passages[0].code[0], analysis);
    assert_eq!(
        document.passages[0].code.last().map(String::as_str),
        Some("Les débuts")
    );
    assert!(document.passages.iter().all(|p| p.fits(chars.len())));
    assert!(document.passages[0].about.contains("not checked"));

    // Marked as checked by the researcher: said on the document and each passage.
    f.engine
        .save_correction(Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index: 0,
            text: None,
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let checked = exported(&f, &job);
    assert!(
        checked.documents[0]
            .about
            .contains(", checked by the researcher")
    );
    assert!(
        checked.documents[0].passages[0]
            .about
            .contains("; checked by")
    );

    // The same analysis again, read from the cache, exports the same passages.
    let again = f
        .analysis(vec![source], Some("Le travail des femmes au port"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(again.id).await, JobStatus::Completed);
    assert_eq!(f.model.calls(), 1);
    let cached = exported(&f, &again);
    assert_eq!(cached.documents.len(), 1);
    assert_eq!(cached.documents[0].passages, project.documents[0].passages);

    // And as a file: the exporter's own tests check what it holds.
    let bytes = kalamu_export::qdpx(&project).unwrap_or_else(|e| panic!("{e}"));
    assert!(bytes.starts_with(b"PK"), "a zip");
}
