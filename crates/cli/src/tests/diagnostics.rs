//! `diagnostics`: the file listed and saved from the app's logs, as the app's Settings save it;
//! never written over a file already there unless asked.

use super::*;
use crate::diagnostics::{self, DiagnosticsAction};

#[test]
fn the_diagnostics_file_holds_the_logs_and_is_saved_where_asked() {
    let f = Folder::new();
    let shell = f.shell();
    let logs = f.dir.path().join("logs");
    std::fs::create_dir_all(&logs).unwrap();
    std::fs::write(
        logs.join("kalamu.log.2026-12-16"),
        "2026-12-16T10:00:00Z  INFO a job started\n",
    )
    .unwrap();

    assert_eq!(
        diagnostics::dispatch(&shell, None, &logs, OUT).unwrap(),
        Code::Done
    );
    // What both shells gather: the day's log among the files, the command line named as the
    // copy that made it.
    let gathered = crate::headless::diagnostics::Gathered::new(
        logs.clone(),
        &shell.settings,
        &Default::default(),
        None,
    );
    let names: Vec<String> = kalamu_diagnostics::prepare(&gathered.inputs(|_| {}))
        .entries()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert!(
        names.iter().any(|n| n.contains("kalamu.log.2026-12-16")),
        "{names:?}"
    );

    let file = f.dir.path().join("report.zip");
    let save = |replace| {
        diagnostics::dispatch(
            &shell,
            Some(DiagnosticsAction::Save {
                file: file.clone(),
                replace,
            }),
            &logs,
            OUT,
        )
    };
    save(false).unwrap();
    let zip = std::fs::read(&file).unwrap();
    assert!(zip.starts_with(b"PK"), "not a zip");
    assert!(matches!(save(false), Err(CliError::Usage(_))));
    save(true).unwrap();
}
