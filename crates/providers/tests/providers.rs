//! Each provider against a local mock server: the request must carry the settings ported from
//! the Python pipelines, and the provider's response must parse into text, usage and model
//! version. Response bodies in `fixtures/` follow each API's documented shape; replace them
//! with recorded responses when live keys are available for a recording run.

use kalamu_core::{
    AnalysisSchema, ApiKey, CutReason, Field, FieldKind, FieldValue, LanguageChoice, LanguageCode,
    PieceRef, PreparedInput, ProcessOutput, ProcessRequest, Provider, ProviderError, SetupOptions,
    StopSignal, Task, Tuning, YOUTUBE_LINK,
};
use kalamu_providers::{Anthropic, Gemini, Mistral, OpenAi, client};
use wiremock::matchers::{body_partial_json, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> serde_json::Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "application/pdf".into(),
        bytes: b"%PDF-1.5 fake".to_vec().into(),
        file_name: "lettre-p1.pdf".into(),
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

/// What every provider's structured output returns for the analysis below.
const ANALYSIS_JSON: &str =
    r#"{"summary":"Réunion de 200 fidèles à Bamako.","keywords":["Bamako","mosquée"]}"#;

/// A summary and keywords, as the shipped research preset asks for.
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

fn audio() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Segment {
            index: 0,
            start_ms: 0,
            end_ms: 60_000,
        },
        mime: "audio/mpeg".into(),
        bytes: vec![0u8; 64].into(),
        file_name: "entretien.mp3".into(),
    }
}

fn request<'a>(
    task: Task,
    model: &'a str,
    input: &'a PreparedInput,
    languages: &'a LanguageChoice,
    options: &'a SetupOptions,
) -> ProcessRequest<'a> {
    ProcessRequest {
        questions: None,
        task,
        model,
        prompt: "Transcribe diplomatically.",
        user_prompt: "Transcribe this page.",
        input,
        languages,
        options,
        tuning: tuning(task, model),
        analysis: (task == Task::Analysis).then(|| &*FIELDS),
        stop: &STOP,
    }
}

/// A model the catalogue lacks: each provider's own settings.
static TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::default);

/// What the engine sends each model the bundled catalogue lists, for each task: the suggested
/// level, the output limit and the abilities that shape the request.
static CATALOGUED: std::sync::LazyLock<Vec<(Task, String, Tuning)>> =
    std::sync::LazyLock::new(|| {
        let catalog = kalamu_catalog::Catalog::bundled();
        let tasks = [
            Task::TextExtraction,
            Task::AudioTranscription,
            Task::Analysis,
            Task::Contents,
            Task::TextCorrection,
            Task::Translation,
        ];
        catalog
            .models
            .iter()
            .flat_map(|m| tasks.map(|task| (task, m.id.clone(), m.tuning(task, None))))
            .collect()
    });

/// The tuning the engine sends `model` for `task`: the catalogue's, or a provider's own
/// settings for a model the catalogue lacks.
fn tuning(task: Task, model: &str) -> &'static Tuning {
    CATALOGUED
        .iter()
        .find(|(t, m, _)| *t == task && m == model)
        .map_or(&*TUNING, |(_, _, tuning)| tuning)
}

/// Cloud providers ignore the stop signal; one shared, never-set signal will do.
static STOP: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);

#[tokio::test]
async fn gemini_sends_pages_at_high_resolution_and_reads_the_text() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.8-flash:streamGenerateContent"))
        .and(header("x-goog-api-key", "test-key"))
        .and(body_partial_json(serde_json::json!({
            "systemInstruction": { "parts": [{ "text": "Transcribe diplomatically." }] },
            "contents": [{ "parts": [
                { "inlineData": { "mimeType": "application/pdf" } },
                { "text": "Transcribe this page." }
            ]}],
            "generationConfig": {
                "mediaResolution": "MEDIA_RESOLUTION_HIGH",
                "thinkingConfig": { "thinkingLevel": "low" }
            },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("gemini_ok.json")))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = gemini
        .process(
            &ApiKey::new("test-key"),
            request(
                Task::TextExtraction,
                "gemini-3.8-flash",
                &input,
                &langs,
                &opts,
            ),
        )
        .await;
    let out = out.unwrap_or_default();
    assert_eq!(out.text, "Bamako, le 3 mai 1957\nMonsieur le Gouverneur,");
    assert_eq!(out.usage.input_tokens, 1290);
    assert_eq!(out.usage.output_tokens, 48 + 120);
    assert_eq!(out.model_version.as_deref(), Some("gemini-3.8-flash-001"));

    // Not logged in the account's project, whatever the project's setting; every filter Google
    // lets a request adjust turned off, and none it no longer takes (civic integrity).
    let sent: serde_json::Value = server
        .received_requests()
        .await
        .unwrap_or_default()
        .last()
        .and_then(|r| serde_json::from_slice(&r.body).ok())
        .unwrap_or_default();
    assert_eq!(sent["store"], false, "{sent}");
    assert_eq!(
        sent["safetySettings"],
        serde_json::json!([
            { "category": "HARM_CATEGORY_HARASSMENT", "threshold": "OFF" },
            { "category": "HARM_CATEGORY_HATE_SPEECH", "threshold": "OFF" },
            { "category": "HARM_CATEGORY_SEXUALLY_EXPLICIT", "threshold": "OFF" },
            { "category": "HARM_CATEGORY_DANGEROUS_CONTENT", "threshold": "OFF" },
            { "category": "HARM_CATEGORY_JAILBREAK", "threshold": "OFF" },
        ])
    );
    let settings = format!(
        "{:?}",
        gemini.request_settings(Task::TextExtraction, "gemini-3.8-flash", &Tuning::default())
    );
    assert!(settings.contains("store"), "{settings}");
}

/// A piece Gemini cannot take inline is refused before anything is sent, at its own limit: a
/// PDF above 50 MB, another file above 72 MB.
#[tokio::test]
async fn gemini_refuses_a_piece_above_its_inline_limit_before_sending() {
    let server = MockServer::start().await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let pdf = PreparedInput {
        bytes: vec![b'%'; 50_000_001].into(),
        ..page()
    };
    let refused = gemini
        .process(
            &ApiKey::new("k"),
            request(
                Task::TextExtraction,
                "gemini-3.8-flash",
                &pdf,
                &langs,
                &opts,
            ),
        )
        .await;
    let Err(ProviderError::InvalidRequest(message)) = refused else {
        panic!("not refused: {refused:?}");
    };
    assert!(message.contains("a PDF of up to 50 MB"), "{message}");
    let picture = PreparedInput {
        bytes: vec![0; 72_000_001].into(),
        mime: "image/png".into(),
        ..page()
    };
    let refused = gemini
        .process(
            &ApiKey::new("k"),
            request(
                Task::TextExtraction,
                "gemini-3.8-flash",
                &picture,
                &langs,
                &opts,
            ),
        )
        .await;
    assert!(
        matches!(&refused, Err(ProviderError::InvalidRequest(m)) if m.contains("72 MB")),
        "{refused:?}"
    );
    assert!(
        server
            .received_requests()
            .await
            .unwrap_or_default()
            .is_empty()
    );
}

/// The registry reaches a provider at the address it is handed, the others where they always
/// are, in the same order as without addresses.
#[tokio::test]
async fn the_registry_reaches_a_provider_at_the_address_handed_to_it() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.8-flash:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("gemini_ok.json")))
        .expect(1)
        .mount(&server)
        .await;
    let addresses = kalamu_providers::Addresses::default().with("gemini", server.uri());
    assert_eq!(addresses.of("gemini"), Some(server.uri().as_str()));
    assert_eq!(addresses.of("openai"), None);
    assert!(kalamu_providers::Addresses::default().is_empty());

    let ids = |providers: &[std::sync::Arc<dyn Provider>]| {
        providers.iter().map(|p| p.id()).collect::<Vec<_>>()
    };
    let at = kalamu_providers::registry_at(client(), &addresses);
    assert_eq!(ids(&at), ids(&kalamu_providers::registry(client())));
    let embedders = kalamu_providers::embedders_at(client(), &addresses);
    assert_eq!(embedders.len(), kalamu_providers::embedders(client()).len());

    let Some(gemini) = at.iter().find(|p| p.id().as_str() == "gemini") else {
        panic!("no Gemini in the registry");
    };
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = gemini
        .process(
            &ApiKey::new("test-key"),
            request(
                Task::TextExtraction,
                "gemini-3.8-flash",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.text, "Bamako, le 3 mai 1957\nMonsieur le Gouverneur,");
}

