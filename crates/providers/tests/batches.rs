//! Economy mode against a local mock server: a batch is sent in the provider's format, polled,
//! and its answers read back under the ids they were sent with, failures included. Response
//! bodies follow each batch API's documented shape.

use kalamu_core::{
    ApiKey, BatchContext, BatchProgress, Batching, LanguageChoice, PieceRef, PreparedInput,
    ProcessRequest, Provider, ProviderError, SetupOptions, StopSignal, Task, Tuning, UploadList,
};
use kalamu_providers::{Anthropic, Gemini, Mistral, OpenAi, client};
use wiremock::matchers::{body_partial_json, body_string_contains, header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn fixture(name: &str) -> serde_json::Value {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn fixture_text(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(path).unwrap_or_default()
}

fn page(number: u32) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(number),
        mime: "application/pdf".into(),
        bytes: b"%PDF-1.5 fake".to_vec().into(),
        file_name: format!("lettre-p{number}.pdf"),
    }
}

static STOP: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);

/// A model the catalogue lacks: each provider's own settings.
static TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::default);

/// Dedicated OCR (`accepts_prompt: false` in the catalogue).
static OCR_TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(|| Tuning {
    no_prompt: true,
    ..Tuning::default()
});

fn requests<'a>(
    model: &'a str,
    pages: &'a [PreparedInput],
    languages: &'a LanguageChoice,
    options: &'a SetupOptions,
) -> Vec<(String, ProcessRequest<'a>)> {
    requests_with_tuning(model, pages, languages, options, &TUNING)
}

fn requests_with_tuning<'a>(
    model: &'a str,
    pages: &'a [PreparedInput],
    languages: &'a LanguageChoice,
    options: &'a SetupOptions,
    tuning: &'a Tuning,
) -> Vec<(String, ProcessRequest<'a>)> {
    pages
        .iter()
        .enumerate()
        .map(|(i, input)| {
            (
                format!("p{i}"),
                ProcessRequest {
                    questions: None,
                    task: Task::TextExtraction,
                    model,
                    prompt: "Transcribe diplomatically.",
                    user_prompt: "Transcribe this page.",
                    input,
                    languages,
                    options,
                    tuning,
                    analysis: None,
                    stop: &STOP,
                },
            )
        })
        .collect()
}

fn context(model: &str) -> BatchContext<'_> {
    BatchContext {
        task: Task::TextExtraction,
        model,
        analysis: None,
        speakers: false,
    }
}

fn jsonl(lines: &[serde_json::Value]) -> String {
    lines.iter().map(|l| format!("{l}\n")).collect()
}

