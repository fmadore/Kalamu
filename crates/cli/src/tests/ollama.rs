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
    let mock = server_here().await;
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
    run_on(shell, action, None, here, home).await
}

async fn run_on(
    shell: &Shell,
    action: Option<OllamaAction>,
    server: Option<&str>,
    here: &str,
    home: &Path,
) -> Result<Code, CliError> {
    let http = kalamu_providers::client();
    ollama::dispatch(
        shell,
        action,
        server,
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

/// Saves a server at `address` as `servers.json` holds it, its box and memory as given.
fn save_server(f: &Folder, address: &str, another_computer: bool, memory_gb: Option<u32>) {
    std::fs::create_dir_all(f.data()).unwrap();
    let servers = kalamu_catalog::OwnServers {
        servers: vec![kalamu_catalog::OwnServer {
            id: ProviderId::new("own-0000abcd"),
            name: "Mac mini".into(),
            address: address.into(),
            dialect: kalamu_core::Dialect::Ollama,
            key: false,
            at_once: 1,
            models: Vec::new(),
            another_computer,
            memory_gb,
        }],
    };
    kalamu_shell::servers::write(&f.data().join("servers.json"), &servers).unwrap();
}

/// A server through an SSH tunnel's end (#502), the stand-in on 127.0.0.1 standing for it: its
/// suggestions chosen for its memory, a model downloaded to its own disk, which nothing here
/// checks.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_on_another_computer_is_offered_models_for_its_memory_and_downloads_one() {
    let f = Folder::new();
    let shell = f.shell();
    let mock = ollama_here().await;
    save_server(&f, &mock.uri(), true, Some(16));
    // `here` is nowhere: the saved server is asked, not Ollama's usual address.
    let nowhere = "http://127.0.0.1:9";
    let home = f.dir.path();
    assert_eq!(
        run_on(&shell, None, Some("mac mini"), nowhere, home)
            .await
            .unwrap(),
        Code::Done
    );
    let pull = Some(OllamaAction::Pull { model: smallest() });
    assert_eq!(
        run_on(&shell, pull, Some("mac mini"), nowhere, home)
            .await
            .unwrap(),
        Code::Done
    );
    assert!(
        mock.received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .any(|r| r.url.path() == "/api/pull")
    );
    // The one rule chooses for the memory saved.
    let saved = kalamu_shell::servers::read(&f.data().join("servers.json"))
        .unwrap()
        .servers;
    let offered = kalamu_shell::ollama::suggestions_for(&saved[0], &[]);
    assert_eq!(offered.memory_gb, Some(16));
    assert!(offered.models.iter().any(|s| s.fits == Some(false)));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_on_the_network_is_refused_a_download_as_before() {
    let f = Folder::new();
    let shell = f.shell();
    save_server(&f, "http://192.168.1.20:11434", true, None);
    let refused = run_on(
        &shell,
        Some(OllamaAction::Pull { model: smallest() }),
        Some("mac mini"),
        "http://127.0.0.1:9",
        f.dir.path(),
    )
    .await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("on the network")),
        "{refused:?}"
    );
}

/// Ollama's own failure when the computer it runs on cannot look up ollama.com, worded for
/// that computer: the server's side for a server on another computer.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_name_lookup_is_said_to_be_on_the_servers_side() {
    let f = Folder::new();
    let shell = f.shell();
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/pull"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            include_str!("../../../providers/tests/fixtures/own/ollama_pull_no_registry.ndjson"),
            "application/x-ndjson",
        ))
        .mount(&mock)
        .await;
    save_server(&f, &mock.uri(), true, None);
    let failed = run_on(
        &shell,
        Some(OllamaAction::Pull { model: smallest() }),
        Some("mac mini"),
        "http://127.0.0.1:9",
        f.dir.path(),
    )
    .await;
    assert!(
        matches!(&failed, Err(CliError::Other(why))
            if why.starts_with("The server could not reach ollama.com: its name lookup failed.")
                && why.contains("no such host")),
        "{failed:?}"
    );
    // Ollama on this computer: this computer's side, never a server's.
    let failed = run(
        &shell,
        Some(OllamaAction::Pull { model: smallest() }),
        &mock.uri(),
        f.dir.path(),
    )
    .await;
    assert!(
        matches!(&failed, Err(CliError::Other(why)) if why.starts_with("This computer could not reach ollama.com")),
        "{failed:?}"
    );
}
