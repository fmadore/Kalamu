//! How a model runs on a server of the researcher's own, and how long its answers take (#375):
//! `/api/ps` read after a trial and for the diagnostics file, `keep_alive` sent to a server on
//! this computer alone, and the durations of an answer's last line kept with it. Against a
//! local mock server. `fixtures/own/ollama_ps.json` is written from Ollama's documentation
//! (docs.ollama.com/api/ps), not recorded: no real server has been asked yet.

mod common;

use common::server_here;
use kalamu_core::{
    ApiKey, LanguageChoice, LoadPlace, PieceRef, PreparedInput, ProcessRequest, Provider,
    ProviderId, SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{Dialect, KEEP_ALIVE, ModelConfig, OwnServer, ServerConfig, try_model};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL: &str = "gemma3:12b";

fn config(address: &str, dialect: Dialect) -> ServerConfig {
    ServerConfig {
        id: ProviderId::new("own-1a2b3c4d"),
        name: "Office Mac".into(),
        address: address.into(),
        dialect,
        key: false,
        at_once: 1,
        models: vec![ModelConfig {
            id: MODEL.into(),
            context: 16_384,
        }],
        another_computer: false,
    }
}

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

/// A streamed answer of one line, its last line with the durations Ollama gives, in
/// nanoseconds.
fn says(content: &str) -> ResponseTemplate {
    let line = json!({
        "model": MODEL,
        "message": { "role": "assistant", "content": content },
        "done": false,
    });
    let last = json!({
        "model": MODEL,
        "message": { "role": "assistant", "content": "" },
        "done": true, "done_reason": "stop",
        "prompt_eval_count": 812, "eval_count": 21,
        "total_duration": 14_191_566_416u64, "load_duration": 9_002_154_458u64,
        "prompt_eval_duration": 383_809_000, "eval_duration": 4_799_921_000u64,
    });
    ResponseTemplate::new(200).set_body_raw(format!("{line}\n{last}\n"), "application/x-ndjson")
}

async fn bodies(server: &MockServer) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.url.path() == "/api/chat")
        .map(|r| r.body_json::<Value>().unwrap_or_default())
        .collect()
}

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG fake".to_vec().into(),
        file_name: "lettre-p1.png".into(),
    }
}

#[tokio::test]
async fn a_job_s_request_to_this_computer_keeps_the_model_loaded_and_records_its_durations() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Bamako"))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri(), Dialect::Ollama));
    let (input, options, tuning, stop) = (
        page(),
        SetupOptions::default(),
        Tuning::default(),
        StopSignal::default(),
    );
    let request = || ProcessRequest {
        questions: None,
        task: Task::TextExtraction,
        model: MODEL,
        prompt: "",
        user_prompt: "Transcribe this page.",
        input: &input,
        languages: &LanguageChoice::Auto,
        options: &options,
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    let recorded = ollama.sent_settings(&request(), false);
    let out = ollama
        .process(&ApiKey::new(""), request())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let body = bodies(&mock).await.pop().unwrap_or_default();
    assert_eq!(body["keep_alive"], json!(KEEP_ALIVE), "{body}");
    assert!(
        recorded
            .iter()
            .any(|s| s.name == "keep_alive" && s.value == KEEP_ALIVE),
        "provenance records what was sent: {recorded:?}"
    );
    let timing = out.timing.unwrap_or_else(|| panic!("no durations kept"));
    assert_eq!(
        (
            timing.total_ms,
            timing.load_ms,
            timing.reading_ms,
            timing.writing_ms
        ),
        (14_191, 9_002, 383, 4_799)
    );
    assert!(timing.loaded_first());
    assert_eq!(timing.answer_ms(), 5_189);
}

#[test]
fn a_server_on_the_network_keeps_its_own_setting() {
    let tuning = Tuning::default();
    for (address, kept) in [
        ("http://localhost:11434", true),
        ("http://127.0.0.1:11434", true),
        ("http://192.168.1.20:11434", false),
        ("https://gpu.example.org", false),
    ] {
        let ollama = OwnServer::new(client(), config(address, Dialect::Ollama));
        let settings = ollama.request_settings(Task::TextExtraction, MODEL, &tuning);
        assert_eq!(
            settings.iter().any(|s| s.name == "keep_alive"),
            kept,
            "{address}"
        );
    }
    // A server through a tunnel said to lead to another computer may be shared: it keeps its
    // own setting too (#502).
    let tunnel = OwnServer::new(
        client(),
        ServerConfig {
            another_computer: true,
            ..config("http://localhost:11435", Dialect::Ollama)
        },
    );
    assert!(
        !tunnel
            .request_settings(Task::TextExtraction, MODEL, &tuning)
            .iter()
            .any(|s| s.name == "keep_alive")
    );
    // An OpenAI-style server is never sent it: it is Ollama's word.
    let other = OwnServer::new(
        client(),
        config("http://localhost:8000/v1", Dialect::OpenAi),
    );
    assert!(
        !other
            .request_settings(Task::TextExtraction, MODEL, &tuning)
            .iter()
            .any(|s| s.name == "keep_alive")
    );
}

#[tokio::test]
async fn what_the_server_holds_in_memory_is_asked_after_a_trial_which_keeps_nothing_loaded() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("4729 Bamako 1957"))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/ps"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_ps.json")))
        .mount(&mock)
        .await;
    let server = config(&mock.uri(), Dialect::Ollama);
    let result = try_model(&client(), &server, MODEL, Some(true), None, None, None).await;
    assert_eq!(result.answers, Ok(()));
    let load = result.load.unwrap_or_else(|| panic!("no load said"));
    assert_eq!(load.model, MODEL);
    assert_eq!(load.place, LoadPlace::Partly);
    assert_eq!(load.context, Some(16_384));
    let sent = bodies(&mock).await;
    assert!(!sent.is_empty());
    assert!(
        sent.iter().all(|b| b.get("keep_alive").is_none()),
        "a trial leaves the model to the server's own time: {sent:?}"
    );
}

#[tokio::test]
async fn a_server_that_does_not_say_says_nothing_and_the_provider_answers_for_it() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/ps"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_ps.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_version.json")))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri(), Dialect::Ollama));
    let key = ApiKey::new("");
    let loaded = ollama.loaded(&key).await.unwrap_or_default();
    assert_eq!(loaded.len(), 2);
    assert!(ollama.changing_model_is_costly());
    let state = ollama.state(&key).await;
    assert_eq!(state.version.as_deref(), Some("0.40.21"));
    assert_eq!(state.loaded, loaded);
    assert_eq!(
        ollama.load_of(&key, "gemma3:4b").await.map(|l| l.place),
        Some(LoadPlace::Graphics)
    );
    assert_eq!(ollama.load_of(&key, "qwen3:4b").await, None);

    // An OpenAI-style server says nothing, and asks nothing.
    let other = OwnServer::new(client(), config(&mock.uri(), Dialect::OpenAi));
    assert_eq!(other.loaded(&key).await, None);
    assert_eq!(other.state(&key).await.version, None);

    // A server that does not answer: nothing said, nothing failed.
    let gone = OwnServer::new(client(), config("http://127.0.0.1:9", Dialect::Ollama));
    assert_eq!(gone.loaded(&key).await, None);
}
