//! What a project says of its folders (#589): the files it holds, those that leave it, and
//! what the researcher asked of a folder.

use kalamu_core::new_files::{NewFile, ProjectFolder};

use super::*;

/// The files left out of the project's folders, by their names.
fn left_out(f: &Fixture, project: kalamu_core::ProjectId) -> Vec<String> {
    let files = f.projects.folder_files(project).unwrap();
    let left = files.iter().filter(|file| file.left_out);
    left.map(|file| kalamu_core::new_files::name_of(&file.path))
        .collect()
}

#[test]
fn a_project_holds_its_documents_files_and_their_pages() {
    let f = fixture();
    let p = f.projects.create("Archives of Kayes", "").unwrap().id;
    let letter = f.file("letter.pdf", "a letter");
    let mut pages = vec![f.file("p1.jpg", "one"), f.file("p2.jpg", "two")];
    for page in &mut pages {
        page.kind = InputKind::Image;
    }
    let pages: Vec<_> = pages.iter().filter_map(kalamu_core::PageFile::of).collect();
    let minutes = SourceFile::image_document("Minutes", pages);
    // A text frozen from a scan: the scan is the project's too, its content unknown.
    let mut frozen = f.file("frozen.txt", "a letter, read");
    let scan = f.dir.path().join("scan.jpg").display().to_string();
    frozen.origin_path = Some(scan.clone());
    let mut video = f.file("video", "");
    video.kind = InputKind::YouTube;
    let sources = vec![letter.clone(), minutes, frozen, video];
    f.projects.add_documents(p, sources, None).unwrap();

    let held = f.projects.held_files(p).unwrap();
    let mut names: Vec<_> = held.iter().map(|h| h.file_name.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["frozen.txt", "letter.pdf", "p1.jpg", "p2.jpg", "scan.jpg"]
    );
    let of = |name: &str| held.iter().find(|h| h.file_name == name).unwrap();
    assert_eq!(of("letter.pdf").path, letter.path);
    assert_eq!(of("letter.pdf").sha256, letter.sha256);
    assert_eq!(of("letter.pdf").modified_ms, letter.modified_ms);
    assert_eq!(
        (of("scan.jpg").path.as_str(), of("scan.jpg").sha256.as_str()),
        (scan.as_str(), "")
    );
    assert!(matches!(
        f.projects.held_files(kalamu_core::ProjectId::new()),
        Err(ProjectError::NotFound)
    ));
}

/// Taken out of the project, or made one with another, a document leaves its file where it
/// is: it is not said new the next time.
#[test]
fn a_document_that_leaves_the_project_leaves_its_file_out() {
    let f = fixture();
    let p = f.projects.create("Archives of Kayes", "").unwrap().id;
    let files = ["recto.jpg", "verso.jpg", "blurred.jpg"].map(|name| f.file(name, name));
    let ids = f.projects.add_documents(p, files.to_vec(), None).unwrap();
    assert!(left_out(&f, p).is_empty());
    f.projects.merge_documents(p, ids[1], ids[0]).unwrap();
    assert_eq!(left_out(&f, p), ["verso.jpg"]);
    f.projects.delete_documents(p, &ids[2..]).unwrap();
    assert_eq!(left_out(&f, p), ["blurred.jpg", "verso.jpg"]);
    let kept = f.projects.folder_files(p).unwrap();
    assert_eq!(kept[0].sha256.as_deref(), Some(files[2].sha256.as_str()));
    // Neither leaves when one of them is another project's.
    let other = f.projects.create("Another", "").unwrap().id;
    assert!(f.projects.delete_documents(other, &ids[..1]).is_err());
    assert!(left_out(&f, other).is_empty());
}

#[test]
fn a_folder_does_as_it_was_last_asked() {
    let f = fixture();
    let p = f.projects.create("Archives of Kayes", "").unwrap().id;
    let ask = |folder: &str, ask| {
        f.projects.ask_of_folder(p, folder, ask).unwrap();
        let mut folders = f.projects.folders(p).unwrap();
        assert_eq!(folders.len(), 1);
        folders.remove(0)
    };
    // Added: what it held and the project did not take is found at the first look.
    let said = ask("/Kayes", FolderAsk::Added);
    let added = ProjectFolder {
        folder: "/Kayes".into(),
        deep: true,
        followed: true,
        looked_at: None,
    };
    assert_eq!(said, added);
    let looked = ProjectFolder {
        looked_at: Some(Timestamp(5)),
        ..added
    };
    f.projects
        .note_in_folders(p, std::slice::from_ref(&looked), &[])
        .unwrap();
    // Stopped then asked again, whatever the case of its name, it is as it was.
    assert!(!ask("/KAYES", FolderAsk::Stop).followed);
    assert_eq!(ask("/kayes/", FolderAsk::Look), looked);
    // Chosen, all it holds and the project does not is new.
    assert!(ask("/Kayes", FolderAsk::Through).looked_at.unwrap() > Timestamp(5));

    let q = f.projects.create("Another", "").unwrap().id;
    f.projects
        .ask_of_folder(q, "/Box", FolderAsk::Look)
        .unwrap();
    let said = f.projects.folders(q).unwrap().remove(0);
    assert_eq!(
        (said.deep, said.followed, said.looked_at),
        (false, true, None)
    );
}