#[tokio::test]
async fn claude_sends_a_message_batch_without_fallbacks_and_reads_its_results() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/messages/batches"))
        .and(body_partial_json(serde_json::json!({ "requests": [
            { "custom_id": "p0", "params": {
                "model": "claude-opus-5-5",
                // Answered over hours in any order: the cache is kept an hour.
                "system": [{ "cache_control": { "type": "ephemeral", "ttl": "1h" } }],
            } },
            { "custom_id": "p1" },
        ] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "msgbatch_1", "type": "message_batch", "processing_status": "in_progress",
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/messages/batches/msgbatch_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "msgbatch_1",
            "processing_status": "in_progress",
            "request_counts": { "processing": 1, "succeeded": 1, "errored": 0,
                "canceled": 0, "expired": 0 },
        })))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/messages/batches/msgbatch_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "msgbatch_1",
            "processing_status": "ended",
            "results_url": format!("{}/messages/batches/msgbatch_1/results", server.uri()),
        })))
        .with_priority(2)
        .mount(&server)
        .await;
    let results = jsonl(&[
        serde_json::json!({ "custom_id": "p1", "result": { "type": "errored", "error": {
            "type": "error", "error": { "type": "invalid_request_error",
                "message": "The PDF could not be read" } } } }),
        serde_json::json!({ "custom_id": "p0", "result": {
            "type": "succeeded", "message": fixture("anthropic_ok.json") } }),
    ]);
    Mock::given(method("GET"))
        .and(path("/messages/batches/msgbatch_1/results"))
        .respond_with(ResponseTemplate::new(200).set_body_string(results))
        .mount(&server)
        .await;

    let claude = Anthropic::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    let (pages, langs, opts) = (
        [page(1), page(2)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    assert!(claude.batches(Task::TextExtraction, "claude-opus-5-5"));
    let id = claude
        .submit_batch(&key, &requests("claude-opus-5-5", &pages, &langs, &opts))
        .await;
    assert_eq!(id.as_deref(), Ok("msgbatch_1"));
    let sent = server.received_requests().await.unwrap_or_default();
    let body: serde_json::Value = serde_json::from_slice(&sent[0].body).unwrap_or_default();
    assert!(
        body.pointer("/requests/0/params/fallbacks").is_none(),
        "a batch refuses fallbacks"
    );
    assert!(
        body.pointer("/requests/0/params/stream").is_none(),
        "a batch's requests are not streamed"
    );
    let settings = claude.sent_settings(
        &requests("claude-opus-5-5", &pages, &langs, &opts)[0].1,
        true,
    );
    assert!(
        settings
            .iter()
            .any(|s| s.name == "system.*.cache_control.ttl")
    );

    let ids = ["p0".to_string(), "p1".to_string()];
    let ctx = context("claude-opus-5-5");
    let working = claude.poll_batch(&key, "msgbatch_1", ctx, &ids).await;
    assert!(matches!(
        working,
        Ok(BatchProgress::Working {
            finished: 1,
            total: 2
        })
    ));
    let Ok(BatchProgress::Ended(mut answers)) =
        claude.poll_batch(&key, "msgbatch_1", ctx, &ids).await
    else {
        panic!("the batch did not end");
    };
    answers.sort_by(|a, b| a.0.cmp(&b.0));
    let text = answers[0].1.as_ref().map(|o| o.text.as_str());
    assert_eq!(text, Ok("بسم الله الرحمن الرحيم"));
    assert_eq!(
        answers[1].1,
        Err(ProviderError::InvalidRequest(
            "The PDF could not be read".into()
        ))
    );
}

#[tokio::test]
async fn openai_uploads_a_jsonl_file_and_reads_the_output_and_error_files() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "file-in" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batches"))
        .and(body_partial_json(serde_json::json!({
            "input_file_id": "file-in",
            "endpoint": "/v1/responses",
            "completion_window": "24h",
            // Should Kalamu never delete them, the answers expire after 30 days.
            "output_expires_after": { "anchor": "created_at", "seconds": 2_592_000 },
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "batch_1", "status": "validating",
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/batches/batch_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "batch_1",
            "status": "expired",
            "output_file_id": "file-out",
            "error_file_id": "file-err",
            "request_counts": { "total": 2, "completed": 1, "failed": 1 },
        })))
        .mount(&server)
        .await;
    let output = jsonl(&[serde_json::json!({
        "id": "batch_req_1", "custom_id": "p0", "error": null,
        "response": { "status_code": 200, "request_id": "r1", "body": fixture("openai_ok.json") },
    })]);
    let errors = jsonl(&[serde_json::json!({
        "id": "batch_req_2", "custom_id": "p1", "response": null,
        "error": { "code": "batch_expired", "message": "This request could not be executed" },
    })]);
    for (file, body) in [("file-out", output), ("file-err", errors)] {
        Mock::given(method("GET"))
            .and(path(format!("/files/{file}/content")))
            .respond_with(ResponseTemplate::new(200).set_body_string(body))
            .mount(&server)
            .await;
    }

    let openai = OpenAi::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    let (pages, langs, opts) = (
        [page(1), page(2)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    assert!(!openai.batches(Task::AudioTranscription, "gpt-transcribe"));
    let id = openai
        .submit_batch(&key, &requests("gpt-6-luna", &pages, &langs, &opts))
        .await;
    assert_eq!(id.as_deref(), Ok("batch_1"));
    let sent = server.received_requests().await.unwrap_or_default();
    let upload = String::from_utf8_lossy(&sent[0].body);
    assert!(upload.contains(r#""custom_id":"p1""#), "{upload}");
    assert!(upload.contains(r#""url":"/v1/responses""#));
    assert!(upload.contains("name=\"purpose\"") && upload.contains("batch"));
    // The requests uploaded expire after seven days, should Kalamu never delete them.
    assert!(upload.contains("name=\"expires_after[anchor]\"\r\n\r\ncreated_at"));
    assert!(upload.contains("name=\"expires_after[seconds]\"\r\n\r\n604800"));
    // Each line caches its instructions explicitly with a 12-hour TTL for batches.
    assert!(
        upload.contains(r#""prompt_cache_options":{"mode":"explicit","ttl":"12h"}"#),
        "{upload}"
    );
    assert!(
        upload.contains(r#""prompt_cache_key":"kalamu-"#),
        "{upload}"
    );
    assert!(upload.contains(r#""role":"developer""#), "{upload}");
    assert!(upload.contains(r#""prompt_cache_breakpoint":{"mode":"explicit"}"#));

    let ids = ["p0".to_string(), "p1".to_string()];
    let Ok(BatchProgress::Ended(mut answers)) = openai
        .poll_batch(&key, "batch_1", context("gpt-6-luna"), &ids)
        .await
    else {
        panic!("the batch did not end");
    };
    answers.sort_by(|a, b| a.0.cmp(&b.0));
    assert!(answers[0].1.is_ok());
    assert!(matches!(answers[1].1, Err(ProviderError::Transient(_))));
}

/// Sent by the engine, OpenAI's requests are uploaded and told to the batch's record first; the
/// batch is then made from the file. An upload cut short made no batch, and one whose batch gets no
/// answer is left to the record to delete.
#[tokio::test]
async fn openai_uploads_its_requests_before_it_makes_the_batch() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "file-in" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batches"))
        .and(body_partial_json(
            serde_json::json!({ "input_file_id": "file-in" }),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "batch_1" })),
        )
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batches"))
        .respond_with(ResponseTemplate::new(522))
        .with_priority(10)
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    let (pages, langs, opts) = ([page(1)], LanguageChoice::Auto, SetupOptions::default());
    let batch = requests("gpt-6-luna", &pages, &langs, &opts);
    let log = UploadList::default();
    assert_eq!(
        openai.upload_batch(&key, &batch, &log).await,
        Ok(Some("file-in".to_string()))
    );
    assert_eq!(log.files(), ["file-in"]);
    let paths = |sent: Vec<wiremock::Request>| -> Vec<String> {
        sent.iter()
            .map(|r| format!("{} {}", r.method, r.url.path()))
            .collect()
    };
    assert_eq!(
        paths(server.received_requests().await.unwrap_or_default()),
        ["POST /files"],
        "no batch asked for yet"
    );
    assert_eq!(
        openai.submit_uploaded_batch(&key, "file-in", &batch).await,
        Ok("batch_1".to_string())
    );
    assert!(matches!(
        openai.submit_uploaded_batch(&key, "file-in", &batch).await,
        Err(ProviderError::Transient(_))
    ));
    assert_eq!(
        paths(server.received_requests().await.unwrap_or_default()),
        ["POST /files", "POST /batches", "POST /batches"],
        "the file uploaded once, and deleted by whoever recorded it"
    );
}

/// Gemini's batches are written item by item into the body that is sent: still one JSON
/// document of the documented shape, each request under its id, sent as JSON.
#[tokio::test]
async fn gemini_sends_each_request_of_a_batch_under_its_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "name": "batches/1", "id": "job_1" })),
        )
        .mount(&server)
        .await;
    let key = ApiKey::new("k");
    let (pages, langs, opts) = (
        [page(1), page(2), page(3)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let sent = gemini
        .submit_batch(&key, &requests("gemini-3.8-flash", &pages, &langs, &opts))
        .await;
    assert_eq!(sent.as_deref(), Ok("batches/1"));

    let received = server.received_requests().await.unwrap_or_default();
    assert_eq!(received.len(), 1);
    assert_eq!(
        received[0]
            .headers
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("application/json")
    );
    let gemini: serde_json::Value = serde_json::from_slice(&received[0].body).unwrap_or_default();
    assert_eq!(gemini["batch"]["display_name"], "kalamu");
    let items = gemini
        .pointer("/batch/input_config/requests/requests")
        .and_then(serde_json::Value::as_array)
        .cloned()
        .unwrap_or_default();
    assert_eq!(items.len(), 3, "{gemini}");
    for (i, item) in items.iter().enumerate() {
        assert_eq!(item["metadata"]["key"], format!("p{i}"));
        assert!(item["request"]["contents"].is_array(), "{item}");
        // Each request asks Google not to log it.
        assert_eq!(item["request"]["store"], false, "{item}");
    }
}

/// The JSON lines of a multipart upload: each line of its body that is a JSON object.
fn uploaded_lines(body: &[u8]) -> Vec<serde_json::Value> {
    String::from_utf8_lossy(body)
        .lines()
        .filter(|l| l.starts_with('{'))
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// A photographed page as Mistral OCR reads it, in the size of the 1755 letter of the test pass
/// (1.8 MB): two of them passed the 2.5 MB an inline job's body may hold.
fn photographed_page(number: u32) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(number),
        mime: "image/jpeg".into(),
        bytes: vec![0xFF; 1_840_941].into(),
        file_name: format!("dodington-p{number}.jpg"),
    }
}

/// Mistral's requests go in a JSON Lines file uploaded for the batch, each under its id, and the
/// job names that file: never inline, where two photographed pages were refused with an HTML
/// "Bad Request (400)" page (1.10.0-rc2).
#[tokio::test]
async fn mistral_uploads_its_requests_as_a_file_the_job_names() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "file-in", "object": "file", "bytes": 5_000_000, "purpose": "batch",
            "filename": "batch.jsonl" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batch/jobs"))
        .and(header("content-type", "application/json"))
        .and(body_partial_json(serde_json::json!({
            "input_files": ["file-in"], "endpoint": "/v1/ocr", "model": "mistral-ocr-4-1",
            "timeout_hours": 24 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_1", "object": "batch", "endpoint": "/v1/ocr", "model": "mistral-ocr-4-1",
            "input_files": ["file-in"], "errors": [], "status": "QUEUED", "created_at": 1,
            "total_requests": 2, "completed_requests": 0, "succeeded_requests": 0,
            "failed_requests": 0 })))
        .mount(&server)
        .await;
    let key = ApiKey::new("k");
    let (pages, langs, opts) = (
        [photographed_page(1), page(2)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let sent = mistral
        .submit_batch(
            &key,
            &requests_with_tuning("mistral-ocr-4-1", &pages, &langs, &opts, &OCR_TUNING),
        )
        .await;
    assert_eq!(sent.as_deref(), Ok("job_1"));

    let received = server.received_requests().await.unwrap_or_default();
    assert_eq!(received.len(), 2, "{received:?}");
    let upload = &received[0];
    assert_eq!(upload.url.path(), "/files");
    let form = upload
        .headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default();
    assert!(form.starts_with("multipart/form-data"), "{form}");
    let text = String::from_utf8_lossy(&upload.body);
    assert!(text.contains("name=\"purpose\"\r\n\r\nbatch"), "no purpose");
    assert!(text.contains("filename=\"batch.jsonl\""), "no file name");
    let lines = uploaded_lines(&upload.body);
    assert_eq!(lines.len(), 2);
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line["custom_id"], format!("p{i}"));
        assert_eq!(line["body"]["model"], "mistral-ocr-4-1");
    }
    assert_eq!(lines[0]["body"]["document"]["type"], "image_url");
    assert!(
        lines[0]["body"]["document"]["image_url"]
            .as_str()
            .is_some_and(|u| u.starts_with("data:image/jpeg;base64,/////")),
        "{}",
        &lines[0]["body"]["document"].to_string()[..80]
    );
    assert_eq!(
        lines[1]["body"]["document"]["document_url"],
        "data:application/pdf;base64,JVBERi0xLjUgZmFrZQ=="
    );

    // The job names the file and holds no request itself.
    let job: serde_json::Value = serde_json::from_slice(&received[1].body).unwrap_or_default();
    assert!(job.get("requests").is_none(), "{job}");
}

/// A file no job will name, because Mistral refused the job, is deleted at once; Mistral's HTML
/// error page reaches the researcher as one short sentence.
#[tokio::test]
async fn mistral_deletes_the_uploaded_file_when_the_job_is_not_made() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "file-in" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batch/jobs"))
        .respond_with(
            ResponseTemplate::new(400)
                .insert_header("content-type", "text/html")
                .set_body_string(fixture_text("mistral_400.html")),
        )
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-in"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "file-in", "object": "file", "deleted": true })))
        .mount(&server)
        .await;
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let (pages, langs, opts) = ([page(1)], LanguageChoice::Auto, SetupOptions::default());
    let sent = mistral
        .submit_batch(
            &ApiKey::new("k"),
            &requests_with_tuning("mistral-ocr-4-1", &pages, &langs, &opts, &OCR_TUNING),
        )
        .await;
    assert_eq!(
        sent,
        Err(ProviderError::InvalidRequest(
            "The provider refused the request (400 Bad Request).".into()
        ))
    );
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received
            .iter()
            .any(|r| r.method.as_str() == "DELETE" && r.url.path() == "/files/file-in"),
        "{received:?}"
    );
}

#[tokio::test]
async fn mistral_batches_chat_text_extraction_through_chat_completions() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "file-chat-in", "object": "file", "bytes": 1024, "purpose": "batch",
            "filename": "batch.jsonl" })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batch/jobs"))
        .and(body_partial_json(serde_json::json!({
            "input_files": ["file-chat-in"],
            "endpoint": "/v1/chat/completions",
            "model": "mistral-5-nano",
            "timeout_hours": 24,
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_chat_1", "object": "batch", "endpoint": "/v1/chat/completions",
            "model": "mistral-5-nano", "input_files": ["file-chat-in"], "errors": [],
            "status": "QUEUED", "created_at": 1, "total_requests": 1,
            "completed_requests": 0, "succeeded_requests": 0, "failed_requests": 0 })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/batch/jobs/job_chat_1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_chat_1",
            "object": "batch",
            "endpoint": "/v1/chat/completions",
            "model": "mistral-5-nano",
            "status": "SUCCESS",
            "outputs": [{
                "custom_id": "p0",
                "response": {
                    "status_code": 200,
                    "body": {
                        "model": "mistral-5-nano",
                        "choices": [{
                            "index": 0,
                            "finish_reason": "stop",
                            "message": {
                                "role": "assistant",
                                "content": [
                                    { "type": "thinking", "thinking": [{ "type": "text", "text": "Reading." }] },
                                    { "type": "text", "text": "Page one text." }
                                ]
                            }
                        }],
                        "usage": { "prompt_tokens": 900, "completion_tokens": 30, "total_tokens": 930 }
                    }
                }
            }]
        })))
        .mount(&server)
        .await;

    let key = ApiKey::new("k");
    let pages = [PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: vec![0x89, 0x50, 0x4E, 0x47].into(),
        file_name: "page-1.png".into(),
    }];
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let chat_tuning = Tuning {
        reasoning: Some("low".into()),
        ..Tuning::default()
    };
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let job_id = mistral
        .submit_batch(
            &key,
            &requests_with_tuning("mistral-5-nano", &pages, &langs, &opts, &chat_tuning),
        )
        .await
        .unwrap_or_default();
    assert_eq!(job_id, "job_chat_1");

    let received = server.received_requests().await.unwrap_or_default();
    let lines = uploaded_lines(&received[0].body);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["body"]["model"], "mistral-5-nano");
    assert_eq!(lines[0]["body"]["reasoning_effort"], "low");
    assert!(lines[0]["body"].get("response_format").is_none());
    assert_eq!(
        lines[0]["body"]["messages"][1]["content"][0]["type"],
        "image_url"
    );

    let polled = mistral
        .poll_batch(
            &key,
            "job_chat_1",
            context("mistral-5-nano"),
            &["p0".into()],
        )
        .await
        .unwrap_or_else(|e| panic!("poll failed: {e}"));
    match polled {
        BatchProgress::Ended(answers) => {
            assert_eq!(answers.len(), 1);
            let out = answers[0].1.as_ref().unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(out.text, "Page one text.");
            assert_eq!(out.usage.input_tokens, 900);
            assert_eq!(out.usage.output_tokens, 30);
        }
        other => panic!("expected Ended, got {other:?}"),
    }
}

