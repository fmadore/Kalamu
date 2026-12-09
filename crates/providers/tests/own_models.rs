//! What a server of the researcher's own says of each model shaping what it is sent: `think`
//! only where the server says the model thinks and takes it, and a model that reads only pages
//! passing its trial on the picture. Against a local mock server; the streamed answers are of
//! the shape `own.rs` describes.

use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, ProviderId,
    SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{Dialect, ModelConfig, OwnServer, ServerConfig, try_model};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const MODEL: &str = "glm-ocr:latest";

fn config(address: &str) -> ServerConfig {
    ServerConfig {
        id: ProviderId::new("own-1a2b3c4d"),
        name: "Office Mac".into(),
        address: address.into(),
        dialect: Dialect::Ollama,
        key: false,
        at_once: 1,
        models: vec![ModelConfig {
            id: MODEL.into(),
            context: 16_384,
        }],
    }
}

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG fake".to_vec(),
        file_name: "lettre-p1.png".into(),
    }
}

/// A streamed answer of one line of content, as Ollama sends one.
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
        "prompt_eval_count": 40, "eval_count": 5,
    });
    ResponseTemplate::new(200).set_body_raw(format!("{line}\n{last}\n"), "application/x-ndjson")
}

async fn bodies(server: &MockServer) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .map(|r| r.body_json::<Value>().unwrap_or_default())
        .collect()
}

fn sends_picture(request: &Request) -> bool {
    String::from_utf8_lossy(&request.body).contains("\"images\"")
}

#[tokio::test]
async fn think_false_is_sent_and_recorded_only_where_the_catalogue_says_so() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Bamako"))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let input = page();
    let options = SetupOptions::default();
    let stop = StopSignal::default();
    for (think, sent) in [(Some(false), Some(json!(false))), (None, None)] {
        let tuning = Tuning {
            think,
            ..Tuning::default()
        };
        let request = || ProcessRequest {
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
        ollama
            .process(&ApiKey::new(""), request())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let body = bodies(&mock).await.pop().unwrap_or_default();
        assert_eq!(body.get("think").cloned(), sent, "{think:?}");
        assert_eq!(
            recorded
                .iter()
                .find(|s| s.name == "think")
                .map(|s| s.value.clone()),
            sent.map(|v| v.to_string()),
            "provenance records what was sent"
        );
    }
}

#[tokio::test]
async fn a_model_that_reads_only_pages_passes_its_trial_on_the_picture() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_picture)
        .respond_with(says("4729\nKALAMU"))
        .mount(&mock)
        .await;
    // The text question: nothing written.
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(|r: &Request| !sends_picture(r))
        .respond_with(says(""))
        .mount(&mock)
        .await;
    let server = config(&mock.uri());
    let model = ModelConfig {
        id: MODEL.into(),
        context: 16_384,
    };
    let result = try_model(&client(), &server, &model, Some(true), None, None).await;
    assert_eq!(result.answers, Ok(()));
    assert!(result.reads_pages, "{result:?}");
    assert!(!result.fills_forms, "the form, a text, is not tried");
    assert!(
        result
            .note
            .as_deref()
            .is_some_and(|n| n.contains("read the picture"))
    );
    assert_eq!(bodies(&mock).await.len(), 2, "the question and the picture");

    // A server that does not say the model reads pictures: the trial ends at the question.
    let quiet = try_model(&client(), &server, &model, None, None, None).await;
    assert!(quiet.answers.is_err());
    assert!(!quiet.reads_pages);
    assert_eq!(bodies(&mock).await.len(), 3);
}

#[tokio::test]
async fn the_trial_sends_think_as_the_model_s_requests_will() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Kalamu"))
        .mount(&mock)
        .await;
    let server = config(&mock.uri());
    let model = ModelConfig {
        id: MODEL.into(),
        context: 16_384,
    };
    try_model(&client(), &server, &model, Some(false), Some(false), None).await;
    let sent = bodies(&mock).await;
    assert!(!sent.is_empty());
    assert!(sent.iter().all(|b| b["think"] == json!(false)), "{sent:?}");
}
