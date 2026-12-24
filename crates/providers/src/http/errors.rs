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
        // Without the address, which may hold what the request was about.
        ProviderError::Transient(err.without_url().to_string())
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
        _ if status.is_redirection() => format!(
            "{who} sent the request on to another address ({}), where Kalamu sends nothing: a \
             network's sign-in page can do so.",
            status_words(status)
        ),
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
        // The two that say the service does not do this at all; every other failure of a server
        // passes: 520 to 527 and 530 are Cloudflare's, sent while the service behind it is slow
        // or down, and a code nobody knows counts as the 500 of its class (RFC 9110, 15).
        501 | 505 => ProviderError::InvalidRequest(message),
        408 | 409 | 425 | 500..=599 => ProviderError::Transient(message),
        413 => ProviderError::InvalidRequest(format!("the page or file is too large: {message}")),
        _ => ProviderError::InvalidRequest(message),
    }
}

#[cfg(test)]
mod tests;
