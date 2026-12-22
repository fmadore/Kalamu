//! How a provider's failed answer is read, against a local mock server: an account that is
//! spent stops the job, the provider's word on trying again is followed, and the provider's
//! id for the request ends the message. The bodies and headers follow each API's documented
//! shape (Anthropic's errors page, OpenAI's guide to error codes); replace them with captured
//! answers when one is recorded.

use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, ProviderError,
    SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::{Anthropic, Mistral, OpenAi, client};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn page() -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"\x89PNG fake".to_vec().into(),
        file_name: "lettre-p1.png".into(),
    }
}

static TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::default);
static STOP: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);

fn request<'a>(
    model: &'a str,
    input: &'a PreparedInput,
    languages: &'a LanguageChoice,
    options: &'a SetupOptions,
) -> ProcessRequest<'a> {
    ProcessRequest {
        questions: None,
        task: Task::TextExtraction,
        model,
        prompt: "Transcribe diplomatically.",
        user_prompt: "Transcribe this page.",
        input,
        languages,
        options,
        tuning: &TUNING,
        analysis: None,
        stop: &STOP,
    }
}

/// A server that answers every request with `answer`.
async fn answering(answer: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(answer)
        .mount(&server)
        .await;
    server
}

/// What `provider` makes of the one answer the server gives.
async fn read(provider: &dyn Provider, model: &str) -> ProviderError {
    let (input, langs, opts) = (page(), LanguageChoice::Auto, SetupOptions::default());
    match provider
        .process(&ApiKey::new("k"), request(model, &input, &langs, &opts))
        .await
    {
        Ok(out) => panic!("an answer where a failure was expected: {}", out.text),
        Err(err) => err,
    }
}

async fn claude_says(answer: ResponseTemplate) -> ProviderError {
    let server = answering(answer).await;
    read(
        &Anthropic::with_base_url(client(), &server.uri()),
        "claude-opus-5-5",
    )
    .await
}

async fn openai_says(answer: ResponseTemplate) -> ProviderError {
    let server = answering(answer).await;
    read(&OpenAi::with_base_url(client(), &server.uri()), "gpt-5.4").await
}

/// Anthropic's answer once the organisation's spend limit is reached: a 429 with no
/// `retry-after`, which was waited on for a quarter of an hour on every piece.
const ANTHROPIC_SPEND_LIMIT: &str = r#"{"type":"error","error":{"type":"rate_limit_error","message":"You have reached your specified API usage limits. You will regain access on 2027-01-01 at 00:00 UTC.","details":{"error_code":"enforced_spend_limit_reached"}},"request_id":"req_011CSHoEeqs5C35K2UUqR7Fy"}"#;

#[tokio::test]
async fn claude_s_spend_limit_stops_the_job_and_names_the_request() {
    let said = claude_says(
        ResponseTemplate::new(429)
            .insert_header("request-id", "req_011CSHoEeqs5C35K2UUqR7Fy")
            .insert_header("x-should-retry", "true")
            .set_body_raw(ANTHROPIC_SPEND_LIMIT, "application/json"),
    )
    .await;
    assert!(
        matches!(&said, ProviderError::QuotaExhausted(m)
            if m.starts_with("You have reached your specified API usage limits")
                && m.ends_with("(request id req_011CSHoEeqs5C35K2UUqR7Fy)")),
        "{said:?}"
    );
    assert!(said.is_fatal_for_job());
}

#[tokio::test]
async fn claude_s_request_id_is_read_from_the_body_when_no_header_carries_it() {
    let said = claude_says(ResponseTemplate::new(400).set_body_raw(
        r#"{"type":"error","error":{"type":"invalid_request_error","message":"messages: at least one message is required"},"request_id":"req_011CSHoEeqs5C35K2UUqR7Fy"}"#,
        "application/json",
    ))
    .await;
    assert_eq!(
        said,
        ProviderError::InvalidRequest(
            "messages: at least one message is required (request id req_011CSHoEeqs5C35K2UUqR7Fy)"
                .into()
        )
    );
}

