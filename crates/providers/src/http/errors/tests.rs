use super::*;

#[test]
fn errors_are_sorted_by_what_to_do_next() {
    let rate = status_error(
        StatusCode::TOO_MANY_REQUESTS,
        None,
        r#"{"error":{"message":"Resource exhausted. Please retry in 12.5s."}}"#,
        "Google",
    );
    assert_eq!(
        rate,
        ProviderError::RateLimited {
            retry_after: Some(Duration::from_secs_f64(12.5)),
            message: "Resource exhausted. Please retry in 12.5s.".into()
        }
    );
    assert!(matches!(
        status_error(
            StatusCode::BAD_REQUEST,
            None,
            r#"{"error":{"message":"API key not valid."}}"#,
            "Google"
        ),
        ProviderError::Auth(_)
    ));
    assert!(matches!(
        status_error(
            StatusCode::BAD_REQUEST,
            None,
            r#"{"type":"error","error":{"message":"Your credit balance is too low"}}"#,
            "Anthropic"
        ),
        ProviderError::QuotaExhausted(_)
    ));
    assert!(status_error(StatusCode::SERVICE_UNAVAILABLE, None, "busy", "Mistral").is_retryable());
    assert!(!status_error(StatusCode::BAD_REQUEST, None, "bad", "Mistral").is_retryable());
}

/// Cloudflare's own codes (520 to 527, 530), sent while the service behind it is slow or down,
/// pass like a 503, and so does a code nobody knows: one met while a batch was waited for gave the
/// batch up. A service that does not do what it is asked will not do it later.
#[test]
fn a_server_s_failure_passes_whatever_its_code() {
    let said = |code: u16| {
        let status = StatusCode::from_u16(code).unwrap_or_default();
        status_error(status, None, "<html>Error</html>", "Claude")
    };
    for code in (520..=527).chain([500, 502, 503, 504, 507, 529, 530, 599]) {
        assert!(
            matches!(said(code), ProviderError::Transient(_)),
            "{code}: {:?}",
            said(code)
        );
    }
    assert_eq!(
        said(520),
        ProviderError::Transient("Claude could not answer the request (520).".into())
    );
    for code in [501, 505] {
        assert!(
            matches!(said(code), ProviderError::InvalidRequest(_)),
            "{code}"
        );
    }
}

/// The page Mistral answered an inline batch of two photographed pages with (1.10.0-rc2),
/// shortened.
const DJANGO_400: &str = "<!doctype html>\n<html lang=\"en\">\n<head>\n  <title>Bad Request \
        (400)</title>\n</head>\n<body>\n  <h1>Bad Request (400)</h1><p></p>\n</body>\n</html>\n";

#[test]
fn an_error_page_becomes_one_sentence_naming_the_provider_and_the_status() {
    let said = status_error(StatusCode::BAD_REQUEST, None, DJANGO_400, "Mistral");
    assert_eq!(
        said,
        ProviderError::InvalidRequest("Mistral refused the request (400 Bad Request).".into())
    );
    assert_eq!(
        said.to_string(),
        "The provider rejected the request: Mistral refused the request (400 Bad Request)."
    );
    // A gateway's page for a service that is down is still worth trying again.
    let down = status_error(
        StatusCode::BAD_GATEWAY,
        None,
        "<html><body>502 Bad Gateway</body></html>",
        "OpenAI",
    );
    assert_eq!(
        down,
        ProviderError::Transient("OpenAI could not answer the request (502 Bad Gateway).".into())
    );
    // An empty body, or one too long to be a message, says the same.
    assert_eq!(
        error_message("  ", StatusCode::BAD_REQUEST, "The provider"),
        "The provider refused the request (400 Bad Request)."
    );
    assert_eq!(
        error_message(&"x".repeat(301), StatusCode::FORBIDDEN, "Anthropic"),
        "Anthropic refused the request (403 Forbidden)."
    );
    assert_eq!(
        error_message("", StatusCode::from_u16(499).unwrap_or_default(), "Google"),
        "Google refused the request (499)."
    );
}

