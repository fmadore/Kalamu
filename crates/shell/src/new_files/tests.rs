//! A project's folders on a real disk, looked in again and again as the researcher works: what
//! came is said once, until it is added or left out.

use std::cell::Cell;

use kalamu_core::{InputKind, ProjectId, SourceFile, SourceId};
use kalamu_projects::FolderAsk;
use kalamu_store::SqliteStore;

use super::*;

struct Place {
    dir: tempfile::TempDir,
    looker: Looker,
    project: ProjectId,
    /// How many files were written here.
    written: Cell<usize>,
}

impl Place {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(SqliteStore::in_memory().unwrap());
        let projects = Projects::new(store.clone(), store);
        let project = projects.create("Archives of Kayes", "").unwrap().id;
        let data = dir.path().join("Kalamu Data");
        let looker = Looker {
            projects,
            exports: Arc::new(ExportLedger::open(data.join("exports.json"))),
            data,
        };
        Self {
            dir,
            looker,
            project,
            written: Cell::new(0),
        }
    }

    fn at(&self, name: &str) -> PathBuf {
        name.split('/')
            .fold(self.dir.path().into(), |p, n| p.join(n))
    }

    fn put(&self, name: &str) -> PathBuf {
        let path = self.at(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        // Each of a length of its own, as files are: two of one length, written in the same
        // instant, are taken for one file that was moved.
        self.written.set(self.written.get() + 1);
        let length = 100 * self.written.get();
        std::fs::write(&path, format!("{name:x<length$}")).unwrap();
        path
    }

    /// Writes a file and dates it in an hour: after everything the project was given.
    fn put_later(&self, name: &str) -> PathBuf {
        let path = self.put(name);
        let file = std::fs::File::options().write(true).open(&path).unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(3_600);
        file.set_modified(later).unwrap();
        path
    }

    /// Adds files of the disk to the project, as they stand.
    fn add(&self, names: &[&str]) {
        let read = |name: &&str| -> SourceFile {
            let path = self.at(name);
            let metadata = std::fs::metadata(&path).unwrap();
            serde_json::from_value(serde_json::json!({
                "id": SourceId::new(),
                "path": path,
                "file_name": path.file_name().unwrap().to_str(),
                "sha256": kalamu_media::hash_file(&path).unwrap(),
                "size_bytes": metadata.len(),
                "modified_ms": kalamu_media::modified_ms(&metadata),
                "kind": InputKind::from_path(&path),
            }))
            .unwrap()
        };
        let sources = names.iter().map(read).collect();
        let projects = &self.looker.projects;
        projects.add_documents(self.project, sources, None).unwrap();
    }

    fn ask(&self, folder: &str, ask: FolderAsk) {
        let folder = self.at(folder).display().to_string();
        let projects = &self.looker.projects;
        projects.ask_of_folder(self.project, &folder, ask).unwrap();
    }

    fn find(&self, left_out: bool) -> NewFiles {
        let stop = StopSignal::default();
        let find = self.looker.find(self.project, left_out, &stop, &mut |_| {});
        find.unwrap()
    }

    /// The files new in any folder, by name.
    fn new_names(&self) -> Vec<String> {
        names(&self.find(false), |f| &f.new)
    }

    fn count(&self) -> Vec<(String, u32)> {
        let counts = self.looker.count(self.project, &StopSignal::default());
        let counts = counts.unwrap().unwrap().into_iter();
        counts.map(|c| (c.name, c.files)).collect()
    }
}

fn names(found: &NewFiles, of: fn(&NewInFolder) -> &Vec<NewFile>) -> Vec<String> {
    let files = found.folders.iter().flat_map(of);
    files.map(|f| f.file_name.clone()).collect()
}