#[tokio::test]
async fn claude_s_word_on_trying_again_is_followed() {
    // Overloaded, and told to try again: as before.
    let overloaded = claude_says(
        ResponseTemplate::new(529)
            .insert_header("x-should-retry", "true")
            .set_body_raw(
                r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#,
                "application/json",
            ),
    )
    .await;
    assert_eq!(overloaded, ProviderError::Transient("Overloaded".into()));
    // A server error the provider says another try will not mend fails the piece at once.
    let final_error = claude_says(
        ResponseTemplate::new(500)
            .insert_header("x-should-retry", "false")
            .set_body_raw(
                r#"{"type":"error","error":{"type":"api_error","message":"Internal server error"}}"#,
                "application/json",
            ),
    )
    .await;
    assert!(
        matches!(&final_error, ProviderError::InvalidRequest(m)
            if m.starts_with("Internal server error")),
        "{final_error:?}"
    );
    assert!(!final_error.is_retryable());
    // A refusal the provider says is worth another try is tried again.
    let conflict = claude_says(
        ResponseTemplate::new(400)
            .insert_header("x-should-retry", "true")
            .set_body_raw(
                r#"{"type":"error","error":{"type":"invalid_request_error","message":"Please retry"}}"#,
                "application/json",
            ),
    )
    .await;
    assert_eq!(conflict, ProviderError::Transient("Please retry".into()));
    // A refused key stays a refused key, whatever the header says.
    let key = claude_says(
        ResponseTemplate::new(401)
            .insert_header("x-should-retry", "true")
            .set_body_raw(
                r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
                "application/json",
            ),
    )
    .await;
    assert!(key.is_fatal_for_job(), "{key:?}");
}

#[tokio::test]
async fn openai_s_codes_for_a_spent_account_stop_the_job() {
    for code in [
        "insufficient_quota",
        "credit_balance_exhausted",
        "organization_usage_limit_exceeded",
    ] {
        let body = serde_json::json!({"error": {
            "message": "Your organization cannot make further requests at the moment.",
            "type": "requests",
            "param": null,
            "code": code,
        }});
        let said = openai_says(
            ResponseTemplate::new(429)
                .insert_header("x-request-id", "req_8c3f1e0b2a7d4c9e8f6a5b4c3d2e1f0a")
                // Even with a wait asked: no wait cures a spent account.
                .insert_header("retry-after", "5")
                .set_body_json(body),
        )
        .await;
        assert!(
            matches!(&said, ProviderError::QuotaExhausted(m)
                if m.ends_with("(request id req_8c3f1e0b2a7d4c9e8f6a5b4c3d2e1f0a)")),
            "{code}: {said:?}"
        );
    }
}

#[tokio::test]
async fn openai_s_rate_limit_is_still_waited_out() {
    let said = openai_says(
        ResponseTemplate::new(429)
            .insert_header("x-request-id", "req_8c3f1e0b2a7d4c9e8f6a5b4c3d2e1f0a")
            .insert_header("x-should-retry", "true")
            .set_body_json(serde_json::json!({"error": {
                "message": "Rate limit reached for gpt-5.4 on tokens per min (TPM). Please try again in 1.4s.",
                "type": "tokens",
                "param": null,
                "code": "rate_limit_exceeded",
            }})),
    )
    .await;
    assert!(
        matches!(&said, ProviderError::RateLimited { retry_after: Some(d), message }
            if d.as_secs_f64() == 1.4
                && message.ends_with("(request id req_8c3f1e0b2a7d4c9e8f6a5b4c3d2e1f0a)")),
        "{said:?}"
    );
    // Told not to try again, a limit fails the piece instead of holding it.
    let told = openai_says(
        ResponseTemplate::new(429)
            .insert_header("x-should-retry", "false")
            .set_body_json(serde_json::json!({"error": {
                "message": "Rate limit reached.",
                "code": "rate_limit_exceeded",
            }})),
    )
    .await;
    assert!(matches!(told, ProviderError::InvalidRequest(_)), "{told:?}");
}

