//! A server of the researcher's own against a local mock server: Ollama at its own address and
//! an OpenAI-style server, their discovery, and the trial of a model.
//!
//! Ollama's `ollama_version`, `ollama_tags`, `ollama_show*`, `ollama_overflow` and
//! `ollama_unopened_thinking` in `fixtures/own/` were recorded from Ollama 0.40.21 on
//! 9 December 2026 (the licence's text, the reasoning and the blobs' folder cut short). The
//! other answers are written from the servers' documentation (Ollama's docs.ollama.com/api/chat;
//! OpenAI's Chat Completions and models list; vLLM's and llama.cpp's additions to the list), not
//! captured. Replace them with recorded answers once a real server has been tried.
//!
//! Ollama's answers are streamed. The `ollama_stream_*.ndjson` streams are written in the shape
//! Ollama's documentation gives for `"stream": true`, one token or so a line, their content taken
//! from the unstreamed answers beside them; the loop (`ollama_stream_loop`) is the one the first
//! run by hand met (#411), shortened. None was captured from a real server yet.

mod common;

use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use common::server_here;
use kalamu_core::{
    AnalysisSchema, ApiKey, CutReason, Field, FieldKind, FieldValue, LanguageChoice, PieceRef,
    PreparedInput, ProcessRequest, Provider, ProviderError, ProviderId, Reach, ServerRecord,
    SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{
    AddressError, Dialect, DiscoverError, ModelConfig, OwnServer, Patience, ServerConfig,
    TRIAL_CONTEXT, TrialResult, checked_address, discover, host_of, on_this_computer, providers,
    try_model,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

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

fn server(address: &str, dialect: Dialect) -> OwnServer {
    OwnServer::new(client(), config(address, dialect))
}

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG fake".to_vec().into(),
        file_name: "lettre-p1.png".into(),
    }
}

fn document() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: "Réunion à la mosquée de Bamako, 3 mai 1957."
            .as_bytes()
            .to_vec()
            .into(),
        file_name: "rapport.txt".into(),
    }
}

static FIELDS: std::sync::LazyLock<AnalysisSchema> = std::sync::LazyLock::new(|| {
    let mut schema = AnalysisSchema {
        fields: vec![
            Field {
                key: String::new(),
                label: "Summary".into(),
                instructions: String::new(),
                kind: FieldKind::Text,
                reason: false,
                no_dictionary: false,
                part: None,
            },
            Field {
                key: String::new(),
                label: "Keywords".into(),
                instructions: String::new(),
                kind: FieldKind::List { max: None },
                reason: false,
                no_dictionary: false,
                part: None,
            },
        ],
    };
    schema.assign_keys();
    schema
});

static TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::default);
static OPTIONS: std::sync::LazyLock<SetupOptions> = std::sync::LazyLock::new(SetupOptions::default);
static NEVER: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);

fn request<'a>(task: Task, input: &'a PreparedInput, stop: &'a StopSignal) -> ProcessRequest<'a> {
    ProcessRequest {
        questions: None,
        task,
        model: MODEL,
        prompt: "Transcribe diplomatically.",
        user_prompt: "Transcribe this page.",
        input,
        languages: &LanguageChoice::Auto,
        options: &OPTIONS,
        tuning: &TUNING,
        analysis: (task == Task::Analysis).then(|| &*FIELDS),
        stop,
    }
}

fn no_key() -> ApiKey {
    ApiKey::new("")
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

fn ok(body: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

fn stream_fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_default()
}

/// Ollama's streamed answer, as it sends one: JSON lines.
fn lines(stream: String) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(stream, "application/x-ndjson")
}

fn streamed(name: &str) -> ResponseTemplate {
    lines(stream_fixture(name))
}

// Ollama ------------------------------------------------------------------------------------

#[tokio::test]
async fn ollama_reads_a_page_asking_for_no_cut() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(body_partial_json(json!({
            "model": MODEL,
            "stream": true,
            "truncate": false,
            "shift": false,
            "options": { "num_ctx": 16384, "num_predict": 4096 },
        })))
        .respond_with(streamed("ollama_stream_page.ndjson"))
        .expect(1)
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);
    let input = page();
    let out = ollama
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,");
    assert!(!out.text.contains("transcribe it"), "thinking kept out");
    assert!(!out.truncated);
    assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (812, 21));
    assert_eq!(out.model_version, None);

    let body = &bodies(&mock).await[0];
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][1]["content"], "Transcribe this page.");
    assert_eq!(body["messages"][1]["images"][0], "iVBORyBmYWtl");
    assert!(body.get("format").is_none(), "no schema for a page");
    // A model the catalogue says nothing of thinking for is sent no `think`.
    assert!(body.get("think").is_none());
    // No key saved: no Authorization header.
    let received = mock.received_requests().await.unwrap_or_default();
    assert!(received[0].headers.get("authorization").is_none());

    // What the record says is what was sent.
    let settings = ollama.sent_settings(&request(Task::TextExtraction, &input, &NEVER), false);
    for setting in settings {
        let at = format!("/{}", setting.name.replace('.', "/"));
        // The temperature left to the server and the seed are recorded as not sent (#372).
        if setting.value.starts_with("not sent") {
            assert!(body.pointer(&at).is_none(), "{at} sent");
            assert!(body.pointer("/options/temperature").is_none());
            continue;
        }
        let sent = body.pointer(&at).unwrap_or_else(|| panic!("{at} not sent"));
        // A word (`keep_alive`'s `15m`) is recorded as written, a number or a flag as JSON.
        let sent = sent
            .as_str()
            .map_or_else(|| sent.to_string(), str::to_string);
        assert_eq!(sent, setting.value, "{at}");
    }
}

#[tokio::test]
async fn ollama_fills_an_analysis_through_its_schema() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(body_partial_json(json!({ "format": { "type": "object" } })))
        .respond_with(streamed("ollama_stream_analysis.ndjson"))
        .expect(1)
        .mount(&mock)
        .await;
    let input = document();
    let out = server(&mock.uri(), Dialect::Ollama)
        .process(&no_key(), request(Task::Analysis, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.fields.len(), 2);
    assert_eq!(
        out.fields[0].value,
        FieldValue::Text("Réunion de 200 fidèles à Bamako.".into())
    );
    let body = &bodies(&mock).await[0];
    let user = body["messages"][1]["content"].as_str().unwrap_or_default();
    assert!(
        user.starts_with("<document name=\"rapport.txt\">"),
        "{user}"
    );
    assert!(user.ends_with("Transcribe this page."), "{user}");
    assert!(body["messages"][1].get("images").is_none());
}

#[tokio::test]
async fn ollama_marks_an_answer_cut_at_its_length() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_length.ndjson"))
        .mount(&mock)
        .await;
    let input = page();
    let out = server(&mock.uri(), Dialect::Ollama)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.truncated);
    assert_eq!(out.cut_reason, CutReason::Limit);
}

#[tokio::test]
async fn ollama_refusing_a_text_too_long_is_said_plainly_and_not_retried() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(ResponseTemplate::new(400).set_body_json(fixture("ollama_overflow.json")))
        .mount(&mock)
        .await;
    let input = document();
    let err = server(&mock.uri(), Dialect::Ollama)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err()
        .unwrap_or_else(|| panic!("refused"));
    let ProviderError::InvalidRequest(message) = &err else {
        panic!("{err:?}");
    };
    assert!(
        message.contains("longer than gemma3:12b reads on Office Mac"),
        "{message}"
    );
    assert!(message.contains("Reads up to"), "{message}");
    assert!(
        message.contains("currently available to the model"),
        "Ollama's own words kept: {message}"
    );
    assert!(!err.is_retryable() && !err.is_fatal_for_job());
}

#[tokio::test]
async fn ollama_reasoning_written_without_an_opening_tag_is_kept_out_of_the_answer() {
    // qwen3:4b under `think: false`, as recorded: the reasoning in the content with no
    // `<think>`, ended by a lone `</think>`, then the answer. Recorded unstreamed, it is sent
    // whole, as a proxy that holds the stream back would: read as one line.
    let recorded = fixture("ollama_unopened_thinking.json");
    let content = recorded["message"]["content"].as_str().unwrap_or_default();
    assert!(!content.contains("<think>") && content.contains("</think>"));
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(|r: &Request| !sends_form(r))
        .respond_with(ok(recorded.clone()))
        .mount(&mock)
        .await;
    // The same shape before a form's answer.
    let mut form = recorded.clone();
    let reasoning = content.split("</think>").next().unwrap_or_default();
    form["message"]["content"] = json!(format!(
        "{reasoning}</think>\n\n{{\"summary\":\"Réunion à Bamako.\",\"keywords\":[\"Bamako\"]}}"
    ));
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_form)
        .respond_with(ok(form))
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);

    let input = document();
    let out = ollama
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Hello how are you today");
    assert_eq!(
        (out.usage.input_tokens, out.usage.output_tokens),
        (16, 4214)
    );

    let out = ollama
        .process(&no_key(), request(Task::Analysis, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        out.fields[0].value,
        FieldValue::Text("Réunion à Bamako.".into())
    );
}

