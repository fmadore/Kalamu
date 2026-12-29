//! How long a large project takes to read, printed: the list of projects, the project, one of
//! its documents, and a tag added; then its comparison table and the two files it writes. Run by
//! hand before and after a change to those reads.

use std::time::Instant;

use super::*;
use crate::MatrixAsk;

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
