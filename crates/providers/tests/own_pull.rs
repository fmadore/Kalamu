//! A model downloaded by Ollama on this computer (#374), against a stand-in Ollama: the request
//! Kalamu sends, the progress told, a failure in Ollama's words, a stop that closes the
//! connection, and a server on the network refused before anything is sent. The streams are
//! written from Ollama's documentation of `/api/pull`; none was recorded.

mod common;

use std::time::Duration;

use common::server_here;
use kalamu_core::StopSignal;
use kalamu_core::pull::{PullEnd, PullProgress, PullStage};
use kalamu_providers::client;
use kalamu_providers::own::{PullError, pull};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn lines(name: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(fixture(name), "application/x-ndjson")
}

#[tokio::test]
async fn ollama_here_is_asked_for_the_model_by_name_and_its_progress_told() {
    let ollama = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/pull"))
        .respond_with(lines("ollama_pull.ndjson"))
        .expect(1)
        .mount(&ollama)
        .await;
    let mut told: Vec<PullProgress> = Vec::new();
    let end = pull(
        &client(),
        &ollama.uri(),
        "gemma3:4b",
        &StopSignal::default(),
        |p| told.push(p),
    )
    .await;
    assert_eq!(end, Ok(PullEnd::Done));
    // The model's name and the stream, nothing else: no key, nothing of the researcher's.
    let sent: Vec<Value> = ollama
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .map(|r| r.body_json::<Value>().unwrap_or_default())
        .collect();
    assert_eq!(sent, [json!({ "model": "gemma3:4b", "stream": true })]);
    assert_eq!(told.last().map(|p| p.stage), Some(PullStage::Done));
    assert_eq!(
        told.last().map(|p| (p.total, p.completed)),
        Some((3_350_272_403, 3_350_272_403))
    );
}

#[tokio::test]
async fn a_failure_is_said_in_ollama_s_words_before_or_during_the_stream() {
    let ollama = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/pull"))
        .respond_with(lines("ollama_pull_error.ndjson"))
        .mount(&ollama)
        .await;
    let err = pull(
        &client(),
        &ollama.uri(),
        "no-such-model",
        &StopSignal::default(),
        |_| {},
    )
    .await
    .err()
    .unwrap_or_else(|| panic!("the download should have failed"));
    assert_eq!(err.code(), "ollama.pull_refused");
    assert_eq!(
        err.words(),
        Some("pull model manifest: file does not exist")
    );

    // An HTTP error before the stream, in the shape of Ollama's errors page.
    let refusing = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/pull"))
        .respond_with(
            ResponseTemplate::new(400).set_body_json(json!({ "error": "invalid model name" })),
        )
        .mount(&refusing)
        .await;
    let err = pull(
        &client(),
        &refusing.uri(),
        "Bad Name",
        &StopSignal::default(),
        |_| {},
    )
    .await
    .err()
    .unwrap_or_else(|| panic!("the download should have failed"));
    assert_eq!(err.words(), Some("invalid model name"));
}

#[tokio::test]
async fn a_server_on_the_network_is_refused_before_anything_is_sent() {
    for address in [
        "http://192.168.1.20:11434",
        "https://gpu.example.edu",
        "not an address",
    ] {
        let err = pull(
            &client(),
            address,
            "gemma3:4b",
            &StopSignal::default(),
            |_| {},
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("the download should have failed"));
        assert_eq!(err.code(), "ollama.pull_not_here", "{address}");
    }
    assert!(matches!(
        pull(&client(), "http://192.168.1.20:11434", "gemma3:4b", &StopSignal::default(), |_| {}).await,
        Err(PullError::NotThisComputer { host }) if host == "192.168.1.20:11434"
    ));
}

#[tokio::test]
async fn nothing_answering_is_said_as_such() {
    let closed = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
        let port = listener
            .local_addr()
            .unwrap_or_else(|e| panic!("{e}"))
            .port();
        drop(listener);
        format!("http://127.0.0.1:{port}")
    };
    let err = pull(
        &client(),
        &closed,
        "gemma3:4b",
        &StopSignal::default(),
        |_| {},
    )
    .await
    .err()
    .unwrap_or_else(|| panic!("the download should have failed"));
    assert_eq!(err.code(), "ollama.pull_nothing_answers");
}

/// A stand-in Ollama that sends the start of a download and then nothing: it says when the start
/// is sent, and whether Kalamu then closed the connection.
async fn half_download(
    head: String,
) -> (
    String,
    tokio::sync::oneshot::Receiver<()>,
    tokio::sync::oneshot::Receiver<bool>,
) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let address = format!(
        "http://{}",
        listener.local_addr().unwrap_or_else(|e| panic!("{e}"))
    );
    let (sent, sent_rx) = tokio::sync::oneshot::channel();
    let (closed, closed_rx) = tokio::sync::oneshot::channel();
    tokio::spawn(async move {
        let Ok((mut socket, _)) = listener.accept().await else {
            return;
        };
        let mut request = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let Ok(n) = socket.read(&mut buf).await else {
                return;
            };
            request.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&request).to_lowercase();
            if let Some(end) = text.find("\r\n\r\n") {
                let length = text
                    .lines()
                    .find_map(|l| l.strip_prefix("content-length:"))
                    .and_then(|v| v.trim().parse::<usize>().ok())
                    .unwrap_or(0);
                if request.len() >= end + 4 + length {
                    break;
                }
            }
            if n == 0 {
                return;
            }
        }
        let chunk = format!("{:x}\r\n{head}\r\n", head.len());
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/x-ndjson\r\ntransfer-encoding: chunked\r\n\r\n{chunk}"
        );
        if socket.write_all(response.as_bytes()).await.is_err() {
            return;
        }
        let _ = sent.send(());
        let ended = tokio::time::timeout(Duration::from_secs(10), socket.read(&mut buf)).await;
        let _ = closed.send(matches!(ended, Ok(Ok(0)) | Ok(Err(_))));
    });
    (address, sent_rx, closed_rx)
}

#[tokio::test]
async fn stop_closes_the_connection_which_ends_ollama_s_download() {
    let head = fixture("ollama_pull.ndjson")
        .lines()
        .take(4)
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    let (address, sent, closed) = half_download(head).await;
    let stop = StopSignal::default();
    let mut told = Vec::new();
    // Stop is pressed once the files are seen coming down, as a researcher would.
    let (seen, mut seen_rx) = tokio::sync::mpsc::unbounded_channel();
    let client = client();
    let asked = pull(&client, &address, "gemma3:4b", &stop, |p| {
        if p.stage == PullStage::Downloading {
            let _ = seen.send(());
        }
        told.push(p);
    });
    let press = async {
        let _ = sent.await;
        let _ = seen_rx.recv().await;
        stop.stop();
    };
    let started = std::time::Instant::now();
    let (end, ()) = tokio::join!(asked, press);
    assert_eq!(end, Ok(PullEnd::Stopped));
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(closed.await.ok(), Some(true), "the connection was closed");
    assert!(told.iter().any(|p| p.stage == PullStage::Downloading));
}