/// What a settled OpenAI batch left is named from the batch, by its id, and deleted file by
/// file; a batch still running names nothing yet, and a file or batch already gone is no error.
#[tokio::test]
async fn openai_names_a_settled_batch_s_files_and_deletes_them() {
    let server = MockServer::start().await;
    for (id, status) in [("batch_done", "completed"), ("batch_busy", "cancelling")] {
        Mock::given(method("GET"))
            .and(path(format!("/batches/{id}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": id,
                "object": "batch",
                "status": status,
                "input_file_id": "file-in",
                "output_file_id": "file-out",
                "error_file_id": null,
            })))
            .mount(&server)
            .await;
    }
    Mock::given(method("GET"))
        .and(path("/batches/batch_gone"))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "error": { "message": "No batch found with id 'batch_gone'.",
                "type": "invalid_request_error" } })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-in"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "file-in", "object": "file", "deleted": true })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-out"))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "error": { "message": "No such File object: file-out" } })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-busy"))
        .respond_with(ResponseTemplate::new(503).set_body_string("overloaded"))
        .mount(&server)
        .await;

    let openai = OpenAi::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    assert_eq!(
        openai.batch_files(&key, "batch_done").await,
        Ok(Some(vec!["file-in".into(), "file-out".into()]))
    );
    assert_eq!(openai.batch_files(&key, "batch_busy").await, Ok(None));
    assert_eq!(
        openai.batch_files(&key, "batch_gone").await,
        Ok(Some(Vec::new()))
    );
    assert_eq!(openai.delete_batch_file(&key, "file-in").await, Ok(()));
    assert_eq!(
        openai.delete_batch_file(&key, "file-out").await,
        Ok(()),
        "already gone"
    );
    assert!(matches!(
        openai.delete_batch_file(&key, "file-busy").await,
        Err(ProviderError::Transient(_))
    ));
    // Only the batches asked about and the files named were touched: nothing was listed.
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received.iter().all(|r| r.url.path() != "/files"),
        "{received:?}"
    );
}

