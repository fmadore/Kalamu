//! An interview analysis as a project for qualitative analysis software (#285): the transcript
//! read, each quotation the model found as a passage of it in code points, coded under the
//! analysis, the field and the theme; what the researcher checked said, and an answer read from
//! the cache exported as any.

use std::collections::BTreeMap;

use kalamu_core::TextOf;
use kalamu_core::qda::{QdaDocument, QdaLeftOutWhy, QdaProject};

use super::*;
use crate::{ProjectQdaDoc, ProjectQdaInput};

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
    assert!(document.passages.iter().all(|p| p.covers(&chars)));
    assert!(project.left_out.is_empty());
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

    // Whole-project QDA export merges theme spellings, emits variables/cases/notes/sets.
    let proj_qda = f
        .engine
        .project_qda(
            ProjectQdaInput {
                name: "Fieldwork project".into(),
                documents: vec![ProjectQdaDoc {
                    title: "Awa (Kankan)".into(),
                    metadata: BTreeMap::from([(
                        kalamu_core::DescriptionField::Site,
                        "Kankan".into(),
                    )]),
                    collections: vec!["Box 1".into()],
                    tags: vec!["oral-history".into()],
                    analysis: Some((again.id, again.setups[0].id, again.sources[0].id)),
                    text: TextOf::Nothing,
                }],
                memos: vec![kalamu_core::Memo {
                    id: kalamu_core::MemoId::new(),
                    project_id: kalamu_core::ProjectId::new(),
                    target: kalamu_core::MemoTarget::Theme {
                        theme: "Tenure".into(),
                    },
                    title: "Fieldnote".into(),
                    body: "Family plots".into(),
                    created_at: Timestamp::now(),
                    updated_at: Timestamp::now(),
                }],
                labels: BTreeMap::from([(("themes".into(), "Les débuts".into()), "Tenure".into())]),
            },
            "Kalamu test",
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(proj_qda.variables.len(), 1);
    assert_eq!(proj_qda.cases.len(), 1);
    assert_eq!(proj_qda.notes.len(), 1);
    assert_eq!(proj_qda.sets.len(), 2);
    assert_eq!(
        proj_qda.documents[0].passages[0]
            .code
            .last()
            .map(String::as_str),
        Some("Tenure")
    );
}

/// The words of each quotation the analysis holds, in the order the export codes them.
fn quoted(f: &Interviews, job: &Job) -> Vec<String> {
    let fields = f.fields(job, 0);
    cited(&fields, "themes")
        .entries
        .iter()
        .chain(&cited(&fields, "quotations").entries)
        .flat_map(|e| e.evidence.iter().map(|q| q.quote.clone()))
        .collect()
}

/// The words each passage of a document lies on.
fn covered(document: &QdaDocument) -> Vec<String> {
    let chars: Vec<char> = document.text.chars().collect();
    document
        .passages
        .iter()
        .map(|p| chars[p.start..p.end].iter().collect())
        .collect()
}

async fn analysed(f: &Interviews, name: &str, text: &str) -> Job {
    let source = f.text_file(name, text);
    f.model.script(&[answer()]);
    let job = f
        .analysis(vec![source], None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    job
}

/// A transcript saved on Windows, its line breaks `\r\n`: each passage lies on its quotation in
/// the text handed over, and in the text the file holds, whose line breaks are `\n`.
#[tokio::test]
async fn a_text_saved_on_windows_is_exported_with_each_quotation_on_its_words() {
    let f = interviews();
    let job = analysed(&f, "awa.txt", &TRANSCRIPT.replace('\n', "\r\n")).await;
    let quotes = quoted(&f, &job);
    assert_eq!(quotes.len(), 3);
    let project = exported(&f, &job);
    assert_eq!(covered(&project.documents[0]), quotes);

    let (qde, texts) = opened(&project);
    assert_eq!(
        texts,
        [TRANSCRIPT.trim_end()],
        "line breaks as the standard asks"
    );
    assert_eq!(selected(&qde, &texts[0]), quotes);
}

/// `project.qde` and the texts of the file written for `project`.
fn opened(project: &QdaProject) -> (String, Vec<String>) {
    let bytes = kalamu_export::qdpx(project).unwrap_or_else(|e| panic!("{e}"));
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap_or_else(|e| panic!("{e}"));
    let mut files: Vec<String> = (0..zip.len())
        .map(|i| {
            let mut file = zip.by_index(i).unwrap_or_else(|e| panic!("{e}"));
            let mut text = String::new();
            std::io::Read::read_to_string(&mut file, &mut text).unwrap_or_else(|e| panic!("{e}"));
            text
        })
        .collect();
    let qde = files.remove(0);
    (qde, files)
}

/// The words each selection of `project.qde` covers in the text, as another program reads them.
fn selected(qde: &str, text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let number = |tag: &str, name: &str| -> usize {
        let from = tag.find(name).map(|i| i + name.len() + 2).unwrap_or(0);
        tag[from..]
            .split('"')
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| panic!("{name} in {tag}"))
    };
    qde.split("<PlainTextSelection ")
        .skip(1)
        .map(|tag| {
            let (from, to) = (number(tag, "startPosition"), number(tag, "endPosition"));
            chars[from..to].iter().collect()
        })
        .collect()
}