#[tokio::test]
async fn gemini_rate_limits_and_recitation_are_reported() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/limited:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(429).set_body_json(serde_json::json!({
            "error": { "code": 429, "message": "Quota exceeded. Please retry in 7s.", "status": "RESOURCE_EXHAUSTED" }
        })))
        .mount(&server)
        .await;
    // A per-minute limit worded as an exceeded quota, as documented/remembered, to be replaced
    // by a captured answer (#270): waited out, not a stopped job.
    Mock::given(method("POST"))
        .and(path("/models/perminute:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(429).set_body_json(serde_json::json!({
            "error": {
                "code": 429,
                "message": "You exceeded your current quota, please check your plan and billing details. For more information on this error, head to: https://ai.google.dev/gemini-api/docs/rate-limits. To monitor your current usage, head to: https://ai.dev/usage?tab=rate-limit. \n* Quota exceeded for metric: generativelanguage.googleapis.com/generate_content_paid_tier_input_token_count, limit: 1000000, model: gemini-3.8-flash\nPlease retry in 33.5s.",
                "status": "RESOURCE_EXHAUSTED"
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/withholds:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "promptFeedback": { "blockReason": "OTHER" },
            "usageMetadata": { "promptTokenCount": 1290 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/recites:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{ "finishReason": "RECITATION", "content": { "parts": [] } }],
            "usageMetadata": { "promptTokenCount": 1290, "candidatesTokenCount": 240 }
        })))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let limited = gemini
        .process(
            &key,
            request(Task::TextExtraction, "limited", &input, &langs, &opts),
        )
        .await;
    assert!(matches!(
        limited,
        Err(ProviderError::RateLimited { retry_after: Some(d), .. }) if d.as_secs() == 7
    ));
    let per_minute = gemini
        .process(
            &key,
            request(Task::TextExtraction, "perminute", &input, &langs, &opts),
        )
        .await;
    assert!(
        matches!(
            per_minute,
            Err(ProviderError::RateLimited { retry_after: Some(d), .. })
                if d == std::time::Duration::from_secs_f64(33.5)
        ),
        "{per_minute:?}"
    );
    let recites = gemini
        .process(
            &key,
            request(Task::TextExtraction, "recites", &input, &langs, &opts),
        )
        .await;
    // Stopped after it wrote: what the response counted is billed, for the job's cost.
    let billed = recites.as_ref().err().and_then(ProviderError::billed);
    assert_eq!(
        billed.map(|u| (u.input_tokens, u.output_tokens)),
        Some((1290, 240)),
        "{recites:?}"
    );
    // A refusal Gemini gives no reason for says so, and what to do instead.
    let withheld = gemini
        .process(
            &key,
            request(Task::TextExtraction, "withholds", &input, &langs, &opts),
        )
        .await;
    assert!(
        matches!(
            withheld,
            Err(ProviderError::Blocked { reason: m, usage: None }) if m.contains("no reason (OTHER)") && m.contains("another model")
        ),
        "nothing counted, nothing billed"
    );
}

fn youtube() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: YOUTUBE_LINK.into(),
        bytes: b"https://www.youtube.com/watch?v=dQw4w9WgXcQ"
            .to_vec()
            .into(),
        file_name: "youtube-dQw4w9WgXcQ".into(),
    }
}

#[tokio::test]
async fn gemini_reads_youtube_videos_from_their_link_at_low_resolution() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.8-flash:streamGenerateContent"))
        .and(body_partial_json(serde_json::json!({
            "contents": [{ "parts": [
                { "fileData": { "fileUri": "https://www.youtube.com/watch?v=dQw4w9WgXcQ" } },
                { "text": "Transcribe this page." }
            ]}],
            "generationConfig": { "mediaResolution": "MEDIA_RESOLUTION_LOW" },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("gemini_ok.json")))
        .mount(&server)
        .await;
    let refusal = |status: u16, message: &str| {
        ResponseTemplate::new(status).set_body_json(serde_json::json!({
            "error": { "code": status, "message": message }
        }))
    };
    Mock::given(method("POST"))
        .and(path("/models/private:streamGenerateContent"))
        .respond_with(refusal(403, "The caller does not have permission"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/removed:streamGenerateContent"))
        .respond_with(refusal(400, "Video not found or unavailable."))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/badkey:streamGenerateContent"))
        .respond_with(refusal(
            400,
            "API key not valid. Please pass a valid API key.",
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/long:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{ "finishReason": "MAX_TOKENS",
                "content": { "parts": [{ "text": "[00:00:01] Bonjour." }] } }]
        })))
        .mount(&server)
        .await;
    // Gemini 4's stop at the most one request writes, when more was asked for.
    Mock::given(method("POST"))
        .and(path("/models/hop:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{ "finishReason": "CONTINUATION", "continuationToken": "t",
                "content": { "parts": [{ "text": "[00:00:01] Bonjour." }] } }]
        })))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (youtube(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let run = |model: &'static str| {
        gemini.process(
            &key,
            request(Task::AudioTranscription, model, &input, &langs, &opts),
        )
    };
    let out = run("gemini-3.8-flash").await.unwrap_or_default();
    assert_eq!(
        out.text,
        "Bamako, le 3 mai 1957
Monsieur le Gouverneur,"
    );
    // A private video is the video's problem, not the key's: the job goes on.
    assert!(matches!(
        run("private").await,
        Err(ProviderError::InvalidRequest(m)) if m.contains("private or unlisted")
    ));
    assert!(matches!(
        run("removed").await,
        Err(ProviderError::InvalidRequest(m)) if m.contains("removed")
    ));
    assert!(matches!(run("badkey").await, Err(ProviderError::Auth(_))));
    for cut_off in ["long", "hop"] {
        assert!(matches!(
            run(cut_off).await,
            Err(ProviderError::Unusable { reason, .. }) if reason.contains("too long")
        ));
    }
}