/// An uploaded file no batch will name, because creating the batch failed, is deleted at once.
#[tokio::test]
async fn openai_deletes_the_uploaded_file_when_the_batch_is_not_made() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": "file-in" })),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/batches"))
        .respond_with(ResponseTemplate::new(400).set_body_json(serde_json::json!({
            "error": { "message": "Invalid endpoint" } })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/file-in"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "file-in", "object": "file", "deleted": true })))
        .mount(&server)
        .await;
    let openai = OpenAi::with_base_url(client(), &server.uri());
    let (pages, langs, opts) = ([page(1)], LanguageChoice::Auto, SetupOptions::default());
    let sent = openai
        .submit_batch(
            &ApiKey::new("k"),
            &requests("gpt-6-luna", &pages, &langs, &opts),
        )
        .await;
    assert_eq!(
        sent,
        Err(ProviderError::InvalidRequest("Invalid endpoint".into()))
    );
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received
            .iter()
            .any(|r| r.method.as_str() == "DELETE" && r.url.path() == "/files/file-in"),
        "{received:?}"
    );
}

/// A settled Mistral job names its input, output and error files; one still running names
/// nothing yet. Each is deleted by its id.
#[tokio::test]
async fn mistral_names_a_settled_job_s_files_and_deletes_them() {
    let server = MockServer::start().await;
    for (id, status) in [
        ("job_done", "SUCCESS"),
        ("job_busy", "CANCELLATION_REQUESTED"),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/batch/jobs/{id}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": id,
                "object": "batch",
                "status": status,
                "input_files": ["7ad0c39f-inline"],
                "output_file": "c1d2e3f4-out",
                "error_file": "a9b8c7d6-err",
                "endpoint": "/v1/ocr",
                "total_requests": 2,
            })))
            .mount(&server)
            .await;
    }
    for file in ["7ad0c39f-inline", "c1d2e3f4-out"] {
        Mock::given(method("DELETE"))
            .and(path(format!("/files/{file}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": file, "object": "file", "deleted": true })))
            .mount(&server)
            .await;
    }
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    assert_eq!(
        mistral.batch_files(&key, "job_done").await,
        Ok(Some(vec![
            "7ad0c39f-inline".into(),
            "c1d2e3f4-out".into(),
            "a9b8c7d6-err".into()
        ]))
    );
    assert_eq!(mistral.batch_files(&key, "job_busy").await, Ok(None));
    assert_eq!(
        mistral.delete_batch_file(&key, "7ad0c39f-inline").await,
        Ok(())
    );
    // Not mounted: the mock server answers 404, which counts as deleted.
    assert_eq!(
        mistral.delete_batch_file(&key, "a9b8c7d6-err").await,
        Ok(())
    );
    // The job's status is read without its answers inline.
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received.iter().all(|r| r.url.query().is_none()),
        "{received:?}"
    );
}

