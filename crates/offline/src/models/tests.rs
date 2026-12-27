#![allow(clippy::unwrap_used)]

use super::*;

const BASE: &ModelFile = &MODELS[3];

fn files(dir: &std::path::Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[tokio::test]
async fn a_model_in_use_cannot_be_removed_and_a_damaged_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    // Right size, wrong content.
    fs::write(dir.path().join(BASE.file), vec![0u8; 16]).unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    assert!(!manager.is_installed(BASE));
    assert!(matches!(
        manager.lease(BASE),
        Err(OfflineError::NotInstalled(_))
    ));
    manager.remove(BASE.id).unwrap();
    assert!(files(dir.path()).is_empty());
}

#[test]
fn whisper_opens_accented_folders_and_on_windows_none_beyond_the_basic_plane() {
    assert!(whisper_opens(
        r"C:\Users\Frédérick\AppData\Local\Kalamu\ggml-silero.bin"
    ));
    assert!(whisper_opens(
        "/Users/Frédérick/Library/Kalamu/ggml-silero.bin"
    ));
    assert!(whisper_opens(r"C:\Users\山田\ggml-silero.bin"));
    assert_eq!(
        whisper_opens(r"C:\Users\😀\ggml-silero.bin"),
        !cfg!(windows)
    );
}

/// The hash read a megabyte at a time is the hash of the bytes at once, byte for byte: it
/// is compared with the pinned SHA-256 of every model file, so any difference would refuse
/// files that are right. Small sizes, sizes around the buffer's megabyte, and one of
/// several.
#[test]
fn the_streamed_hash_is_the_hash_of_the_whole_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for size in [
        0usize,
        1,
        8193,
        (1 << 20) - 1,
        1 << 20,
        (1 << 20) + 1,
        3 * 1024 * 1024 + 7,
    ] {
        let bytes: Vec<u8> = (0..size)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                seed as u8
            })
            .collect();
        let path = dir.path().join(format!("{size}.bin"));
        fs::write(&path, &bytes).unwrap();
        assert_eq!(
            sha256_of_file(&path).unwrap(),
            hex::encode(Sha256::digest(&bytes)),
            "{size} bytes"
        );
    }
    // And a known value: the SHA-256 of "abc" (FIPS 180-2).
    let abc = dir.path().join("abc");
    fs::write(&abc, b"abc").unwrap();
    assert_eq!(
        sha256_of_file(&abc).unwrap(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

struct Released(Mutex<Vec<&'static str>>);

impl Release for Released {
    fn release(&self, id: &'static str) {
        lock(&self.0).push(id);
    }
}

/// Told while the file is still there, so a helper holding it open is stopped before the
/// file is deleted (Windows refuses otherwise), and with every lease of it refused meanwhile.
struct Watcher {
    manager: ModelManager,
    seen: Mutex<Vec<(bool, bool)>>,
}

impl Release for Watcher {
    fn release(&self, id: &'static str) {
        let file = self.manager.find(id).unwrap();
        let there = self.manager.dir.join(file.file).exists();
        let refused = matches!(self.manager.lease(file), Err(OfflineError::NotInstalled(_)));
        lock(&self.seen).push((there, refused));
    }
}

#[test]
fn engines_let_go_before_the_file_is_deleted_and_nothing_leases_it_meanwhile() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    // A sparse file of the model's length reads as installed.
    let path = dir.path().join(BASE.file);
    fs::File::create(&path)
        .unwrap()
        .set_len(BASE.bytes)
        .unwrap();
    drop(manager.lease(BASE).unwrap());
    let watcher = Arc::new(Watcher {
        manager: manager.clone(),
        seen: Mutex::new(Vec::new()),
    });
    let weak: Weak<Watcher> = Arc::downgrade(&watcher);
    manager.on_remove(weak);
    manager.remove(BASE.id).unwrap();
    assert_eq!(*lock(&watcher.seen), [(true, true)]);
    assert!(!path.exists());
    // The claim ends with the removal.
    assert!(lock(&manager.state).removing.is_empty());
}

#[test]
fn removing_a_file_tells_the_engines_that_loaded_it() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let released = Arc::new(Released(Mutex::new(Vec::new())));
    let weak: Weak<Released> = Arc::downgrade(&released);
    manager.clone().on_remove(weak);
    manager.remove(BASE.id).unwrap();
    assert_eq!(*lock(&released.0), [BASE.id]);
    // A dropped engine is forgotten.
    drop(released);
    manager.remove(BASE.id).unwrap();
    assert!(
        lock(&manager.releasers)
            .iter()
            .all(|r| r.strong_count() == 0)
    );
}

static KEPT_FILES: [ModelFile; 1] = [ModelFile {
    id: "test-kept",
    file: "test-kept.bin",
    source: "",
    bytes: 3,
    // SHA-256 of b"abc"
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    languages: &[],
    pair: None,
    memory: None,
}];
static KEPT_SET: ModelSet = ModelSet {
    files: &KEPT_FILES,
    companion: None,
};

/// Other bytes of the same length under the same write time: what only a hash would tell
/// apart, so a check that passes did not hash.
fn swap_keeping_the_write_time(path: &std::path::Path, bytes: &[u8]) {
    let modified = fs::metadata(path).unwrap().modified().unwrap();
    fs::write(path, bytes).unwrap();
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_modified(modified).unwrap();
}

/// A file checked once is not hashed again by the sessions after it while its length and
/// write time stay what they were; anything else about it has it hashed again.
#[test]
fn a_file_checked_once_is_not_hashed_again_by_the_next_session_unless_it_changed() {
    let model = &KEPT_FILES[0];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(model.file);
    fs::write(&path, b"abc").unwrap();
    let session = || ModelManager::new(dir.path().to_owned(), &KEPT_SET);

    // Never checked: hashed, and recorded beside the file.
    let first = session();
    first.lease(model).unwrap().verify().unwrap();
    let records = first.records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[model.file].sha256, model.sha256);
    assert_eq!(records[model.file].bytes, 3);

    // The next session trusts the record: no hash, which would refuse these bytes.
    swap_keeping_the_write_time(&path, b"xyz");
    let second = session();
    second.lease(model).unwrap().verify().unwrap();
    assert_eq!(
        second.lease(model).unwrap().read_verified().unwrap(),
        b"xyz"
    );

    // Written since (another write time): hashed again, refused, and forgotten.
    fs::write(&path, b"xyz").unwrap();
    let file = fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(SystemTime::now() + std::time::Duration::from_secs(5))
        .unwrap();
    drop(file);
    let third = session();
    assert!(matches!(
        third.lease(model).unwrap().verify(),
        Err(OfflineError::Integrity)
    ));
    assert!(third.records().is_empty());

    // A record made against another hash (an earlier release pinned another file under
    // this name) is not this file's: hashed again.
    fs::write(&path, b"abc").unwrap();
    let fourth = session();
    fourth.lease(model).unwrap().verify().unwrap();
    fourth.change_records(|records| {
        records.get_mut(model.file).unwrap().sha256 = "0".repeat(64);
        true
    });
    swap_keeping_the_write_time(&path, b"xyz");
    let fifth = session();
    assert!(matches!(
        fifth.lease(model).unwrap().read_verified(),
        Err(OfflineError::Integrity)
    ));

    // A record that cannot be read is no record.
    fs::write(&path, b"abc").unwrap();
    fs::write(dir.path().join(VERIFIED_FILE), b"not json").unwrap();
    let sixth = session();
    sixth.lease(model).unwrap().verify().unwrap();
    assert_eq!(sixth.records().len(), 1);
}