/// A YouTube video analysed (a visual description, a summary, #476): sent as its link at low
/// resolution, as for a transcript, under the fields' schema, and its answer read into them; a
/// video too long for one answer says so in the words of an analysis.
#[tokio::test]
async fn gemini_analyses_a_youtube_video_from_its_link() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-4-hydrogen:streamGenerateContent"))
        .and(body_partial_json(serde_json::json!({
            "contents": [{ "parts": [
                { "fileData": { "fileUri": "https://www.youtube.com/watch?v=dQw4w9WgXcQ" } },
                { "text": "Transcribe this page." }
            ]}],
            "generationConfig": {
                "mediaResolution": "MEDIA_RESOLUTION_LOW",
                "responseMimeType": "application/json",
            },
            "store": false,
        })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("gemini_youtube_analysis.json")),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/long:streamGenerateContent"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{ "finishReason": "MAX_TOKENS",
                "content": { "parts": [{ "text": "{\"summary\": \"[00:00:00] A lec" }] } }]
        })))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    assert!(
        gemini
            .accepted_inputs(Task::Analysis)
            .contains(&YOUTUBE_LINK)
    );
    // Only an analysis reads a video among the tasks that answer in fields.
    for task in [Task::Contents, Task::TextCorrection, Task::Translation] {
        assert!(!gemini.accepted_inputs(task).contains(&YOUTUBE_LINK));
    }
    let (input, langs, opts) = (youtube(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let out = gemini
        .process(
            &key,
            request(Task::Analysis, "gemini-4-hydrogen", &input, &langs, &opts),
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let summary = out.fields.iter().find(|f| f.key == "summary");
    assert!(
        matches!(summary.map(|f| &f.value), Some(FieldValue::Text(t)) if t.starts_with("[00:00:00] A lecture")),
        "{:?}",
        out.fields
    );
    assert_eq!(out.usage.input_tokens, 171_000);
    let long = gemini
        .process(&key, request(Task::Analysis, "long", &input, &langs, &opts))
        .await;
    assert!(
        matches!(&long, Err(ProviderError::Unusable { reason, .. }) if reason.contains("too long to read") && reason.starts_with("the answer")),
        "{long:?}"
    );
}

#[tokio::test]
async fn claude_uses_the_current_api_version_and_skips_thinking_blocks() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(header("x-api-key", "test-key"))
        .and(header("anthropic-version", "2026-10-21"))
        .and(header("anthropic-beta", "server-side-fallback-2026-07-01"))
        .and(body_partial_json(serde_json::json!({
            "model": "claude-opus-5-5",
            "system": [{
                "type": "text",
                "text": "Transcribe diplomatically.",
                "cache_control": { "type": "ephemeral" },
            }],
            "output_config": { "effort": "low" },
            "fallbacks": "default",
            "messages": [{ "role": "user", "content": [
                { "type": "document", "source": { "type": "base64", "media_type": "application/pdf" } },
                { "type": "text", "text": "Transcribe this page." }
            ]}],
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("anthropic_ok.json")))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = claude
        .process(
            &ApiKey::new("test-key"),
            request(
                Task::TextExtraction,
                "claude-opus-5-5",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.text, "بسم الله الرحمن الرحيم");
    assert_eq!(out.model_version.as_deref(), Some("claude-opus-5-5"));
    assert_eq!(out.usage.output_tokens, 31);
    // Claude counts cached input apart; Kalamu's total includes it.
    assert_eq!(out.usage.input_tokens, 2105);
    assert_eq!(out.usage.cached_input_tokens, 800);
}

fn sse(name: &str) -> ResponseTemplate {
    let body = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(name),
    )
    .unwrap_or_default();
    ResponseTemplate::new(200).set_body_raw(body, "text/event-stream")
}

/// A request sent on its own is streamed, so a long answer is not cut off by a limit on the
/// whole request; the events are put back together into the message.
#[tokio::test]
async fn claude_streams_its_answer_and_it_reads_as_a_whole_one() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(header("accept", "text/event-stream"))
        .and(body_partial_json(serde_json::json!({
            "model": "claude-opus-5-5",
            "stream": true,
        })))
        .respond_with(sse("anthropic_stream.sse"))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = claude
        .process(
            &ApiKey::new("k"),
            request(
                Task::TextExtraction,
                "claude-opus-5-5",
                &input,
                &langs,
                &opts,
            ),
        )
        .await;
    let Ok(out) = out else {
        panic!("{out:?}");
    };
    assert_eq!(out.text, "بسم الله الرحمن الرحيم");
    assert_eq!(out.model_version.as_deref(), Some("claude-opus-5-5"));
    assert_eq!(out.usage.output_tokens, 31);
    assert_eq!(out.usage.input_tokens, 2105);
    assert_eq!(out.usage.cached_input_tokens, 800);
    assert!(out.usage.attempts.is_empty());
}

/// Claude Fable declined part-way and Claude Opus 5.5 went on from its text: the answer is
/// both, provenance names Opus, and each attempt is kept with its model to be priced at its own
/// prices (the refusal wrote output, so it is billed whatever its category).
#[tokio::test]
async fn a_fallback_mid_answer_is_read_whole_and_billed_by_attempt() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(header("anthropic-beta", "server-side-fallback-2026-07-01"))
        .and(body_partial_json(
            serde_json::json!({ "fallbacks": "default", "stream": true }),
        ))
        .respond_with(sse("anthropic_stream_fallback.sse"))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let mut asked = request(
        Task::TextExtraction,
        "claude-fable-5-2",
        &input,
        &langs,
        &opts,
    );
    let tuning = Tuning {
        refusal_fallback: true,
        ..Tuning::default()
    };
    asked.tuning = &tuning;
    let out = claude.process(&ApiKey::new("k"), asked).await;
    let Ok(out) = out else {
        panic!("{out:?}");
    };
    assert_eq!(out.text, "Le registre de la paroisse");
    assert_eq!(out.model_version.as_deref(), Some("claude-opus-5-5"));
    let models: Vec<&str> = out
        .usage
        .attempts
        .iter()
        .map(|a| a.model.as_str())
        .collect();
    assert_eq!(models, ["claude-fable-5-2", "claude-opus-5-5"]);
    assert_eq!(out.usage.input_tokens, 4010);
    assert_eq!(out.usage.output_tokens, 700);
}

/// A refusal before any output is billed only in the categories Anthropic bills: after a
/// fallback, a `cyber` refusal's attempt costs nothing and only the answer is kept.
#[tokio::test]
async fn a_refusal_before_any_output_is_billed_only_in_billed_categories() {
    let server = MockServer::start().await;
    let iterations = |declined_out: u64| {
        serde_json::json!([
            { "type": "message", "model": "claude-sonnet-5-5", "input_tokens": 900,
              "output_tokens": declined_out },
            { "type": "fallback_message", "model": "claude-sonnet-5", "input_tokens": 900,
              "output_tokens": 50 },
        ])
    };
    let answered = |category: &str| {
        serde_json::json!({
            "type": "message", "model": "claude-sonnet-5",
            "content": [
                { "type": "fallback", "from": { "model": "claude-sonnet-5-5" },
                  "to": { "model": "claude-sonnet-5" },
                  "trigger": { "type": "refusal", "category": category } },
                { "type": "text", "text": "Texte" },
            ],
            "stop_reason": "end_turn", "stop_details": null,
            "usage": { "input_tokens": 900, "output_tokens": 50, "iterations": iterations(0) },
        })
    };
    for (model, category) in [("cyber", "cyber"), ("bio", "bio")] {
        Mock::given(method("POST"))
            .and(path("/messages"))
            .and(body_partial_json(serde_json::json!({ "model": model })))
            .respond_with(ResponseTemplate::new(200).set_body_json(answered(category)))
            .mount(&server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_partial_json(serde_json::json!({ "model": "general" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "type": "message", "model": "general", "content": [],
            "stop_reason": "refusal",
            "stop_details": { "type": "refusal", "category": "general_harms" },
            "usage": { "input_tokens": 1500, "output_tokens": 0 }
        })))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let run = |model| {
        claude.process(
            &key,
            request(Task::TextExtraction, model, &input, &langs, &opts),
        )
    };
    let cyber = run("cyber").await.unwrap_or_default();
    let models: Vec<&str> = cyber
        .usage
        .attempts
        .iter()
        .map(|a| a.model.as_str())
        .collect();
    assert_eq!(
        models,
        ["claude-sonnet-5"],
        "a cyber refusal before output is free"
    );
    assert_eq!(cyber.usage.input_tokens, 900);
    let bio = run("bio").await.unwrap_or_default();
    assert_eq!(bio.usage.attempts.len(), 2, "a bio refusal is billed");
    assert_eq!(bio.usage.input_tokens, 1800);
    let general = run("general").await;
    assert!(
        matches!(&general, Err(ProviderError::Blocked { usage: None, .. })),
        "{general:?}"
    );
}

#[tokio::test]
async fn claude_refusals_and_credit_errors_are_told_apart() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_partial_json(serde_json::json!({ "model": "refuses" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "type": "message", "model": "refuses", "content": [],
            "stop_reason": "refusal", "stop_details": { "type": "refusal", "category": null },
            "usage": { "input_tokens": 1500, "output_tokens": 12 }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_partial_json(serde_json::json!({ "model": "broke" })))
        .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!({
            "type": "error",
            "error": { "type": "invalid_request_error", "message": "Your credit balance is too low to access the Anthropic API." }
        })))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let refused = claude
        .process(
            &key,
            request(Task::TextExtraction, "refuses", &input, &langs, &opts),
        )
        .await;
    assert!(
        matches!(
            &refused,
            Err(ProviderError::Blocked { usage: Some(u), .. }) if u.output_tokens == 12
        ),
        "Claude bills a refusal's tokens: {refused:?}"
    );
    let broke = claude
        .process(
            &key,
            request(Task::TextExtraction, "broke", &input, &langs, &opts),
        )
        .await;
    assert!(matches!(&broke, Err(e) if e.is_fatal_for_job()));
}

#[tokio::test]
async fn openai_sends_pdf_pages_as_input_files() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/responses"))
        .and(header("authorization", "Bearer test-key"))
        .and(body_partial_json(serde_json::json!({
            "model": "gpt-6.1-sol",
            // Cached up to the instructions only, so the page is never written to the cache.
            "prompt_cache_options": { "mode": "explicit" },
            "input": [
                { "role": "developer", "content": [{
                    "type": "input_text",
                    "text": "Transcribe diplomatically.",
                    "prompt_cache_breakpoint": { "mode": "explicit" },
                }]},
                { "role": "user", "content": [
                    { "type": "input_file", "filename": "lettre-p1.pdf" },
                    { "type": "input_text", "text": "Transcribe this page." }
                ]},
            ],
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("openai_ok.json")))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = openai
        .process(
            &ApiKey::new("test-key"),
            request(Task::TextExtraction, "gpt-6.1-sol", &input, &langs, &opts),
        )
        .await
        .unwrap_or_default();
    assert_eq!(
        out.text,
        "RÉPUBLIQUE DU NIGER\nFraternité – Travail – Progrès"
    );
    assert_eq!(out.usage.input_tokens, 1500);
}

#[tokio::test]
async fn openai_diarized_transcripts_become_segments() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("openai_diarized.json")))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let langs = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    let (input, opts) = (audio(), SetupOptions::default());
    let out = openai
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "gpt-4o-transcribe-diarize",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.segments.len(), 2);
    assert_eq!(out.segments[1].speaker.as_deref(), Some("Speaker B"));
    assert_eq!(out.segments[1].start_ms, 4_200);
    // The model's clauses are joined into one turn per speaker.
    assert_eq!(out.segments[1].text, "Je vous en prie, asseyez-vous.");
    assert_eq!(out.segments[1].end_ms, 11_000);
}

