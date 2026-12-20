//! `copies` and `about`: the safety copies listed and one brought in, checked first, as the
//! app brings one in; a second place checked, refused while a project is kept on this
//! computer, chosen with the newest copy sent there, and given up; a newer release named from the model list in use, nothing asked of the
//! network.

use super::*;
use crate::copies::{self, CopiesAction};

#[test]
fn a_copy_is_brought_in_only_when_it_is_a_job_database() {
    let f = Folder::new();
    let shell = f.shell();
    assert_eq!(copies::dispatch(&shell, None, OUT).unwrap(), Code::Done);

    let bring = |file: PathBuf| copies::dispatch(&shell, Some(CopiesAction::BringIn { file }), OUT);
    let stranger = f.dir.path().join("notes.sqlite");
    std::fs::write(&stranger, "not a database").unwrap();
    assert!(matches!(bring(stranger), Err(CliError::Usage(_))));

    // A copy of this very database, as a second place keeps one.
    let elsewhere = f.dir.path().join("jobs-daily-2026-12-01-101500.sqlite");
    kalamu_store::protect::copy_database(&f.data().join("jobs.sqlite"), &elsewhere).unwrap();
    assert_eq!(bring(elsewhere).unwrap(), Code::Done);
    let names: Vec<String> = std::fs::read_dir(f.data().join("backups"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert!(names.iter().any(|n| n.contains("brought-in")), "{names:?}");
}

#[test]
fn a_second_place_is_checked_then_chosen_unless_a_project_is_kept_here() {
    let f = Folder::new();
    let shell = f.shell();
    // A daily copy, as a launch makes one.
    let backups = f.data().join("backups");
    std::fs::create_dir_all(&backups).unwrap();
    kalamu_store::protect::copy_database(
        &f.data().join("jobs.sqlite"),
        &backups.join("jobs-daily-2026-12-01-101500.sqlite"),
    )
    .unwrap();
    let usb = f.dir.path().join("usb");
    std::fs::create_dir_all(&usb).unwrap();
    let place = |folder: &Path, check: bool, yes: bool| {
        copies::dispatch(
            &shell,
            Some(CopiesAction::SecondPlace {
                folder: Some(folder.to_path_buf()),
                check,
                none: false,
                yes,
            }),
            OUT,
        )
    };
    let protection = kalamu_store::protect::Protection::new(f.data().join("jobs.sqlite"), backups);

    // Inside the data folder, or missing: refused.
    assert!(matches!(
        place(&f.data(), true, true),
        Err(CliError::Usage(_))
    ));
    assert!(matches!(
        place(&usb.join("gone"), true, true),
        Err(CliError::Usage(_))
    ));
    // Only checked: nothing chosen.
    assert_eq!(place(&usb, true, false).unwrap(), Code::Done);
    assert!(protection.second_place().is_none());
    // Not asked at a terminal and no --yes: nothing chosen.
    assert!(matches!(place(&usb, false, false), Err(CliError::Usage(_))));
    assert!(protection.second_place().is_none());

    // A project kept on this computer refuses it, before anything is written.
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Entretiens", "").unwrap().id;
    projects.set_kept_here(project, true).unwrap();
    let refused = place(&usb, false, true);
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::KeptHere),
        "{refused:?}"
    );
    assert!(protection.second_place().is_none());

    projects.set_kept_here(project, false).unwrap();
    assert_eq!(place(&usb, false, true).unwrap(), Code::Done);
    let second = protection.second_place().unwrap();
    assert_eq!(
        second.sent.map(|s| s.name).as_deref(),
        Some("jobs-daily-2026-12-01-101500.sqlite")
    );
    assert!(
        second
            .folder
            .join("jobs-daily-2026-12-01-101500.sqlite")
            .exists()
    );

    let none = CopiesAction::SecondPlace {
        folder: None,
        check: false,
        none: true,
        yes: false,
    };
    assert_eq!(
        copies::dispatch(&shell, Some(none), OUT).unwrap(),
        Code::Done
    );
    assert!(protection.second_place().is_none());
}

#[test]
fn about_names_a_newer_release_from_the_list_in_use() {
    let f = Folder::new();
    let shell = f.shell();
    let mut list = kalamu_catalog::Catalog::clone(&shell.engine.catalog());
    list.latest_version = Some("99.0.0".into());
    shell.engine.set_catalog(list);
    assert!(
        shell
            .engine
            .catalog()
            .newer_release(env!("CARGO_PKG_VERSION"))
            .is_some()
    );
    assert_eq!(
        crate::about::about(&shell, &f.dir.path().join("logs"), OUT).unwrap(),
        Code::Done
    );
}
