//! `copies` and `about`: the safety copies listed and one brought in, checked first, as the
//! app brings one in; a newer release named from the model list in use, nothing asked of the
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
fn about_names_a_newer_release_from_the_list_in_use() {
    let f = Folder::new();
    let shell = f.shell();
    let mut list = shell.engine.catalog();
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
