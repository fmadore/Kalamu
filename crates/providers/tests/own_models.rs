//! What a server of the researcher's own says of each model shaping what it is sent: `think`
//! only where the server says the model thinks and takes it, and a model that reads only pages
//! passing its trial on the picture; and every request reading in the model's one context.
//! Against a local mock server; the streamed answers are of the shape `own.rs` describes.

mod common;

use common::server_here;
use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, ProviderId,
    RequestSetting, SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{Dialect, ModelConfig, OwnServer, Patience, ServerConfig, try_model};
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
        another_computer: false,
    }
}

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG fake".to_vec().into(),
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

/// The bodies of the requests sent with one: not the trial's `/api/ps` after it (#375).
async fn bodies(server: &MockServer) -> Vec<Value> {
    server
        .received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .map(|r| r.body_json::<Value>().unwrap_or_default())
        .filter(|b| !b.is_null())
        .collect()
}

fn sends_picture(request: &Request) -> bool {
    String::from_utf8_lossy(&request.body).contains("\"images\"")
}

#[tokio::test]
async fn think_false_is_sent_and_recorded_only_where_the_catalogue_says_so() {
    let mock = server_here().await;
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

/// A model with reasoning levels (#371) is sent the level chosen, as Ollama takes it: `none` as
/// `false`, a named level by its name where the server named levels, any other as `true`; the
/// catalogue's fixed `think` is then not read. Named levels are written from Ollama's
/// documentation: no recorded model lists them.
#[tokio::test]
async fn the_reasoning_level_is_sent_as_think_and_recorded() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Bamako"))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let input = page();
    let options = SetupOptions::default();
    let stop = StopSignal::default();
    let cases = [
        ("none", false, json!(false), "false"),
        ("high", false, json!(true), "true"),
        ("none", true, json!(false), "false"),
        ("medium", true, json!("medium"), "medium"),
    ];
    for (level, by_name, sent, recorded_as) in cases {
        let tuning = Tuning {
            reasoning: Some(level.into()),
            think_levels: by_name,
            // Never read once the model has levels.
            think: Some(false),
            ..Tuning::default()
        };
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
        ollama
            .process(&ApiKey::new(""), request())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
        let body = bodies(&mock).await.pop().unwrap_or_default();
        assert_eq!(body.get("think"), Some(&sent), "{level} {by_name}");
        assert_eq!(
            recorded
                .iter()
                .find(|s| s.name == "think")
                .map(|s| s.value.as_str()),
            Some(recorded_as),
            "{level} {by_name}"
        );
    }
}

#[tokio::test]
async fn a_model_that_reads_only_pages_passes_its_trial_on_the_picture() {
    let mock = server_here().await;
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
    let result = try_model(&client(), &server, MODEL, Some(true), None, None, None).await;
    assert_eq!(result.answers, Ok(()));
    assert!(result.reads_pages, "{result:?}");
    assert!(!result.fills_forms, "the form, a text, is not tried");
    assert!(
        result
            .note
            .as_deref()
            .is_some_and(|n| n.contains("read a picture"))
    );
    assert_eq!(result.places_text, Some(false), "it read no page in blocks");
    assert_eq!(
        bodies(&mock).await.len(),
        3,
        "the question, the picture and the page"
    );

    // A server that does not say whether the model reads pictures: an answer without a word is
    // an answer, and the picture is shown all the same.
    let quiet = try_model(&client(), &server, MODEL, None, None, None, None).await;
    assert_eq!(quiet.answers, Ok(()));
    assert!(quiet.reads_pages && !quiet.fills_forms, "{quiet:?}");
    assert_eq!(bodies(&mock).await.len(), 6);
}

/// A question refused, and nothing said of pictures: the trial ends there.
#[tokio::test]
async fn a_question_refused_ends_the_trial_of_a_model_that_is_not_said_to_read_pictures() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(ResponseTemplate::new(400))
        .mount(&mock)
        .await;
    let server = config(&mock.uri());
    let result = try_model(&client(), &server, MODEL, None, None, None, None).await;
    assert!(result.answers.is_err());
    assert!(!result.reads_pages && result.places_text.is_none());
    assert_eq!(bodies(&mock).await.len(), 1);
}