#[test]
fn a_file_left_out_is_kept_with_the_project() {
    let f = fixture();
    let p = f.projects.create("Archives of Kayes", "").unwrap().id;
    let file = NewFile {
        path: "/Kayes/taxi.pdf".into(),
        file_name: "taxi.pdf".into(),
        within: String::new(),
        kind: InputKind::Pdf,
        size_bytes: 9,
        modified_ms: Some(1),
    };
    f.projects
        .leave_out(p, std::slice::from_ref(&file))
        .unwrap();
    let kept = f.projects.folder_files(p).unwrap();
    assert_eq!(kept, vec![file.left_out()]);
    assert_eq!(
        (kept[0].path.as_str(), kept[0].left_out),
        ("/Kayes/taxi.pdf", true)
    );
    let gone = kalamu_core::ProjectId::new();
    assert!(matches!(
        f.projects.leave_out(gone, &[file]),
        Err(ProjectError::NotFound)
    ));
}

/// New files are read as the project's were: by its last job that read one of their kind
/// itself, else one read the same way.
#[test]
fn new_files_are_read_like_the_last_of_their_kind() {
    let f = fixture();
    let p = f.projects.create("Archives of Kayes", "").unwrap().id;
    let of_kind = |name: &str, kind: InputKind| SourceFile {
        kind,
        ..f.file(name, name)
    };
    let photograph = of_kind("p1.jpg", InputKind::Image);
    let report = of_kind("report.pdf", InputKind::Pdf);
    let interview = of_kind("interview.mp4", InputKind::Video);
    let mut frozen = of_kind("p1.txt", InputKind::Text);
    frozen.derived_from = Some(kalamu_core::DerivedFrom {
        snapshot_id: "s1".into(),
        job_id: JobId::new(),
        setup_id: SetupId::new(),
        source_id: photograph.id,
        original_path: photograph.path.clone(),
        unit: None,
        timed: false,
        pseudonymised: false,
        made_with: None,
        upstream_sha256: None,
        made_from: None,
        placed: false,
        has_pages: false,
    });
    let base = f.job(Task::TextExtraction, vec![photograph.clone()]);
    let made = |name: &str, day: i64, change: &dyn Fn(&mut Job)| {
        let mut job = Job {
            id: JobId::new(),
            name: name.into(),
            created_at: Timestamp(day),
            ..base.clone()
        };
        change(&mut job);
        f.store.create_job(&job).unwrap();
        f.projects.link_job(p, job.id, None).unwrap();
    };
    let like = |kinds: &[InputKind]| -> Vec<(InputKind, String)> {
        let found = f.projects.read_like(p, kinds).unwrap();
        found.into_iter().map(|l| (l.kind, l.name)).collect()
    };
    assert!(like(&[InputKind::Image]).is_empty());

    made("Tried", 1, &|job| job.settings.sample_pages = Some(1));
    assert_eq!(
        like(&[InputKind::Image]),
        [(InputKind::Image, "Tried".into())]
    );
    made("Reports", 2, &|job| job.sources = vec![report.clone()]);
    // Pages all the same, and all of them rather than a few.
    assert_eq!(
        like(&[InputKind::Image]),
        [(InputKind::Image, "Reports".into())]
    );
    made("Photographs", 3, &|_| {});
    made("Reports again", 4, &|job| {
        job.sources = vec![report.clone()]
    });
    made("Given up", 5, &|job| job.status = JobStatus::Cancelled);
    made("Themes", 6, &|job| {
        job.task = Task::Analysis;
        job.sources = vec![frozen.clone()];
    });
    made("Interview", 7, &|job| {
        job.task = Task::AudioTranscription;
        job.sources = vec![interview.clone()];
    });
    let kinds = [
        InputKind::Image,
        InputKind::Pdf,
        InputKind::Audio,
        InputKind::Text,
    ];
    let read = [
        (InputKind::Image, "Photographs".to_string()),
        (InputKind::Pdf, "Reports again".to_string()),
        (InputKind::Audio, "Interview".to_string()),
    ];
    assert_eq!(like(&kinds), read);
    assert!(like(&[]).is_empty());
}