#[test]
fn a_message_in_json_or_short_plain_text_is_kept() {
    let bad = StatusCode::BAD_REQUEST;
    // Mistral's own shape, and the list FastAPI gives for a request that does not validate.
    assert_eq!(
        error_message(
            r#"{"object":"error","message":"Invalid model: mistral-ocr-9","type":"invalid_request_error"}"#,
            bad,
            "Mistral"
        ),
        "Invalid model: mistral-ocr-9"
    );
    assert_eq!(
        error_message(
            r#"{"detail":[{"loc":["body","endpoint"],"msg":"Input should be '/v1/ocr'","type":"enum"}]}"#,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Mistral"
        ),
        "Input should be '/v1/ocr'"
    );
    assert_eq!(
        error_message(r#"{"error":"file not found"}"#, bad, "OpenAI"),
        "file not found"
    );
    assert_eq!(error_message(" busy \n", bad, "Mistral"), "busy");
    // JSON with no message is no message, whatever its length.
    assert_eq!(
        error_message(r#"{"code":17}"#, bad, "Mistral"),
        "Mistral refused the request (400 Bad Request)."
    );
    // A long message is cut, and says so.
    let long = format!(r#"{{"message":"{}"}}"#, "é".repeat(400));
    let said = error_message(&long, bad, "Mistral");
    assert_eq!(said.chars().count(), 300);
    assert!(said.ends_with('…'));
}

#[test]
fn who_answered_is_named_by_the_provider_s_address() {
    let named =
        |url: &str| answered_by(&reqwest::Url::parse(url).unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(named("https://api.mistral.ai/v1/batch/jobs"), "Mistral");
    assert_eq!(named("https://api.openai.com/v1/files"), "OpenAI");
    assert_eq!(named("https://api.anthropic.com/v1/messages"), "Anthropic");
    assert_eq!(
        named("https://generativelanguage.googleapis.com/v1beta/models"),
        "Google"
    );
    assert_eq!(named("http://127.0.0.1:4000/batch/jobs"), "The provider");
    // A look-alike is not the provider.
    assert_eq!(named("https://notmistral.ai/v1"), "The provider");
}

#[test]
fn a_wait_asked_for_is_bounded_and_nonsense_is_ignored() {
    assert_eq!(retry_after_value(" 7 "), Some(Duration::from_secs(7)));
    assert_eq!(retry_after_value("0.5"), Some(Duration::from_millis(500)));
    assert_eq!(retry_after_value("86400"), Some(Duration::from_secs(300)));
    for nonsense in [
        "-3",
        "NaN",
        "inf",
        "-inf",
        "1e400",
        "Wed, 21 Oct 2026 07:28:00 GMT",
    ] {
        assert_eq!(retry_after_value(nonsense), None, "{nonsense}");
    }
    assert_eq!(
        stated_retry("Please retry in 86400s."),
        Some(Duration::from_secs(300))
    );
    assert_eq!(
        stated_retry(&format!("Please retry in {}s", "9".repeat(400))),
        None
    );
}

/// A `Retry-After` header's wait, bounded as [`status_error`] bounds it.
fn retry_after_value(value: &str) -> Option<Duration> {
    retry_after_secs(value).and_then(wait)
}

/// A message's stated wait, bounded as [`status_error`] bounds it.
fn stated_retry(message: &str) -> Option<Duration> {
    stated_secs(message).and_then(wait)
}

#[test]
fn a_wait_is_read_in_the_words_each_provider_uses() {
    assert_eq!(
        stated_retry("Please retry in 33s."),
        Some(Duration::from_secs(33))
    );
    assert_eq!(
        stated_retry("Please try again in 1.2s. Visit the rate limits page."),
        Some(Duration::from_secs_f64(1.2))
    );
    assert_eq!(
        stated_retry("Please try again in 20ms."),
        Some(Duration::from_millis(20))
    );
    assert_eq!(
        stated_retry("Please try again in 6m0s."),
        Some(Duration::from_secs(360).min(Duration::from_secs(300)))
    );
    assert_eq!(stated_secs("Please try again in 1m30s."), Some(90.0));
    assert_eq!(stated_secs("Retry in 2 seconds"), Some(2.0));
    assert_eq!(stated_secs("Please try again later."), None);
    assert_eq!(
        retry_info_secs(&serde_json::json!({"error": {"details": [
            {"@type": "type.googleapis.com/google.rpc.Help"},
            {"@type": "type.googleapis.com/google.rpc.RetryInfo", "retryDelay": "33s"}
        ]}})),
        Some(33.0)
    );
}

// The bodies below are as documented/remembered, to be replaced by a captured answer (#270).

/// Google's per-minute limit on Gemini, worded as an exceeded quota, its wait at the end
/// of a message longer than a researcher is shown.
const GEMINI_PER_MINUTE: &str = r#"{"error":{"code":429,"message":"You exceeded your current quota, please check your plan and billing details. For more information on this error, head to: https://ai.google.dev/gemini-api/docs/rate-limits. To monitor your current usage, head to: https://ai.dev/usage?tab=rate-limit. \n* Quota exceeded for metric: generativelanguage.googleapis.com/generate_content_paid_tier_input_token_count, limit: 1000000, model: gemini-3.8-flash\nPlease retry in 33.5s.","status":"RESOURCE_EXHAUSTED","details":[{"@type":"type.googleapis.com/google.rpc.QuotaFailure","violations":[{"quotaMetric":"generativelanguage.googleapis.com/generate_content_paid_tier_input_token_count","quotaId":"GenerateContentPaidTierInputTokensPerModelPerMinute"}]},{"@type":"type.googleapis.com/google.rpc.RetryInfo","retryDelay":"33s"}]}}"#;

/// The same answer for a quota per day, which no wait of minutes cures.
const GEMINI_PER_DAY: &str = r#"{"error":{"code":429,"message":"You exceeded your current quota, please check your plan and billing details. For more information on this error, head to: https://ai.google.dev/gemini-api/docs/rate-limits.\n* Quota exceeded for metric: generativelanguage.googleapis.com/generate_content_free_tier_requests, limit: 250, model: gemini-3.8-flash\nPlease retry in 33.5s.","status":"RESOURCE_EXHAUSTED","details":[{"@type":"type.googleapis.com/google.rpc.QuotaFailure","violations":[{"quotaMetric":"generativelanguage.googleapis.com/generate_content_free_tier_requests","quotaId":"GenerateRequestsPerDayPerProjectPerModel-FreeTier"}]},{"@type":"type.googleapis.com/google.rpc.RetryInfo","retryDelay":"33s"}]}}"#;

/// OpenAI's per-minute limit.
const OPENAI_PER_MINUTE: &str = r#"{"error":{"message":"Rate limit reached for gpt-5.4 in organization org-abc on tokens per min (TPM): Limit 30000, Used 29500, Requested 1200. Please try again in 1.4s. Visit https://platform.openai.com/account/rate-limits to learn more.","type":"tokens","param":null,"code":"rate_limit_exceeded"}}"#;

/// OpenAI's account out of credit.
const OPENAI_NO_CREDIT: &str = r#"{"error":{"message":"You exceeded your current quota, please check your plan and billing details. For more information on this error, read the docs: https://platform.openai.com/docs/guides/error-codes/api-errors.","type":"insufficient_quota","param":null,"code":"insufficient_quota"}}"#;

#[test]
fn a_limit_that_states_a_wait_is_waited_out_whatever_it_is_called() {
    let too_many = StatusCode::TOO_MANY_REQUESTS;
    let gemini = status_error(too_many, None, GEMINI_PER_MINUTE, "Google");
    assert!(
        matches!(
            gemini,
            ProviderError::RateLimited { retry_after: Some(d), .. } if d == Duration::from_secs(33)
        ),
        "{gemini:?}"
    );
    // Without the structured detail, the words at the end of the whole message.
    let words_only = serde_json::json!({"error": {
        "code": 429,
        "message": serde_json::from_str::<Value>(GEMINI_PER_MINUTE)
            .ok()
            .and_then(|v| v.pointer("/error/message")?.as_str().map(str::to_string)),
    }})
    .to_string();
    assert!(matches!(
        status_error(too_many, None, &words_only, "Google"),
        ProviderError::RateLimited { retry_after: Some(d), .. } if d == Duration::from_secs_f64(33.5)
    ));
    assert!(matches!(
        status_error(too_many, None, OPENAI_PER_MINUTE, "OpenAI"),
        ProviderError::RateLimited { retry_after: Some(d), .. } if d == Duration::from_secs_f64(1.4)
    ));
    // A Retry-After header is a stated wait too.
    assert!(matches!(
        status_error(
            too_many,
            Some(20.0),
            r#"{"error":{"message":"You exceeded your current quota."}}"#,
            "Google"
        ),
        ProviderError::RateLimited { retry_after: Some(d), .. } if d == Duration::from_secs(20)
    ));
}

#[test]
fn an_exhausted_account_still_stops_the_job() {
    let too_many = StatusCode::TOO_MANY_REQUESTS;
    for (body, who) in [
        (GEMINI_PER_DAY, "Google"),
        (OPENAI_NO_CREDIT, "OpenAI"),
        // Quota words and no wait.
        (
            r#"{"error":{"message":"You exceeded your current quota, please check your plan and billing details."}}"#,
            "Google",
        ),
        // A wait longer than any retry waits for.
        (
            r#"{"error":{"message":"You exceeded your current quota. Please retry in 7200s."}}"#,
            "Google",
        ),
    ] {
        let said = status_error(too_many, None, body, who);
        assert!(
            matches!(said, ProviderError::QuotaExhausted(_)),
            "{who}: {said:?}"
        );
    }
    // Even with a Retry-After header.
    assert!(matches!(
        status_error(too_many, Some(5.0), OPENAI_NO_CREDIT, "OpenAI"),
        ProviderError::QuotaExhausted(_)
    ));
    assert!(matches!(
        status_error(StatusCode::PAYMENT_REQUIRED, Some(5.0), "pay", "Mistral"),
        ProviderError::QuotaExhausted(_)
    ));
}

/// A proxy's or a firewall's answer in the provider's place is said to be theirs, and is
/// not read as a refused key (#284); the provider's own refusal still is.
#[test]
fn a_proxys_answer_is_told_apart_from_the_providers() {
    let page = "<html><body><h1>Access denied</h1>Policy: AI services</body></html>";
    let said = failed(
        StatusCode::FORBIDDEN,
        &Heard::default(),
        page,
        "Mistral",
        false,
    );
    assert!(
        matches!(&said, ProviderError::Proxy(m)
                if m.starts_with("Mistral was not reached") && m.contains("403 Forbidden")
                    && m.contains("not Mistral's answer about the API key")),
        "{said:?}"
    );
    assert!(said.is_fatal_for_job());
    assert!(matches!(
        failed(
            StatusCode::UNAUTHORIZED,
            &Heard::default(),
            r#"{"message":"Unauthorized"}"#,
            "Mistral",
            false
        ),
        ProviderError::Auth(_)
    ));
    assert!(matches!(
        failed(
            StatusCode::PROXY_AUTHENTICATION_REQUIRED,
            &Heard::default(),
            "",
            "OpenAI",
            false
        ),
        ProviderError::Proxy(m) if m.contains("name and password")
    ));
    // Headers that name a proxy, whatever the status and the body.
    assert!(matches!(
        failed(
            StatusCode::BAD_GATEWAY,
            &Heard::default(),
            "",
            "Google",
            true
        ),
        ProviderError::Proxy(_)
    ));
    // A page from an address Kalamu does not know (a server of the researcher's own) is
    // not called a proxy's.
    assert!(matches!(
        failed(
            StatusCode::FORBIDDEN,
            &Heard::default(),
            page,
            "The provider",
            false
        ),
        ProviderError::Auth(_)
    ));
}

/// An error with a cause, as reqwest reports a proxy's tunnel that failed.
#[derive(Debug)]
struct Tunnel(Cause);

impl std::fmt::Display for Tunnel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("error sending request")
    }
}

impl std::error::Error for Tunnel {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct Cause(&'static str);

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Cause {}

#[test]
fn a_proxy_that_will_not_open_the_way_is_named() {
    let asks = Tunnel(Cause("tunnel error: proxy authorization required"));
    assert!(matches!(
        proxy_refusal(&asks, "Anthropic"),
        Some(ProviderError::Proxy(m)) if m.contains("asks for a name and password")
    ));
    let refused = Tunnel(Cause("tunnel error: unsuccessful"));
    assert!(matches!(
        proxy_refusal(&refused, "Anthropic"),
        Some(ProviderError::Proxy(m)) if m.contains("refused to connect")
    ));
    assert!(proxy_refusal(&Tunnel(Cause("connection refused")), "Anthropic").is_none());
}
