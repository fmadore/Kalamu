//! Quick decisions on a server of the researcher's own, against a local mock server: llama.cpp's
//! server and Ollama asked through System One (`POST /v1/systemone`), each in its dialect; a
//! model that is not a decision model refused; the decision trial, passed and failed; and the
//! decision models a listing names found. The answers are written from llama.cpp's README at
//! v1.2.0 and Ollama's API reference (`fixtures/own/systemone_*.json` and the answers below),
//! never recorded from a server: replace them once a real one has been tried.

mod common;

use common::server_here;
use kalamu_core::decision::{ChoiceOption, Probabilities};
use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, ProviderError,
    ProviderId, Question, QuestionKind, QuestionSet, SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{
    Dialect, ModelConfig, OwnServer, Patience, ServerConfig, discover, try_decision,
};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const MODEL: &str = "d1-2b";

fn config(address: &str, dialect: Dialect) -> ServerConfig {
    ServerConfig {
        id: ProviderId::new("own-1a2b3c4d"),
        name: "Lab PC".into(),
        address: address.into(),
        dialect,
        key: false,
        at_once: 1,
        models: vec![ModelConfig {
            id: MODEL.into(),
            context: 8_192,
        }],
        another_computer: false,
    }
}

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_default()).unwrap_or_default()
}

/// The questions the llama.cpp fixture answers.
fn questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            Question {
                key: "route".into(),
                instructions: "Which team should handle this?".into(),
                kind: QuestionKind::Choice {
                    options: ["billing", "shipping", "technical"]
                        .map(|id| ChoiceOption {
                            id: id.into(),
                            description: String::new(),
                        })
                        .to_vec(),
                },
            },
            Question {
                key: "angry".into(),
                instructions: "Is the customer angry?".into(),
                kind: QuestionKind::YesNo {
                    yes: None,
                    no: None,
                },
            },
            Question {
                key: "urgency".into(),
                instructions: "How urgent is this?".into(),
                kind: QuestionKind::Scale {
                    levels: ["can wait", "this week", "today", "right now"]
                        .map(String::from)
                        .to_vec(),
                },
            },
        ],
    }
}

async fn decide(
    server: &OwnServer,
    input: &PreparedInput,
    asked: &QuestionSet,
) -> Result<kalamu_core::ProcessOutput, ProviderError> {
    let options = SetupOptions::default();
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    server
        .process(
            &ApiKey::new(""),
            ProcessRequest {
                questions: Some(asked),
                task: Task::QuickDecision,
                model: MODEL,
                prompt: "",
                user_prompt: "",
                input,
                languages: &LanguageChoice::Auto,
                options: &options,
                tuning: &tuning,
                analysis: None,
                stop: &stop,
            },
        )
        .await
}

fn picture() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG".to_vec().into(),
        file_name: "notes-p1.png".into(),
    }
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

#[tokio::test]
async fn llama_cpp_s_server_is_asked_at_v1_with_a_data_url() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("systemone_llamacpp.json")))
        .mount(&mock)
        .await;
    let server = OwnServer::new(
        client(),
        config(&format!("{}/v1", mock.uri()), Dialect::OpenAi),
    );
    let asked = questions();
    let read = decide(&server, &picture(), &asked)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(asked.check_answers(&read.decisions).is_ok());
    assert_eq!(
        read.decisions[1].answer,
        Probabilities::YesNo { yes: 0.6328 }
    );
    let sent = bodies(&mock).await;
    assert_eq!(sent[0]["model"], MODEL);
    assert_eq!(sent[0]["images"], json!(["data:image/png;base64,iVBORw=="]));
    assert_eq!(sent[0]["state"], "The attached picture.");
    assert!(sent[0].get("keep_alive").is_none());
}

#[tokio::test]
async fn ollama_is_asked_with_bare_base64_and_its_keep_alive() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("systemone_llamacpp.json")))
        .mount(&mock)
        .await;
    let server = OwnServer::new(client(), config(&mock.uri(), Dialect::Ollama));
    decide(&server, &picture(), &questions())
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let sent = bodies(&mock).await;
    assert_eq!(sent[0]["images"], json!(["iVBORw=="]));
    // A server on this computer keeps the model loaded through the job, as for its other work.
    assert!(sent[0]["keep_alive"].is_string(), "{}", sent[0]);
}