/// A download checks the hash as the file comes: its first use does not read it again.
#[test]
fn a_file_a_download_installed_is_recorded_and_a_removed_one_forgotten() {
    let model = &KEPT_FILES[0];
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(model.file);
    fs::write(&path, b"abc").unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &KEPT_SET);
    manager.installed(model);
    swap_keeping_the_write_time(&path, b"xyz");
    let next = ModelManager::new(dir.path().to_owned(), &KEPT_SET);
    next.lease(model).unwrap().verify().unwrap();
    next.remove(model.id).unwrap();
    assert!(next.records().is_empty());
    // Removing what was never recorded writes no record.
    let empty = tempfile::tempdir().unwrap();
    let none = ModelManager::new(empty.path().to_owned(), &KEPT_SET);
    none.remove(model.id).unwrap();
    assert!(files(empty.path()).is_empty());
}

#[test]
fn verify_caches_stamp_and_invalidates_when_file_changes_or_is_removed() {
    static TEST_FILES: [ModelFile; 1] = [ModelFile {
        id: "test-cache",
        file: "test-cache.bin",
        source: "",
        bytes: 3,
        // SHA-256 of b"abc"
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        languages: &[],
        pair: None,
        memory: None,
    }];
    static TEST_SET: ModelSet = ModelSet {
        files: &TEST_FILES,
        companion: None,
    };
    let model = &TEST_FILES[0];

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(model.file);
    fs::write(&path, b"abc").unwrap();

    let manager = ModelManager::new(dir.path().to_owned(), &TEST_SET);
    let lease = manager.lease(model).unwrap();
    lease.verify().unwrap();
    assert!(lock(&manager.state).verified.contains_key(model.id));
    // Second verify hits cache, and read_verified returns the bytes.
    assert_eq!(lease.read_verified().unwrap(), b"abc");
    drop(lease);

    // Removing the model clears its cached stamp.
    manager.remove(model.id).unwrap();
    assert!(!lock(&manager.state).verified.contains_key(model.id));

    // Corrupt bytes of the same length fail verification.
    fs::write(&path, b"xyz").unwrap();
    let lease = manager.lease(model).unwrap();
    assert!(matches!(lease.verify(), Err(OfflineError::Integrity)));
    assert!(matches!(
        lease.read_verified(),
        Err(OfflineError::Integrity)
    ));
}

/// The voice-activity model is checked against its hash as the speech models are (#655). A
/// damaged one is not used, and goes: no list shows it, for the researcher to remove it, and the
/// next speech model downloaded brings back only a file that is not there.
#[test]
fn a_damaged_voice_activity_model_is_not_used_and_goes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(VAD.file);
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    assert_eq!(manager.vad_path(), None, "not downloaded");

    // The right length, and other bytes.
    fs::write(&path, vec![0u8; VAD.bytes as usize]).unwrap();
    assert!(manager.is_installed(&VAD));
    assert_eq!(manager.vad_path(), None);
    assert!(!manager.is_installed(&VAD), "downloaded again when asked");
    assert!(lock(&manager.state).leases.is_empty());

    // One a download checked as it came is used, in this session and the next.
    fs::write(&path, vec![0u8; VAD.bytes as usize]).unwrap();
    manager.installed(&VAD);
    let used = Some(path.to_str().unwrap().to_owned());
    assert_eq!(manager.vad_path(), used);
    let next = ModelManager::new(dir.path().to_owned(), &WHISPER);
    assert_eq!(next.vad_path(), used);
}
