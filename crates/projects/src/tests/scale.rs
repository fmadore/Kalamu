//! How long a large project takes to read, printed: the list of projects, the project, one of
//! its documents, and a tag added; then its comparison table and the two files it writes. Run by
//! hand before and after a change to those reads.

use std::time::Instant;

use super::*;
use crate::{AttachChoice, MatrixAsk};

/// The median of five runs of `work`, in milliseconds.
fn median(mut work: impl FnMut()) -> f64 {
    let mut times = [0.0; 5].map(|_: f64| {
        let started = Instant::now();
        work();
        started.elapsed().as_secs_f64() * 1000.0
    });
    times.sort_by(f64::total_cmp);
    times[2]
}

#[test]
#[ignore = "a timing, not a check: run by hand before and after a change to these reads"]
fn a_large_project_read() {
    for size in [1_000, 3_000, 10_000] {
        let f = fixture();
        let project = f.projects.create("Letters", "").unwrap().id;
        // Ten collections of files read by one job, each twentieth of them tagged alike.
        let one = f.file("letter.pdf", "one");
        let sources: Vec<SourceFile> = (0..size)
            .map(|n| SourceFile {
                id: SourceId::new(),
                sha256: kalamu_core::fingerprint::sha256_hex(n.to_string().as_bytes()),
                path: format!("/archive/letters/letter-{n:05}.pdf"),
                file_name: format!("letter-{n:05}.pdf"),
                ..one.clone()
            })
            .collect();
        let mut documents = Vec::new();
        for (n, box_of) in sources.chunks(size / 10).enumerate() {
            let collection = f
                .projects
                .create_collection(project, &format!("Box {n}"))
                .unwrap();
            documents.extend(
                f.projects
                    .add_documents(project, box_of.to_vec(), Some(collection.id))
                    .unwrap(),
            );
        }
        let job = f.job(Task::TextExtraction, sources);
        f.projects.link_jobs(project, &[job.id], None).unwrap();
        for (n, ids) in documents.chunks(size / 20).enumerate() {
            f.projects
                .tag_documents(project, ids, &format!("Subject {n}"))
                .unwrap();
        }

        let list = median(|| drop(f.projects.list().unwrap()));
        let view = median(|| drop(f.projects.view(project).unwrap()));
        let document = median(|| drop(f.projects.document(project, documents[7]).unwrap()));
        let mut n = 0;
        let tag = median(|| {
            n += 1;
            let tag = format!("New {n}");
            f.projects
                .tag_documents(project, &documents[..1], &tag)
                .unwrap();
        });
        println!(
            "{size} documents: the list {list:.1} ms, the project {view:.1} ms, \
             a document {document:.1} ms, a tag {tag:.1} ms"
        );
    }
}

/// The same project screened against a question: the job started in it tied to its documents,
/// the project read with every document's answer, another job of the same files looked at before
/// it is attached and then attached, and what each document is read in.
#[test]
#[ignore = "a timing, not a check: run by hand before and after a change to these reads"]
fn a_large_project_screened() {
    for size in [1_000, 5_000] {
        let f = fixture();
        let project = f.projects.create("Letters", "").unwrap().id;
        let one = f.file("letter.txt", "one");
        let sources: Vec<SourceFile> = (0..size)
            .map(|n| SourceFile {
                id: SourceId::new(),
                kind: InputKind::Text,
                sha256: kalamu_core::fingerprint::sha256_hex(n.to_string().as_bytes()),
                path: format!("/archive/letters/letter-{n:05}.txt"),
                file_name: format!("letter-{n:05}.txt"),
                ..one.clone()
            })
            .collect();
        let documents = f
            .projects
            .add_documents(project, sources.clone(), None)
            .unwrap();
        let elsewhere: Vec<SourceFile> = sources
            .iter()
            .map(|s| SourceFile {
                id: SourceId::new(),
                ..s.clone()
            })
            .collect();
        let screened = f.screening(sources, &vec!["Relevant"; size]);
        let other = f.job(Task::Analysis, elsewhere);

        let once = |work: &mut dyn FnMut()| {
            let started = Instant::now();
            work();
            started.elapsed().as_secs_f64() * 1000.0
        };
        let tied = once(&mut || drop(f.projects.link_job(project, screened.id, None).unwrap()));
        let view = median(|| {
            let view = f.projects.view(project).unwrap();
            assert_eq!(view.choices[0].answers.len(), size);
        });
        let mut choices = Vec::new();
        let plan = once(&mut || {
            let plan = f.projects.attach_plan(project, other.id).unwrap();
            choices.extend(plan.into_iter().map(|m| AttachChoice {
                source_id: m.source_id,
                document: m.proposed,
            }));
        });
        assert!(choices.iter().all(|c| c.document.is_some()));
        let attached = once(&mut || {
            let made = f.projects.attach(project, other.id, &choices, None);
            assert_eq!(made.unwrap(), documents);
        });
        let texts = median(|| drop(f.projects.document_texts(project, &documents).unwrap()));
        println!(
            "{size} documents: a job started there tied {tied:.0} ms, the project read \
             {view:.0} ms, another job looked at {plan:.0} ms and attached {attached:.0} ms, \
             what each is read in {texts:.0} ms"
        );
    }
}

#[test]
#[ignore = "a timing, not a check: run by hand before and after a change to these reads"]
fn a_large_comparison_table() {
    for size in [100, 1_000, 5_000] {
        let of = super::matrix::review::many(size);
        let ask = MatrixAsk::of(of.project);
        let table = median(|| drop(of.matrix(&ask).shown(&ask.filter, ask.order).page(0, 50)));
        let shown = of.matrix(&ask).shown(&ask.filter, ask.order);
        assert_eq!(shown.rows.len(), size);
        let comparison = median(|| drop(shown.comparison()));
        let evidence = median(|| drop(shown.evidence()));
        println!(
            "{size} documents: the table {table:.1} ms, and once it is read the comparison \
             {comparison:.1} ms, the passages {evidence:.1} ms"
        );
    }
}
