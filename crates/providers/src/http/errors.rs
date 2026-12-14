//! Turning HTTP failures into [`ProviderError`]s the engine knows how to handle: a proxy's
//! answer told apart from the provider's, a status and its body read as what to do next, and
//! the waits a provider asks for.

use std::time::Duration;

use kalamu_core::ProviderError;
use reqwest::{Response, StatusCode};
use serde_json::Value;

/// A request that got no answer, as the engine handles it. A connection that could not be made
/// is [`ProviderError::Unreachable`]: the request never left, so it is tried again without
/// counting as an attempt, and several in a row pause the job. A proxy that refused to open
/// the way to the provider is said to be the proxy's doing.
pub(super) fn network(err: reqwest::Error) -> ProviderError {
    let who = err.url().map_or("the provider", answered_by);
    if let Some(proxy) = proxy_refusal(&err, who) {
        return proxy;
    }
    if err.is_connect() {
        ProviderError::Unreachable(format!(
            "could not connect to {who}; check the internet connection"
        ))
    } else if err.is_timeout() {
        ProviderError::Transient("the request timed out".into())
    } else {
        ProviderError::Transient(err.to_string())
    }
}

/// Every message in an error's chain of causes, lower-cased, for the words a proxy's refusal is
/// told by: reqwest names a failed tunnel only in a cause.
pub(crate) fn causes(err: &(dyn std::error::Error + 'static)) -> String {
    let mut words = String::new();
    let mut next = Some(err);
    while let Some(e) = next {
        words.push_str(&e.to_string().to_lowercase());
        words.push('\n');
        next = e.source();
    }
    words
}

/// A proxy that would not open the way to the provider (an HTTPS request goes through a
/// proxy's tunnel): one that asks for a name and password, which Kalamu cannot give yet, or
/// one that refused. A proxy that could not be reached at all is a connection like any other.
pub(crate) fn proxy_refusal(
    err: &(dyn std::error::Error + 'static),
    who: &str,
) -> Option<ProviderError> {
    let words = causes(err);
    if words.contains("proxy authorization required") {
        Some(ProviderError::Proxy(asks_for_password(who, None)))
    } else if words.contains("tunnel error: unsuccessful") {
        Some(ProviderError::Proxy(format!(
            "{who} was not reached: the proxy this computer goes through refused to connect to \
             it. Ask the network's administrators to let Kalamu reach {who}, or connect through \
             another network."
        )))
    } else {
        None
    }
}

/// What a proxy that asks for a name and password is told by, `status` when it answered.
fn asks_for_password(who: &str, status: Option<StatusCode>) -> String {
    let words = status
        .map(|s| format!(" ({})", status_words(s)))
        .unwrap_or_default();
    format!(
        "{who} was not reached: the proxy this computer goes through asks for a name and \
         password{words}, which Kalamu cannot give. Ask the network's administrators, or \
         connect through another network."
    )
}

/// Whether a response's headers say a proxy answered it: one that asks for a name and password
/// (`Proxy-Authenticate`), or Squid's own error.
pub(super) fn proxy_headers(response: &Response) -> bool {
    let headers = response.headers();
    headers.contains_key(reqwest::header::PROXY_AUTHENTICATE)
        || headers.contains_key("x-squid-error")
}

/// What an answer's headers say, besides its status: how long to wait, the id the provider
/// gave the request, whether the provider says to try it again, and any rate-limit headroom.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Heard {
    /// A `Retry-After` header's seconds, as asked: [`status_error`] bounds them.
    pub retry_after: Option<f64>,
    /// The provider's id for the request, from its headers ([`REQUEST_ID_HEADERS`]).
    pub request_id: Option<String>,
    /// `x-should-retry`, which Anthropic and OpenAI send: `false` when trying again cannot
    /// help, `true` when it can.
    pub should_retry: Option<bool>,
    /// Remaining requests in the current rate-limit window, when reported.
    pub remaining_requests: Option<u64>,
    /// Remaining tokens in the current rate-limit window, when reported.
    pub remaining_tokens: Option<u64>,
}

/// Headers carrying remaining request headroom across Anthropic, OpenAI, and Mistral.
const REMAINING_REQUEST_HEADERS: [&str; 3] = [
    "anthropic-ratelimit-requests-remaining",
    "x-ratelimit-remaining-requests",
    "x-ratelimit-remaining",
];

/// Headers carrying remaining token headroom across Anthropic and OpenAI.
const REMAINING_TOKEN_HEADERS: [&str; 3] = [
    "anthropic-ratelimit-input-tokens-remaining",
    "anthropic-ratelimit-tokens-remaining",
    "x-ratelimit-remaining-tokens",
];

impl From<&Response> for Heard {
    fn from(response: &Response) -> Self {
        let headers = response.headers();
        let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
        let count = |names: &[&str]| {
            names
                .iter()
                .find_map(|name| text(name)?.trim().parse::<u64>().ok())
        };
        Heard {
            retry_after: text(reqwest::header::RETRY_AFTER.as_str()).and_then(retry_after_secs),
            request_id: REQUEST_ID_HEADERS
                .iter()
                .find_map(|name| text(name).and_then(request_id)),
            should_retry: text("x-should-retry").and_then(should_retry),
            remaining_requests: count(&REMAINING_REQUEST_HEADERS),
            remaining_tokens: count(&REMAINING_TOKEN_HEADERS),
        }
    }
}

/// An `x-should-retry` header's value; `None` for anything but `true` or `false`.
fn should_retry(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// The headers a provider names a request by: Anthropic's `request-id`, OpenAI's
/// `x-request-id`, and `mistral-correlation-id`, which Mistral's answers carry though its
/// documentation does not list it. Google documents none.
const REQUEST_ID_HEADERS: [&str; 3] = ["request-id", "x-request-id", "mistral-correlation-id"];

/// The longest request id kept, in characters; a longer value is no id.
const MAX_REQUEST_ID_CHARS: usize = 100;

/// A request id as given, when it looks like one: letters, digits, `-`, `_` and `.` only, so
/// that a header cannot put words or markup into a message.
fn request_id(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()
        && value.len() <= MAX_REQUEST_ID_CHARS
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')))
    .then(|| value.to_string())
}

/// A failed answer as the engine handles it: a proxy's ([`proxy_answer`]) told apart from the
/// provider's ([`status_error`]). The provider's own word on trying again (`x-should-retry`)
/// then settles a failure that is neither the account's nor the key's, and its id for the
/// request (a header's, or the `request_id` of Anthropic's body) closes the message, for a
/// report to the provider.
pub(crate) fn failed(
    status: StatusCode,
    heard: &Heard,
    body: &str,
    who: &str,
    proxied: bool,
) -> ProviderError {
    if let Some(proxy) = proxy_answer(status, body, who, proxied) {
        return proxy;
    }
    let err = retried_as_told(status_error(status, heard.retry_after, body, who), heard);
    let id = heard.request_id.clone().or_else(|| {
        serde_json::from_str::<Value>(body)
            .ok()?
            .get("request_id")?
            .as_str()
            .and_then(request_id)
    });
    match id {
        Some(id) => with_request_id(err, &id),
        None => err,
    }
}

/// A failure as the provider says to treat it (`x-should-retry`): `false` makes a limit or a
/// passing problem final for the piece, `true` makes a refused request worth another try. A
/// refused key and an exhausted account stay what they are: they stop the job, whatever the
/// header says.
fn retried_as_told(err: ProviderError, heard: &Heard) -> ProviderError {
    match (heard.should_retry, err) {
        (Some(false), ProviderError::RateLimited { message, .. })
        | (Some(false), ProviderError::Transient(message)) => ProviderError::InvalidRequest(
            format!("{message} (the provider says trying again will not help)"),
        ),
        (Some(true), ProviderError::InvalidRequest(message)) => ProviderError::Transient(message),
        (_, err) => err,
    }
}

/// A failure's message closed by the provider's id for the request: "… (request id req_…)".
pub(crate) fn with_request_id(err: ProviderError, id: &str) -> ProviderError {
    let noted = |message: String| format!("{message} (request id {id})");
    match err {
        ProviderError::Auth(m) => ProviderError::Auth(noted(m)),
        ProviderError::QuotaExhausted(m) => ProviderError::QuotaExhausted(noted(m)),
        ProviderError::RateLimited {
            retry_after,
            message,
        } => ProviderError::RateLimited {
            retry_after,
            message: noted(message),
        },
        ProviderError::Transient(m) => ProviderError::Transient(noted(m)),
        ProviderError::InvalidRequest(m) => ProviderError::InvalidRequest(noted(m)),
        ProviderError::Other(m) => ProviderError::Other(noted(m)),
        other => other,
    }
}

/// A proxy's or a firewall's answer in the provider's place, worded as theirs so that it is not
/// read as a refused key (#284): a 407, a failure whose headers name a proxy (`proxied`), or a
/// refusal (401, 403) written as a web page from the address of a provider Kalamu knows, all
/// four of which answer in JSON. `None` for anything else.
pub(crate) fn proxy_answer(
    status: StatusCode,
    body: &str,
    who: &str,
    proxied: bool,
) -> Option<ProviderError> {
    if status == StatusCode::PROXY_AUTHENTICATION_REQUIRED {
        return Some(ProviderError::Proxy(asks_for_password(who, Some(status))));
    }
    let page = looks_like_markup(body.trim());
    let known = PROVIDER_DOMAINS.iter().any(|(_, name)| *name == who);
    let refused = matches!(status.as_u16(), 401 | 403);
    if (proxied && !status.is_success()) || (refused && page && known) {
        let words = status_words(status);
        return Some(ProviderError::Proxy(format!(
            "{who} was not reached: a proxy or a firewall on this network answered in its place \
             ({words}). This is not {who}'s answer about the API key. Ask the network's \
             administrators to let Kalamu reach {who}, or connect through another network."
        )));
    }
    None
}

/// The longest wait a provider may ask for before a retry. A longer one would hold a slot of
/// the job for nothing: the call is tried again after this, and asked to wait again if need be.
const MAX_RETRY_WAIT_SECS: f64 = 300.0;

/// A `Retry-After` header in seconds. An HTTP date, a negative or a non-finite number is
/// ignored, and the engine falls back to its own delay.
fn retry_after_secs(value: &str) -> Option<f64> {
    asked(value.trim().parse::<f64>().ok()?)
}

/// A wait in seconds as asked, not yet bounded; `None` for one that is negative or not a number.
fn asked(secs: f64) -> Option<f64> {
    (secs.is_finite() && secs >= 0.0).then_some(secs)
}

/// A wait in seconds as asked, capped at [`MAX_RETRY_WAIT_SECS`]; `None` for one that is
/// negative or not a number.
fn wait(secs: f64) -> Option<Duration> {
    asked(secs).map(|secs| Duration::from_secs_f64(secs.min(MAX_RETRY_WAIT_SECS)))
}

/// The longest error message passed on as the provider wrote it, in characters.
const MAX_MESSAGE_CHARS: usize = 300;

/// The providers whose services Kalamu calls, by the domain of their addresses, as a researcher
/// knows them.
const PROVIDER_DOMAINS: [(&str, &str); 4] = [
    ("mistral.ai", "Mistral"),
    ("openai.com", "OpenAI"),
    ("anthropic.com", "Anthropic"),
    ("googleapis.com", "Google"),
];

/// Who answered a request with an error, as [`error_message`] names it: the provider whose
/// service the address belongs to, or "The provider" for any other (a proxy, a test server).
pub(super) fn answered_by(url: &reqwest::Url) -> &'static str {
    let host = url.host_str().unwrap_or_default();
    PROVIDER_DOMAINS
        .iter()
        .find(|(domain, _)| {
            host == *domain
                || host
                    .strip_suffix(domain)
                    .is_some_and(|sub| sub.ends_with('.'))
        })
        .map_or("The provider", |(_, name)| name)
}

/// What a researcher reads of an HTTP error's body: the provider's own message, from the shapes
/// the four providers use (`detail` as FastAPI lists it included), cut to a readable length; a
/// short plain text as it is; and for an error page in HTML, an empty body or a long one that is
/// no message, one sentence naming who answered and the status, "Mistral refused the request
/// (400 Bad Request)." rather than the page.
pub(crate) fn error_message(body: &str, status: StatusCode, who: &str) -> String {
    let parsed: Option<Value> = serde_json::from_str(body).ok();
    let message = parsed.as_ref().and_then(json_message);
    let body = body.trim();
    let plain = !body.is_empty()
        && parsed.is_none()
        && body.chars().count() <= MAX_MESSAGE_CHARS
        && !looks_like_markup(body);
    match message.or(plain.then_some(body)) {
        Some(message) => shortened(message),
        None if status.is_server_error() => {
            format!(
                "{who} could not answer the request ({}).",
                status_words(status)
            )
        }
        None => format!("{who} refused the request ({}).", status_words(status)),
    }
}

/// The provider's own message in a JSON error body, whole, from the shapes the four providers
/// use.
fn json_message(body: &Value) -> Option<&str> {
    [
        "/error/message",
        "/message",
        "/detail",
        "/detail/0/msg",
        "/error",
    ]
    .iter()
    .filter_map(|at| body.pointer(at)?.as_str().map(str::trim))
    .find(|m| !m.is_empty())
}

/// Whether a body is a page or a document of markup rather than a message: it opens with a tag.
fn looks_like_markup(body: &str) -> bool {
    body.starts_with('<')
}

/// "400 Bad Request": the status's number and its standard words, or the number alone.
fn status_words(status: StatusCode) -> String {
    match status.canonical_reason() {
        Some(reason) => format!("{} {reason}", status.as_u16()),
        None => status.as_u16().to_string(),
    }
}

/// A message cut to [`MAX_MESSAGE_CHARS`], with an ellipsis where it was cut.
pub(crate) fn shortened(message: &str) -> String {
    if message.chars().count() <= MAX_MESSAGE_CHARS {
        return message.to_string();
    }
    let cut: String = message.chars().take(MAX_MESSAGE_CHARS - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The wait a message states, in seconds as asked: "Please retry in 12.5s", as Gemini words
/// its per-minute limits, or "Please try again in 1.2s", "in 20ms", "in 6m0s", as OpenAI does.
fn stated_secs(message: &str) -> Option<f64> {
    let lower = message.to_lowercase();
    let at = ["retry in ", "try again in "]
        .iter()
        .filter_map(|words| lower.find(words).map(|i| i + words.len()))
        .min()?;
    duration_secs(&lower[at..])
}

/// The duration a text opens with, in seconds: "33s", "1.2 s", "20ms", "6m0s", "1h"; a number
/// with no unit is seconds.
fn duration_secs(text: &str) -> Option<f64> {
    let mut rest = text;
    let mut total = None;
    while rest.starts_with(|c: char| c.is_ascii_digit()) {
        let len = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let number: f64 = rest[..len].parse().ok()?;
        rest = rest[len..].trim_start();
        let (scale, unit) = if rest.starts_with("ms") {
            (0.001, 2)
        } else if rest.starts_with('h') {
            (3600.0, 1)
        } else if rest.starts_with('m') {
            (60.0, 1)
        } else if rest.starts_with('s') {
            (1.0, 1)
        } else {
            (1.0, 0)
        };
        total = Some(total.unwrap_or(0.0) + number * scale);
        rest = &rest[unit..];
        if unit == 0 {
            break;
        }
    }
    asked(total?)
}

/// The wait Gemini states in a `google.rpc.RetryInfo` detail of its error: `"retryDelay":
/// "33s"`.
fn retry_info_secs(body: &Value) -> Option<f64> {
    body.pointer("/error/details")?
        .as_array()?
        .iter()
        .filter_map(|detail| detail.get("retryDelay")?.as_str())
        .find_map(duration_secs)
}

/// The codes with which a provider says the account itself is spent, which no wait cures:
/// OpenAI's `insufficient_quota`, `credit_balance_exhausted` and
/// `organization_usage_limit_exceeded` (its guide to error codes), and Anthropic's
/// `enforced_spend_limit_reached`, a 429 with no `retry-after` sent once the spend limit set
/// for the organisation or its workspace is reached.
const SPENT_CODES: [&str; 4] = [
    "insufficient_quota",
    "credit_balance_exhausted",
    "organization_usage_limit_exceeded",
    "enforced_spend_limit_reached",
];

/// Whether an error body carries one of [`SPENT_CODES`]: as OpenAI's `error.code` or
/// `error.type`, or Anthropic's `error.details.error_code`.
pub(crate) fn account_spent(body: &Value) -> bool {
    ["/error/code", "/error/type", "/error/details/error_code"]
        .iter()
        .filter_map(|at| body.pointer(at)?.as_str())
        .any(|code| SPENT_CODES.contains(&code))
}

/// An HTTP failure as the engine handles it. A 429 that states a wait (a `Retry-After` header,
/// Gemini's `RetryInfo`, or words in the message) is a limit to wait out, whatever else the
/// message says: Google words its per-minute limits as an exceeded quota (#270). An exhausted
/// account still stops the job: a 402, a code in [`SPENT_CODES`], a low credit balance, a
/// quota per day, a wait longer than [`MAX_RETRY_WAIT_SECS`], or quota words with no wait.
pub(crate) fn status_error(
    status: StatusCode,
    retry_after: Option<f64>,
    body: &str,
    who: &str,
) -> ProviderError {
    let message = error_message(body, status, who);
    let parsed: Option<Value> = serde_json::from_str(body).ok();
    // The whole message: the wait comes last, after the cut a researcher reads.
    let whole = parsed.as_ref().and_then(json_message).unwrap_or(body);
    let lower = whole.to_lowercase();
    let raw = body.to_lowercase();
    // A code that says the account is spent, wherever the provider puts it.
    let spent = parsed.as_ref().is_some_and(account_spent);
    let quota = spent
        || lower.contains("credit balance")
        || raw.contains("insufficient_quota")
        || lower.contains("exceeded your current quota")
        || lower.contains("billing")
        || (lower.contains("quota") && lower.contains("per day"));
    // What no wait cures, wherever the body says it: Gemini names a daily quota in its
    // `QuotaFailure` detail ("GenerateRequestsPerDayPerProjectPerModel").
    let exhausted = spent
        || raw.contains("insufficient_quota")
        || lower.contains("credit balance")
        || raw.contains("per day")
        || raw.contains("perday")
        || raw.contains("daily");
    let stated = retry_after
        .or_else(|| parsed.as_ref().and_then(retry_info_secs))
        .or_else(|| stated_secs(whole));
    let waits = stated.is_some_and(|secs| secs <= MAX_RETRY_WAIT_SECS) && !exhausted;
    let retry_after = stated.and_then(wait);
    match status.as_u16() {
        401 | 403 => ProviderError::Auth(message),
        402 => ProviderError::QuotaExhausted(message),
        400 if lower.contains("api key not valid") || lower.contains("api_key_invalid") => {
            ProviderError::Auth(message)
        }
        429 if waits => ProviderError::RateLimited {
            retry_after,
            message,
        },
        _ if quota => ProviderError::QuotaExhausted(message),
        429 => ProviderError::RateLimited {
            retry_after,
            message,
        },
        // OpenAI (503 server_is_overloaded) and Anthropic (529 overloaded_error) may send
        // Retry-After; honouring it holds the shared provider gate instead of dropping the wait.
        503 | 529 if retry_after.is_some() => ProviderError::RateLimited {
            retry_after,
            message,
        },
        408 | 409 | 425 | 500 | 502 | 503 | 504 | 529 => ProviderError::Transient(message),
        413 => ProviderError::InvalidRequest(format!("the page or file is too large: {message}")),
        _ => ProviderError::InvalidRequest(message),
    }
}

#[cfg(test)]
mod tests {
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
        assert!(
            status_error(StatusCode::SERVICE_UNAVAILABLE, None, "busy", "Mistral").is_retryable()
        );
        assert!(!status_error(StatusCode::BAD_REQUEST, None, "bad", "Mistral").is_retryable());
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
            ProviderError::Transient(
                "OpenAI could not answer the request (502 Bad Gateway).".into()
            )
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
}