#[tokio::test]
async fn ollama_a_picture_s_marker_echoed_at_the_edges_is_left_out_and_one_inside_kept() {
    // A model that echoes the marker its picture was given under, before and after the page.
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_marker.ndjson"))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    // A page whose own text names the marker keeps it where it stands.
    let inside = "Le texte cite <image> au milieu.";
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says(&format!("<start_of_image>{inside}")))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    // An answer of markers alone is no answer.
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("<start_of_image>\n<end_of_image>"))
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);
    let input = page();
    let key = no_key();
    let read = || ollama.process(&key, request(Task::TextExtraction, &input, &NEVER));

    let out = read().await.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,");
    let out = read().await.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, inside);
    let empty = read().await;
    assert!(
        matches!(&empty, Err(ProviderError::Unusable { reason, usage })
            if reason.contains("returned no text") && usage.input_tokens == 40),
        "{empty:?}"
    );
}

#[tokio::test]
async fn a_model_gone_from_the_server_and_a_server_that_does_not_answer_are_named() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(json!({"error": "model 'gemma3:12b' not found"})),
        )
        .mount(&mock)
        .await;
    let input = page();
    let err = server(&mock.uri(), Dialect::Ollama)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err();
    assert!(
        matches!(&err, Some(ProviderError::InvalidRequest(m)) if m.contains("no longer on Office Mac")),
        "{err:?}"
    );

    let closed = closed_address();
    let err = server(&closed, Dialect::Ollama)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err();
    let Some(ProviderError::Unreachable(message)) = &err else {
        panic!("{err:?}");
    };
    assert!(
        message.starts_with("Office Mac did not answer at 127.0.0.1:"),
        "{message}"
    );
    assert!(!message.contains("internet"), "{message}");
}

#[tokio::test]
async fn a_saved_key_is_sent_to_a_server_behind_a_proxy() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(header("authorization", "Bearer proxy-key"))
        .respond_with(streamed("ollama_stream_page.ndjson"))
        .expect(1)
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(
        client(),
        ServerConfig {
            key: true,
            ..config(&mock.uri(), Dialect::Ollama)
        },
    );
    assert!(ollama.needs_key());
    let input = page();
    ollama
        .process(
            &ApiKey::new("proxy-key"),
            request(Task::TextExtraction, &input, &NEVER),
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
}

#[tokio::test]
async fn an_error_in_the_middle_of_an_answer_is_the_failure_it_names() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_error.ndjson"))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);
    let input = page();
    // The model's runner stopped: passing, tried again, in the server's words.
    let err = ollama
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err();
    let Some(ProviderError::Transient(message)) = &err else {
        panic!("{err:?}");
    };
    assert!(
        message.starts_with("Office Mac stopped in the middle of its answer: model runner"),
        "{message}"
    );

    // A lack of memory, or a text longer than the model reads, said mid-answer as Ollama
    // says them before one: in plain words, not tried again.
    for (words, said) in [
        (
            "llama runner process has terminated: cudaMalloc failed: out of memory",
            "has not the memory to run gemma3:12b",
        ),
        (
            "the prompt is longer than the context length currently available to the model",
            "longer than gemma3:12b reads on Office Mac",
        ),
    ] {
        let mock = server_here().await;
        let head = stream_fixture("ollama_stream_page.ndjson")
            .lines()
            .take(3)
            .map(|l| format!("{l}\n"))
            .collect::<String>();
        Mock::given(method("POST"))
            .and(path("/api/chat"))
            .respond_with(lines(format!("{head}{}\n", json!({ "error": words }))))
            .mount(&mock)
            .await;
        let err = server(&mock.uri(), Dialect::Ollama)
            .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
            .await
            .err();
        assert!(
            matches!(&err, Some(ProviderError::InvalidRequest(m)) if m.contains(said)),
            "{err:?}"
        );
        assert!(err.is_some_and(|e| !e.is_retryable()));
    }
}

#[tokio::test]
async fn an_answer_that_repeats_itself_is_stopped_and_kept_as_nothing() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_loop.ndjson"))
        .mount(&mock)
        .await;
    let input = page();
    let err = server(&mock.uri(), Dialect::Ollama)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err()
        .unwrap_or_else(|| panic!("a loop kept as an answer"));
    let ProviderError::CutOff { usage, reason } = &err else {
        panic!("{err:?}");
    };
    assert_eq!(*reason, CutReason::Repetition);
    assert!(usage.output_tokens > 1_000, "{usage:?}");
    assert_eq!(err.code(), "provider.cut_off_repetition");
    let words = err.to_string();
    assert!(words.contains("same words over and over"), "{words}");
    assert!(
        words.contains("another model") && words.contains("crop"),
        "{words}"
    );
    // Not asked again at once, which would likely loop again; the researcher retries it.
    assert!(!err.is_retryable() && !err.is_fatal_for_job());
}

/// A stand-in Ollama that sends the head of an answer and then nothing: it says when the head
/// is sent, and whether Kalamu then closed the connection.
async fn half_answer(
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
        // The request, headers and body, read whole.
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
        // Nothing more is sent: the connection ends only when Kalamu closes it.
        let ended = tokio::time::timeout(Duration::from_secs(10), socket.read(&mut buf)).await;
        let _ = closed.send(matches!(ended, Ok(Ok(0)) | Ok(Err(_))));
    });
    (address, sent_rx, closed_rx)
}

#[tokio::test]
async fn a_stop_between_two_lines_closes_the_connection_and_leaves_the_page_to_resume() {
    let head = stream_fixture("ollama_stream_page.ndjson")
        .lines()
        .take(8)
        .map(|l| format!("{l}\n"))
        .collect::<String>();
    let (address, sent, closed) = half_answer(head).await;
    let ollama = server(&address, Dialect::Ollama);
    let input = page();
    let stop = StopSignal::default();
    let key = no_key();
    let asked = ollama.process(&key, request(Task::TextExtraction, &input, &stop));
    let pause = async {
        let _ = sent.await;
        stop.stop();
    };
    let started = Instant::now();
    let (answer, ()) = tokio::join!(asked, pause);
    // Stopped, as any interrupted piece: done again when the job resumes, nothing kept.
    assert_eq!(answer.err(), Some(ProviderError::Interrupted));
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(closed.await.ok(), Some(true), "the connection was closed");
}

#[tokio::test]
async fn a_server_on_this_computer_is_never_asked_through_a_proxy() {
    // A proxy, as the system's settings may name one, and the server.
    let proxy = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_page.ndjson"))
        .mount(&proxy)
        .await;
    let ollama = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(streamed("ollama_stream_page.ndjson"))
        .mount(&ollama)
        .await;
    let through_proxy = reqwest::Client::builder()
        .proxy(reqwest::Proxy::all(proxy.uri()).unwrap_or_else(|e| panic!("{e}")))
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let input = page();

    // On this computer: straight to the server, the proxy never asked.
    let local = OwnServer::new(
        through_proxy.clone(),
        config(&ollama.uri(), Dialect::Ollama),
    );
    assert_eq!(local.reach(), Reach::ThisComputer);
    local
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bodies(&ollama).await.len(), 1);
    assert!(bodies(&proxy).await.is_empty(), "the proxy was asked");

    // On the network: through the proxy, as the system's settings say.
    let network = OwnServer::new(
        through_proxy,
        config("http://192.0.2.10:11434", Dialect::Ollama),
    );
    assert_eq!(network.reach(), Reach::Network);
    network
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bodies(&proxy).await.len(), 1);
}

// OpenAI-style ------------------------------------------------------------------------------