/// GPT Transcribe is told the languages its API takes, and the names to spell as keywords; it
/// answers with the languages it heard and, priced by the minute, is costed from the part's
/// length when it reports tokens rather than seconds.
#[tokio::test]
async fn gpt_transcribe_sends_keywords_and_reads_the_languages_heard() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("openai_transcribe.json")))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    // Mooré has no code the API takes; Cantonese's is one of those it documents.
    let langs = LanguageChoice::Explicit(["fr", "mos", "yue"].map(LanguageCode::new).to_vec());
    let opts = SetupOptions {
        vocabulary: Some("Kankan\nEl Hadj Kaba, <madrasa>".into()),
        ..SetupOptions::default()
    };
    let input = audio();
    let out = openai
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "gpt-transcribe",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    let sent = server.received_requests().await.unwrap_or_default();
    let body = String::from_utf8_lossy(&sent[0].body);
    let fields = |name: &str| -> Vec<String> {
        body.split(&format!("name=\"{name}\"\r\n\r\n"))
            .skip(1)
            .filter_map(|rest| rest.split("\r\n").next())
            .map(str::to_string)
            .collect()
    };
    assert_eq!(fields("languages[]"), ["fr", "yue"]);
    assert!(fields("language").is_empty());
    assert_eq!(fields("keywords[]"), ["Kankan", "El Hadj Kaba", "madrasa"]);
    assert_eq!(fields("response_format"), ["json"]);
    // Kalamu's instructions are not context for the recording: none is sent.
    assert!(fields("prompt").is_empty());

    assert!(out.text.starts_with("Bonjour"));
    assert_eq!(out.detected_language, Some(LanguageCode::new("fr")));
    assert_eq!(out.usage.input_tokens, 410);
    // No seconds reported: the part's own minute is what is billed.
    assert_eq!(out.usage.audio_seconds, 60.0);
    let catalog = kalamu_catalog::Catalog::bundled();
    let model = catalog.models.iter().find(|m| m.id == "gpt-transcribe");
    let cost = model.and_then(|m| catalog.actual_cost(m, &out.usage));
    assert!(cost.is_some_and(|c| (c - 0.0045).abs() < 1e-9), "{cost:?}");
}

/// A response that reports the recording's length is costed from it, and one that heard no
/// language it could name gives none.
#[tokio::test]
async fn gpt_transcribe_reads_a_length_reported_in_seconds() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "text": "…",
            "languages": [],
            "usage": { "type": "duration", "seconds": 42.5 },
        })))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (audio(), LanguageChoice::Auto, SetupOptions::default());
    let out = openai
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "gpt-transcribe",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.usage.audio_seconds, 42.5);
    assert_eq!(out.detected_language, None);
    let sent = server.received_requests().await.unwrap_or_default();
    let body = String::from_utf8_lossy(&sent[0].body);
    assert!(!body.contains("keywords[]") && !body.contains("languages[]"));
}

/// A picture goes at `original` detail to a model the catalogue says reads it so (GPT-6 Astra),
/// and at `high` to the others.
#[tokio::test]
async fn openai_sends_pictures_at_the_detail_the_catalogue_asks() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/responses"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("openai_ok.json")))
        .mount(&server)
        .await;
    // The header of a page scanned at 300 dpi: 2480 × 3508, which `original` keeps.
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
    png.extend(2480u32.to_be_bytes());
    png.extend(3508u32.to_be_bytes());
    png.extend([8, 2, 0, 0, 0]);
    let input = PreparedInput {
        mime: "image/png".into(),
        bytes: png.into(),
        file_name: "lettre-p1.png".into(),
        ..page()
    };
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let openai = OpenAi::with_base_url(client(), &server.uri());
    for (model, detail) in [("gpt-6-astra", "original"), ("gpt-6.2-sol", "high")] {
        let request = request(Task::TextExtraction, model, &input, &langs, &opts);
        let recorded = openai.sent_settings(&request, false);
        let _ = openai.process(&ApiKey::new("k"), request).await;
        let sent = server.received_requests().await.unwrap_or_default();
        let body: serde_json::Value = sent
            .last()
            .and_then(|r| serde_json::from_slice(&r.body).ok())
            .unwrap_or_default();
        assert_eq!(
            body.pointer("/input/1/content/0/detail"),
            Some(&serde_json::json!(detail)),
            "{model}"
        );
        assert!(
            recorded
                .iter()
                .any(|s| s.name == "input.*.content.*.detail" && s.value == detail),
            "{model}"
        );
    }
}

#[tokio::test]
async fn mistral_ocr_returns_markdown_without_image_links() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/ocr"))
        .and(body_partial_json(serde_json::json!({
            "model": "mistral-ocr-4-1",
            "document": { "type": "document_url" },
            "include_blocks": true,
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("mistral_ocr.json")))
        .mount(&server)
        .await;
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = mistral
        .process(
            &ApiKey::new("k"),
            request(
                Task::TextExtraction,
                "mistral-ocr-4-1",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.text, "# L'Essor\n\nBamako, 12 juin 1958.");
    assert_eq!(out.usage.pages, 1);
}

/// Asked for in HTML, a page's tables come apart from its text, which holds their places.
#[tokio::test]
async fn mistral_ocr_gives_each_table_where_it_stands_on_the_page() {
    let mut answer = fixture("mistral_ocr_tables.json");
    let table = "<table><tr><th rowspan=\"2\">Cercle</th><th colspan=\"2\">Écoles</th></tr>\
                 <tr><th>1956</th><th>1957</th></tr>\
                 <tr><td>Kayes</td><td>12</td><td>14</td></tr></table>";
    let before = "# Rapport annuel\n\nLes écoles ouvertes dans la région :";
    let read = async |answer: &serde_json::Value| {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/ocr"))
            .and(body_partial_json(
                serde_json::json!({ "table_format": "html" }),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(answer))
            .mount(&server)
            .await;
        let mistral = Mistral::with_base_url(client(), &server.uri());
        let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
        let model = "mistral-ocr-4-1";
        let asked = request(Task::TextExtraction, model, &input, &langs, &opts);
        let read = mistral.process(&ApiKey::new("k"), asked).await;
        read.unwrap_or_else(|e| panic!("{e}"))
    };
    let out = read(&answer).await;
    let whole = format!("{before}\n\n{table}\n\nBamako, 12 juin 1958.");
    assert_eq!(out.text, whole);
    // The table's place on the page holds its words, whichever way its block gives them.
    let words = "Cercle Écoles 1956 1957 Kayes 12 14";
    let placed = |out: &ProcessOutput| {
        let words = out.regions.iter().map(|r| r.text.split_whitespace());
        words
            .map(|w| w.collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
    };
    assert_eq!(placed(&out)[2], words);
    answer["pages"][0]["blocks"][2]["table_id"] = serde_json::Value::Null;
    answer["pages"][0]["blocks"][2]["content"] = table.into();
    assert_eq!(placed(&read(&answer).await)[2], words);

    // A table whose place is not in the text comes last, and is not lost.
    answer["pages"][0]["markdown"] = before.into();
    assert_eq!(read(&answer).await.text, format!("{before}\n\n{table}"));
}

#[tokio::test]
async fn mistral_chat_models_extract_text_with_prompt_and_read_text_chunks() {
    let picture = PreparedInput {
        mime: "image/jpeg".into(),
        bytes: vec![0xff, 0xd8, 0xff].into(),
        file_name: "bulletin-page.jpg".into(),
        ..page()
    };
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    for model in ["mistral-5-nano", "mistral-5-flash"] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .and(body_partial_json(serde_json::json!({
                "model": model,
                "reasoning_effort": "low",
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "model": model,
                "choices": [{
                    "index": 0,
                    "finish_reason": "stop",
                    "message": {
                        "role": "assistant",
                        "content": [
                            { "type": "thinking", "thinking": [{ "type": "text", "text": "Reading scan." }] },
                            { "type": "text", "text": "BULLETIN DE L'AFRIQUE\nOCCIDENTALE FRANÇAISE" },
                        ]
                    }
                }],
                "usage": {
                    "prompt_tokens": 1934,
                    "completion_tokens": 64,
                    "total_tokens": 1998,
                    "prompt_tokens_details": { "cached_tokens": 100 }
                }
            })))
            .mount(&server)
            .await;
        let mistral = Mistral::with_base_url(client(), &server.uri());
        let out = mistral
            .process(
                &ApiKey::new("k"),
                request(Task::TextExtraction, model, &picture, &langs, &opts),
            )
            .await
            .unwrap_or_default();
        assert_eq!(out.text, "BULLETIN DE L'AFRIQUE\nOCCIDENTALE FRANÇAISE");
        assert_eq!(out.model_version.as_deref(), Some(model));
        assert_eq!(out.usage.input_tokens, 1934);
        assert_eq!(out.usage.output_tokens, 64);
        assert_eq!(out.usage.cached_input_tokens, 100);
        let sent = server.received_requests().await.unwrap_or_default();
        assert_eq!(sent.len(), 1);
        let body: serde_json::Value = serde_json::from_slice(&sent[0].body).unwrap_or_default();
        assert!(body.get("response_format").is_none(), "{body}");
        assert_eq!(body["messages"][0]["content"], "Transcribe diplomatically.");
        assert_eq!(body["messages"][1]["content"][0]["type"], "image_url");
    }
}

#[tokio::test]
async fn voxtral_returns_segments_with_speakers_and_language() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("voxtral.json")))
        .mount(&server)
        .await;
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let opts = SetupOptions {
        diarize: true,
        timestamps: true,
        ..SetupOptions::default()
    };
    let (input, langs) = (audio(), LanguageChoice::Auto);
    let out = mistral
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "voxtral-small-transcribe-3-0",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    assert_eq!(out.segments.len(), 2);
    assert_eq!(out.segments[0].speaker.as_deref(), Some("Speaker 1"));
    assert_eq!(
        out.detected_language.as_ref().map(LanguageCode::as_str),
        Some("fr")
    );
    assert!((out.usage.audio_seconds - 61.5).abs() < 1e-9);

    // Without a language chosen, Voxtral is asked to say the one it detected (its `language`
    // is otherwise null), with segments and speakers.
    let received = server.received_requests().await.unwrap_or_default();
    let form = String::from_utf8_lossy(&received[0].body).to_string();
    for (name, value) in [
        ("return_language", "true"),
        ("timestamp_granularities", "segment"),
        ("diarize", "true"),
    ] {
        assert!(
            form.contains(&format!("name=\"{name}\"\r\n\r\n{value}\r\n")),
            "{name}"
        );
    }
    assert!(!form.contains("name=\"language\""));
    assert!(!form.contains("name=\"context_bias\""));
}

