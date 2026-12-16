//! `ollama`: a stand-in for Ollama on 127.0.0.1, never the real one nor ollama.com. Whether it
//! answers, the suggestions it does not have yet, and a suggested model downloaded by it, its
//! progress followed to Ollama's `success`; a model not suggested, or an address that is not
//! this computer, refused before anything is asked.

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;
use crate::ollama::{self, OllamaAction};

/// Ollama's answer to a pull, as its API documentation writes it (the providers' fixture).
const PULLED: &str = include_str!("../../../providers/tests/fixtures/own/ollama_pull.ndjson");

async fn ollama_here() -> MockServer {
    let mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.21" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "models": [] })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/pull"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(PULLED, "application/x-ndjson"))
        .mount(&mock)
        .await;
    mock
}

/// The smallest model Kalamu suggests, so the check of room on the disk asks for least.
fn smallest() -> String {
    kalamu_catalog::ollama_suggested()
        .into_iter()
        .min_by_key(|m| m.download_bytes.unwrap_or(0))
        .unwrap()
        .id
}

async fn run(
    shell: &Shell,
    action: Option<OllamaAction>,
    here: &str,
    home: &Path,
) -> Result<Code, CliError> {
    let http = kalamu_providers::client();
    ollama::dispatch(
        shell,
        action,
        &http,
        here,
        Some(home),
        std::future::pending(),
        OUT,
    )
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn ollama_here_is_said_and_a_suggested_model_is_downloaded_by_it() {
    let f = Folder::new();
    let shell = f.shell();
    let mock = ollama_here().await;
    let home = f.dir.path();
    assert_eq!(
        run(&shell, None, &mock.uri(), home).await.unwrap(),
        Code::Done
    );
    let pull = Some(OllamaAction::Pull { model: smallest() });
    assert_eq!(
        run(&shell, pull, &mock.uri(), home).await.unwrap(),
        Code::Done
    );
    let asked: Vec<serde_json::Value> = mock
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.url.path() == "/api/pull")
        .map(|r| r.body_json().unwrap())
        .collect();
    // Only the model's name is sent.
    assert_eq!(asked, [json!({ "model": smallest(), "stream": true })]);
    // Nothing answering is said, not an error.
    assert_eq!(
        run(&shell, None, "http://127.0.0.1:9", home).await.unwrap(),
        Code::Done
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_not_suggested_or_another_computer_is_refused_before_asking() {
    let f = Folder::new();
    let shell = f.shell();
    let mock = ollama_here().await;
    let home = f.dir.path();
    let refused = run(
        &shell,
        Some(OllamaAction::Pull {
            model: "some-model:70b".into(),
        }),
        &mock.uri(),
        home,
    )
    .await;
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
    let refused = run(
        &shell,
        Some(OllamaAction::Pull { model: smallest() }),
        "http://192.168.1.20:11434",
        home,
    )
    .await;
    assert!(
        matches!(&refused, Err(CliError::Other(why)) if why.contains("only to Ollama on this computer")),
        "{refused:?}"
    );
    assert!(
        mock.received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .all(|r| r.url.path() != "/api/pull"),
        "nothing asked"
    );
}