/// Claude keeps an ended batch, its requests and answers, until it is deleted: the batch itself
/// is named, by its id, and deleted with the key in its header; one still running or being
/// cancelled names nothing yet, and a batch already gone is no error.
#[tokio::test]
async fn claude_names_an_ended_batch_and_deletes_it() {
    let server = MockServer::start().await;
    for (id, status) in [
        ("msgbatch_done", "ended"),
        ("msgbatch_busy", "in_progress"),
        ("msgbatch_stopping", "canceling"),
    ] {
        Mock::given(method("GET"))
            .and(path(format!("/messages/batches/{id}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": id,
                "type": "message_batch",
                "processing_status": status,
                "request_counts": { "processing": 0, "succeeded": 2, "errored": 0,
                    "canceled": 0, "expired": 0 },
                "ended_at": null,
                "created_at": "2026-11-16T09:00:00Z",
                "expires_at": "2026-11-17T09:00:00Z",
                "archived_at": null,
                "cancel_initiated_at": null,
                "results_url": null,
            })))
            .mount(&server)
            .await;
    }
    let not_found = || {
        ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "type": "error",
            "error": { "type": "not_found_error", "message": "Not found" },
        }))
    };
    Mock::given(method("GET"))
        .and(path("/messages/batches/msgbatch_gone"))
        .respond_with(not_found())
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/messages/batches/msgbatch_done"))
        .and(header("x-api-key", "k"))
        .and(header("anthropic-version", "2026-10-21"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "msgbatch_done", "type": "message_batch_deleted" })))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/messages/batches/msgbatch_gone"))
        .respond_with(not_found())
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/messages/batches/msgbatch_overloaded"))
        .respond_with(ResponseTemplate::new(529).set_body_json(serde_json::json!({
            "type": "error",
            "error": { "type": "overloaded_error", "message": "Overloaded" },
        })))
        .mount(&server)
        .await;

    let claude = Anthropic::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    assert_eq!(
        claude.batch_files(&key, "msgbatch_done").await,
        Ok(Some(vec!["msgbatch_done".into()]))
    );
    assert_eq!(claude.batch_files(&key, "msgbatch_busy").await, Ok(None));
    assert_eq!(
        claude.batch_files(&key, "msgbatch_stopping").await,
        Ok(None)
    );
    assert_eq!(
        claude.batch_files(&key, "msgbatch_gone").await,
        Ok(Some(Vec::new()))
    );
    assert_eq!(
        claude.delete_batch_file(&key, "msgbatch_done").await,
        Ok(())
    );
    assert_eq!(
        claude.delete_batch_file(&key, "msgbatch_gone").await,
        Ok(()),
        "already gone"
    );
    assert!(
        claude
            .delete_batch_file(&key, "msgbatch_overloaded")
            .await
            .is_err()
    );
    // Only the batches asked about were touched: nothing was listed, nothing cancelled, and
    // the key went only in its header.
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received.iter().all(|r| r.url.path() != "/messages/batches"
            && !r.url.path().ends_with("/cancel")
            && r.url.query().is_none()),
        "{received:?}"
    );
}