#[tokio::test]
async fn an_openai_style_server_reads_a_page_with_only_portable_fields() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(body_partial_json(
            json!({ "model": MODEL, "max_tokens": 4096, "stream": false }),
        ))
        .respond_with(ok(fixture("chat_page.json")))
        .expect(1)
        .mount(&mock)
        .await;
    let chat = server(&format!("{}/v1", mock.uri()), Dialect::OpenAi);
    let input = page();
    let out = chat
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, le 3 mai 1957\n\nMonsieur le Gouverneur,");
    assert_eq!(
        (out.usage.input_tokens, out.usage.output_tokens),
        (1210, 21)
    );

    let body = &bodies(&mock).await[0];
    let image = &body["messages"][1]["content"][0];
    assert_eq!(image["type"], "image_url");
    assert_eq!(
        image["image_url"]["url"],
        "data:image/png;base64,iVBORyBmYWtl"
    );
    for absent in [
        "max_completion_tokens",
        "reasoning_effort",
        "response_format",
        "plugins",
    ] {
        assert!(body.get(absent).is_none(), "{absent} sent");
    }
    let settings = chat.sent_settings(&request(Task::TextExtraction, &input, &NEVER), false);
    let names: Vec<&str> = settings.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["max_tokens", "temperature", "seed"]);
    assert!(
        settings[1..]
            .iter()
            .all(|s| s.value.starts_with("not sent"))
    );
    assert!(body.get("temperature").is_none() && body.get("seed").is_none());
    assert_eq!(body["max_tokens"].to_string(), settings[0].value);
}

#[tokio::test]
async fn an_openai_style_server_fills_an_analysis_through_a_strict_schema() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(body_partial_json(json!({
            "response_format": { "type": "json_schema", "json_schema": { "strict": true } },
        })))
        .respond_with(ok(fixture("chat_analysis.json")))
        .expect(1)
        .mount(&mock)
        .await;
    let input = document();
    let out = server(&mock.uri(), Dialect::OpenAi)
        .process(&no_key(), request(Task::Analysis, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        out.fields[1].value,
        FieldValue::List(vec!["Bamako".into(), "mosquée".into()])
    );
}

#[tokio::test]
async fn an_openai_style_answer_cut_at_its_length_is_marked() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ok(fixture("chat_length.json")))
        .mount(&mock)
        .await;
    let input = page();
    let out = server(&mock.uri(), Dialect::OpenAi)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.truncated);
    assert_eq!(out.cut_reason, CutReason::Limit);
}

#[tokio::test]
async fn an_openai_style_answer_loses_a_picture_s_marker_at_its_edges_only() {
    let answer = |content: &str| {
        let mut body = fixture("chat_page.json");
        body["choices"][0]["message"]["content"] = json!(content);
        ok(body)
    };
    let mock = server_here().await;
    for content in [
        "<|image|>\nBamako, le 3 mai 1957",
        "Bamako, le 3 mai 1957\n<end_of_image>",
        "Bamako, <image> le 3 mai 1957",
        "<image>",
    ] {
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(answer(content))
            .up_to_n_times(1)
            .mount(&mock)
            .await;
    }
    let input = page();
    let chat = server(&mock.uri(), Dialect::OpenAi);
    let mut texts = Vec::new();
    for _ in 0..3 {
        let out = chat
            .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        texts.push(out.text);
    }
    assert_eq!(
        texts,
        [
            "Bamako, le 3 mai 1957",
            "Bamako, le 3 mai 1957",
            "Bamako, <image> le 3 mai 1957",
        ]
    );
    let empty = chat
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await;
    assert!(
        matches!(&empty, Err(ProviderError::Unusable { usage, .. }) if usage.input_tokens == 1210),
        "{empty:?}"
    );
}

#[tokio::test]
async fn an_openai_style_server_refusing_a_text_too_long_is_said_plainly() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(400).set_body_json(fixture("vllm_overflow.json")))
        .mount(&mock)
        .await;
    let input = document();
    let err = server(&mock.uri(), Dialect::OpenAi)
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err();
    assert!(
        matches!(&err, Some(ProviderError::InvalidRequest(m)) if m.contains("reads on Office Mac")),
        "{err:?}"
    );
}

#[tokio::test]
async fn a_text_read_in_part_is_refused_and_one_without_usage_is_taken_on_its_word() {
    let mock = server_here().await;
    let input = PreparedInput {
        bytes: "Bamako. ".repeat(500).into_bytes().into(),
        ..document()
    };
    // 4,000 characters and more, read as 100 tokens.
    let mut part = fixture("chat_page.json");
    part["usage"]["prompt_tokens"] = json!(100);
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ok(part))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    let chat = server(&mock.uri(), Dialect::OpenAi);
    let err = chat
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .err();
    let Some(ProviderError::Unusable { reason, usage }) = &err else {
        panic!("{err:?}");
    };
    assert!(
        reason.contains("Office Mac read only part of the text"),
        "{reason}"
    );
    assert_eq!((usage.input_tokens, usage.output_tokens), (100, 21));

    let mut silent = fixture("chat_page.json");
    silent
        .as_object_mut()
        .map(|o| o.remove("usage"))
        .unwrap_or_default();
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ok(silent))
        .mount(&mock)
        .await;
    chat.process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
}

#[tokio::test]
async fn openrouter_alone_is_told_not_to_compress() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/chat/completions"))
        .respond_with(ok(fixture("chat_page.json")))
        .mount(&mock)
        .await;
    let addr: SocketAddr = mock.address().to_owned();
    // openrouter.ai, reached at the mock server.
    let resolving = reqwest::Client::builder()
        .no_proxy()
        .resolve("openrouter.ai", addr)
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    let input = page();
    let openrouter = OwnServer::new(
        resolving,
        config(
            &format!("http://openrouter.ai:{}/api/v1", addr.port()),
            Dialect::OpenAi,
        ),
    );
    openrouter
        .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let body = &bodies(&mock).await[0];
    assert_eq!(
        body["plugins"],
        json!([{ "id": "context-compression", "enabled": false }])
    );
    assert_eq!(openrouter.reach(), Reach::Network);
}

// Both --------------------------------------------------------------------------------------

/// Answers after a delay, noting when each request reached the server: requests sent one at a
/// time reach it at least the delay apart, however slow the machine running the test.
struct Noted {
    answer: ResponseTemplate,
    received: Arc<Mutex<Vec<Instant>>>,
}

impl Respond for Noted {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.received
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .push(Instant::now());
        self.answer.clone()
    }
}

#[tokio::test]
async fn requests_wait_for_the_server_s_turn() {
    let mock = server_here().await;
    let delay = Duration::from_millis(400);
    let received = Arc::new(Mutex::new(Vec::new()));
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(Noted {
            answer: streamed("ollama_stream_page.ndjson").set_delay(delay),
            received: received.clone(),
        })
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);
    let input = page();
    let key = no_key();
    let (a, b) = tokio::join!(
        ollama.process(&key, request(Task::TextExtraction, &input, &NEVER)),
        ollama.process(&key, request(Task::TextExtraction, &input, &NEVER)),
    );
    assert!(a.is_ok() && b.is_ok());
    let times = received.lock().unwrap_or_else(|p| p.into_inner()).clone();
    assert_eq!(times.len(), 2);
    // The second was sent only once the first was answered, never beside it.
    assert!(
        times[1].duration_since(times[0]) >= delay,
        "one at a time: {:?} apart",
        times[1].duration_since(times[0])
    );

    // A request waiting for its turn stops when the job does, and never reaches the server.
    let stop = StopSignal::default();
    stop.stop();
    let (first, waiting) = tokio::join!(
        ollama.process(&key, request(Task::TextExtraction, &input, &NEVER)),
        ollama.process(&key, request(Task::TextExtraction, &input, &stop)),
    );
    assert!(first.is_ok());
    assert_eq!(waiting.err(), Some(ProviderError::Interrupted));
    assert_eq!(received.lock().unwrap_or_else(|p| p.into_inner()).len(), 3);
}

/// An SSH tunnel's end is `localhost`; only the researcher's box moves it onto the network
/// (#502), for every rule that asks `reach()`, and the box changes nothing for a network address.
#[test]
fn a_server_said_to_lead_to_another_computer_is_on_the_network_whatever_its_address() {
    for (address, ticked, reach) in [
        ("http://localhost:11435", false, Reach::ThisComputer),
        ("http://localhost:11435", true, Reach::Network),
        ("http://127.0.0.1:11434", true, Reach::Network),
        ("http://192.168.1.20:11434", false, Reach::Network),
        ("http://192.168.1.20:11434", true, Reach::Network),
    ] {
        let config = ServerConfig {
            another_computer: ticked,
            ..config(address, Dialect::Ollama)
        };
        assert_eq!(config.on_this_computer(), reach == Reach::ThisComputer);
        let server = OwnServer::new(kalamu_providers::client(), config);
        assert_eq!(server.reach(), reach, "{address}, ticked: {ticked}");
    }
}