#[tokio::test]
async fn the_trial_sends_think_as_the_model_s_requests_will() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Kalamu"))
        .mount(&mock)
        .await;
    let server = config(&mock.uri());
    try_model(
        &client(),
        &server,
        MODEL,
        Some(false),
        None,
        Some(false),
        None,
    )
    .await;
    let sent = bodies(&mock).await;
    assert!(!sent.is_empty());
    assert!(sent.iter().all(|b| b["think"] == json!(false)), "{sent:?}");
    assert!(
        sent.iter()
            .all(|b| b["options"]["num_predict"] == json!(1_024)),
        "{sent:?}"
    );
}

/// A model that thinks counts its reasoning against the longest answer: `qwen3:4b`, which
/// cannot stop thinking and so is sent no `think`, reasoned past 1,024 tokens over the form on
/// the run by hand of 10 December 2026 and failed its trial with no text. A trial not telling
/// the model `think: false` leaves it room.
#[tokio::test]
async fn the_trial_leaves_a_model_that_may_think_room_to_reason() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Kalamu"))
        .mount(&mock)
        .await;
    let server = config(&mock.uri());
    try_model(&client(), &server, MODEL, Some(false), None, None, None).await;
    let sent = bodies(&mock).await;
    assert!(!sent.is_empty());
    for body in &sent {
        assert!(body.get("think").is_none(), "{body}");
        assert_eq!(body["options"]["num_predict"], json!(3_072), "{body}");
        assert!(
            body["options"]["num_ctx"].as_u64() > Some(3_072),
            "the answer fits in the trial's context: {body}"
        );
    }
}

/// One context for a whole job: a page and a text, asking different longest answers, are both
/// sent the model's *Reads up to*; the picture's largest side is recorded for the page alone.
#[tokio::test]
async fn every_request_reads_in_the_model_s_context_and_a_picture_s_side_is_recorded() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(says("Bamako"))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let text = PreparedInput {
        piece: PieceRef::page(2),
        mime: "text/plain".into(),
        bytes: b"Bamako, 1957".to_vec().into(),
        file_name: "lettre-p2.txt".into(),
    };
    let options = SetupOptions::default();
    let stop = StopSignal::default();
    let mut recorded = Vec::new();
    for (input, answer) in [(page(), Some(2_000)), (text, None)] {
        let tuning = Tuning {
            max_output_tokens: answer,
            image_max_side: Some(2_048),
            ..Tuning::default()
        };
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
        recorded.push(ollama.sent_settings(&request(), false));
        ollama
            .process(&ApiKey::new(""), request())
            .await
            .unwrap_or_else(|e| panic!("{e}"));
    }
    let sent = bodies(&mock).await;
    assert_eq!(sent.len(), 2);
    for body in &sent {
        assert_eq!(body["options"]["num_ctx"], json!(16_384), "{body}");
    }
    assert_eq!(sent[0]["options"]["num_predict"], json!(2_000));
    assert_ne!(sent[1]["options"]["num_predict"], json!(2_000));
    let setting = |settings: &[RequestSetting], name: &str| {
        settings
            .iter()
            .find(|s| s.name == name)
            .map(|s| s.value.clone())
    };
    for settings in &recorded {
        assert_eq!(
            setting(settings, "options.num_ctx").as_deref(),
            Some("16384")
        );
    }
    assert_eq!(
        setting(&recorded[0], "image_max_side").as_deref(),
        Some("2048")
    );
    assert_eq!(
        setting(&recorded[1], "image_max_side"),
        None,
        "a text carries no picture"
    );
}

#[tokio::test]
async fn ollama_discovers_mistral_5_nano_with_named_thinking_levels() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.25" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            include_str!("fixtures/own/ollama_tags_mistral_5_nano.json"),
            "application/json",
        ))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(
            include_str!("fixtures/own/ollama_show_mistral_5_nano.json"),
            "application/json",
        ))
        .mount(&mock)
        .await;

    let found = kalamu_providers::own::discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::Ollama);
    assert_eq!(found.version.as_deref(), Some("0.40.25"));
    assert_eq!(found.models.len(), 1);
    let m = &found.models[0];
    assert_eq!(m.id, "mistral-5-nano:95b-a7b");
    assert_eq!(m.vision, Some(false));
    assert_eq!(m.thinking, Some(true));
    assert_eq!(m.think(), None, "cannot turn thinking off");
    assert_eq!(m.think_values, ["low", "true", "high", "max"]);
    assert_eq!(m.context, Some(1_048_576));
    assert_eq!(m.parameter_size.as_deref(), Some("98.5B"));
    assert_eq!(m.quantisation.as_deref(), Some("mxfp4"));
}
