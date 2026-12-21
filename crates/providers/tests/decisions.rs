//! A quick decision through Google's Decisions API, against a local mock server: what each kind
//! of piece and question is sent as, and how each answer is read. The answers in
//! `fixtures/decisions/` were written from Google's documentation and the google-genai 3.11.0
//! types (December 2026), not captured from the live service: replace them with recorded ones
//! when a recording run is made.

use kalamu_core::decision::ChoiceOption;
use kalamu_core::{
    ApiKey, Batching, LanguageChoice, PieceRef, PreparedInput, Probabilities, ProcessRequest,
    Provider, ProviderError, Question, QuestionKind, QuestionSet, SetupOptions, StopSignal, Task,
    Tuning, YOUTUBE_LINK,
};
use kalamu_providers::{Gemini, client};
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const MODEL: &str = "gemini-decision-2";

fn fixture(name: &str) -> Value {
    let path = format!(
        "{}/tests/fixtures/decisions/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

/// Three questions about an archive page: a yes or no with what each means, a choice and a
/// scale.
fn questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            Question {
                key: "handwritten".into(),
                instructions: "Is this page handwritten?".into(),
                kind: QuestionKind::YesNo {
                    yes: Some("Written by hand, in ink or pencil.".into()),
                    no: Some("Typed or printed.".into()),
                },
            },
            Question {
                key: "kind".into(),
                instructions: "What kind of document is it?".into(),
                kind: QuestionKind::Choice {
                    options: ["letter", "register", "report"]
                        .map(|id| ChoiceOption {
                            id: id.into(),
                            description: if id == "register" {
                                "A list of entries, one per line.".into()
                            } else {
                                String::new()
                            },
                        })
                        .to_vec(),
                },
            },
            Question {
                key: "legible".into(),
                instructions: "How legible is it?".into(),
                kind: QuestionKind::Scale {
                    levels: ["Barely", "In part", "Fully"].map(String::from).to_vec(),
                },
            },
        ],
    }
}

fn picture() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/jpeg".into(),
        bytes: vec![0xff, 0xd8, 0xff, 0xe0].into(),
        file_name: "letter-p1.jpg".into(),
    }
}

fn pdf_page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(2),
        mime: "application/pdf".into(),
        bytes: b"%PDF-1.5 one page".to_vec().into(),
        file_name: "register-p2.pdf".into(),
    }
}

fn text() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: "Monsieur le Gouverneur, j'ai l'honneur de vous écrire."
            .as_bytes()
            .to_vec()
            .into(),
        file_name: "lettre.txt".into(),
    }
}

static STOP: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);
static LANGUAGES: LanguageChoice = LanguageChoice::Auto;
static OPTIONS: std::sync::LazyLock<SetupOptions> = std::sync::LazyLock::new(SetupOptions::default);

/// The tuning the engine sends for a set-up that chose `resolution`, or the model's default.
fn tuning(resolution: Option<&str>) -> Tuning {
    let catalog = kalamu_catalog::Catalog::bundled();
    let model = catalog.model(&kalamu_core::ProviderId::new("gemini"), MODEL);
    let mut tuning = model
        .map(|m| m.tuning(Task::QuickDecision, None))
        .unwrap_or_default();
    if let Some(chosen) = resolution {
        tuning.image_detail = Some(chosen.to_string());
    }
    tuning
}

fn request<'a>(
    model: &'a str,
    input: &'a PreparedInput,
    questions: &'a QuestionSet,
    tuning: &'a Tuning,
) -> ProcessRequest<'a> {
    ProcessRequest {
        task: Task::QuickDecision,
        model,
        prompt: "",
        user_prompt: "",
        input,
        languages: &LANGUAGES,
        options: &OPTIONS,
        tuning,
        analysis: None,
        questions: Some(questions),
        stop: &STOP,
    }
}

async fn server_answering(status: u16, body: Value) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/decisions"))
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    server
}

/// The one request the server received, as JSON.
async fn sent(server: &MockServer) -> Value {
    let received: Vec<Request> = server.received_requests().await.unwrap_or_default();
    received
        .first()
        .and_then(|r| serde_json::from_slice(&r.body).ok())
        .unwrap_or_default()
}