/// Voxtral 3 takes a language with timestamps and speakers, and the names and words to spell as
/// one `context_bias` field each; a language without a two-letter code is left to detection.
#[tokio::test]
async fn voxtral_is_told_the_language_and_the_names_with_timestamps() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/audio/transcriptions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("voxtral.json")))
        .mount(&server)
        .await;
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let opts = SetupOptions {
        diarize: true,
        timestamps: true,
        vocabulary: Some("Samory Touré\nBobo-Dioulasso, madrasa".into()),
        ..SetupOptions::default()
    };
    let input = audio();
    for code in ["fr", "mos"] {
        let langs = LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
        let request = request(
            Task::AudioTranscription,
            "voxtral-mini-transcribe-3-0",
            &input,
            &langs,
            &opts,
        );
        let settings: Vec<String> = mistral
            .sent_settings(&request, false)
            .iter()
            .map(|s| s.name.clone())
            .collect();
        assert_eq!(
            settings.contains(&"return_language".to_string()),
            code == "mos",
            "{settings:?}"
        );
        assert!(mistral.process(&ApiKey::new("k"), request).await.is_ok());
    }
    let received = server.received_requests().await.unwrap_or_default();
    let forms: Vec<String> = received
        .iter()
        .map(|r| String::from_utf8_lossy(&r.body).to_string())
        .collect();
    let field = |name: &str, value: &str| format!("name=\"{name}\"\r\n\r\n{value}\r\n");
    assert!(forms[0].contains(&field("language", "fr")));
    assert!(forms[0].contains(&field("timestamp_granularities", "segment")));
    assert!(forms[0].contains(&field("diarize", "true")));
    assert!(!forms[0].contains("name=\"return_language\""));
    for term in ["Samory Touré", "Bobo-Dioulasso", "madrasa"] {
        assert!(forms[0].contains(&field("context_bias", term)), "{term}");
    }
    // Mooré has no two-letter code, which Voxtral refuses: it is detected, and said.
    assert!(!forms[1].contains("name=\"language\""));
    assert!(forms[1].contains(&field("return_language", "true")));
}

#[tokio::test]
async fn bad_keys_are_reported_as_auth_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/models"))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "error": { "message": "Incorrect API key provided", "type": "invalid_request_error" }
        })))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let result = openai.list_models(&ApiKey::new("wrong")).await;
    assert!(matches!(result, Err(ProviderError::Auth(_))));
}