#[tokio::test]
async fn a_model_that_does_not_decide_is_refused_in_the_server_s_words() {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(ResponseTemplate::new(501).set_body_json(json!({
            "error": { "code": 501, "message": "This model is not a decision model",
                       "type": "not_supported_error" }
        })))
        .mount(&mock)
        .await;
    let server = OwnServer::new(
        client(),
        config(&format!("{}/v1", mock.uri()), Dialect::OpenAi),
    );
    let refused = decide(&server, &picture(), &questions()).await;
    assert!(refused.is_err(), "{refused:?}");
}

#[tokio::test]
async fn a_recording_is_refused_before_anything_is_sent() {
    let mock = server_here().await;
    let server = OwnServer::new(client(), config(&mock.uri(), Dialect::Ollama));
    let recording = PreparedInput {
        piece: PieceRef::Whole,
        mime: "audio/wav".into(),
        bytes: vec![0; 16].into(),
        file_name: "talk.wav".into(),
    };
    let refused = decide(&server, &recording, &questions()).await;
    assert!(
        matches!(refused, Err(ProviderError::Unsupported(_))),
        "{refused:?}"
    );
    assert!(bodies(&mock).await.is_empty());
}

/// A decision model that answers each question as the trial knows it, or wrongly: no, and
/// the option known for another.
struct Trial {
    right: bool,
}

/// The options the trial knows, and those a wrong model picks.
const KNOWN: [&str; 2] = ["letter", "4729"];
const WRONG: [&str; 2] = ["recipe", "1066"];

impl Respond for Trial {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let body: Value = request.body_json().unwrap_or_default();
        let (yes, picked) = if self.right {
            (0.9, KNOWN)
        } else {
            (0.2, WRONG)
        };
        let mut answers = serde_json::Map::new();
        for (key, q) in body["questions"].as_object().into_iter().flatten() {
            let answer = match q["type"].as_str() {
                Some("noul") => json!({ "type": "noul", "noul": yes }),
                Some("choice") => {
                    let options: Vec<&String> = q["criteria"]
                        .as_object()
                        .into_iter()
                        .flatten()
                        .map(|(k, _)| k)
                        .collect();
                    let rest = 0.2 / (options.len() - 1) as f64;
                    let probabilities: serde_json::Map<String, Value> = options
                        .iter()
                        .map(|o| {
                            let p = if picked.contains(&o.as_str()) {
                                0.8
                            } else {
                                rest
                            };
                            ((*o).clone(), json!(p))
                        })
                        .collect();
                    json!({ "type": "choice", "probabilities": probabilities })
                }
                _ => json!({ "type": "score",
                             "probabilities": { "0": 0.1, "1": 0.2, "2": 0.7 } }),
            };
            answers.insert(key.clone(), answer);
        }
        ResponseTemplate::new(200).set_body_json(json!({
            "model": MODEL, "answers": answers,
            "usage": { "input_tokens": 120, "output_tokens": 0 }
        }))
    }
}

async fn trial_server(right: bool) -> MockServer {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(Trial { right })
        .mount(&mock)
        .await;
    mock
}

#[tokio::test]
async fn a_model_that_answers_as_known_earns_quick_decisions() {
    let mock = trial_server(true).await;
    let server = config(&format!("{}/v1", mock.uri()), Dialect::OpenAi);
    let tried = try_decision(&client(), &server, MODEL, Some(true), None).await;
    assert!(tried.decides && tried.pictures, "{tried:?}");
    assert!(tried.failure.is_none() && tried.reasons.is_empty());
    let sent = bodies(&mock).await;
    assert_eq!(sent.len(), 2, "the letter, then the picture");
    assert!(
        sent[0]["state"]
            .as_str()
            .is_some_and(|s| s.contains("Tomas"))
    );
    assert!(
        sent[1]["images"][0]
            .as_str()
            .is_some_and(|i| i.starts_with("data:image/png"))
    );

    // A model its server does not say reads pictures is not shown one.
    let mock = trial_server(true).await;
    let server = config(&mock.uri(), Dialect::Ollama);
    let tried = try_decision(&client(), &server, MODEL, None, None).await;
    assert!(tried.decides && !tried.pictures);
    assert_eq!(tried.reasons[0].code, "decision_no_pictures");
    assert_eq!(bodies(&mock).await.len(), 1);
}