#[tokio::test]
async fn a_server_says_where_it_is_and_what_it_is_not_used_for() {
    let local = server("http://localhost:11434", Dialect::Ollama);
    assert_eq!(local.id(), ProviderId::new("own-1a2b3c4d"));
    assert!(!local.needs_key());
    assert_eq!(local.reach(), Reach::ThisComputer);
    assert_eq!(
        local.server(),
        Some(ServerRecord {
            name: "Office Mac".into(),
            address: "http://localhost:11434".into(),
        })
    );
    assert_eq!(
        local.accepted_inputs(Task::TextExtraction),
        ["text/plain", "image/png", "image/jpeg"]
    );
    assert!(local.accepted_inputs(Task::AudioTranscription).is_empty());
    assert_eq!(
        server("http://192.168.1.20:11434", Dialect::Ollama).reach(),
        Reach::Network
    );
    let audio = PreparedInput {
        mime: "audio/mpeg".into(),
        ..page()
    };
    assert!(matches!(
        local
            .process(&no_key(), request(Task::AudioTranscription, &audio, &NEVER))
            .await,
        Err(ProviderError::Unsupported(_))
    ));
    // The longest answer the engine asks for wins over the one Kalamu would fill.
    let asked = Tuning {
        max_output_tokens: Some(1_000),
        ..Tuning::default()
    };
    let settings = local.request_settings(Task::Analysis, MODEL, &asked);
    assert!(
        settings
            .iter()
            .any(|s| s.name == "options.num_predict" && s.value == "1000")
    );
    // A model the configuration lacks reads 8,192 tokens.
    let settings = local.request_settings(Task::Analysis, "other", &Tuning::default());
    assert!(
        settings
            .iter()
            .any(|s| s.name == "options.num_ctx" && s.value == "8192")
    );
    assert_eq!(
        providers(client(), &[config("http://localhost:1", Dialect::OpenAi)]).len(),
        1
    );
}

#[tokio::test]
async fn each_server_lists_its_models() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ok(fixture("ollama_tags.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("vllm_models.json")))
        .mount(&mock)
        .await;
    let ollama = server(&mock.uri(), Dialect::Ollama);
    assert_eq!(
        ollama.list_models(&no_key()).await,
        Ok(vec![
            "gemma3:4b".into(),
            "qwen3:4b".into(),
            "embeddinggemma:latest".into(),
            "gemma3:270m".into(),
            "gemma4:e2b".into(),
            "llama3.2:3b".into(),
        ])
    );
    let chat = server(&format!("{}/v1", mock.uri()), Dialect::OpenAi);
    assert_eq!(
        chat.list_models(&no_key()).await,
        Ok(vec!["Qwen/Qwen3-VL-8B-Instruct".into()])
    );
}

// Addresses ---------------------------------------------------------------------------------

#[test]
fn addresses_are_checked_in_one_place() {
    assert_eq!(
        checked_address("  http://localhost:11434/ "),
        Ok("http://localhost:11434".into())
    );
    assert_eq!(
        checked_address("https://gpu.example.edu/llm/v1/"),
        Ok("https://gpu.example.edu/llm/v1".into())
    );
    assert_eq!(checked_address(""), Err(AddressError::Empty));
    assert_eq!(checked_address("ftp://host"), Err(AddressError::Scheme));
    assert_eq!(
        checked_address("localhost:11434"),
        Err(AddressError::Scheme)
    );
    assert_eq!(
        checked_address("http://me:secret@host:11434"),
        Err(AddressError::Credentials)
    );
    assert_eq!(
        checked_address("http://me@host"),
        Err(AddressError::Credentials)
    );
    assert_eq!(
        checked_address("http://host/?key=1"),
        Err(AddressError::Query)
    );
    assert_eq!(checked_address("http://host/#x"), Err(AddressError::Query));
    assert_eq!(
        checked_address("not an address"),
        Err(AddressError::NotAnAddress)
    );
}

#[test]
fn this_computer_is_known_by_its_address_alone() {
    for here in [
        "http://localhost:11434",
        "http://LOCALHOST:11434",
        "http://localhost.:11434",
        "http://127.0.0.1:11434",
        "http://127.0.0.2:8080",
        "http://[::1]:11434",
    ] {
        assert!(on_this_computer(here), "{here}");
    }
    for away in [
        "http://192.168.1.20:11434",
        "https://gpu.example.edu/v1",
        "http://localhost.example.com",
        "http://128.0.0.1",
        "nonsense",
    ] {
        assert!(!on_this_computer(away), "{away}");
    }
    assert_eq!(
        host_of("http://192.168.1.20:11434/v1"),
        "192.168.1.20:11434"
    );
    assert_eq!(host_of("http://[::1]:11434"), "[::1]:11434");
    assert_eq!(host_of("https://gpu.example.edu/v1"), "gpu.example.edu");
}

// Discovery ---------------------------------------------------------------------------------

/// A model Ollama runs at ollama.com, as its documentation describes one in `/api/tags`: none
/// was on the server recorded.
fn cloud_tag() -> Value {
    json!({
        "name": "gpt-oss:120b-cloud",
        "model": "gpt-oss:120b-cloud",
        "remote_model": "gpt-oss:120b",
        "remote_host": "https://ollama.com:443",
        "modified_at": "2026-11-21T09:00:00Z",
        "size": 384,
        "digest": "569662207105a8bbd1fbe3e3fdf7dcdbc4d1d9ef7e2ab7d7a8b6d3d5d8b1a2c3",
        "details": { "format": "", "family": "gptoss", "parameter_size": "116.8B",
            "quantization_level": "MXFP4" }
    })
}

/// An Ollama server answering discovery with `tags`, and the recorded `/api/show` of four of
/// its models; the others' details cannot be read.
async fn ollama_server(tags: Value) -> MockServer {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ok(fixture("ollama_version.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ok(tags))
        .mount(&mock)
        .await;
    for (model, shown) in [
        ("gemma3:4b", "ollama_show.json"),
        ("gemma3:270m", "ollama_show_text_only.json"),
        ("qwen3:4b", "ollama_show_thinking.json"),
        ("embeddinggemma:latest", "ollama_show_embedding.json"),
    ] {
        Mock::given(method("POST"))
            .and(path("/api/show"))
            .and(body_partial_json(json!({ "model": model })))
            .respond_with(ok(fixture(shown)))
            .mount(&mock)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({"error": "remote"})))
        .mount(&mock)
        .await;
    mock
}

#[tokio::test]
async fn ollama_is_found_with_what_each_model_can_do() {
    let mut tags = fixture("ollama_tags.json");
    if let Some(models) = tags["models"].as_array_mut() {
        models.push(cloud_tag());
    }
    let mock = ollama_server(tags).await;
    let found = discover(
        &client(),
        &format!("{}/", mock.uri()),
        None,
        Patience::IN_PASSING,
    )
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::Ollama);
    assert_eq!(found.address, mock.uri());
    assert_eq!(found.version.as_deref(), Some("0.40.21"));
    // In the list's order; embeddinggemma:latest kept, for Settings to show apart.
    let [gemma, qwen, embedding, small, gemma4, llama, cloud] = found.models.as_slice() else {
        panic!("{:?}", found.models);
    };
    assert_eq!(gemma.id, "gemma3:4b");
    assert_eq!(gemma.completion, Some(true));
    assert_eq!(gemma.vision, Some(true));
    assert_eq!(gemma.audio, Some(false));
    assert_eq!(gemma.thinking, Some(false));
    assert_eq!(
        gemma.think(),
        None,
        "a model without thinking is sent no think"
    );
    assert_eq!(gemma.context, Some(131_072));
    // Its parameters set no context: the server runs it with what it is asked.
    assert_eq!(gemma.serving_context, None);
    assert_eq!(gemma.parameter_size.as_deref(), Some("3.9B"));
    assert_eq!(gemma.quantisation.as_deref(), Some("Q4_K_M"));
    assert_eq!(gemma.size_bytes, Some(3_350_272_403));
    assert!(
        gemma
            .digest
            .as_deref()
            .is_some_and(|d| d.starts_with("68ceab7e"))
    );
    assert_eq!(gemma.elsewhere, None);
    assert_eq!(
        (qwen.id.as_str(), qwen.vision, qwen.context),
        ("qwen3:4b", Some(false), Some(262_144))
    );
    // It thinks, and its server lists `true` alone among what it takes: it cannot stop, and
    // is sent no `think`, which it would ignore.
    assert_eq!(qwen.thinking, Some(true));
    assert_eq!(qwen.think_values, ["true"]);
    assert_eq!(qwen.think(), None);
    assert_eq!(
        (
            embedding.id.as_str(),
            embedding.completion,
            embedding.embedding
        ),
        ("embeddinggemma:latest", Some(false), Some(true))
    );
    assert_eq!(embedding.serving_context, Some(2_048));
    assert_eq!(embedding.parameter_size.as_deref(), Some("307.58M"));
    assert_eq!(embedding.quantisation.as_deref(), Some("BF16"));
    assert_eq!(
        (small.id.as_str(), small.vision, small.context),
        ("gemma3:270m", Some(false), Some(32_768))
    );
    // Its details unread, what the list says of it.
    assert_eq!(
        (
            gemma4.id.as_str(),
            gemma4.vision,
            gemma4.audio,
            gemma4.context
        ),
        ("gemma4:e2b", Some(true), Some(true), Some(131_072))
    );
    // A model that thinks, whose details (and so what it takes) could not be read: told not to.
    assert_eq!(gemma4.thinking, Some(true));
    assert_eq!(gemma4.think(), Some(false));
    assert_eq!(gemma4.quantisation.as_deref(), Some("Q4_K_M"));
    assert_eq!(llama.id, "llama3.2:3b");
    assert_eq!(cloud.elsewhere.as_deref(), Some("https://ollama.com:443"));
    assert_eq!(cloud.vision, None, "the server did not say");
    assert_eq!(cloud.parameter_size.as_deref(), Some("116.8B"));
    // Its details are never asked for: it cannot be ticked.
    let asked: Vec<Value> = mock
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.url.path() == "/api/show")
        .map(|r| r.body_json::<Value>().unwrap_or_default())
        .collect();
    assert!(
        !asked.iter().any(|b| b["model"] == "gpt-oss:120b-cloud"),
        "{asked:?}"
    );
    assert_eq!(asked.len(), 6, "one /api/show for each model on the server");
}