#[tokio::test]
async fn analyses_send_the_document_and_the_fields_as_a_schema_and_read_them_back() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.8-flash:streamGenerateContent"))
        .and(body_partial_json(serde_json::json!({
            "generationConfig": { "responseMimeType": "application/json",
                "responseJsonSchema": { "required": ["summary", "keywords"] } },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "candidates": [{ "finishReason": "STOP",
                "content": { "parts": [{ "text": ANALYSIS_JSON }] } }],
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/responses"))
        .and(body_partial_json(serde_json::json!({
            "text": { "format": { "type": "json_schema", "name": "analysis", "strict": true } },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "model": "gpt-6-luna",
            "output": [{ "type": "message",
                "content": [{ "type": "output_text", "text": ANALYSIS_JSON }] }],
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/messages"))
        .and(body_partial_json(serde_json::json!({
            "messages": [{ "content": [
                { "type": "document", "source": { "type": "text", "media_type": "text/plain" },
                  "title": "rapport.txt" },
                { "type": "text" }
            ]}],
            "output_config": { "effort": "low", "format": { "type": "json_schema" } },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "model": "claude-haiku-5-5", "stop_reason": "end_turn",
            "content": [{ "type": "text", "text": ANALYSIS_JSON }],
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/chat/completions"))
        .and(body_partial_json(serde_json::json!({
            "messages": [
                { "role": "system" },
                { "role": "user", "content": [{ "type": "text" }, { "type": "text" }] },
            ],
            "response_format": { "type": "json_schema",
                "json_schema": { "name": "analysis", "strict": true,
                    "schema": { "required": ["summary", "keywords"] } } },
            "reasoning_effort": "none",
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "model": "mistral-small-2603",
            "choices": [{ "index": 0, "finish_reason": "stop",
                "message": { "role": "assistant", "content": ANALYSIS_JSON } }],
            "usage": { "prompt_tokens": 210, "completion_tokens": 30, "total_tokens": 240 },
        })))
        .mount(&server)
        .await;

    let (input, langs, opts) = (document(), LanguageChoice::Auto, SetupOptions::default());
    let key = ApiKey::new("k");
    let providers: [(Box<dyn Provider>, &str); 4] = [
        (
            Box::new(Gemini::with_base_url(client(), &server.uri())),
            "gemini-3.8-flash",
        ),
        (
            Box::new(OpenAi::with_base_url(client(), &server.uri())),
            "gpt-6-luna",
        ),
        (
            Box::new(Anthropic::with_base_url(client(), &server.uri())),
            "claude-haiku-5-5",
        ),
        (
            Box::new(Mistral::with_base_url(client(), &server.uri())),
            "mistral-small-2603",
        ),
    ];
    for (provider, model) in providers {
        assert!(
            provider
                .accepted_inputs(Task::Analysis)
                .contains(&"text/plain")
        );
        let out = provider
            .process(&key, request(Task::Analysis, model, &input, &langs, &opts))
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
        assert_eq!(
            out.text,
            "Summary
Réunion de 200 fidèles à Bamako.

Keywords: Bamako; mosquée",
            "{model}"
        );
        assert_eq!(
            out.fields[1].value,
            FieldValue::List(vec!["Bamako".into(), "mosquée".into()]),
            "{model}"
        );
    }
}

#[tokio::test]
async fn hosted_models_through_mistral_run_at_low_effort_and_read_the_text_chunk() {
    for model in ["zai-glm-5-3", "deepseek-v4-1-flash-1017"] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/chat/completions"))
            .and(body_partial_json(serde_json::json!({
                "model": model,
                "messages": [
                    { "role": "system" },
                    { "role": "user", "content": [{ "type": "text" }, { "type": "text" }] },
                ],
                "response_format": { "type": "json_schema",
                    "json_schema": { "name": "analysis", "strict": true } },
                // GLM rejects `none`, Mistral's own lowest setting; DeepSeek's lowest is `low`.
                "reasoning_effort": "low",
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "model": model,
                "choices": [{ "index": 0, "finish_reason": "stop",
                    "message": { "role": "assistant", "content": [
                        { "type": "thinking", "closed": true,
                          "thinking": [{ "type": "text", "text": "A report from Bamako." }] },
                        { "type": "text", "text": ANALYSIS_JSON },
                    ] } }],
                "usage": { "prompt_tokens": 210, "completion_tokens": 40, "total_tokens": 250,
                    "completion_tokens_details": { "reasoning_tokens": 10 } },
            })))
            .mount(&server)
            .await;

        let (input, langs, opts) = (document(), LanguageChoice::Auto, SetupOptions::default());
        let out = Mistral::with_base_url(client(), &server.uri())
            .process(
                &ApiKey::new("k"),
                request(Task::Analysis, model, &input, &langs, &opts),
            )
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
        assert_eq!(
            out.fields[1].value,
            FieldValue::List(vec!["Bamako".into(), "mosquée".into()])
        );
        assert_eq!(out.model_version.as_deref(), Some(model));
        // A stable cache key for the shared system prompt, which says nothing of it.
        let received = server.received_requests().await.unwrap_or_default();
        let sent: serde_json::Value = serde_json::from_slice(&received[0].body).unwrap_or_default();
        let key = sent["prompt_cache_key"].as_str().unwrap_or_default();
        assert!(key.starts_with("kalamu-") && key.len() == 39, "{key}");
        assert!(!key.contains("Transcribe"));
    }
}

/// The values at a dotted path, `*` standing for every element of an array.
fn values_at<'a>(value: &'a serde_json::Value, path: &[&str]) -> Vec<&'a serde_json::Value> {
    match path.split_first() {
        None => vec![value],
        Some((&"*", rest)) => value
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|v| values_at(v, rest))
            .collect(),
        Some((key, rest)) => value
            .get(*key)
            .map(|v| values_at(v, rest))
            .unwrap_or_default(),
    }
}

#[tokio::test]
async fn gemini_transcribe_sends_no_prompt_and_reads_speakers_and_timings() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.5-transcribe:generateContent"))
        .and(body_partial_json(serde_json::json!({
            "generationConfig": {
                "audioTranscriptionConfig": {
                    "diarization": true,
                    "wordTimestamp": true,
                    "languageCodes": ["fr-FR", "fr-CA"],
                }
            }
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("gemini_transcribe.json")))
        .mount(&server)
        .await;
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let langs = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    let input = audio();
    let opts = SetupOptions {
        diarize: true,
        ..SetupOptions::default()
    };
    let out = gemini
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "gemini-3.5-transcribe",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_default();
    // No prompt, system instruction or thinking reaches a speech-to-text model.
    let sent: serde_json::Value = server
        .received_requests()
        .await
        .unwrap_or_default()
        .last()
        .and_then(|r| serde_json::from_slice(&r.body).ok())
        .unwrap_or_default();
    assert!(sent.get("systemInstruction").is_none());
    assert_eq!(
        sent.pointer("/contents/0/parts")
            .and_then(|p| p.as_array())
            .map(Vec::len),
        Some(1)
    );
    assert!(sent.pointer("/generationConfig/thinkingConfig").is_none());
    // Not logged in the account's project either.
    assert_eq!(sent["store"], false, "{sent}");
    // A pipeline's record states the set-up's options apart, so it claims none of the
    // settings they decide; the result's provenance gives the ones sent.
    let catalogued = tuning(Task::AudioTranscription, "gemini-3.5-transcribe");
    assert!(
        gemini
            .request_settings(
                Task::AudioTranscription,
                "gemini-3.5-transcribe",
                catalogued
            )
            .is_empty()
    );
    let named = request(
        Task::AudioTranscription,
        "gemini-3.5-transcribe",
        &input,
        &langs,
        &opts,
    );
    let sent_settings = format!("{:?}", gemini.sent_settings(&named, false));
    assert!(sent_settings.contains("diarization"), "{sent_settings}");

    // Recorded from the live API on 3 November 2026, trimmed to three parts.
    assert_eq!(
        out.text,
        "Bonjour, merci de nous recevoir.\nJe suis arrivé en 1972.\nMon père était commerçant."
    );
    assert_eq!(out.segments.len(), 2);
    // Speakers are labelled from `spk:0`, and read from one.
    assert_eq!(out.segments[0].speaker.as_deref(), Some("Speaker 1"));
    assert_eq!(
        (out.segments[0].start_ms, out.segments[0].end_ms),
        (100, 2_400)
    );
    // One speaker's utterances are joined into one turn.
    assert_eq!(out.segments[1].speaker.as_deref(), Some("Speaker 2"));
    assert_eq!(
        out.segments[1].text,
        "Je suis arrivé en 1972. Mon père était commerçant."
    );
    assert_eq!(
        (out.segments[1].start_ms, out.segments[1].end_ms),
        (7_700, 12_100)
    );
    assert_eq!(out.usage.input_tokens, 1_308);
    assert_eq!(out.usage.output_tokens, 177);
}

#[tokio::test]
async fn gemini_transcribe_pieces_over_fifteen_minutes_go_through_files_api_and_delete() {
    let server = MockServer::start().await;
    let upload_session = format!("{}/upload-session", server.uri());
    Mock::given(method("POST"))
        .and(path("/upload/files"))
        .and(header("x-goog-upload-protocol", "resumable"))
        .and(header("x-goog-upload-command", "start"))
        .respond_with(ResponseTemplate::new(200).insert_header("x-goog-upload-url", upload_session))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/upload-session"))
        .and(header("X-Goog-Upload-Offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "file": {
                "name": "files/temp-audio-1",
                "uri": "https://generativelanguage.googleapis.com/v1beta/files/temp-audio-1"
            }
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-transcribe-1:generateContent"))
        .and(body_partial_json(serde_json::json!({
            "contents": [{
                "role": "user",
                "parts": [{
                    "fileData": {
                        "mimeType": "audio/mpeg",
                        "fileUri": "https://generativelanguage.googleapis.com/v1beta/files/temp-audio-1"
                    }
                }]
            }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("gemini_transcribe.json")))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/temp-audio-1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .expect(1)
        .mount(&server)
        .await;

    let gemini = Gemini::with_base_url(client(), &server.uri());
    let langs = LanguageChoice::Auto;
    let mut input = audio();
    input.piece = PieceRef::Segment {
        index: 0,
        start_ms: 0,
        end_ms: 25 * 60_000,
    };
    let opts = SetupOptions::default();
    let out = gemini
        .process(
            &ApiKey::new("k"),
            request(
                Task::AudioTranscription,
                "gemini-transcribe-1",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.text.contains("Bonjour"));
}

#[tokio::test]
async fn the_settings_a_provider_reports_are_the_ones_it_sends() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&server)
        .await;
    let whole = PreparedInput {
        piece: PieceRef::Whole,
        ..page()
    };
    let cases: [(Box<dyn Provider>, &[&str]); 4] = [
        (
            Box::new(Gemini::with_base_url(client(), &server.uri())),
            &["gemini-3.8-flash"],
        ),
        (
            Box::new(OpenAi::with_base_url(client(), &server.uri())),
            &["gpt-6-luna"],
        ),
        (
            Box::new(Anthropic::with_base_url(client(), &server.uri())),
            &["claude-haiku-5-5", "claude-sonnet-5-5"],
        ),
        (
            Box::new(Mistral::with_base_url(client(), &server.uri())),
            &[
                "mistral-ocr-4-1",
                "mistral-5-nano",
                "mistral-5-flash",
                "mistral-small-2603",
                "zai-glm-5-3",
                "deepseek-v4-1-flash-1017",
            ],
        ),
    ];
    let picture = PreparedInput {
        mime: "image/jpeg".into(),
        bytes: vec![0xff, 0xd8, 0xff].into(),
        file_name: "lettre-p1.jpg".into(),
        ..page()
    };
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    for (provider, models) in cases {
        for model in models {
            // Every setting the record of a pipeline names; those a request leaves out must be
            // absent from its body, not only those it keeps present.
            let named: Vec<String> = [Task::TextExtraction, Task::Analysis]
                .into_iter()
                .flat_map(|task| provider.request_settings(task, model, tuning(task, model)))
                .map(|s| s.name)
                .collect();
            for (task, input) in [
                (Task::TextExtraction, page()),
                (Task::TextExtraction, picture.clone()),
                (Task::Analysis, whole.clone()),
                (Task::Analysis, document()),
                (Task::AudioTranscription, youtube()),
                (Task::Analysis, youtube()),
            ] {
                if !provider
                    .accepted_inputs_for(task, tuning(task, model))
                    .contains(&input.mime.as_str())
                {
                    continue;
                }
                let request = request(task, model, &input, &langs, &opts);
                let settings = provider.sent_settings(&request, false);
                let before = server.received_requests().await.unwrap_or_default().len();
                // The answer does not matter: only the request is checked.
                let _ = provider.process(&ApiKey::new("k"), request).await;
                let received = server.received_requests().await.unwrap_or_default();
                if received.len() == before {
                    continue;
                }
                let body: serde_json::Value = received
                    .last()
                    .and_then(|r| serde_json::from_slice(&r.body).ok())
                    .unwrap_or_default();
                let case = format!("{model} {task:?} {}", input.mime);
                assert_settings_sent(&body, &[], &settings, &named, &case);
            }
        }
    }
}

/// Each setting is at its path in `body` (below `prefix`) with its value, and every other name
/// in `named` is not there at all.
fn assert_settings_sent(
    body: &serde_json::Value,
    prefix: &[&str],
    settings: &[kalamu_core::RequestSetting],
    named: &[String],
    case: &str,
) {
    let at = |name: &str| {
        let path: Vec<&str> = prefix.iter().copied().chain(name.split('.')).collect();
        values_at(body, &path)
    };
    for setting in settings {
        let sent = at(&setting.name);
        assert!(!sent.is_empty(), "{case}: {} not sent", setting.name);
        for value in sent {
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_string);
            assert_eq!(text, setting.value, "{case}: {}", setting.name);
        }
    }
    for name in named {
        if !settings.iter().any(|s| &s.name == name) {
            assert!(at(name).is_empty(), "{case}: {name} sent but not recorded");
        }
    }
}

/// A batch's requests carry what is recorded for each of them, which may differ from a request
/// sent on its own (Claude's batches refuse `fallbacks`).
#[tokio::test]
async fn the_settings_recorded_for_a_batch_are_the_ones_it_sends() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&server)
        .await;
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let input = page();
    let cases: [(Box<dyn Provider>, &str, &[&str]); 2] = [
        (
            Box::new(Anthropic::with_base_url(client(), &server.uri())),
            "claude-sonnet-5-5",
            &["requests", "*", "params"],
        ),
        (
            Box::new(Gemini::with_base_url(client(), &server.uri())),
            "gemini-3.8-flash",
            &[
                "batch",
                "input_config",
                "requests",
                "requests",
                "*",
                "request",
            ],
        ),
    ];
    for (provider, model, prefix) in cases {
        let request = request(Task::TextExtraction, model, &input, &langs, &opts);
        let settings = provider.sent_settings(&request, true);
        let named: Vec<String> = provider
            .request_settings(
                Task::TextExtraction,
                model,
                tuning(Task::TextExtraction, model),
            )
            .into_iter()
            .map(|s| s.name)
            .collect();
        let _ = provider
            .batching()
            .unwrap_or_else(|| panic!("{model} has a batch service"))
            .submit_batch(&ApiKey::new("k"), &[("p0".into(), request)])
            .await;
        let received = server.received_requests().await.unwrap_or_default();
        let body: serde_json::Value = received
            .last()
            .and_then(|r| serde_json::from_slice(&r.body).ok())
            .unwrap_or_default();
        assert_settings_sent(&body, prefix, &settings, &named, &format!("{model} batch"));
    }
}

/// An answer that stops at the model's output limit keeps what was read and says so.
#[tokio::test]
async fn an_answer_cut_off_at_the_output_limit_is_marked() {
    let cut_off = [
        serde_json::json!({
            "candidates": [{
                "content": { "parts": [{ "text": "Bamako, le 3" }] },
                "finishReason": "MAX_TOKENS"
            }],
            "usageMetadata": {}
        }),
        serde_json::json!({
            "status": "incomplete",
            "incomplete_details": { "reason": "max_output_tokens" },
            "output": [{
                "type": "message",
                "content": [{ "type": "output_text", "text": "Bamako, le 3" }]
            }],
            "usage": {}
        }),
        serde_json::json!({
            "content": [{ "type": "text", "text": "Bamako, le 3" }],
            "stop_reason": "max_tokens",
            "usage": {}
        }),
    ];
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let input = page();
    for (i, body) in cut_off.into_iter().enumerate() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
        let (provider, model): (Box<dyn Provider>, &str) = match i {
            0 => (
                Box::new(Gemini::with_base_url(client(), &server.uri())),
                "gemini-3.8-flash",
            ),
            1 => (
                Box::new(OpenAi::with_base_url(client(), &server.uri())),
                "gpt-6-luna",
            ),
            _ => (
                Box::new(Anthropic::with_base_url(client(), &server.uri())),
                "claude-haiku-5-5",
            ),
        };
        let output = provider
            .process(
                &ApiKey::new("k"),
                request(Task::TextExtraction, model, &input, &langs, &opts),
            )
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
        assert_eq!(output.text, "Bamako, le 3", "{model}");
        assert!(output.truncated, "{model}");
        assert_eq!(output.cut_reason, CutReason::Limit, "{model}");
    }
}

/// An answer stopped early for a reason other than the output limit (a Gemini filter after it
/// wrote, an OpenAI response left incomplete) keeps what was written, marked as cut off, never
/// as a whole page; one with nothing written is a refusal that carries what was billed.
#[tokio::test]
async fn an_answer_stopped_early_for_another_reason_is_marked_as_cut_off() {
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let input = page();
    // Gemini's safety filter, and OpenAI's `interrupted`: each says why, so the message is not
    // the output limit's.
    let cases: [(&str, &str, &str, CutReason); 2] = [
        (
            "gemini_stopped_early.json",
            "gemini-3.8-flash",
            "Bamako, le 3 mai 1957\nMonsieur le",
            CutReason::Filter,
        ),
        (
            "openai_incomplete.json",
            "gpt-6-luna",
            "RÉPUBLIQUE DU NIGER\nFraternité",
            CutReason::Other,
        ),
    ];
    for (name, model, text, reason) in cases {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(fixture(name)))
            .mount(&server)
            .await;
        let provider: Box<dyn Provider> = if model.starts_with("gemini") {
            Box::new(Gemini::with_base_url(client(), &server.uri()))
        } else {
            Box::new(OpenAi::with_base_url(client(), &server.uri()))
        };
        let output = provider
            .process(
                &ApiKey::new("k"),
                request(Task::TextExtraction, model, &input, &langs, &opts),
            )
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
        assert_eq!(output.text, text, "{model}");
        assert!(output.truncated, "{model}");
        assert_eq!(output.cut_reason, reason, "{model}");
    }

    // Incomplete with nothing written: refused, with what the response counted.
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "incomplete",
            "incomplete_details": { "reason": "interrupted" },
            "output": [],
            "usage": { "input_tokens": 1500, "output_tokens": 0 }
        })))
        .mount(&server)
        .await;
    let empty = OpenAi::with_base_url(client(), &server.uri())
        .process(
            &ApiKey::new("k"),
            request(Task::TextExtraction, "gpt-6-luna", &input, &langs, &opts),
        )
        .await;
    assert!(
        matches!(&empty, Err(ProviderError::Blocked { reason, usage: Some(u) })
            if reason.contains("interrupted") && u.input_tokens == 1500),
        "{empty:?}"
    );
}

/// An analysis's answer cut off at the output limit cannot be read and is not worth asking for
/// again: it fails once, not to be retried, carrying what it was billed.
#[tokio::test]
async fn an_analysis_cut_off_at_the_output_limit_fails_without_retry() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("anthropic_max_tokens_analysis.json")),
        )
        .mount(&server)
        .await;
    let (input, langs, opts) = (document(), LanguageChoice::Auto, SetupOptions::default());
    let err = Anthropic::with_base_url(client(), &server.uri())
        .process(
            &ApiKey::new("k"),
            request(Task::Analysis, "claude-haiku-5-5", &input, &langs, &opts),
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("a cut-off analysis cannot be read"));
    assert!(
        matches!(
            err,
            ProviderError::CutOff {
                reason: CutReason::Limit,
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(err.code(), "provider.cut_off");
    assert!(!err.is_retryable());
    assert_eq!(
        err.billed().map(|u| (u.input_tokens, u.output_tokens)),
        Some((2100, 64_000))
    );
}

/// Claude Opus and Sonnet 5.6 may stop with `schema_enforcement_failed`, over HTTP 200, when the
/// answer does not keep to the form asked for. Another try can give a good one and this one was
/// billed: the error is the one the engine asks again after, with what it consumed.
#[tokio::test]
async fn an_analysis_claude_could_not_keep_to_its_form_is_asked_again() {
    let server = MockServer::start().await;
    let mut message = fixture("anthropic_ok.json");
    message["stop_reason"] = "schema_enforcement_failed".into();
    Mock::given(method("POST"))
        .and(path("/messages"))
        .respond_with(ResponseTemplate::new(200).set_body_json(message))
        .mount(&server)
        .await;
    let claude = Anthropic::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let error = claude
        .process(
            &ApiKey::new("k"),
            request(Task::Analysis, "claude-opus-5-6", &input, &langs, &opts),
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("an answer out of its form is not an analysis"));
    assert!(error.is_retryable());
    assert!(
        matches!(&error, ProviderError::InvalidAnswer { usage, .. }
            if usage.output_tokens == 31 && usage.input_tokens == 2105),
        "{error:?}"
    );
}

/// An analysis's answer a filter stopped half-way fails as the limit's does, but says it was
/// the filter: the researcher is not told to send fewer pages.
#[tokio::test]
async fn an_analysis_stopped_by_a_filter_says_so() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("gemini_safety_analysis.json")),
        )
        .mount(&server)
        .await;
    let (input, langs, opts) = (document(), LanguageChoice::Auto, SetupOptions::default());
    let err = Gemini::with_base_url(client(), &server.uri())
        .process(
            &ApiKey::new("k"),
            request(Task::Analysis, "gemini-3.8-flash", &input, &langs, &opts),
        )
        .await
        .err()
        .unwrap_or_else(|| panic!("a filtered analysis cannot be read"));
    assert!(
        matches!(
            err,
            ProviderError::CutOff {
                reason: CutReason::Filter,
                ..
            }
        ),
        "{err}"
    );
    assert_eq!(err.code(), "provider.cut_off_filter");
    assert!(!err.to_string().contains("output limit"), "{err}");
    assert!(!err.is_retryable());
    assert_eq!(err.billed().map(|u| u.input_tokens), Some(2100));
}

