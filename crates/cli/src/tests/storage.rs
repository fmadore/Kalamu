//! `storage`: the data folder measured, the answers no job uses cleared only when asked, and
//! the copies for listening removed.

use super::*;
use crate::storage::{self, StorageAction};

#[tokio::test(flavor = "multi_thread")]
async fn unused_answers_are_cleared_when_asked_and_listening_copies_removed() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    commands::run(&shell, f.run(false, None), OUT)
        .await
        .unwrap();
    assert_eq!(storage::dispatch(&shell, None, OUT).unwrap(), Code::Done);

    // The job deleted, its answers are kept until cleared.
    let job = shell.engine.jobs().unwrap()[0].id;
    shell.engine.delete_job(job).unwrap();
    assert_eq!(
        storage::dispatch(&shell, Some(StorageAction::Unused), OUT).unwrap(),
        Code::Done
    );
    assert!(shell.store.unused_results().unwrap().results > 0);
    // Never without asking: a script says --yes.
    let refused = storage::dispatch(&shell, Some(StorageAction::ClearUnused { yes: false }), OUT);
    let Err(e @ CliError::Usage(_)) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert!(e.to_string().contains("--yes"), "{e}");
    assert!(shell.store.unused_results().unwrap().results > 0);
    storage::dispatch(&shell, Some(StorageAction::ClearUnused { yes: true }), OUT).unwrap();
    assert_eq!(shell.store.unused_results().unwrap().results, 0);
    // Nothing left: said without asking.
    storage::dispatch(&shell, Some(StorageAction::ClearUnused { yes: false }), OUT).unwrap();

    let listening = f.data().join("listening");
    std::fs::create_dir_all(listening.join("job")).unwrap();
    std::fs::write(listening.join("job").join("piece.wav"), [0u8; 1000]).unwrap();
    storage::dispatch(&shell, Some(StorageAction::ClearListening), OUT).unwrap();
    assert!(!listening.exists());
    assert!(f.data().join("jobs.sqlite").is_file());
}