#[test]
fn what_came_since_is_said_until_it_is_added_or_left_out() {
    let place = Place::new();
    for name in ["p1.jpg", "p2.jpg", "p3.jpg", "blurred.jpg"] {
        place.put(&format!("Box 12/{name}"));
    }
    // From New job, or one by one: the folder is known from the files it gave.
    place.add(&["Box 12/p1.jpg", "Box 12/p2.jpg", "Box 12/p3.jpg"]);
    assert!(place.count().is_empty(), "what was not taken is left out");
    assert!(place.count().is_empty());

    place.put_later("Box 12/p4.jpg");
    place.put_later("Box 12/p5.pdf");
    place.put_later("Box 12/Day 2/p6.jpg");
    assert_eq!(place.count(), [("Box 12".to_string(), 2)]);
    // Said again until something is done about it.
    let found = place.find(false);
    assert_eq!(names(&found, |f| &f.new), ["p4.jpg", "p5.pdf"]);
    assert!(names(&found, |f| &f.left_out).is_empty(), "not asked for");
    place.add(&["Box 12/p4.jpg"]);
    let left: Vec<_> = place.find(false).folders.remove(0).new;
    assert_eq!(left.len(), 1);
    place
        .looker
        .projects
        .leave_out(place.project, &left)
        .unwrap();
    assert!(place.count().is_empty());
    let found = place.find(true);
    assert_eq!(names(&found, |f| &f.left_out), ["blurred.jpg", "p5.pdf"]);

    // Renamed or moved, neither the files held nor those left out come back.
    std::fs::rename(place.at("Box 12/p1.jpg"), place.at("Box 12/Letter 1.jpg")).unwrap();
    std::fs::rename(place.at("Box 12/p5.pdf"), place.at("Box 12/Receipt.pdf")).unwrap();
    assert!(place.count().is_empty());
}

#[test]
fn a_folder_added_is_looked_through_with_its_sub_folders() {
    let place = Place::new();
    place.put("Kayes/a.jpg");
    place.put("Kayes/refused.jpg");
    place.add(&["Kayes/a.jpg"]);
    let given = ["Kayes", "Kayes/a.jpg"].map(|name| place.at(name).display().to_string());
    place.looker.added_from(place.project, &given).unwrap();
    assert!(place.count().is_empty());
    place.put("Kayes/Day 2/b.jpg");
    assert_eq!(place.count(), [("Kayes".to_string(), 1)]);
    let found = place.find(false);
    assert_eq!(found.folders[0].new[0].within, "Day 2");
    assert!(found.folders[0].deep);

    // Stopped, it is not looked in, nor what is inside it, until asked again.
    place.ask("Kayes", FolderAsk::Stop);
    assert!(place.count().is_empty());
    let stopped = place.find(false).not_looked_in;
    assert_eq!(stopped.len(), 1);
    assert!(stopped[0].stopped && stopped[0].name == "Kayes");
    place.ask("Kayes", FolderAsk::Look);
    assert_eq!(place.new_names(), ["b.jpg"]);
}

#[test]
fn a_folder_chosen_offers_all_it_holds() {
    let place = Place::new();
    place.put("Phone/IMG_1.jpg");
    place.put("Phone/Trip/IMG_2.jpg");
    assert!(place.find(false).folders.is_empty());
    place.ask("Phone", FolderAsk::Through);
    assert_eq!(place.new_names(), ["IMG_1.jpg", "IMG_2.jpg"]);
}

/// Downloads gave two files of its sixty: it is not the project's folder, and says so.
#[test]
fn a_folder_that_is_mostly_not_the_project_s_is_left_alone() {
    let place = Place::new();
    for name in ["a.pdf", "b.pdf", "taxi.pdf", "menu.pdf", "ticket.pdf"] {
        place.put(&format!("Downloads/{name}"));
    }
    place.add(&["Downloads/a.pdf", "Downloads/b.pdf"]);
    place.put_later("Downloads/invoice.pdf");
    assert!(place.count().is_empty());
    let found = place.find(true);
    assert!(found.folders.is_empty());
    assert_eq!(found.not_looked_in.len(), 1);
    assert!(!found.not_looked_in[0].stopped);
    place.ask("Downloads", FolderAsk::Look);
    assert_eq!(place.new_names(), ["invoice.pdf"]);
}