/// A provider, its model, the task, and where its body holds the level and the output limit.
type Case = (
    Box<dyn Provider>,
    &'static str,
    Task,
    &'static [&'static str],
    &'static [&'static str],
);

#[tokio::test]
async fn each_model_is_sent_its_own_reasoning_level_and_output_limit() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&server)
        .await;
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let whole = PreparedInput {
        piece: PieceRef::Whole,
        ..page()
    };
    let tuned = Tuning {
        reasoning: Some("high".into()),
        max_output_tokens: Some(128_000),
        ..Tuning::default()
    };
    let cases: [Case; 4] = [
        (
            Box::new(Gemini::with_base_url(client(), &server.uri())),
            "gemini-3.8-flash",
            Task::TextExtraction,
            &["generationConfig", "thinkingConfig", "thinkingLevel"],
            &["generationConfig", "maxOutputTokens"],
        ),
        (
            Box::new(OpenAi::with_base_url(client(), &server.uri())),
            "gpt-6.1-terra",
            Task::TextExtraction,
            &["reasoning", "effort"],
            &["max_output_tokens"],
        ),
        (
            Box::new(Anthropic::with_base_url(client(), &server.uri())),
            "claude-opus-5-5",
            Task::TextExtraction,
            &["output_config", "effort"],
            &["max_tokens"],
        ),
        (
            Box::new(Mistral::with_base_url(client(), &server.uri())),
            "mistral-large-4-0",
            Task::Analysis,
            &["reasoning_effort"],
            &["max_tokens"],
        ),
    ];
    for (provider, model, task, level_at, limit_at) in cases {
        let input = if task == Task::Analysis {
            whole.clone()
        } else {
            page()
        };
        let mut request = request(task, model, &input, &langs, &opts);
        request.tuning = &tuned;
        let _ = provider.process(&ApiKey::new("k"), request).await;
        let received = server.received_requests().await.unwrap_or_default();
        let body: serde_json::Value = received
            .last()
            .and_then(|r| serde_json::from_slice(&r.body).ok())
            .unwrap_or_default();
        assert_eq!(
            values_at(&body, level_at),
            [&serde_json::json!("high")],
            "{model}"
        );
        assert_eq!(
            values_at(&body, limit_at),
            [&serde_json::json!(128_000)],
            "{model}"
        );
    }

    // Where Mistral documents no output limit, none is sent: the model writes until it is done.
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let mut request = request(Task::Analysis, "mistral-medium-3-5", &whole, &langs, &opts);
    let open = Tuning {
        reasoning: Some("none".into()),
        ..Tuning::default()
    };
    request.tuning = &open;
    let _ = mistral.process(&ApiKey::new("k"), request).await;
    let received = server.received_requests().await.unwrap_or_default();
    let body: serde_json::Value = received
        .last()
        .and_then(|r| serde_json::from_slice(&r.body).ok())
        .unwrap_or_default();
    assert!(body.get("max_tokens").is_none(), "{body}");
    assert_eq!(body["reasoning_effort"], "none");
}