#[tokio::test]
async fn an_embedding_model_is_known_on_what_its_details_say() {
    // The list without its capabilities: `/api/show` alone says what each model does.
    let mut tags = fixture("ollama_tags.json");
    for model in tags["models"].as_array_mut().into_iter().flatten() {
        if let Some(model) = model.as_object_mut() {
            model.remove("capabilities");
        }
    }
    let mock = ollama_server(tags).await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let said: Vec<(&str, Option<bool>)> = found
        .models
        .iter()
        .map(|m| (m.id.as_str(), m.completion))
        .collect();
    // A model whose abilities are unknown is still offered, for its trial to decide.
    assert_eq!(
        said,
        [
            ("gemma3:4b", Some(true)),
            ("qwen3:4b", Some(true)),
            ("embeddinggemma:latest", Some(false)),
            ("gemma3:270m", Some(true)),
            ("gemma4:e2b", None),
            ("llama3.2:3b", None)
        ]
    );
    assert_eq!(found.models[2].embedding, Some(true));
    assert_eq!(found.models[4].vision, None);
}

#[tokio::test]
async fn an_openai_style_server_is_found_at_its_address_or_under_v1() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ok(fixture("vllm_models.json")))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
    assert_eq!(found.address, mock.uri());
    assert_eq!(found.version, None);
    assert_eq!(found.models[0].id, "Qwen/Qwen3-VL-8B-Instruct");
    assert_eq!(found.models[0].context, Some(32_768));
    assert_eq!(found.models[0].vision, None);

    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("other_models.json")))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.address, format!("{}/v1", mock.uri()));
    let contexts: Vec<Option<u32>> = found.models.iter().map(|m| m.context).collect();
    assert_eq!(contexts, [Some(131_072), Some(131_072), Some(163_840)]);
    let vision: Vec<Option<bool>> = found.models.iter().map(|m| m.vision).collect();
    assert_eq!(vision, [None, Some(true), Some(false)]);
}

#[tokio::test]
async fn llama_server_single_model_discovery_and_props() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("llamacpp_models.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/props"))
        .respond_with(ok(fixture("llamacpp_props.json")))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
    assert_eq!(found.address, format!("{}/v1", mock.uri()));
    let model = &found.models[0];
    assert_eq!(model.id, "gemma-4-E2B_q4_0-it.gguf");
    assert_eq!(model.context, Some(131_072));
    // `/props` carries the exact per-slot context when `-np 2` halves `meta.n_ctx`.
    assert_eq!(model.serving_context, Some(4_096));
    assert_eq!(model.vision, Some(true));
    assert_eq!(model.quantisation.as_deref(), Some("Q4_0"));
    assert_eq!(model.size_bytes, Some(3_333_699_724));
}

#[tokio::test]
async fn llama_server_router_mode_does_not_autoload_unloaded_models() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("llamacpp_router_models.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/props"))
        .respond_with(ok(json!({
            "role": "router",
            "default_generation_settings": { "n_ctx": 0 }
        })))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.models.len(), 3);

    let text = &found.models[0];
    assert_eq!(text.id, "gemma4-text");
    assert_eq!(text.loaded, Some(false));
    assert_eq!(text.serving_context, Some(4_096));
    assert_eq!(text.vision, Some(false));

    let vision = &found.models[1];
    assert_eq!(vision.id, "gemma4-vision");
    assert_eq!(vision.loaded, Some(true));
    assert_eq!(vision.serving_context, Some(8_192));
    assert_eq!(vision.vision, Some(true));

    let cache_model = &found.models[2];
    assert_eq!(cache_model.id, "ggml-org/gemma-4-E4B-it-GGUF:Q8_0");
    assert_eq!(cache_model.loaded, Some(false));
    assert_eq!(cache_model.serving_context, None);

    let requests = mock.received_requests().await.unwrap_or_default();
    assert!(
        !requests
            .iter()
            .any(|r| r.url.path() == "/props" && r.url.query().is_some()),
        "discovery must never call /props?model= on router mode"
    );
}

#[tokio::test]
async fn lm_studio_discovery_enriches_from_api_v1_models() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("lmstudio_models.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v1/models"))
        .respond_with(ok(fixture("lmstudio_api_models.json")))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.address, format!("{}/v1", mock.uri()));
    assert_eq!(found.models.len(), 3);

    let gemma = &found.models[0];
    assert_eq!(gemma.id, "gemma-4-e2b-it");
    assert_eq!(gemma.completion, Some(true));
    assert_eq!(gemma.vision, Some(true));
    assert_eq!(gemma.loaded, Some(true));
    assert_eq!(gemma.serving_context, Some(4_096));
    assert_eq!(gemma.context, Some(131_072));
    assert_eq!(gemma.quantisation.as_deref(), Some("Q4_0"));
    assert_eq!(gemma.parameter_size.as_deref(), Some("4.6B"));

    let glm = &found.models[1];
    assert_eq!(glm.id, "glm-ocr");
    assert_eq!(glm.completion, Some(true));
    assert_eq!(glm.vision, Some(true));
    assert_eq!(glm.loaded, Some(false));
    assert_eq!(glm.serving_context, None);

    let embed = &found.models[2];
    assert_eq!(embed.id, "text-embedding-nomic-embed-text-v1.5");
    assert_eq!(embed.completion, Some(false));
    assert_eq!(embed.embedding, Some(true));
    assert_eq!(embed.loaded, Some(false));

    let chat = server(&found.address, Dialect::OpenAi);
    let identity = chat
        .identity(&no_key(), "gemma-4-e2b-it")
        .await
        .unwrap_or_else(|| panic!("expected identity"));
    assert_eq!(identity.quantisation.as_deref(), Some("Q4_0"));
    assert_eq!(identity.parameter_size.as_deref(), Some("4.6B"));
    assert_eq!(
        identity.listed.get("format").map(String::as_str),
        Some("gguf")
    );
}

