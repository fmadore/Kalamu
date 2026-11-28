//! A project kept on this computer (#282): set and lifted, the day it was first kept held,
//! told to the engine by its documents' links and contents, and named in provenance.

use kalamu_core::SourceDocuments;

use super::*;

#[test]
fn a_kept_project_is_told_by_its_links_and_contents_and_named_in_provenance() {
    let f = fixture();
    let p = f.projects.create("Interviews", "").unwrap();
    let open = f.projects.create("Newspapers", "").unwrap();
    let a = f.file("a.pdf", "a");
    f.projects
        .add_documents(p.id, vec![a.clone()], None)
        .unwrap();
    let job = f.job(Task::TextExtraction, vec![a.clone()]);
    f.projects.link_job(p.id, job.id, None).unwrap();
    let b = f.file("b.pdf", "b");
    f.projects
        .add_documents(open.id, vec![b.clone()], None)
        .unwrap();

    assert!(f.projects.kept_here().unwrap().is_empty(), "none kept yet");
    let kept = f.projects.set_kept_here(p.id, true).unwrap();
    let since = kept.kept_here.unwrap();
    // Kept again, it keeps the day it was first kept.
    let again = f.projects.set_kept_here(p.id, true).unwrap();
    assert_eq!(again.kept_here, Some(since));
    // Renamed, it stays kept.
    assert_eq!(
        f.projects.update(p.id, "Entretiens", "").unwrap().kept_here,
        Some(since)
    );

    let here = f.projects.kept_here().unwrap();
    assert_eq!(
        here.linked(job.id, a.id).map(|k| k.name.as_str()),
        Some("Entretiens")
    );
    assert_eq!(here.holding(&a.sha256).map(|k| k.id), Some(p.id));
    assert_eq!(here.holding(&b.sha256), None, "the open project's");
    assert!(here.project(open.id).is_none());

    let documents = f.projects.documents(job.id, a.id).unwrap();
    assert_eq!(documents[0].kept_here, Some(since));
    let json = serde_json::to_value(&documents[0]).unwrap();
    assert_eq!(json["kept_here"], since.0);

    // Lifted: nothing is kept, and provenance no longer says it.
    let lifted = f.projects.set_kept_here(p.id, false).unwrap();
    assert_eq!(lifted.kept_here, None);
    assert!(f.projects.kept_here().unwrap().is_empty());
    let documents = f.projects.documents(job.id, a.id).unwrap();
    assert!(
        serde_json::to_value(&documents[0])
            .unwrap()
            .get("kept_here")
            .is_none()
    );
}
