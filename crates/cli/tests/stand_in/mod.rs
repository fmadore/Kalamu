//! A stand-in for Ollama on 127.0.0.1, for the tests that run the built program.

use std::time::{Duration, Instant};

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate};

/// The model it has, which reads pictures.
pub const READER: &str = "glm-ocr:latest";

/// Whether `done` came within a time no test should need.
pub fn soon(done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > Duration::from_secs(60) {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

/// What the trial's picture holds, as Ollama streams an answer.
pub fn says() -> ResponseTemplate {
    let line = json!({
        "model": READER, "done": false,
        "message": { "role": "assistant", "content": "4729\nKALAMU" },
    });
    let last = json!({
        "model": READER, "done": true, "done_reason": "stop",
        "message": { "role": "assistant", "content": "" },
        "prompt_eval_count": 40, "eval_count": 5,
    });
    ResponseTemplate::new(200).set_body_raw(format!("{line}\n{last}\n"), "application/x-ndjson")
}

async fn answers(mock: &MockServer, verb: &str, at: &str, body: serde_json::Value) {
    Mock::given(method(verb))
        .and(path(at))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(mock)
        .await;
}

/// Ollama with one model that reads pictures, its questions answered by `chat`.
pub async fn ollama(chat: impl Respond + 'static) -> MockServer {
    let mock = MockServer::start().await;
    answers(
        &mock,
        "GET",
        "/api/version",
        json!({ "version": "0.40.21" }),
    )
    .await;
    let model = json!({
        "name": READER, "model": READER, "size": 2_200_000_000_u64,
        "digest": "68ceab7e468a31c988b44d5a4984a0e21f58c4f7158c6ce29c1804babac38df7",
        "details": { "family": "glm", "parameter_size": "1.1B", "quantization_level": "Q8_0" },
        "capabilities": ["completion", "vision"],
    });
    answers(&mock, "GET", "/api/tags", json!({ "models": [model] })).await;
    let shown = json!({
        "capabilities": ["completion", "vision"],
        "model_info": { "general.architecture": "glm", "glm.context_length": 16_384 },
    });
    answers(&mock, "POST", "/api/show", shown).await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(chat)
        .mount(&mock)
        .await;
    mock
}