#[tokio::test]
async fn unsloth_studio_prefers_v1_over_bare_models_and_reads_props() {
    let mock = server_here().await;
    // Unsloth serves both GET /models and GET /v1/models, while chat lives only under /v1.
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ok(fixture("unsloth_models.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ok(fixture("unsloth_models.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/props"))
        .respond_with(ok(fixture("unsloth_props.json")))
        .mount(&mock)
        .await;

    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.address, format!("{}/v1", mock.uri()));
    assert_eq!(found.models.len(), 3);

    let loaded = &found.models[0];
    assert_eq!(loaded.id, "gemma-4-E2B_q4_0-it");
    assert_eq!(loaded.loaded, Some(true));
    assert_eq!(loaded.context, Some(131_072));
    assert_eq!(loaded.serving_context, Some(8_192));
    assert_eq!(loaded.vision, Some(true));
    assert_eq!(loaded.quantisation.as_deref(), Some("Q4_0"));

    let glm = &found.models[1];
    assert_eq!(glm.id, "local/GLM-OCR-GGUF");
    assert_eq!(glm.loaded, Some(false));
    assert_eq!(glm.quantisation.as_deref(), Some("Q8_0"));
    assert_eq!(glm.vision, None);
}

#[tokio::test]
async fn overflow_errors_from_llamacpp_lmstudio_and_unsloth_are_recognised() {
    let input = document();
    for name in [
        "llamacpp_overflow.json",
        "lmstudio_overflow.json",
        "unsloth_overflow.json",
    ] {
        let mock = server_here().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .respond_with(ResponseTemplate::new(400).set_body_json(fixture(name)))
            .expect(1)
            .mount(&mock)
            .await;
        let err = server(&mock.uri(), Dialect::OpenAi)
            .process(&no_key(), request(Task::TextExtraction, &input, &NEVER))
            .await
            .err();
        assert!(
            matches!(&err, Some(ProviderError::InvalidRequest(m)) if m.contains("is longer than")),
            "{name}: {err:?}"
        );
    }
}

#[tokio::test]
async fn each_failure_to_find_a_server_is_told_apart() {
    let closed = closed_address();
    assert!(matches!(
        discover(&client(), &closed, None, Patience::IN_PASSING).await,
        Err(DiscoverError::NothingAnswers { host }) if closed.ends_with(&host)
    ));
    let words = discover(&client(), &closed, None, Patience::IN_PASSING)
        .await
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(!words.contains("internet"), "{words}");

    let nothing = server_here().await;
    assert!(matches!(
        discover(&client(), &nothing.uri(), None, Patience::IN_PASSING).await,
        Err(DiscoverError::NotAServer { .. })
    ));

    let locked = server_here().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({"error": "unauthorized"})))
        .mount(&locked)
        .await;
    assert!(matches!(
        discover(&client(), &locked.uri(), None, Patience::IN_PASSING).await,
        Err(DiscoverError::KeyNeeded { .. })
    ));
    assert!(matches!(
        discover(
            &client(),
            &locked.uri(),
            Some(&ApiKey::new("wrong")),
            Patience::IN_PASSING
        )
        .await,
        Err(DiscoverError::KeyRefused { .. })
    ));
    let refused = discover(
        &client(),
        "http://me:pw@localhost:11434",
        None,
        Patience::IN_PASSING,
    )
    .await;
    assert!(matches!(
        refused,
        Err(DiscoverError::Address(AddressError::Credentials))
    ));

    // Each failure has its own id for the interface, and names the host where there is one.
    let ids = [
        (
            DiscoverError::NothingAnswers { host: "h:1".into() },
            "server.nothing_answers",
        ),
        (
            DiscoverError::NotReady {
                host: "h:1".into(),
                after: None,
            },
            "server.not_ready",
        ),
        (
            DiscoverError::NotAServer { host: "h:1".into() },
            "server.not_a_server",
        ),
        (
            DiscoverError::KeyNeeded { host: "h:1".into() },
            "server.key_needed",
        ),
        (
            DiscoverError::KeyRefused { host: "h:1".into() },
            "server.key_refused",
        ),
        (
            DiscoverError::Other {
                host: "h:1".into(),
                message: "x".into(),
            },
            "server.unreadable",
        ),
    ];
    for (error, id) in ids {
        assert_eq!(error.code(), id);
        assert_eq!(error.host(), Some("h:1"));
    }
    let refused = refused.err().unwrap_or_else(|| panic!("refused"));
    assert_eq!(refused.code(), "server.address_credentials");
    assert_eq!(refused.host(), None);
}

/// A server with one model that takes `asleep` to answer the first question put to it, as one
/// started by that question does, then answers at once.
async fn asleep(asleep: Duration) -> MockServer {
    let mock = server_here().await;
    let version = ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.25" }));
    Mock::given(path("/api/version"))
        .respond_with(version.clone().set_delay(asleep))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    Mock::given(path("/api/version"))
        .respond_with(version)
        .mount(&mock)
        .await;
    Mock::given(path("/api/tags"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "models": [{ "name": MODEL }] })),
        )
        .mount(&mock)
        .await;
    mock
}

const BRIEF: Duration = Duration::from_millis(300);

#[tokio::test]
async fn a_server_started_by_being_asked_is_waited_for_when_it_is_asked_for() {
    let slow = Duration::from_millis(1500);
    let patient = Patience {
        answer: BRIEF,
        ready: Duration::from_secs(20),
    };
    let found = discover(&client(), &asleep(slow).await.uri(), None, patient)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::Ollama);
    assert_eq!(found.models.len(), 1);

    // In passing it is not waited for, and it is never said that nothing answers.
    let mock = asleep(slow).await;
    let in_passing = Patience {
        answer: BRIEF,
        ready: Duration::ZERO,
    };
    let err = discover(&client(), &mock.uri(), None, in_passing)
        .await
        .err();
    assert!(
        matches!(&err, Some(DiscoverError::NotReady { host, after: None }) if mock.uri().ends_with(host)),
        "{err:?}"
    );
    let words = err.map(|e| e.to_string()).unwrap_or_default();
    assert!(words.contains("not ready"), "{words}");
    assert!(!words.contains("Nothing answers"), "{words}");
}

#[tokio::test]
async fn a_server_that_says_it_is_not_ready_is_asked_again() {
    // llama.cpp's server answers every route so while it reads its model.
    let loading =
        json!({"error": {"code": 503, "message": "Loading model", "type": "unavailable_error"}});
    let mock = server_here().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(503).set_body_json(loading))
        .up_to_n_times(3)
        .mount(&mock)
        .await;
    Mock::given(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{ "id": "soma-8b", "object": "model" }],
        })))
        .mount(&mock)
        .await;
    let patient = Patience {
        answer: Duration::from_secs(5),
        ready: Duration::from_secs(20),
    };
    let found = discover(&client(), &mock.uri(), None, patient)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
    assert_eq!(found.models[0].id, "soma-8b");
}

#[tokio::test]
async fn a_server_that_stays_not_ready_is_told_apart_from_the_wrong_kind() {
    let answering = async |status: u16, headers: &[(&str, &str)]| {
        let mock = server_here().await;
        let mut said = ResponseTemplate::new(status).set_body_string("<h1>Later</h1>");
        for (name, value) in headers {
            said = said.insert_header(*name, *value);
        }
        Mock::given(method("GET"))
            .respond_with(said)
            .mount(&mock)
            .await;
        let asked_for = Patience {
            answer: Duration::from_secs(5),
            ready: Duration::from_secs(1),
        };
        let err = discover(&client(), &mock.uri(), None, asked_for)
            .await
            .err();
        // Kept until its requests are counted: a server dropped answers no more.
        let asked = mock.received_requests().await.map_or(0, |r| r.len());
        (err, asked)
    };
    // It says when to come back: later than it is waited for, it is not asked again.
    let (busy, asked) = answering(429, &[("Retry-After", "90")]).await;
    assert!(
        matches!(&busy, Some(DiscoverError::NotReady { after: Some(after), .. }) if after.as_secs() == 90),
        "{busy:?}"
    );
    assert_eq!(asked, 3, "each route once");
    for status in [502, 503, 504, 522, 524] {
        let (starting, _) = answering(status, &[]).await;
        assert!(
            matches!(&starting, Some(DiscoverError::NotReady { after: None, .. })),
            "{status}: {starting:?}"
        );
    }
    // A page that failed is no promise that a model is there, and a proxy that could not reach
    // the server has not reached it.
    let (failed, _) = answering(500, &[]).await;
    assert!(
        matches!(&failed, Some(DiscoverError::NotAServer { .. })),
        "{failed:?}"
    );
    let (proxied, _) = answering(503, &[("X-Squid-Error", "ERR_CONNECT_FAIL 111")]).await;
    assert!(
        matches!(&proxied, Some(DiscoverError::NothingAnswers { .. })),
        "{proxied:?}"
    );
}

#[tokio::test]
async fn a_route_that_is_not_ready_does_not_hide_the_ones_that_answer() {
    let mock = server_here().await;
    Mock::given(path("/api/version"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&mock)
        .await;
    Mock::given(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{ "id": "soma-8b", "object": "model" }],
        })))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
}

/// An address where nothing listens: a port the system gave, then closed.
fn closed_address() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let port = listener.local_addr().map(|a| a.port()).unwrap_or_default();
    drop(listener);
    format!("http://127.0.0.1:{port}")
}

// The trial ---------------------------------------------------------------------------------

fn sends_picture(request: &Request) -> bool {
    String::from_utf8_lossy(&request.body).contains("\"images\"")
}

fn sends_form(request: &Request) -> bool {
    String::from_utf8_lossy(&request.body).contains("\"format\"")
}

/// A streamed answer of one line of content: the trial goes through the same reading as work.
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
    lines(format!("{line}\n{last}\n"))
}

/// The trial's page, asked for in blocks with the prompt such a model was trained with.
fn sends_page(request: &Request) -> bool {
    String::from_utf8_lossy(&request.body).contains(kalamu_core::page_blocks::INSTRUCTION)
}