/// A file changed since its analysis holds other words where its quotations were: its document
/// is left out and said, never exported with other words coded.
#[tokio::test]
async fn a_text_changed_since_its_analysis_is_left_out_and_said() {
    let f = interviews();
    let job = analysed(&f, "awa.txt", TRANSCRIPT).await;
    let source = job.sources[0].clone();
    let left_out = |project: &QdaProject| -> Vec<(String, QdaLeftOutWhy)> {
        assert!(project.documents.is_empty());
        project
            .left_out
            .iter()
            .map(|l| (l.name.clone(), l.why))
            .collect()
    };
    std::fs::write(&source.path, format!("Dakar, mars 2024\n{TRANSCRIPT}"))
        .unwrap_or_else(|e| panic!("{e}"));
    let changed = vec![("awa".to_string(), QdaLeftOutWhy::Changed)];
    assert_eq!(left_out(&exported(&f, &job)), changed);

    // The same length and date as before, which would pass for the file analysed: the words at
    // the quotations' places say it is not.
    std::fs::write(&source.path, TRANSCRIPT.replace("1998", "1989"))
        .unwrap_or_else(|e| panic!("{e}"));
    let was = std::time::UNIX_EPOCH
        + std::time::Duration::from_millis(source.modified_ms.unwrap_or_default() as u64);
    std::fs::File::options()
        .write(true)
        .open(&source.path)
        .and_then(|file| file.set_modified(was))
        .unwrap_or_else(|e| panic!("{e}"));
    kalamu_media::check_unchanged(&source).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(left_out(&exported(&f, &job)), changed);

    std::fs::remove_file(&source.path).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        left_out(&exported(&f, &job)),
        [("awa".to_string(), QdaLeftOutWhy::Unreadable)]
    );
}

fn project_of(documents: Vec<(&str, TextOf)>) -> ProjectQdaInput {
    ProjectQdaInput {
        name: "Entretiens de Kankan".into(),
        documents: documents
            .into_iter()
            .map(|(title, text)| ProjectQdaDoc {
                title: title.into(),
                metadata: BTreeMap::from([(kalamu_core::DescriptionField::Site, title.into())]),
                collections: vec!["Box 1".into()],
                tags: Vec::new(),
                analysis: None,
                text,
            })
            .collect(),
        memos: Vec::new(),
        labels: BTreeMap::new(),
    }
}

/// A project's documents no analysis has read: each in its text, a scan's as read and a text
/// file's own, with its case; one with none, or none chosen, said with why.
#[tokio::test]
async fn a_project_s_documents_are_exported_in_their_text_when_nothing_has_analysed_them() {
    let f = fixture();
    let pdf = f.pdf("lettre.pdf", 1);
    let ocr = f.new_job(vec![pdf], &["fake-model"]);
    assert_eq!(f.run(ocr.id).await, JobStatus::Completed);
    let text_file = |name: &str, text: &str| {
        let path = f.dir.path().join(name);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
    };
    let own = text_file("notes.txt", "Carnet de terrain.\r\nLe prix du sel.\r\n");
    let blank = text_file("vide.txt", "\n \n");
    let changed = text_file("change.txt", "Premier état.");
    std::fs::write(&changed.path, "Second état, plus long.").unwrap_or_else(|e| panic!("{e}"));
    let project = f
        .engine
        .project_qda(
            project_of(vec![
                (
                    "Lettre",
                    TextOf::Result {
                        job_id: ocr.id,
                        setup_id: ocr.setups[0].id,
                        source_id: ocr.sources[0].id,
                    },
                ),
                ("Lue deux fois", TextOf::Undecided),
                ("Carnet", TextOf::Own(Box::new(own))),
                ("À lire", TextOf::Nothing),
                ("Vide", TextOf::Own(Box::new(blank))),
                ("Changée", TextOf::Own(Box::new(changed))),
            ]),
            "Kalamu test",
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<&str> = project.documents.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["Lettre", "Carnet"]);
    assert!(!project.documents[0].text.trim().is_empty());
    assert_eq!(
        project.documents[1].text,
        "Carnet de terrain.\r\nLe prix du sel.\r\n"
    );
    let left_out: Vec<(&str, QdaLeftOutWhy)> = project
        .left_out
        .iter()
        .map(|l| (l.name.as_str(), l.why))
        .collect();
    assert_eq!(
        left_out,
        [
            ("Lue deux fois", QdaLeftOutWhy::Undecided),
            ("À lire", QdaLeftOutWhy::NoText),
            ("Vide", QdaLeftOutWhy::NoText),
            ("Changée", QdaLeftOutWhy::Changed),
        ]
    );
    // Each document's case and set name its place among those written.
    let cases: Vec<(&str, &[usize])> = project
        .cases
        .iter()
        .map(|c| (c.name.as_str(), c.source_indices.as_slice()))
        .collect();
    assert_eq!(cases, [("Lettre", &[0][..]), ("Carnet", &[1])]);
    assert_eq!(project.sets[0].source_indices, [0, 1]);
}