/// An inline Gemini batch leaves no file: once it has ended it names only itself, which holds
/// its answers, and is deleted; one Google no longer knows names nothing. A batch small enough
/// to go inline uploads nothing.
#[tokio::test]
async fn an_inline_gemini_batch_uploads_nothing_and_is_deleted_once_ended() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/batches/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "batches/1",
            "metadata": { "state": "BATCH_STATE_SUCCEEDED",
                "output": { "inlinedResponses": { "inlinedResponses": [
                    { "response": fixture("gemini_ok.json"), "metadata": { "key": "p0" } },
                ] } } },
            "done": true,
        })))
        .mount(&server)
        .await;
    let key = ApiKey::new("k");
    let gemini = Gemini::with_base_url(client(), &server.uri());
    let (pages, langs, opts) = (
        [page(1), page(2)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    assert_eq!(
        gemini
            .upload_batch(
                &key,
                &requests("gemini-3.8-flash", &pages, &langs, &opts),
                &UploadList::default(),
            )
            .await,
        Ok(None)
    );
    assert_eq!(
        gemini.batch_files(&key, "batches/1").await,
        Ok(Some(vec!["batches/1".to_string()]))
    );
    // Not mounted: Google no longer knows the batch.
    assert_eq!(
        gemini.batch_files(&key, "batches/gone").await,
        Ok(Some(Vec::new()))
    );
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received.iter().all(|r| r.method.as_str() == "GET"),
        "{received:?}"
    );

    Mock::given(method("DELETE"))
        .and(path("/batches/1"))
        .and(header("x-goog-api-key", "k"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .expect(1)
        .mount(&server)
        .await;
    assert_eq!(gemini.delete_batch_file(&key, "batches/1").await, Ok(()));
    // One already gone counts as deleted; a refusal is an error the engine retries later,
    // never the job's.
    assert_eq!(gemini.delete_batch_file(&key, "batches/gone").await, Ok(()));
    Mock::given(method("DELETE"))
        .and(path("/batches/refused"))
        .respond_with(ResponseTemplate::new(500).set_body_json(serde_json::json!({
            "error": { "code": 500, "message": "Internal error.", "status": "INTERNAL" } })))
        .mount(&server)
        .await;
    assert!(
        gemini
            .delete_batch_file(&key, "batches/refused")
            .await
            .is_err()
    );
    // Nothing but a file or a batch is ever deleted, and never by an address that would reach
    // another method.
    for name in [
        "models/gemini-3.8-flash",
        "batches/1:cancel",
        "batches/",
        "cachedContents/1",
    ] {
        assert!(
            matches!(
                gemini.delete_batch_file(&key, name).await,
                Err(ProviderError::InvalidRequest(_))
            ),
            "{name}"
        );
    }
}

/// A page large enough that two of them pass the 20 MB a batch may carry inline.
fn large_page(number: u32) -> PreparedInput {
    PreparedInput {
        bytes: vec![b'%'; 8 * 1024 * 1024].into(),
        ..page(number)
    }
}

/// A Gemini batch above the inline limit is written as JSON Lines, uploaded through the Files
/// API's resumable upload, and made from the file; its answers are read from the file Google
/// writes, by key, a failed line included. Once it has ended it names both files, which are
/// deleted, one already gone counting as deleted. Shapes from Google's batch, Files and
/// reference pages; no live run has confirmed them.
#[tokio::test]
async fn gemini_uploads_a_large_batch_as_a_file_and_reads_the_answers_file() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/upload/files"))
        .and(header("x-goog-api-key", "k"))
        .and(header("X-Goog-Upload-Protocol", "resumable"))
        .and(header("X-Goog-Upload-Command", "start"))
        .and(header(
            "X-Goog-Upload-Header-Content-Type",
            "application/jsonl",
        ))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header(
                    "x-goog-upload-url",
                    format!("{}/upload-session/1?upload_id=xyz", server.uri()),
                )
                .set_body_json(serde_json::json!({})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/upload-session/1"))
        .and(header("X-Goog-Upload-Offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "file": {
                "name": "files/kalamu-in",
                "displayName": "kalamu-batch",
                "mimeType": "application/jsonl",
                "sizeBytes": "22369700",
                "uri": "https://generativelanguage.googleapis.com/v1beta/files/kalamu-in",
                "state": "ACTIVE",
                "source": "UPLOADED",
            }
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/models/gemini-3.8-flash:batchGenerateContent"))
        .and(body_partial_json(serde_json::json!({ "batch": {
            "display_name": "kalamu",
            "input_config": { "file_name": "files/kalamu-in" },
        } })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "batches/big",
            "metadata": { "state": "BATCH_STATE_PENDING" },
        })))
        .mount(&server)
        .await;
    let ended = serde_json::json!({
        "name": "batches/big",
        "metadata": {
            "name": "batches/big",
            "model": "models/gemini-3.8-flash",
            "state": "BATCH_STATE_SUCCEEDED",
            "inputConfig": { "fileName": "files/kalamu-in" },
            "output": { "responsesFile": "files/batch-out" },
            "batchStats": { "requestCount": "2", "successfulRequestCount": "1",
                "failedRequestCount": "1" },
        },
        "done": true,
        "response": { "responsesFile": "files/batch-out" },
    });
    Mock::given(method("GET"))
        .and(path("/batches/big"))
        .respond_with(ResponseTemplate::new(200).set_body_json(ended))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/batches/busy"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "name": "batches/busy",
            "metadata": { "state": "BATCH_STATE_RUNNING",
                "inputConfig": { "fileName": "files/other-in" } },
        })))
        .mount(&server)
        .await;
    let answers = jsonl(&[
        serde_json::json!({ "key": "p1", "error": { "code": 400,
            "message": "The document has no pages.", "status": "INVALID_ARGUMENT" } }),
        serde_json::json!({ "key": "p0", "response": fixture("gemini_ok.json") }),
    ]);
    Mock::given(method("GET"))
        .and(path("/download/files/batch-out:download"))
        .and(header("x-goog-api-key", "k"))
        .respond_with(ResponseTemplate::new(200).set_body_string(answers))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/kalamu-in"))
        .and(header("x-goog-api-key", "k"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/batch-out"))
        .respond_with(ResponseTemplate::new(404).set_body_json(serde_json::json!({
            "error": { "code": 404, "message": "File not found.", "status": "NOT_FOUND" } })))
        .mount(&server)
        .await;

    let gemini = Gemini::with_base_url(client(), &server.uri());
    let key = ApiKey::new("k");
    let (pages, langs, opts) = (
        [large_page(1), large_page(2)],
        LanguageChoice::Auto,
        SetupOptions::default(),
    );
    let batch = requests("gemini-3.8-flash", &pages, &langs, &opts);
    let file = gemini
        .upload_batch(&key, &batch, &UploadList::default())
        .await;
    assert_eq!(file, Ok(Some("files/kalamu-in".to_string())));
    let id = gemini
        .submit_uploaded_batch(&key, "files/kalamu-in", &batch)
        .await;
    assert_eq!(id.as_deref(), Ok("batches/big"));

    let sent = server.received_requests().await.unwrap_or_default();
    let upload = sent
        .iter()
        .find(|r| r.url.path() == "/upload-session/1")
        .map(|r| r.body.clone())
        .unwrap_or_default();
    let start = sent.iter().find(|r| r.url.path() == "/upload/files");
    assert_eq!(
        start
            .and_then(|r| r.headers.get("X-Goog-Upload-Header-Content-Length"))
            .and_then(|v| v.to_str().ok()),
        Some(upload.len().to_string().as_str())
    );
    let lines: Vec<serde_json::Value> = String::from_utf8_lossy(&upload)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    assert_eq!(lines.len(), 2);
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line["key"], format!("p{i}"));
        assert!(line["request"]["contents"].is_array());
        assert_eq!(
            line["request"]["generationConfig"]["mediaResolution"],
            "MEDIA_RESOLUTION_HIGH"
        );
        assert_eq!(line["request"]["store"], false);
    }
    // The bytes are sent and the upload finished in one request (wiremock's matcher would split
    // the value at its comma), and the key goes to the API's own address, never to the upload
    // session's.
    let session: Vec<_> = sent
        .iter()
        .filter(|r| r.url.path() == "/upload-session/1")
        .collect();
    assert_eq!(session.len(), 1);
    assert_eq!(
        session[0]
            .headers
            .get("X-Goog-Upload-Command")
            .and_then(|v| v.to_str().ok()),
        Some("upload, finalize")
    );
    assert!(!session[0].headers.contains_key("x-goog-api-key"));

    let ids = ["p0".to_string(), "p1".to_string()];
    let Ok(BatchProgress::Ended(mut answers)) = gemini
        .poll_batch(&key, "batches/big", context("gemini-3.8-flash"), &ids)
        .await
    else {
        panic!("the batch did not end");
    };
    answers.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        answers[0].1.as_ref().map(|o| o.text.as_str()),
        Ok("Bamako, le 3 mai 1957\nMonsieur le Gouverneur,")
    );
    assert_eq!(
        answers[1].1,
        Err(ProviderError::InvalidRequest(
            "The document has no pages.".into()
        ))
    );

    assert_eq!(
        gemini.batch_files(&key, "batches/big").await,
        Ok(Some(vec![
            "files/kalamu-in".into(),
            "files/batch-out".into(),
            "batches/big".into()
        ]))
    );
    assert_eq!(gemini.batch_files(&key, "batches/busy").await, Ok(None));
    assert_eq!(
        gemini.delete_batch_file(&key, "files/kalamu-in").await,
        Ok(())
    );
    assert_eq!(
        gemini.delete_batch_file(&key, "files/batch-out").await,
        Ok(()),
        "already gone"
    );
    // The batch goes last; nothing was listed.
    assert_eq!(gemini.delete_batch_file(&key, "batches/big").await, Ok(()));
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received
            .iter()
            .any(|r| r.method.as_str() == "DELETE" && r.url.path() == "/batches/big"),
        "{received:?}"
    );
    assert!(
        received
            .iter()
            .all(|r| r.url.path() != "/files" && r.url.path() != "/batches"),
        "{received:?}"
    );
}