/// What OpenAI's Responses API sends back for an analysis, by its output items.
async fn openai_analysis(
    output: serde_json::Value,
) -> Result<kalamu_core::ProcessOutput, ProviderError> {
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let input = document();
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/responses"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "completed",
            "model": "gpt-6.2-sol",
            "output": output,
            "usage": { "input_tokens": 7300, "output_tokens": 40 }
        })))
        .mount(&server)
        .await;
    OpenAi::with_base_url(client(), &server.uri())
        .process(
            &ApiKey::new("k"),
            request(Task::Analysis, "gpt-6.2-sol", &input, &langs, &opts),
        )
        .await
}

/// A refusal is the model declining even when text comes with it: under the analysis's schema
/// that text is no answer, so the call is refused, carrying what was billed, never kept as a
/// success with its fields empty.
#[tokio::test]
async fn openai_refusal_beside_text_is_refused_not_kept() {
    let refused = openai_analysis(serde_json::json!([{
        "type": "message",
        "role": "assistant",
        "content": [
            { "type": "output_text", "text": r#"{"summary":"","keywords":[]}"# },
            { "type": "refusal", "refusal": "I can't help with that." }
        ]
    }]))
    .await;
    assert!(
        matches!(&refused, Err(ProviderError::Blocked { reason, usage: Some(u) })
            if reason.contains("can't help") && u.input_tokens == 7300),
        "{refused:?}"
    );
}

/// A model that writes what it is doing before its answer (`phase: commentary`) has only its
/// answer read: the commentary would otherwise break the analysis's JSON.
#[tokio::test]
async fn openai_commentary_before_the_answer_is_left_out() {
    let out = openai_analysis(serde_json::json!([
        { "type": "reasoning", "id": "rs_1", "summary": [] },
        {
            "type": "message",
            "role": "assistant",
            "phase": "commentary",
            "content": [{ "type": "output_text", "text": "Reading the document's names." }]
        },
        {
            "type": "message",
            "role": "assistant",
            "phase": "final_answer",
            "content": [{ "type": "output_text", "text": ANALYSIS_JSON }]
        }
    ]))
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        out.fields[1].value,
        FieldValue::List(vec!["Bamako".into(), "mosquée".into()])
    );
}

/// The answer of the 1.10.0 test pass: GPT-6.2 Sol left every field empty for a newspaper
/// issue of about 4,800 words, at the price of its input alone. The provider reads it as it
/// stands, a well-formed answer; measured against the text sent it is refused as broken
/// (`structured::refuse_empty`, which the engine applies to every analysis), and kept for a
/// short text.
#[tokio::test]
async fn an_empty_answer_to_a_long_text_is_well_formed_but_refused_against_the_text() {
    let out = openai_analysis(serde_json::json!([{
        "type": "message",
        "role": "assistant",
        "content": [{ "type": "output_text", "text": r#"{"summary":"","keywords":[]}"# }]
    }]))
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(out.fields.iter().all(|a| a.value.is_empty()));
    let refused = kalamu_core::structured::refuse_empty(out.clone(), &FIELDS, Some(4_800));
    assert!(
        matches!(&refused, Err(ProviderError::InvalidAnswer { usage, .. })
            if usage.input_tokens == 7300),
        "{refused:?}"
    );
    assert!(kalamu_core::structured::refuse_empty(out, &FIELDS, Some(207)).is_ok());
}

#[tokio::test]
async fn gemini_streams_its_answer_and_skips_thought_parts() {
    let server = MockServer::start().await;
    let sse = concat!(
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"thought\":true,\"text\":\"Thinking\"}]}}],\"modelVersion\":\"gemini-4-carbon\"}\r\n\r\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"Bamako, \"}]}}]}\r\n\r\n",
        "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"1958.\"}]},\"finishReason\":\"STOP\"}],\"usageMetadata\":{\"promptTokenCount\":50,\"candidatesTokenCount\":4,\"thoughtsTokenCount\":10}}\r\n\r\n",
    );
    Mock::given(method("POST"))
        .and(path("/models/gemini-4-carbon:streamGenerateContent"))
        .and(header("accept", "text/event-stream"))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = Gemini::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = provider
        .process(
            &ApiKey::new("k"),
            request(
                Task::TextExtraction,
                "gemini-4-carbon",
                &input,
                &langs,
                &opts,
            ),
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, 1958.");
    assert_eq!(out.usage.input_tokens, 50);
    assert_eq!(out.usage.output_tokens, 14);
    assert_eq!(out.model_version.as_deref(), Some("gemini-4-carbon"));
    assert!(!out.truncated);
}

#[tokio::test]
async fn openai_streams_its_answer_and_sends_prompt_cache_key() {
    let server = MockServer::start().await;
    let sse = concat!(
        "event: response.created\r\n",
        "data: {\"type\":\"response.created\",\"response\":{\"id\":\"resp_1\",\"status\":\"in_progress\"}}\r\n\r\n",
        "event: response.completed\r\n",
        "data: {\"type\":\"response.completed\",\"response\":{\"id\":\"resp_1\",\"model\":\"gpt-6.2-sol\",\"status\":\"completed\",\"output\":[{\"type\":\"message\",\"content\":[{\"type\":\"output_text\",\"text\":\"Bamako, 1958.\"}]}],\"usage\":{\"input_tokens\":80,\"output_tokens\":5,\"input_tokens_details\":{\"cached_tokens\":40}}}}\r\n\r\n",
    );
    Mock::given(method("POST"))
        .and(path("/responses"))
        .and(header("accept", "text/event-stream"))
        .and(body_partial_json(serde_json::json!({ "stream": true })))
        .respond_with(ResponseTemplate::new(200).set_body_raw(sse, "text/event-stream"))
        .mount(&server)
        .await;

    let provider = OpenAi::with_base_url(client(), &server.uri());
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    let out = provider
        .process(
            &ApiKey::new("k"),
            request(Task::TextExtraction, "gpt-6.2-sol", &input, &langs, &opts),
        )
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.text, "Bamako, 1958.");
    assert_eq!(out.usage.input_tokens, 80);
    assert_eq!(out.usage.output_tokens, 5);
    assert_eq!(out.usage.cached_input_tokens, 40);

    let received = server.received_requests().await.unwrap_or_default();
    let body: serde_json::Value = serde_json::from_slice(&received[0].body).unwrap_or_default();
    let key = body
        .get("prompt_cache_key")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    assert!(
        key.starts_with("kalamu-") && key.len() == "kalamu-".len() + 32,
        "{key}"
    );
}