/// What Soma-1X Lite and the model it was trained from answered to the trial's page.
const PAGE_PLACED: &str = include_str!("../src/own/trial-page-soma.txt");
const PAGE_MADE_UP: &str = include_str!("../src/own/trial-page-parent.txt");

async fn trial_server(picture: &str, form: &str) -> MockServer {
    let mock = server_here().await;
    // Asked before the picture's own answer, which it would otherwise be given.
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_page)
        .respond_with(says("I see a letter."))
        .with_priority(2)
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_picture)
        .respond_with(says(picture))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_form)
        .respond_with(says(form))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(|r: &Request| !sends_picture(r) && !sends_form(r))
        .respond_with(says("The name is Kalamu."))
        .mount(&mock)
        .await;
    mock
}

#[tokio::test]
async fn a_model_that_reads_the_picture_and_fills_the_form_does_both() {
    let mock = trial_server("4729\nKALAMU", r#"{"city":"Bamako","year":"1957"}"#).await;
    let result = try_model(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        Some(true),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(result.answers, Ok(()));
    assert!(result.reads_pages && result.fills_forms, "{result:?}");
    assert_eq!(result.note, None);
    assert!(result.reasons.is_empty());
    assert_eq!(result.places_text, None, "not shown the page");
    // The three requests of the trial; then `/api/ps`, which sends no body (#375).
    let sent: Vec<Value> = bodies(&mock)
        .await
        .into_iter()
        .filter(|b| !b.is_null())
        .collect();
    assert_eq!(sent.len(), 3);
    // Every request at the trial's context, whatever *Reads up to* will be.
    assert!(
        sent.iter()
            .all(|b| b["options"]["num_ctx"] == json!(TRIAL_CONTEXT)),
        "{sent:?}"
    );
    // The bundled picture, as the server received it.
    let picture = sent
        .iter()
        .find_map(|b| b["messages"][1]["images"][0].as_str())
        .unwrap_or_default();
    assert!(picture.starts_with("iVBORw0KGgo"), "a PNG");
}

#[tokio::test]
async fn a_model_that_fails_both_is_said_to_and_a_blind_one_is_not_shown_the_picture() {
    let mock = trial_server("I see a number.", r#"{"city":"Dakar","year":""}"#).await;
    let result = try_model(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        Some(false),
        None,
        None,
        None,
    )
    .await;
    assert_eq!(result.answers, Ok(()));
    assert!(!result.reads_pages && !result.fills_forms);
    // Said for the screen too, each reason by its code (#372).
    let codes: Vec<&str> = result.reasons.iter().map(|r| r.code.as_str()).collect();
    assert_eq!(codes, ["no_pictures", "form_wrong"]);
    let note = result.note.unwrap_or_default();
    assert!(note.contains("reads no pictures"), "{note}");
    assert!(note.contains("did not fill the form"), "{note}");
    assert!(
        !bodies(&mock)
            .await
            .iter()
            .any(|b| b.to_string().contains("\"images\""))
    );

    let result = try_model(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        None,
        None,
        None,
        None,
    )
    .await;
    assert!(!result.reads_pages);
    assert!(
        result
            .note
            .unwrap_or_default()
            .contains("did not read the number"),
    );
}

#[tokio::test]
async fn a_model_that_does_not_answer_stops_the_trial_with_the_server_s_words() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(ResponseTemplate::new(500).set_body_json(json!({
            "error": "model requires more system memory (12.4 GiB) than is available (7.1 GiB)"
        })))
        // OOM is systemic: the trial stops at once instead of retrying with the picture.
        .expect(1)
        .mount(&mock)
        .await;
    let result = try_model(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        Some(true),
        None,
        None,
        None,
    )
    .await;
    let Err(why) = &result.answers else {
        panic!("{result:?}");
    };
    assert!(why.words.contains("more system memory"), "{why:?}");
    assert_eq!(why.code, "provider.invalid_request");
    assert!(!result.reads_pages && !result.fills_forms);
}

async fn try_ollama(mock: &MockServer, vision: Option<bool>) -> TrialResult {
    try_model(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        vision,
        None,
        None,
        None,
    )
    .await
}

/// The page's answer of a model made for reading pages alone, over the trial server's own.
async fn page_answered(mock: &MockServer, answer: &str) {
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_page)
        .respond_with(says(answer))
        .with_priority(1)
        .mount(mock)
        .await;
}

/// Soma-1X Lite on a server of the researcher's own (#84): it fills no form, or fills one with a
/// sentence where a year was asked, and says where each block of the page stands.
#[tokio::test]
async fn a_model_made_for_reading_pages_in_blocks_is_known_by_where_it_places_them() {
    for form in [
        r#"{"city":"Bamako","year":"Some year in the 1950s"}"#,
        r#"{"city":"Bamako","year":"They were in Bamako in 1957. It reached Dakar a week later."}"#,
    ] {
        let mock = trial_server("KALAMU\n4729", form).await;
        page_answered(&mock, PAGE_PLACED).await;
        let result = try_ollama(&mock, None).await;
        assert_eq!(result.answers, Ok(()));
        assert_eq!(result.places_text, Some(true), "{result:?}");
        assert!(result.reads_pages && !result.fills_forms, "{result:?}");
        let codes: Vec<&str> = result.reasons.iter().map(|r| r.code.as_str()).collect();
        assert_eq!(codes, ["form_wrong"]);
        // The page as every page of the model will be asked for: its own prompt, at the
        // temperature its authors read at, within the trial's context.
        let sent = bodies(&mock).await;
        let page: Vec<&Value> = sent
            .iter()
            .filter(|b| b.to_string().contains("Parse the page"))
            .collect();
        assert_eq!(page.len(), 1);
        assert_eq!(
            page[0]["messages"][0]["content"],
            json!(kalamu_core::page_blocks::SYSTEM_PROMPT)
        );
        assert_eq!(page[0]["options"]["temperature"], json!(0.0));
        assert_eq!(page[0]["options"]["num_ctx"], json!(TRIAL_CONTEXT));
    }
}

/// A general model that writes words around the right ones still fills forms, whatever it makes
/// of the page; one that places the blocks it copied from the prompt anywhere places nothing.
#[tokio::test]
async fn a_model_that_makes_the_places_up_keeps_what_it_did() {
    let loosely = r#"{"city":"Bamako","year":"Well, the year was 1957."}"#;
    let mock = trial_server("4729", loosely).await;
    page_answered(&mock, PAGE_MADE_UP).await;
    let result = try_ollama(&mock, Some(true)).await;
    assert!(result.reads_pages && result.fills_forms, "{result:?}");
    assert_eq!(result.places_text, Some(false));
    assert!(result.reasons.is_empty(), "{result:?}");

    let mock = trial_server("4729", r#"{"city":"Dakar","year":""}"#).await;
    let result = try_ollama(&mock, Some(true)).await;
    assert!(result.reads_pages && !result.fills_forms, "{result:?}");
    assert_eq!(result.places_text, Some(false));
}

/// A page it places counts as read, whatever it made of the picture's number.
#[tokio::test]
async fn a_page_read_in_its_blocks_makes_up_for_the_picture() {
    let mock = trial_server("KALAMU", r#"{"city":"Dakar","year":""}"#).await;
    page_answered(&mock, PAGE_PLACED).await;
    let result = try_ollama(&mock, Some(true)).await;
    assert!(result.reads_pages, "{result:?}");
    assert_eq!(result.places_text, Some(true));
    let codes: Vec<&str> = result.reasons.iter().map(|r| r.code.as_str()).collect();
    assert_eq!(codes, ["form_wrong"]);
}

/// A server that refuses pictures is not sent a page too.
#[tokio::test]
async fn a_page_is_not_sent_where_the_picture_was_refused() {
    let mock = trial_server("4729", r#"{"city":"Dakar","year":""}"#).await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .and(sends_picture)
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": "this model does not support image input"
        })))
        .with_priority(1)
        .mount(&mock)
        .await;
    let result = try_ollama(&mock, None).await;
    assert!(!result.reads_pages && !result.fills_forms, "{result:?}");
    assert_eq!(result.places_text, None);
    let pictures = bodies(&mock)
        .await
        .iter()
        .filter(|b| b.to_string().contains("\"images\""))
        .count();
    assert_eq!(pictures, 1, "the bundled picture alone");
}