#[tokio::test]
async fn a_model_that_answers_wrongly_or_not_at_all_earns_nothing() {
    let mock = trial_server(false).await;
    let server = config(&mock.uri(), Dialect::Ollama);
    let tried = try_decision(&client(), &server, MODEL, Some(true), None).await;
    assert!(!tried.decides && !tried.pictures);
    assert_eq!(tried.reasons[0].code, "decision_wrong");
    assert_eq!(
        tried.reasons[0].words.as_deref(),
        Some("letter: no; kind: recipe")
    );

    // Not a decision model at all: a failure, worded as every provider's.
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": "model \"gemma3:4b\" does not support decisions"
        })))
        .mount(&mock)
        .await;
    let tried = try_decision(
        &client(),
        &config(&mock.uri(), Dialect::Ollama),
        MODEL,
        None,
        None,
    )
    .await;
    assert!(!tried.decides);
    assert!(tried.failure.is_some(), "{tried:?}");
}

#[tokio::test]
async fn a_listing_names_its_decision_models() {
    // llama.cpp's router, as its README at v1.2.0 shows a decision model not loaded.
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [
                { "id": "my-decision-model", "object": "model",
                  "architecture": { "input_modalities": ["text", "image"],
                                    "output_modalities": ["decisions"] },
                  "status": { "value": "unloaded" } },
                { "id": "writer", "object": "model",
                  "architecture": { "input_modalities": ["text"],
                                    "output_modalities": ["text"] } }
            ]
        })))
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
    let decides: Vec<(&str, bool)> = found
        .models
        .iter()
        .map(|m| (m.id.as_str(), m.decides))
        .collect();
    assert_eq!(decides, [("my-decision-model", true), ("writer", false)]);
    assert_eq!(found.models[0].vision, Some(true));

    // Ollama, by `decision` among a model's capabilities.
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.21" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "models": [{ "name": "nimble:latest", "model": "nimble:latest" }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "capabilities": ["decision"] })),
        )
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(found.models[0].decides);
}

/// Live-recorded Ollama 0.40.23 (Apple Silicon MLX, btsam2, 21 December 2026) fixtures for
/// `nemotron-3.5-decision:8b`: discovered as a text-only decision model (`decides: true`,
/// `vision: Some(false)`, `context: Some(131_072)`, `parameter_size: Some("8.5B")`) and passes
/// Kalamu's decision trial without pictures.
#[tokio::test]
async fn nemotron_3_5_decision_on_ollama_is_discovered_and_passes_the_trial() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.23" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_tags_nemotron_decision.json")),
        )
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_show_nemotron_decision.json")),
        )
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("systemone_ollama_nemotron.json")),
        )
        .mount(&mock)
        .await;

    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found.dialect, Dialect::Ollama);
    let nem = found
        .models
        .iter()
        .find(|m| m.id == "nemotron-3.5-decision:8b")
        .unwrap_or_else(|| panic!("{:?}", found.models));
    assert!(nem.decides);
    assert_eq!(nem.vision, Some(false));
    assert_eq!(nem.completion, Some(false));
    assert_eq!(nem.context, Some(131_072));
    assert_eq!(nem.parameter_size.as_deref(), Some("8.5B"));
    assert_eq!(nem.quantisation.as_deref(), Some("nvfp4"));

    let server = config(&mock.uri(), Dialect::Ollama);
    let tried = try_decision(
        &client(),
        &server,
        "nemotron-3.5-decision:8b",
        nem.vision,
        None,
    )
    .await;
    assert!(tried.decides && !tried.pictures, "{tried:?}");
    assert!(tried.failure.is_none());
    assert_eq!(tried.reasons[0].code, "decision_no_pictures");
}
