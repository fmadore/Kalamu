//! A kept project's pictures are known one by one: a page of a document made of several, alone,
//! moved or beside fewer others, and a picture kept on its own put into such a document.

use super::super::ordered::{Pages, pages};
use super::*;

/// The bench whose provider, a company's service, reads pictures, with its projects given to the
/// engine and one of them, *Entretiens*, kept.
struct Pictures {
    p: Pages,
    projects: Projects,
    project: ProjectId,
}

fn pictures() -> Pictures {
    let p = pages();
    let projects = Projects::new(p.store.clone(), p.store.clone());
    p.engine.set_source_documents(Arc::new(projects.clone()));
    let project = projects
        .create("Entretiens", "")
        .and_then(|made| projects.set_kept_here(made.id, true))
        .unwrap_or_else(|e| panic!("{e}"));
    Pictures {
        p,
        projects,
        project: project.id,
    }
}

impl Pictures {
    fn add(&self, source: &SourceFile) {
        self.projects
            .add_documents(self.project, vec![source.clone()], None)
            .unwrap_or_else(|e| panic!("{e}"));
    }

    /// The pictures as the pages of one document.
    fn together(&self, files: &[SourceFile]) -> SourceFile {
        self.p
            .engine
            .image_document("Lettre", files)
            .unwrap_or_else(|e| panic!("{e}"))
            .source
    }

    /// A job for `source`, made outside the project.
    fn job(&self, source: &SourceFile) -> Result<Job, EngineError> {
        let mut new = cloud_job(Task::TextExtraction, vec![source.clone()]);
        new.setups[0].provider = ProviderId::new("eye");
        new.setups[0].model = "eye-1".into();
        self.p.engine.create_job(new)
    }

    /// Whose the source is, as New job asks to offer only engines on this computer.
    fn kept(&self, source: &SourceFile) -> Option<String> {
        self.p
            .engine
            .sources_kept_here(std::slice::from_ref(source))
            .unwrap_or_else(|e| panic!("{e}"))
            .map(|p| p.name)
    }

    fn sent(&self) -> usize {
        self.p.eye.calls.load(Ordering::SeqCst)
    }
}

#[tokio::test]
async fn a_kept_document_s_pictures_are_refused_alone_moved_or_fewer() {
    let k = pictures();
    let files = k.p.images(&["1.png", "2.png", "3.png", "another.png"]);
    let letter = k.together(&files[..3]);
    k.add(&letter);

    let mut moved = letter.clone();
    moved.pages.rotate_left(1);
    let mut settled = moved.clone();
    settled.settle_pages();
    assert_ne!(settled.sha256, letter.sha256, "another order, another hash");
    let mut fewer = letter.clone();
    fewer.pages.pop();
    fewer.settle_pages();
    for (what, source) in [
        ("as it is", &letter),
        ("one picture alone", &files[1]),
        ("moved", &moved),
        ("moved, its hash made again", &settled),
        ("one picture fewer", &fewer),
    ] {
        assert_eq!(k.kept(source).as_deref(), Some("Entretiens"), "{what}");
        refused(k.job(source));
    }
    assert!(k.p.store.list_jobs().unwrap_or_default().is_empty());

    // A picture the project does not hold goes as before.
    assert_eq!(k.kept(&files[3]), None);
    assert!(k.job(&files[3]).is_ok());
}

#[tokio::test]
async fn a_picture_kept_on_its_own_is_refused_as_the_page_of_a_document() {
    let k = pictures();
    let files = k.p.images(&["1.png", "2.png", "3.png"]);
    k.add(&files[1]);
    let letter = k.together(&files);
    assert_eq!(k.kept(&letter).as_deref(), Some("Entretiens"));
    refused(k.job(&letter));
    // Without it, the two others are nobody's.
    assert!(
        k.job(&k.together(&[files[0].clone(), files[2].clone()]))
            .is_ok()
    );
}

#[tokio::test]
async fn a_job_on_one_picture_cannot_start_once_its_document_is_kept() {
    let k = pictures();
    let files = k.p.images(&["1.png", "2.png"]);
    let job = k.job(&files[1]).unwrap_or_else(|e| panic!("{e}"));
    k.add(&k.together(&files));
    refused(k.p.engine.start(job.id));
    refused(k.p.engine.check_kept_job(job.id));
    assert_eq!(k.sent(), 0);
}