/// A piece of an interview, as the engine cuts a recording.
fn recording(index: u32) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Segment {
            index,
            start_ms: u64::from(index) * 60_000,
            end_ms: u64::from(index + 1) * 60_000,
        },
        mime: "audio/mpeg".into(),
        bytes: vec![index as u8; 64].into(),
        file_name: format!("entretien-{index}.mp3"),
    }
}

fn transcriptions<'a>(
    pieces: &'a [PreparedInput],
    languages: &'a LanguageChoice,
    options: &'a SetupOptions,
) -> Vec<(String, ProcessRequest<'a>)> {
    pieces
        .iter()
        .enumerate()
        .map(|(i, input)| {
            (
                format!("p{i}"),
                ProcessRequest {
                    questions: None,
                    task: Task::AudioTranscription,
                    model: "voxtral-mini-transcribe-3-0",
                    prompt: "",
                    user_prompt: "",
                    input,
                    languages,
                    options,
                    tuning: &TUNING,
                    analysis: None,
                    stop: &STOP,
                },
            )
        })
        .collect()
}

/// Mounts `/files` answering an upload for `purpose` with each of `ids` in turn.
async fn uploads(server: &MockServer, purpose: &str, ids: &[&str]) {
    for (i, id) in ids.iter().enumerate() {
        Mock::given(method("POST"))
            .and(path("/files"))
            .and(body_string_contains(format!(
                "name=\"purpose\"\r\n\r\n{purpose}\r\n"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "id": id, "object": "file", "bytes": 64, "purpose": purpose })))
            .up_to_n_times(1)
            .with_priority(i as u8 + 1)
            .mount(server)
            .await;
    }
}