#[tokio::test]
async fn a_picture_is_sent_with_its_questions_and_each_kind_is_read_as_probabilities() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/decisions"))
        .and(header("x-goog-api-key", "k"))
        .and(body_partial_json(json!({
            "model": MODEL,
            "input": [{ "type": "image", "mime_type": "image/jpeg", "resolution": "low" }],
            "questions": {
                "handwritten": {
                    "type": "noul",
                    "instructions": "Is this page handwritten?",
                    "criteria": {
                        "true_description": "Written by hand, in ink or pencil.",
                        "false_description": "Typed or printed."
                    }
                },
                "kind": {
                    "type": "choice",
                    "criteria": {
                        "letter": "",
                        "register": "A list of entries, one per line.",
                        "report": ""
                    }
                },
                "legible": { "type": "score", "criteria": ["Barely", "In part", "Fully"] }
            }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("answers.json")))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (input, set, tuned) = (picture(), questions(), tuning(Some("low")));
    let out = gemini
        .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    // Inline, as base64, never as a Files API address.
    let body = sent(&server).await;
    assert_eq!(body["input"][0]["data"], "/9j/4A==");
    assert!(body["input"][0].get("uri").is_none());
    // In the question set's order, probabilities alone.
    let keys: Vec<&str> = out.decisions.iter().map(|d| d.key.as_str()).collect();
    assert_eq!(keys, ["handwritten", "kind", "legible"]);
    assert_eq!(out.decisions[0].answer, Probabilities::YesNo { yes: 0.93 });
    assert_eq!(
        out.decisions[1].answer,
        Probabilities::Choice {
            options: [("letter", 0.81), ("register", 0.04), ("report", 0.15)]
                .map(|(k, p)| (k.to_string(), p))
                .into()
        }
    );
    // A score's levels in the question's order, whatever order its keys were written in.
    assert_eq!(
        out.decisions[2].answer,
        Probabilities::Scale {
            levels: vec![0.08, 0.22, 0.7]
        }
    );
    assert_eq!(set.check_answers(&out.decisions), Ok(()));
    // Billed for what it read; a decision writes nothing.
    assert_eq!((out.usage.input_tokens, out.usage.output_tokens), (742, 0));
    assert!(out.text.is_empty());
    // Google's own confidence, choice and score are not kept.
    let stored = serde_json::to_string(&out.decisions).unwrap_or_default();
    assert!(
        !stored.contains("confidence") && !stored.contains("1.62"),
        "{stored}"
    );
}

#[tokio::test]
async fn a_pdf_page_asks_for_its_picture_alone_and_a_text_goes_without_its_name() {
    let server = server_answering(200, fixture("answers.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (page, set, default) = (pdf_page(), questions(), tuning(None));
    let read = gemini
        .process(&ApiKey::new("k"), request(MODEL, &page, &set, &default))
        .await;
    assert!(read.is_ok(), "{read:?}");
    let body = sent(&server).await;
    assert_eq!(
        body["input"][0],
        json!({
            "type": "document",
            "data": "JVBERi0xLjUgb25lIHBhZ2U=",
            "mime_type": "application/pdf",
            "resolution": "medium",
            "processing": { "type": "static", "page_options": { "content_layers": ["page_image"] } }
        }),
        "the model's default resolution, and the page's picture without its text layer"
    );
    // What the record says was sent is what was sent.
    let settings = gemini.sent_settings(&request(MODEL, &page, &set, &default), false);
    let named: Vec<(&str, &str)> = settings
        .iter()
        .map(|s| (s.name.as_str(), s.value.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("input.resolution", "medium"),
            ("input.processing.page_options.content_layers", "page_image")
        ]
    );
    assert_eq!(
        gemini.request_settings(Task::QuickDecision, MODEL, &tuning(Some("high"))),
        [
            kalamu_core::RequestSetting::new("input.resolution", "high"),
            kalamu_core::RequestSetting::new(
                "input.processing.page_options.content_layers",
                "page_image"
            ),
        ]
    );

    let server = server_answering(200, fixture("answers.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let words = text();
    let read = gemini
        .process(&ApiKey::new("k"), request(MODEL, &words, &set, &default))
        .await;
    assert!(read.is_ok(), "{read:?}");
    let body = sent(&server).await;
    assert_eq!(
        body["input"],
        json!([{ "type": "text", "text": "Monsieur le Gouverneur, j'ai l'honneur de vous écrire." }])
    );
    assert!(
        gemini
            .sent_settings(&request(MODEL, &words, &set, &default), false)
            .is_empty()
    );
}

/// Blocked input, as a 400 naming the filter or a 200 with feedback: a refusal for the piece,
/// worded as Gemini's other refusals are, never tried again.
#[tokio::test]
async fn blocked_input_is_refused_for_the_piece_in_either_form() {
    let (input, set, tuned) = (picture(), questions(), tuning(None));
    for (status, answer) in [
        (400, fixture("blocked_400.json")),
        (200, fixture("blocked_feedback.json")),
    ] {
        let server = server_answering(status, answer).await;
        let gemini = Gemini::with_base_url(client(), &server.uri());
        let refused = gemini
            .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
            .await;
        match &refused {
            Err(
                e @ ProviderError::Blocked {
                    reason,
                    usage: None,
                },
            ) => {
                assert!(
                    reason.contains("Gemini's own safety check stopped it"),
                    "{reason}"
                );
                assert!(reason.contains("No setting changes this"), "{reason}");
                assert!(!e.is_retryable() && !e.is_fatal_for_job());
            }
            other => panic!("not a refusal ({status}): {other:?}"),
        }
    }
    // Another 400 is the request's fault, as for every call.
    let server = server_answering(
        400,
        json!({ "error": { "code": 400, "message": "Too many questions.", "status": "INVALID_ARGUMENT" } }),
    )
    .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let refused = gemini
        .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
        .await;
    assert!(
        matches!(&refused, Err(ProviderError::InvalidRequest(m)) if m.contains("Too many questions")),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_rate_limit_is_waited_out_and_a_broken_answer_asked_again() {
    let (input, set, tuned) = (picture(), questions(), tuning(None));
    let server = server_answering(429, fixture("rate_limited.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let limited = gemini
        .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
        .await;
    match &limited {
        Err(e @ ProviderError::RateLimited { retry_after, .. }) => {
            assert_eq!(retry_after.map(|d| d.as_secs()), Some(7));
            assert!(e.is_retryable());
        }
        other => panic!("not a rate limit: {other:?}"),
    }

    let server = server_answering(200, fixture("malformed.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let broken = gemini
        .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
        .await;
    match &broken {
        Err(e @ ProviderError::InvalidAnswer { reason, usage }) => {
            assert!(
                reason.contains("\"handwritten\" cannot be read"),
                "{reason}"
            );
            // Billed, so the job's cost counts it, and asked again.
            assert_eq!(usage.input_tokens, 600);
            assert!(e.is_retryable());
        }
        other => panic!("not a broken answer: {other:?}"),
    }

    // An answer that leaves a question out is read as it is: the engine's check refuses it.
    let mut partial = fixture("answers.json");
    if let Some(answers) = partial["answers"].as_object_mut() {
        answers.remove("legible");
    }
    let server = server_answering(200, partial).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let out = gemini
        .process(&ApiKey::new("k"), request(MODEL, &input, &set, &tuned))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(set.check_answers(&out.decisions).is_err());
}

#[tokio::test]
async fn audio_video_and_youtube_links_are_sent_as_documented() {
    let set = questions();
    let tuned = tuning(Some("low"));

    // Audio recording: inline base64, no resolution setting.
    let server = server_answering(200, fixture("answers.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let audio = PreparedInput {
        piece: PieceRef::Segment {
            index: 0,
            start_ms: 0,
            end_ms: 15_000,
        },
        mime: "audio/ogg".into(),
        bytes: b"OggS".to_vec().into(),
        file_name: "interview-01.ogg".into(),
    };
    assert!(
        gemini
            .process(&ApiKey::new("k"), request(MODEL, &audio, &set, &tuned))
            .await
            .is_ok()
    );
    let body = sent(&server).await;
    assert_eq!(
        body["input"],
        json!([{ "type": "audio", "data": "T2dnUw==", "mime_type": "audio/ogg" }])
    );
    assert!(
        gemini
            .sent_settings(&request(MODEL, &audio, &set, &tuned), false)
            .is_empty()
    );

    // Video file: inline base64 with resolution.
    let server = server_answering(200, fixture("answers.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let video = PreparedInput {
        piece: PieceRef::Whole,
        mime: "video/mp4".into(),
        bytes: b"ftyp".to_vec().into(),
        file_name: "clip.mp4".into(),
    };
    assert!(
        gemini
            .process(&ApiKey::new("k"), request(MODEL, &video, &set, &tuned))
            .await
            .is_ok()
    );
    let body = sent(&server).await;
    assert_eq!(
        body["input"],
        json!([{ "type": "video", "data": "ZnR5cA==", "mime_type": "video/mp4", "resolution": "low" }])
    );
    assert_eq!(
        gemini.sent_settings(&request(MODEL, &video, &set, &tuned), false),
        [kalamu_core::RequestSetting::new("input.resolution", "low")]
    );

    // YouTube link: URI video block with resolution.
    let server = server_answering(200, fixture("answers.json")).await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let yt = PreparedInput {
        piece: PieceRef::Whole,
        mime: YOUTUBE_LINK.into(),
        bytes: b"https://www.youtube.com/watch?v=dQw4w9WgXcQ"
            .to_vec()
            .into(),
        file_name: "video".into(),
    };
    assert!(
        gemini
            .process(&ApiKey::new("k"), request(MODEL, &yt, &set, &tuned))
            .await
            .is_ok()
    );
    let body = sent(&server).await;
    assert_eq!(
        body["input"],
        json!([{
            "type": "video",
            "uri": "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            "mime_type": "video/mp4",
            "resolution": "low"
        }])
    );
    assert_eq!(
        gemini.sent_settings(&request(MODEL, &yt, &set, &tuned), false),
        [kalamu_core::RequestSetting::new("input.resolution", "low")]
    );
}

#[test]
fn gemini_reads_what_the_catalogue_says_its_decision_models_read_and_never_batches_them() {
    let gemini = Gemini::new(client());
    let catalog = kalamu_catalog::Catalog::bundled();
    let accepted = gemini.accepted_inputs(Task::QuickDecision);
    for model in catalog.decision_models() {
        if model.0.provider.as_str() == "gemini" {
            for input in &model.0.inputs {
                assert!(accepted.contains(&input.as_str()), "{input}");
            }
            assert!(!gemini.batches(Task::QuickDecision, &model.0.id));
        }
    }
    assert!(accepted.iter().any(|m| m.starts_with("audio/")));
    assert!(
        accepted
            .iter()
            .any(|m| m.starts_with("video/") && *m != YOUTUBE_LINK)
    );
    assert!(accepted.contains(&YOUTUBE_LINK));
}
