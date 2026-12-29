#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

use super::*;

const PAYLOAD: &[u8] = b"a small stand-in for a model";

/// A one-request HTTP server on a loopback port that sends `body` after `head`, then keeps
/// the socket open and silent when `hang` is set.
fn serve(head: &str, body: Vec<u8>, hang: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let head = head.to_owned();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut line = String::new();
        while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line != "\r\n" {
            line.clear();
        }
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
        let _ = stream.flush();
        if hang {
            std::thread::sleep(Duration::from_secs(30));
        }
    });
    format!("http://{address}/model.bin")
}

fn ok(body: &[u8], hang: bool) -> String {
    serve(
        &format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            PAYLOAD.len()
        ),
        body.to_vec(),
        hang,
    )
}

/// How the file server answers.
#[derive(Clone, Copy)]
enum Server {
    /// Ranges honoured; the first answer cut after this many bytes.
    CutFirstAfter(usize),
    /// Ranges honoured.
    Ranges,
    /// The whole file, whatever was asked.
    NoRanges,
    /// Ranges honoured, but the first answer claims a length near the largest number.
    HugeLengthFirst,
}

/// A server of `PAYLOAD` for any number of requests, recording the `Range` each asked for
/// (empty for none).
fn file_server(server: Server) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let record = asked.clone();
    std::thread::spawn(move || {
        for (n, stream) in listener.incoming().enumerate() {
            let Ok(mut stream) = stream else {
                return;
            };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            let mut range = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 0) && line != "\r\n" {
                if let Some(value) = line.to_ascii_lowercase().strip_prefix("range:") {
                    range = value.trim().to_owned();
                }
                line.clear();
            }
            record.lock().unwrap().push(range.clone());
            let start = range
                .strip_prefix("bytes=")
                .and_then(|r| r.trim_end_matches('-').parse::<usize>().ok());
            let (head, body) = match (server, start) {
                (Server::NoRanges, _) | (_, None) => (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        PAYLOAD.len()
                    ),
                    PAYLOAD.to_vec(),
                ),
                (_, Some(start)) => (
                    format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\
                         Content-Range: bytes {start}-{}/{}\r\nConnection: close\r\n\r\n",
                        PAYLOAD.len() - start,
                        PAYLOAD.len() - 1,
                        PAYLOAD.len()
                    ),
                    PAYLOAD[start..].to_vec(),
                ),
            };
            let (head, body) = match server {
                Server::CutFirstAfter(cut) if n == 0 => (head, body[..cut].to_vec()),
                Server::HugeLengthFirst if n == 0 => (
                    head.replace(
                        &format!("Content-Length: {}", body.len()),
                        &format!("Content-Length: {}", u64::MAX - 2),
                    ),
                    Vec::new(),
                ),
                _ => (head, body),
            };
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(&body);
            let _ = stream.flush();
        }
    });
    (format!("http://{address}/model.bin"), asked)
}

fn transfer(url: String) -> Transfer {
    Transfer {
        url,
        bytes: PAYLOAD.len() as u64,
        sha256: hex::encode(Sha256::digest(PAYLOAD)),
        stall: Duration::from_millis(800),
    }
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

use crate::models::{MODELS, VAD, WHISPER};
use crate::tessdata::TESSDATA;

const BASE: &ModelFile = &MODELS[3];

#[test]
fn production_downloads_are_pinned_https() {
    for model in MODELS
        .iter()
        .chain([&VAD])
        .chain(crate::FAMILIES.iter().flat_map(|f| f.set.files))
        .chain(&crate::OMNILINGUAL_MODELS)
        .chain(crate::OMNILINGUAL_MODELS.iter().filter_map(|m| m.pair))
        .chain(&crate::diarize::DIARISATION_MODELS)
        .chain([&crate::diarize::SEGMENTATION_MODEL])
        .chain(TESSDATA.files)
    {
        let transfer = Transfer::pinned(model);
        assert!(
            transfer.url.starts_with("https://huggingface.co/")
                || transfer
                    .url
                    .starts_with("https://raw.githubusercontent.com/tesseract-ocr/"),
            "{}",
            transfer.url
        );
        // A full commit hash, never a branch name that moves.
        assert!(
            transfer.url.split('/').any(|part| part.len() == 40),
            "{}",
            transfer.url
        );
        assert_eq!(model.sha256.len(), 64);
    }
}

#[tokio::test]
async fn a_verified_download_is_installed_under_its_final_name_only() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    manager
        .download_from(BASE, &transfer(ok(PAYLOAD, false)))
        .await
        .unwrap();
    assert_eq!(files(dir.path()), [BASE.file]);
    assert!(manager.list().iter().all(|m| !m.downloading));
}

#[tokio::test]
async fn a_hash_mismatch_installs_nothing_and_leaves_no_partial_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut corrupt = PAYLOAD.to_vec();
    corrupt[0] ^= 1;
    let error = ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(ok(&corrupt, false)))
        .await
        .unwrap_err();
    assert!(matches!(error, OfflineError::Integrity), "{error}");
    assert!(files(dir.path()).is_empty());
}