/// Recordings go in a Mistral batch too: each uploaded for transcription first, its request
/// naming it by `file_id` with the fields a request sent at once carries, the job on the
/// transcriptions endpoint; its answers are read as transcriptions, and once it has settled the
/// recordings are named for deleting with the job's own files.
#[tokio::test]
async fn mistral_batches_recordings_uploaded_one_by_one() {
    let server = MockServer::start().await;
    uploads(&server, "audio", &["rec-0", "rec-1"]).await;
    uploads(&server, "batch", &["file-in"]).await;
    Mock::given(method("POST"))
        .and(path("/batch/jobs"))
        .and(body_partial_json(serde_json::json!({
            "input_files": ["file-in"], "endpoint": "/v1/audio/transcriptions",
            "model": "voxtral-mini-transcribe-3-0", "timeout_hours": 24 })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_audio", "status": "QUEUED", "input_files": ["file-in"],
            "endpoint": "/v1/audio/transcriptions", "total_requests": 2 })))
        .mount(&server)
        .await;
    let key = ApiKey::new("k");
    let pieces = [recording(0), recording(1)];
    let langs = LanguageChoice::Explicit(vec![kalamu_core::LanguageCode::new("fr")]);
    let opts = SetupOptions {
        diarize: true,
        vocabulary: Some("Samory Touré".into()),
        ..SetupOptions::default()
    };
    let mistral = Mistral::with_base_url(client(), &server.uri());
    assert!(mistral.batches(Task::AudioTranscription, "voxtral-mini-transcribe-3-0"));
    let sent = mistral
        .submit_batch(&key, &transcriptions(&pieces, &langs, &opts))
        .await;
    assert_eq!(sent.as_deref(), Ok("job_audio"));

    let received = server.received_requests().await.unwrap_or_default();
    assert_eq!(received.len(), 4, "{received:?}");
    let recording_sent = String::from_utf8_lossy(&received[0].body).to_string();
    assert!(recording_sent.contains("filename=\"entretien-0.mp3\""));
    assert!(recording_sent.contains("Content-Type: audio/mpeg"));
    let lines = uploaded_lines(&received[2].body);
    assert_eq!(lines.len(), 2);
    for (i, line) in lines.iter().enumerate() {
        assert_eq!(line["custom_id"], format!("p{i}"));
        assert_eq!(
            line["body"],
            serde_json::json!({
                "model": "voxtral-mini-transcribe-3-0",
                "file_id": format!("rec-{i}"),
                "language": "fr",
                "timestamp_granularities": ["segment"],
                "diarize": true,
                "context_bias": ["Samory Touré"],
            })
        );
    }

    // The answers, read as transcriptions.
    Mock::given(method("GET"))
        .and(path("/batch/jobs/job_audio"))
        .and(wiremock::matchers::query_param("inline", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_audio", "status": "SUCCESS", "endpoint": "/v1/audio/transcriptions",
            "outputs": [
                { "custom_id": "p1", "response": { "status_code": 200, "body": {
                    "model": "voxtral-mini-transcribe-3-0", "text": " Merci.", "language": null,
                    "segments": [{ "start": 0.4, "end": 1.0, "text": " Merci.",
                        "speaker_id": "speaker_2" }],
                    "usage": { "prompt_audio_seconds": 60 } } } },
                { "custom_id": "p0", "response": { "status_code": 422, "body": {
                    "message": "Invalid language alpha2 code" } } },
            ] })))
        .mount(&server)
        .await;
    let ids = ["p0".to_string(), "p1".to_string()];
    let ctx = BatchContext {
        task: Task::AudioTranscription,
        model: "voxtral-mini-transcribe-3-0",
        analysis: None,
        speakers: true,
    };
    let Ok(BatchProgress::Ended(mut answers)) =
        mistral.poll_batch(&key, "job_audio", ctx, &ids).await
    else {
        panic!("the batch did not end");
    };
    answers.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        answers[0].1,
        Err(ProviderError::InvalidRequest(
            "Invalid language alpha2 code".into()
        ))
    );
    let out = answers[1].1.as_ref().ok();
    assert_eq!(out.map(|o| o.segments.len()), Some(1));
    assert_eq!(out.map(|o| o.warnings.len()), Some(0));
    assert_eq!(
        out.and_then(|o| o.segments[0].speaker.as_deref()),
        Some("Speaker 2")
    );
    assert_eq!(out.map(|o| o.usage.audio_seconds), Some(60.0));

    // Settled: its files, and the recordings its requests' file names.
    Mock::given(method("GET"))
        .and(path("/batch/jobs/job_audio"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "job_audio", "status": "SUCCESS", "endpoint": "/v1/audio/transcriptions",
            "input_files": ["file-in"], "output_file": "file-out", "error_file": null })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/files/file-in/content"))
        .respond_with(ResponseTemplate::new(200).set_body_string(jsonl(&lines)))
        .mount(&server)
        .await;
    assert_eq!(
        mistral.batch_files(&key, "job_audio").await,
        Ok(Some(vec![
            "file-in".into(),
            "file-out".into(),
            "rec-0".into(),
            "rec-1".into()
        ]))
    );
}

/// A recording uploaded for a batch that is never made is deleted at once, like the requests'
/// file: no job will name it.
#[tokio::test]
async fn mistral_deletes_the_recordings_when_the_job_is_not_made() {
    let server = MockServer::start().await;
    uploads(&server, "audio", &["rec-0"]).await;
    // The second recording is refused.
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(ResponseTemplate::new(413).set_body_json(serde_json::json!({
            "message": "File too large" })))
        .with_priority(10)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/files/rec-0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "rec-0", "object": "file", "deleted": true })))
        .mount(&server)
        .await;
    let pieces = [recording(0), recording(1)];
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let sent = Mistral::with_base_url(client(), &server.uri())
        .submit_batch(&ApiKey::new("k"), &transcriptions(&pieces, &langs, &opts))
        .await;
    assert!(
        matches!(sent, Err(ProviderError::InvalidRequest(_))),
        "{sent:?}"
    );
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received
            .iter()
            .any(|r| r.method.as_str() == "DELETE" && r.url.path() == "/files/rec-0"),
        "{received:?}"
    );
    assert!(
        received.iter().all(|r| r.url.path() != "/batch/jobs"),
        "{received:?}"
    );
}

/// Sent by the engine, in two steps: each recording is told to the batch's record as soon as
/// Mistral gives its id, before the next is uploaded, so one uploaded before a refusal is
/// recorded and deleted later even when deleting it at once would fail. Nothing is deleted
/// here, and no job is made.
#[tokio::test]
async fn mistral_tells_the_record_of_each_file_as_it_is_uploaded() {
    let server = MockServer::start().await;
    uploads(&server, "audio", &["rec-0"]).await;
    Mock::given(method("POST"))
        .and(path("/files"))
        .respond_with(ResponseTemplate::new(413).set_body_json(serde_json::json!({
            "message": "File too large" })))
        .with_priority(10)
        .mount(&server)
        .await;
    let pieces = [recording(0), recording(1)];
    let (langs, opts) = (LanguageChoice::Auto, SetupOptions::default());
    let log = UploadList::default();
    let mistral = Mistral::with_base_url(client(), &server.uri());
    let uploaded = mistral
        .upload_batch(
            &ApiKey::new("k"),
            &transcriptions(&pieces, &langs, &opts),
            &log,
        )
        .await;
    assert!(
        matches!(uploaded, Err(ProviderError::InvalidRequest(_))),
        "{uploaded:?}"
    );
    assert_eq!(log.files(), ["rec-0"]);
    let received = server.received_requests().await.unwrap_or_default();
    assert!(
        received
            .iter()
            .all(|r| r.method.as_str() != "DELETE" && r.url.path() != "/batch/jobs"),
        "{received:?}"
    );
}