#[tokio::test]
async fn mistral_s_request_id_ends_the_message() {
    for header in ["x-request-id", "mistral-correlation-id"] {
        let server = answering(
            ResponseTemplate::new(503)
                .insert_header(header, "0199a1b2c3d47e8f9a0b1c2d3e4f5a6b")
                .set_body_json(serde_json::json!({
                    "object": "error",
                    "message": "Service unavailable",
                    "type": "service_unavailable",
                })),
        )
        .await;
        let said = read(
            &Mistral::with_base_url(client(), &server.uri()),
            "mistral-ocr-latest",
        )
        .await;
        assert_eq!(
            said,
            ProviderError::Transient(
                "Service unavailable (request id 0199a1b2c3d47e8f9a0b1c2d3e4f5a6b)".into()
            ),
            "{header}"
        );
    }
}

#[tokio::test]
async fn a_header_that_is_no_id_is_left_out() {
    let said = openai_says(
        ResponseTemplate::new(400)
            .insert_header("x-request-id", "<b>not an id</b>")
            .set_body_json(serde_json::json!({"error": {"message": "Bad input."}})),
    )
    .await;
    assert_eq!(said, ProviderError::InvalidRequest("Bad input.".into()));
}

#[tokio::test]
async fn overloads_with_retry_after_honour_the_wait() {
    let openai = openai_says(
        ResponseTemplate::new(503)
            .insert_header("retry-after", "7")
            .insert_header("x-request-id", "req_overload503")
            .set_body_json(serde_json::json!({"error": {
                "message": "Server is overloaded.",
                "code": "server_is_overloaded",
            }})),
    )
    .await;
    assert!(
        matches!(&openai, ProviderError::RateLimited { retry_after: Some(d), message }
            if d.as_secs() == 7 && message.ends_with("(request id req_overload503)")),
        "{openai:?}"
    );

    let anthropic = claude_says(
        ResponseTemplate::new(529)
            .insert_header("retry-after", "12")
            .insert_header("request-id", "req_overload529")
            .set_body_json(serde_json::json!({
                "type": "error",
                "error": { "type": "overloaded_error", "message": "Overloaded" },
            })),
    )
    .await;
    assert!(
        matches!(&anthropic, ProviderError::RateLimited { retry_after: Some(d), message }
            if d.as_secs() == 12 && message.ends_with("(request id req_overload529)")),
        "{anthropic:?}"
    );
}

#[tokio::test]
async fn anthropic_streamed_spend_limit_stops_the_job_with_request_id() {
    let stream = "event: error\ndata: {\"type\":\"error\",\"error\":{\"type\":\"rate_limit_error\",\"message\":\"Your organization has reached its spend limit.\",\"details\":{\"error_code\":\"enforced_spend_limit_reached\"}}}\n\n";
    let said = claude_says(
        ResponseTemplate::new(200)
            .insert_header("request-id", "req_stream_spent_1")
            .set_body_raw(stream, "text/event-stream"),
    )
    .await;
    assert_eq!(
        said,
        ProviderError::QuotaExhausted(
            "Your organization has reached its spend limit. (request id req_stream_spent_1)".into()
        )
    );
}

/// A redirect to another host would carry the key's header there, which reqwest drops for
/// `Authorization` alone: it is not followed, and the failure says why. One on the same host is.
#[tokio::test]
async fn a_key_never_follows_a_redirect_to_another_host() {
    let elsewhere = MockServer::start().await;
    Mock::given(wiremock::matchers::any())
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .expect(0)
        .mount(&elsewhere)
        .await;
    let there = elsewhere.uri().replace("127.0.0.1", "localhost");
    let server = MockServer::start().await;
    Mock::given(path("/messages"))
        .respond_with(
            ResponseTemplate::new(307).insert_header("location", format!("{there}/messages")),
        )
        .mount(&server)
        .await;
    let answer = kalamu_providers::client()
        .post(format!("{}/messages", server.uri()))
        .header("x-api-key", "secret")
        .send()
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(answer.status().as_u16(), 307);

    Mock::given(path("/moved"))
        .respond_with(ResponseTemplate::new(307).insert_header("location", "/here"))
        .mount(&server)
        .await;
    Mock::given(path("/here"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&server)
        .await;
    let answer = kalamu_providers::client()
        .get(format!("{}/moved", server.uri()))
        .send()
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(answer.status().as_u16(), 200);
}