#[tokio::test]
async fn a_stalled_connection_fails_and_keeps_what_arrived() {
    let dir = tempfile::tempdir().unwrap();
    let error = ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(ok(&PAYLOAD[..5], true)))
        .await
        .unwrap_err();
    assert!(matches!(error, OfflineError::Stalled), "{error}");
    assert_eq!(files(dir.path()), [BASE.partial()]);
    assert_eq!(
        fs::read(dir.path().join(BASE.partial())).unwrap(),
        &PAYLOAD[..5]
    );
}

#[tokio::test]
async fn a_cut_download_continues_where_it_stopped() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let (url, asked) = file_server(Server::CutFirstAfter(10));
    let error = manager
        .download_from(BASE, &transfer(url.clone()))
        .await
        .unwrap_err();
    assert!(matches!(error, OfflineError::Download(_)), "{error}");
    assert_eq!(files(dir.path()), [BASE.partial()]);
    manager.download_from(BASE, &transfer(url)).await.unwrap();
    assert_eq!(files(dir.path()), [BASE.file]);
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
    assert_eq!(*asked.lock().unwrap(), ["", "bytes=10-"]);
}

#[tokio::test]
async fn a_resumed_download_shows_what_was_kept_and_a_cancel_keeps_what_arrived() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), &PAYLOAD[..10]).unwrap();
    let url = serve(
        &format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Length: {}\r\n\
             Content-Range: bytes 10-{}/{}\r\nConnection: close\r\n\r\n",
            PAYLOAD.len() - 10,
            PAYLOAD.len() - 1,
            PAYLOAD.len()
        ),
        PAYLOAD[10..15].to_vec(),
        true,
    );
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let running = manager.clone();
    let mut long = transfer(url);
    long.stall = Duration::from_secs(20);
    let download = tokio::spawn(async move { running.download_from(BASE, &long).await });
    let mut shown = 0;
    for _ in 0..50 {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let status = manager
            .list()
            .into_iter()
            .find(|m| m.id == BASE.id)
            .unwrap();
        shown = status.downloaded_bytes;
        if shown == 15 {
            break;
        }
    }
    assert_eq!(shown, 15, "the bytes kept and those received since");
    // The same count read from memory alone, for progress said while it runs; none for a
    // model that is not coming.
    assert_eq!(manager.receiving(BASE.id), Some(15));
    assert_eq!(manager.receiving(VAD.id), None);
    assert_eq!(manager.receiving("no-such-model"), None);
    manager.cancel_download();
    let error = download.await.unwrap().unwrap_err();
    assert!(matches!(error, OfflineError::Cancelled), "{error}");
    assert_eq!(
        fs::read(dir.path().join(BASE.partial())).unwrap(),
        &PAYLOAD[..15]
    );
    // Stopped, the list still shows what was kept, for the next download to continue.
    let status = manager
        .list()
        .into_iter()
        .find(|m| m.id == BASE.id)
        .unwrap();
    assert!(!status.downloading && !status.installed);
    assert_eq!(status.downloaded_bytes, 15);
    assert_eq!(manager.receiving(BASE.id), None);
}

/// Asked for a model, the file it needs first comes before it: the model's row reads as
/// downloading from the start, and a second download is refused at once (#388).
#[tokio::test]
async fn a_model_reads_as_downloading_while_the_file_it_needs_first_comes() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let running = manager.clone();
    let mut first = transfer(ok(&PAYLOAD[..5], true));
    first.stall = Duration::from_secs(20);
    let then = transfer(ok(PAYLOAD, false));
    let download = tokio::spawn(async move {
        running
            .download_all(&[(&VAD, first), (BASE, then)], |_| Ok(u64::MAX))
            .await
    });
    let status = |manager: &ModelManager| {
        manager
            .list()
            .into_iter()
            .find(|m| m.id == BASE.id)
            .unwrap()
    };
    for _ in 0..50 {
        if lock(&manager.state).download.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(status(&manager).downloading);
    let again = manager
        .download_all(&[(BASE, transfer(ok(PAYLOAD, false)))], |_| Ok(u64::MAX))
        .await
        .unwrap_err();
    assert!(matches!(again, OfflineError::Busy), "{again}");
    manager.cancel_download();
    let error = download.await.unwrap().unwrap_err();
    assert!(matches!(error, OfflineError::Cancelled), "{error}");
    assert!(!status(&manager).downloading);
    assert!(lock(&manager.state).wanted.is_none());
}