/// Neither the results a job wrote beside its files, nor a table exported there, nor what is
/// in Kalamu's own folder.
#[test]
fn what_kalamu_wrote_is_not_new() {
    let place = Place::new();
    place.put("Box/scan.jpg");
    place.put("Box/letter.jpg");
    place.put("Kalamu Data/originals/one/x1.jpg");
    place.put("Kalamu Data/originals/one/x2.jpg");
    place.add(&[
        "Box/scan.jpg",
        "Box/letter.jpg",
        "Kalamu Data/originals/one/x1.jpg",
        "Kalamu Data/originals/one/x2.jpg",
    ]);
    place.put_later("Kalamu Data/originals/one/x3.jpg");
    place.put_later("Box/scan.txt");
    let record = r#"{ "source": { "file_name": "scan.jpg", "sha256": "x" } }"#;
    std::fs::write(place.at("Box/scan.provenance.json"), record).unwrap();
    let table = place.put_later("Box/themes.csv");
    let bytes = std::fs::read(&table).unwrap();
    place.looker.exports.record(&table, &bytes);
    place.put_later("Box/my notes.txt");
    let found = place.find(false);
    assert_eq!(names(&found, |f| &f.new), ["my notes.txt"]);
    assert_eq!(found.folders.len(), 1);
    // Added to the project whole, the disk's folder would hold Kalamu's.
    place.ask(".", FolderAsk::Added);
    assert_eq!(place.new_names(), ["my notes.txt"]);
}

#[test]
fn a_folder_that_is_away_is_said_and_holds_up_nothing() {
    let place = Place::new();
    for name in ["Drive/a.jpg", "Drive/b.jpg", "Here/c.jpg", "Here/d.jpg"] {
        place.put(name);
    }
    place.add(&["Drive/a.jpg", "Drive/b.jpg", "Here/c.jpg", "Here/d.jpg"]);
    std::fs::rename(place.at("Drive"), place.at("Unplugged")).unwrap();
    place.put_later("Here/e.jpg");
    assert_eq!(place.count(), [("Here".to_string(), 1)]);
    let found = place.find(false);
    let away: Vec<_> = found
        .folders
        .iter()
        .map(|f| (f.name.as_str(), f.away))
        .collect();
    assert_eq!(away, [("Drive", true), ("Here", false)]);
    // Back, it is looked in for the first time.
    std::fs::rename(place.at("Unplugged"), place.at("Drive")).unwrap();
    place.put_later("Drive/f.jpg");
    assert_eq!(place.new_names(), ["f.jpg", "e.jpg"]);
}

#[test]
fn a_look_stopped_is_not_taken_for_a_whole_one() {
    let place = Place::new();
    for name in ["Box/a.jpg", "Box/b.jpg", "Box/blurred.jpg"] {
        place.put(name);
    }
    place.add(&["Box/a.jpg", "Box/b.jpg"]);
    let stop = StopSignal::default();
    stop.stop();
    let found = place.looker.find(place.project, false, &stop, &mut |_| {});
    assert!(found.unwrap().stopped);
    assert_eq!(place.looker.count(place.project, &stop).unwrap(), None);
    assert!(
        place
            .looker
            .projects
            .folders(place.project)
            .unwrap()
            .is_empty()
    );
    assert!(place.count().is_empty());
    assert_eq!(
        place.looker.projects.folders(place.project).unwrap().len(),
        1
    );
}

#[test]
fn a_project_put_away_says_nothing_and_answers_when_asked() {
    let place = Place::new();
    place.put("Box/a.jpg");
    place.put("Box/b.jpg");
    place.add(&["Box/a.jpg", "Box/b.jpg"]);
    place.put_later("Box/c.jpg");
    let projects = &place.looker.projects;
    projects.set_archived(place.project, true).unwrap();
    assert!(place.count().is_empty());
    assert_eq!(place.new_names(), ["c.jpg"]);
    let gone = ProjectId::new();
    let count = place.looker.count(gone, &StopSignal::default());
    assert!(matches!(count, Err(ProjectError::NotFound)));
}

/// How far it has got is told over every folder, not begun again at each.
#[test]
fn progress_is_counted_over_every_folder() {
    let place = Place::new();
    for name in ["A/1.jpg", "A/2.jpg", "B/3.jpg", "B/4.jpg"] {
        place.put(name);
    }
    place.add(&["A/1.jpg", "A/2.jpg", "B/3.jpg", "B/4.jpg"]);
    let mut told = Vec::new();
    let stop = StopSignal::default();
    let mut tell = |p: LookProgress| told.push(p.looked_at);
    place
        .looker
        .find(place.project, false, &stop, &mut tell)
        .unwrap();
    assert_eq!(told, [2, 4]);
}