/// llama.cpp's server and vLLM start such a model thinking unless told otherwise, and give all it
/// writes as its thinking, the answer empty (measured on Soma-1X Lite, 25 December 2026). The
/// server says nothing of pictures; the empty answer is why the model is shown one.
#[tokio::test]
async fn a_model_whose_every_word_is_taken_for_thinking_is_still_known() {
    let mock = MockServer::start().await;
    let thought = |words: &str| {
        ok(json!({
            "model": MODEL,
            "choices": [{ "index": 0, "finish_reason": "stop", "message": {
                "role": "assistant", "content": "", "reasoning_content": words } }],
            "usage": { "prompt_tokens": 1_712, "completion_tokens": 179 },
        }))
    };
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .and(sends_page)
        .respond_with(thought(PAGE_PLACED))
        .with_priority(1)
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/chat/completions"))
        .respond_with(thought("Kalamu"))
        .mount(&mock)
        .await;
    let address = format!("{}/v1", mock.uri());
    let result = try_model(
        &client(),
        &config(&address, Dialect::OpenAi),
        MODEL,
        None,
        None,
        None,
        None,
    )
    .await;
    assert_eq!(result.answers, Ok(()), "{result:?}");
    assert!(result.reads_pages && !result.fills_forms, "{result:?}");
    assert_eq!(result.places_text, Some(true));
    let codes: Vec<&str> = result.reasons.iter().map(|r| r.code.as_str()).collect();
    assert_eq!(codes, ["text_failed"]);

    // Its pages are then read from there too, each block where it stands.
    let options = SetupOptions {
        page_blocks: true,
        temperature: Some(kalamu_core::page_blocks::TEMPERATURE),
        ..SetupOptions::default()
    };
    let (input, stop) = (page(), StopSignal::default());
    let read = server(&address, Dialect::OpenAi)
        .process(
            &no_key(),
            ProcessRequest {
                prompt: kalamu_core::page_blocks::SYSTEM_PROMPT,
                user_prompt: kalamu_core::page_blocks::INSTRUCTION,
                options: &options,
                ..request(Task::TextExtraction, &input, &stop)
            },
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        read.text
            .starts_with("KALAMU 4729\n\nThe letter was written")
    );
    assert!(!read.text.contains("<block"), "{}", read.text);
    assert_eq!(read.regions.len(), 4);
    assert_eq!(read.regions[0].text, "KALAMU 4729");
    assert!((read.regions[0].x - 0.303).abs() < 1e-6);
    let sent = bodies(&mock).await;
    assert_eq!(sent.last().map(|b| &b["temperature"]), Some(&json!(0.0)));
}

/// The shell runs a discovery and a trial each on a task of its own, which a trial's
/// cancellation aborts: both must be sendable to another thread.
#[test]
fn a_discovery_and_a_trial_can_run_on_a_task_of_their_own() {
    fn sendable<T: Send>(_: &T) {}
    let client = client();
    let server = config("http://localhost:11434", Dialect::Ollama);
    let key = no_key();
    sendable(&try_model(
        &client,
        &server,
        MODEL,
        None,
        None,
        None,
        Some(&key),
    ));
    sendable(&discover(
        &client,
        "http://localhost:11434",
        Some(&key),
        Patience::IN_PASSING,
    ));
}

#[tokio::test]
async fn an_openai_style_speech_model_earns_audio_transcription_in_its_trial() {
    let mock = server_here().await;
    // Dedicated speech server (speaches / whisper.cpp): `/chat/completions` returns 404,
    // `/audio/transcriptions` returns JSON with `text`.
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": { "message": "This is not a chat model" }
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "text": "" })))
        .mount(&mock)
        .await;

    let server = config(&mock.uri(), Dialect::OpenAi);
    // Fallback when `/v1/models` gave no audio metadata (`audio: None`).
    let result = try_model(
        &client(),
        &server,
        "whisper-large-v3",
        None,
        None,
        None,
        None,
    )
    .await;
    assert_eq!(result.answers, Ok(()));
    assert!(result.transcribes_audio, "{result:?}");
    assert!(!result.reads_pages && !result.fills_forms);

    // Multimodal OpenAI-style model reporting `vision: Some(true)` and `audio: Some(true)`
    // (such as Gemma 4 on `llama-server`): still runs chat, picture and form trials normally
    // rather than short-circuiting to audio-only.
    let multi_mock = server_here().await;
    let openai_reply = |content: &str| {
        ResponseTemplate::new(200).set_body_json(json!({
            "choices": [{ "message": { "content": content }, "finish_reason": "stop" }],
            "usage": { "prompt_tokens": 80, "completion_tokens": 10 }
        }))
    };
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(|r: &Request| String::from_utf8_lossy(&r.body).contains("image_url"))
        .respond_with(openai_reply("4729\nKALAMU"))
        .mount(&multi_mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(|r: &Request| String::from_utf8_lossy(&r.body).contains("json_schema"))
        .respond_with(openai_reply(r#"{"city":"Bamako","year":"1957"}"#))
        .mount(&multi_mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(|r: &Request| {
            let s = String::from_utf8_lossy(&r.body);
            !s.contains("image_url") && !s.contains("json_schema")
        })
        .respond_with(openai_reply("Kalamu"))
        .mount(&multi_mock)
        .await;
    let multi_server = config(&multi_mock.uri(), Dialect::OpenAi);
    let multi = try_model(
        &client(),
        &multi_server,
        "gemma4-e2b",
        Some(true),
        Some(true),
        None,
        None,
    )
    .await;
    assert_eq!(multi.answers, Ok(()));
    assert!(multi.reads_pages && multi.fills_forms, "{multi:?}");
    assert!(!multi.transcribes_audio);
}

#[tokio::test]
async fn an_openai_style_server_transcribes_audio_with_verbose_json_and_json_fallback() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "text": "Bonjour de Bamako.",
            "language": "fr",
            "duration": 3.5,
            "segments": [
                { "start": 0.0, "end": 3.5, "text": "Bonjour de Bamako." }
            ]
        })))
        .mount(&mock)
        .await;

    let server = OwnServer::new(client(), config(&mock.uri(), Dialect::OpenAi));
    assert!(
        server
            .accepted_inputs(Task::AudioTranscription)
            .contains(&"audio/wav")
    );
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "audio/wav".into(),
        bytes: b"RIFF....WAVE".to_vec().into(),
        file_name: "interview.wav".into(),
    };
    let languages = LanguageChoice::Explicit(vec![kalamu_core::LanguageCode::new("fr")]);
    let options = SetupOptions {
        vocabulary: Some("Bamako".into()),
        ..SetupOptions::default()
    };
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    let request = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: "whisper-large-v3",
        prompt: "",
        user_prompt: "",
        input: &input,
        languages: &languages,
        options: &options,
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    let out = server
        .process(&no_key(), request)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bonjour de Bamako.");
    assert_eq!(
        out.detected_language,
        Some(kalamu_core::LanguageCode::new("fr"))
    );
    assert_eq!(out.segments.len(), 1);
    assert!((out.usage.audio_seconds - 3.5).abs() < 1e-6);
    assert_eq!(
        server.sent_settings(&request, false),
        [kalamu_core::RequestSetting::new(
            "response_format",
            "verbose_json"
        )]
    );

    // Server that rejects `verbose_json` with 400 falls back once to `json`.
    let fallback_mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .and(|r: &Request| String::from_utf8_lossy(&r.body).contains("verbose_json"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": { "message": "unsupported response_format" }
        })))
        .expect(1)
        .mount(&fallback_mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .and(|r: &Request| !String::from_utf8_lossy(&r.body).contains("verbose_json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "text": "Fallback ok."
        })))
        .expect(2)
        .mount(&fallback_mock)
        .await;

    let fallback_server = OwnServer::new(client(), config(&fallback_mock.uri(), Dialect::OpenAi));
    let options = SetupOptions::default();
    let request = || ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: "whisper-large-v3",
        prompt: "",
        user_prompt: "",
        input: &input,
        languages: &LanguageChoice::Auto,
        options: &options,
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    let out = fallback_server
        .process(&no_key(), request())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Fallback ok.");
    // What is recorded with it is the format it came in (#581).
    assert_eq!(
        fallback_server.sent_settings(&request(), false),
        [kalamu_core::RequestSetting::new("response_format", "json")]
    );
    // Its next part goes straight to `json`: never sent twice again.
    let again = fallback_server
        .process(&no_key(), request())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.text, "Fallback ok.");

    // Ollama still refuses audio transcription clearly.
    let ollama = OwnServer::new(client(), config(&mock.uri(), Dialect::Ollama));
    assert!(ollama.accepted_inputs(Task::AudioTranscription).is_empty());
    let request = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: MODEL,
        prompt: "",
        user_prompt: "",
        input: &input,
        languages: &LanguageChoice::Auto,
        options: &SetupOptions::default(),
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    assert!(matches!(
        ollama.process(&no_key(), request).await,
        Err(ProviderError::Unsupported(_))
    ));
}