/// Not downloading, the list shows the part kept, and a paired encoder already whole; a part
/// longer than its file counts for nothing, as the next download drops it.
#[test]
fn a_stopped_download_shows_what_the_next_one_continues_from() {
    let dir = tempfile::tempdir().unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let shown = |manager: &ModelManager| {
        manager
            .list()
            .into_iter()
            .find(|m| m.id == BASE.id)
            .unwrap()
            .downloaded_bytes
    };
    assert_eq!(shown(&manager), 0);
    fs::write(dir.path().join(BASE.partial()), &PAYLOAD[..10]).unwrap();
    assert_eq!(shown(&manager), 10);
    // Lengthened without writing it.
    fs::File::options()
        .write(true)
        .open(dir.path().join(BASE.partial()))
        .unwrap()
        .set_len(BASE.bytes + 1)
        .unwrap();
    assert_eq!(shown(&manager), 0);

    // A vision model whose encoder arrived whole before the download stopped.
    let model = &crate::vision::VISION_MODELS[0];
    let encoder = model.pair.unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &crate::vision::VISION);
    fs::File::create(dir.path().join(encoder.file))
        .unwrap()
        .set_len(encoder.bytes)
        .unwrap();
    fs::write(dir.path().join(model.partial()), &PAYLOAD[..10]).unwrap();
    let status = manager
        .list()
        .into_iter()
        .find(|m| m.id == model.id)
        .unwrap();
    assert_eq!(status.downloaded_bytes, encoder.bytes + 10);
    assert_eq!(status.bytes, encoder.bytes + model.bytes);
}

#[tokio::test]
async fn a_server_that_ignores_ranges_sends_the_file_again_from_the_start() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), &PAYLOAD[..10]).unwrap();
    let (url, asked) = file_server(Server::NoRanges);
    ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(url))
        .await
        .unwrap();
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
    assert_eq!(*asked.lock().unwrap(), ["bytes=10-"]);
}

/// A length the server claims is added to what was kept without wrapping around: refused,
/// and the file downloaded once more from the start.
#[tokio::test]
async fn a_length_near_the_largest_number_does_not_wrap_around() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), &PAYLOAD[..10]).unwrap();
    let (url, asked) = file_server(Server::HugeLengthFirst);
    ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(url))
        .await
        .unwrap();
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
    assert_eq!(*asked.lock().unwrap(), ["bytes=10-", ""]);
}

#[tokio::test]
async fn a_damaged_part_is_dropped_and_the_file_downloaded_once_more() {
    let dir = tempfile::tempdir().unwrap();
    // Wrong bytes: the rest makes a file whose hash fails.
    fs::write(dir.path().join(BASE.partial()), b"0123456789").unwrap();
    let (url, asked) = file_server(Server::Ranges);
    ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(url))
        .await
        .unwrap();
    assert_eq!(files(dir.path()), [BASE.file]);
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
    assert_eq!(*asked.lock().unwrap(), ["bytes=10-", ""]);

    // Longer than the file: dropped before anything is asked.
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), vec![0u8; 100]).unwrap();
    let (url, asked) = file_server(Server::Ranges);
    ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(url))
        .await
        .unwrap();
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
    assert_eq!(*asked.lock().unwrap(), [""]);
}

#[tokio::test]
async fn a_whole_part_is_installed_without_asking_again() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), PAYLOAD).unwrap();
    let (url, asked) = file_server(Server::Ranges);
    ModelManager::new(dir.path().to_owned(), &WHISPER)
        .download_from(BASE, &transfer(url))
        .await
        .unwrap();
    assert_eq!(files(dir.path()), [BASE.file]);
    assert!(asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_full_drive_is_reported_before_anything_is_downloaded() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), &PAYLOAD[..10]).unwrap();
    let (url, asked) = file_server(Server::Ranges);
    let manager = ModelManager::new(dir.path().to_owned(), &WHISPER);
    let error = manager
        .download_all(&[(BASE, transfer(url.clone()))], |_| Ok(1000))
        .await
        .unwrap_err();
    // What is still to come, the part counted, and the reserve.
    let needed = (PAYLOAD.len() - 10) as u64 + RESERVE;
    assert!(
        matches!(error, OfflineError::NoSpace { needed: n, available: 1000 } if n == needed),
        "{error:?}"
    );
    assert_eq!(error.code(), "offline.no_space");
    assert!(asked.lock().unwrap().is_empty());
    assert_eq!(files(dir.path()), [BASE.partial()]);
    // With room, it continues.
    manager
        .download_all(&[(BASE, transfer(url))], |_| Ok(u64::MAX))
        .await
        .unwrap();
    assert_eq!(fs::read(dir.path().join(BASE.file)).unwrap(), PAYLOAD);
}

#[test]
fn parts_of_models_no_longer_listed_are_deleted_and_others_kept() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(BASE.partial()), b"kept").unwrap();
    fs::write(dir.path().join(VAD.partial()), b"kept").unwrap();
    fs::write(dir.path().join("ggml-tiny.bin.part"), b"gone").unwrap();
    fs::write(dir.path().join("notes.txt"), b"not ours").unwrap();
    remove_stale_partials(dir.path(), &WHISPER);
    let mut expected = vec![BASE.partial(), VAD.partial(), "notes.txt".to_owned()];
    expected.sort();
    assert_eq!(files(dir.path()), expected);
}

#[test]
fn a_content_range_is_read() {
    assert_eq!(
        content_range(Some("bytes 100-999/1000")),
        (Some(100), Some(1000))
    );
    assert_eq!(content_range(Some("bytes 100-999/*")), (Some(100), None));
    assert_eq!(content_range(None), (None, None));
    assert_eq!(content_range(Some("items 1-2/3")), (None, None));
}
