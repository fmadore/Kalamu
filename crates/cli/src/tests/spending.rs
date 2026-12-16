//! `spending` and `spending export`: the ledger a job paid into, reported and written as a
//! workbook and a CSV beside it, as Settings › Spending writes them; a researcher's file is
//! never replaced.

use super::*;
use crate::spending::{self, SpendingAction};

fn export(shell: &Shell, file: PathBuf, replace: bool) -> Result<Code, CliError> {
    spending::dispatch(
        shell,
        Some(SpendingAction::Export {
            file: Some(file),
            year: None,
            replace,
        }),
        None,
        OUT,
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn the_ledger_is_reported_and_exported_beside_the_researchers_files() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    // Nothing spent yet: a report of nothing.
    assert_eq!(
        spending::dispatch(&shell, None, Some(2026), OUT).unwrap(),
        Code::Done
    );
    commands::run(&shell, f.run(false, None), OUT)
        .await
        .unwrap();
    assert_eq!(
        spending::dispatch(&shell, None, None, OUT).unwrap(),
        Code::Done
    );

    let folder = f.dir.path().join("ledger");
    std::fs::create_dir_all(&folder).unwrap();
    // A CSV of the researcher's own under the name the export would take.
    std::fs::write(folder.join("Spending.csv"), "my own notes").unwrap();
    export(&shell, folder.join("Spending.xlsx"), false).unwrap();
    assert!(folder.join("Spending.xlsx").is_file());
    assert_eq!(
        std::fs::read_to_string(folder.join("Spending.csv")).unwrap(),
        "my own notes"
    );
    let csv = std::fs::read_to_string(folder.join("Spending (2).csv")).unwrap();
    assert!(csv.contains("gemini") && csv.contains(MODEL), "{csv}");

    // The workbook is not replaced unless asked; asked, the export's own files are.
    let refused = export(&shell, folder.join("Spending.xlsx"), false);
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    export(&shell, folder.join("Spending"), true).unwrap();
    let names: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    // The app recognises the files the command line wrote, and the other way round.
    assert!(f.data().join("exports.json").is_file());
}
