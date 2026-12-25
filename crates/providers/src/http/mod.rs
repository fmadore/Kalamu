//! What every provider shares: the HTTP client, sending a request and reading its answer, whole
//! or streamed; turning HTTP failures into [`ProviderError`]s the engine knows how to handle is
//! [`errors`]'s.

use std::sync::Arc;
use std::time::{Duration, Instant};

use base64::Engine as _;
use bytes::Bytes;
use kalamu_core::{PreparedInput, ProviderError};
use reqwest::multipart::Part;
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use serde_json::Value;

mod errors;

use crate::frames::{EVENT, Frames};
pub(crate) use errors::{
    Heard, account_spent, error_message, failed, proxy_refusal, shortened, status_error,
    with_request_id,
};
use errors::{answered_by, network, proxy_headers};

/// How long a streamed answer may go without a byte, its headers included, before it is called
/// stalled and tried again.
pub(crate) const STREAMED_IDLE: Duration = Duration::from_secs(600);
/// The most a streamed request may take in all, in place of the client's 900-second limit on a
/// request answered whole.
pub(crate) const STREAMED_LIMIT: Duration = Duration::from_secs(4 * 60 * 60);
/// How long a stream's own end is waited for once its answer is finished.
const LAST_BYTES: Duration = Duration::from_secs(10);

/// One client for all providers: it keeps connections alive and follows the system proxy, which
/// many institutional networks require.
///
/// A connection gone silent (the network dropped, the laptop woke from sleep) is found by TCP
/// keep-alive rather than a read timeout: reqwest's read timeout also runs while a model thinks
/// before its first byte, which on a long handwritten page takes minutes, whereas the
/// provider's computer answers the keep-alive probes all the while. Unanswered for about a
/// minute (30 s idle, then three probes 10 s apart, where the system lets the count be set),
/// the request fails and is tried again. The total limit stays for a provider that keeps the
/// connection and never answers, and a batch's upload keeps its own allowance
/// ([`upload_timeout`]).
///
/// A redirect is followed on the same host alone, and never from HTTPS to HTTP: reqwest drops
/// `Authorization` when an answer leads elsewhere, but not the headers Anthropic's and Google's
/// keys go in, and what was sent would follow. Any other is an answer that says so
/// ([`errors`]).
pub fn client() -> Client {
    builder().redirect(same_host()).build().unwrap_or_default()
}

/// The redirects [`client`] follows.
fn same_host() -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(|attempt| {
        let safe = attempt.previous().last().is_none_or(|from| {
            from.host_str() == attempt.url().host_str()
                && !(from.scheme() == "https" && attempt.url().scheme() == "http")
        });
        if !safe {
            attempt.stop()
        } else if attempt.previous().len() > 10 {
            attempt.error("too many redirects")
        } else {
            attempt.follow()
        }
    })
}

/// A client that never goes through a proxy and never follows redirects, for a server on this
/// computer: the system's proxy settings may send even `localhost` through a university's proxy,
/// and a redirect could leave loopback despite `Reach::ThisComputer`. A server elsewhere keeps
/// [`client`], which follows them on the same host. Otherwise the same as [`client`].
pub(crate) fn client_without_proxy() -> Client {
    builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_default()
}

/// What [`client`] and [`client_without_proxy`] share.
fn builder() -> reqwest::ClientBuilder {
    Client::builder()
        .connect_timeout(Duration::from_secs(15))
        // Long handwritten pages and recordings can take minutes on the slower models, and
        // Google advises at least 15 minutes for hard prompts on Gemini 4 Argon.
        .timeout(Duration::from_secs(900))
        .tcp_keepalive(KEEPALIVE_IDLE)
        .tcp_keepalive_interval(KEEPALIVE_INTERVAL)
        .tcp_keepalive_retries(KEEPALIVE_PROBES)
        .user_agent(concat!("Kalamu/", env!("CARGO_PKG_VERSION")))
}

/// How long a connection may carry nothing before the system asks whether the other end is
/// still there.
const KEEPALIVE_IDLE: Duration = Duration::from_secs(30);
/// Between two of those questions.
const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(10);
/// Questions unanswered before the connection is called lost.
const KEEPALIVE_PROBES: u32 = 3;

/// A prepared piece's bytes as a request's body takes them: the same allocation, shared with
/// the input, so a file is not copied for each attempt at uploading it.
pub(crate) fn shared(bytes: &Arc<[u8]>) -> Bytes {
    Bytes::from_owner(Arc::clone(bytes))
}

/// A multipart form's part holding `bytes` under a file name and a type, its length known.
pub(crate) fn part(bytes: Bytes, file_name: &str, mime: &str) -> Result<Part, ProviderError> {
    let length = bytes.len() as u64;
    Part::stream_with_length(bytes, length)
        .file_name(file_name.to_string())
        .mime_str(mime)
        .map_err(|e| ProviderError::InvalidRequest(e.to_string()))
}

/// The "file" part of a form that sends a prepared piece as it is (a recording to transcribe):
/// its bytes shared, under its file name and type.
pub(crate) fn file_part(input: &PreparedInput) -> Result<Part, ProviderError> {
    part(shared(&input.bytes), &input.file_name, &input.mime)
}

pub(crate) fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

pub(crate) fn data_url(mime: &str, bytes: &[u8]) -> String {
    format!("data:{mime};base64,{}", base64(bytes))
}

/// The slowest upload a batch is given time for: 1 Mbit/s, a weak connection's upstream.
const SLOWEST_UPLOAD_BYTES_PER_SEC: u64 = 128 * 1024;

/// What a request that uploads `bytes` is given before it is called timed out: five minutes
/// for the provider to answer, plus the body at the slowest upload. A batch of 64 MB has about
/// thirteen minutes, one of 200 MB half an hour; a fixed fifteen minutes cut the large ones off
/// while they were still being sent.
pub(crate) fn upload_timeout(bytes: usize) -> Duration {
    Duration::from_secs(300 + bytes as u64 / SLOWEST_UPLOAD_BYTES_PER_SEC)
}

/// A request carrying a JSON body already written (a batch's), given the time to upload it.
/// The bytes become the request's body as they are, without another copy.
pub(crate) fn with_json_body(request: RequestBuilder, body: Vec<u8>) -> RequestBuilder {
    request
        .timeout(upload_timeout(body.len()))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .body(body)
}

/// Sends a request and returns the JSON body of a successful response.
pub(crate) async fn send_json(request: RequestBuilder) -> Result<Value, ProviderError> {
    let body = send_text(request).await?;
    serde_json::from_str(&body).map_err(|e| ProviderError::Other(format!("invalid JSON: {e}")))
}

/// [`send_json`] for a provider that words some failures itself: `own` reads a failed answer's
/// status and body first, and any failure it does not claim (`None`) is handled as
/// [`send_json`] handles it, a proxy's answer included, which never reaches `own`.
pub(crate) async fn send_json_reading(
    request: RequestBuilder,
    own: impl FnOnce(StatusCode, &str) -> Option<ProviderError>,
) -> Result<Value, ProviderError> {
    let (response, answered) = Answered::send(request).await?;
    let body = whole(response).await?;
    if answered.succeeded() {
        return serde_json::from_str(&body)
            .map_err(|e| ProviderError::Other(format!("invalid JSON: {e}")));
    }
    if !answered.proxied
        && let Some(err) = own(answered.status, &body)
    {
        return Err(err);
    }
    Err(answered.failure(&body))
}

/// Logs metadata of an HTTP response (never URLs with query strings, keys, prompts, or bodies)
/// so exported diagnostics can trace latency, status codes, headroom, and provider request ids.
fn log_response(who: &str, status: StatusCode, heard: &Heard, started: Instant) {
    tracing::debug!(
        provider = who,
        status = status.as_u16(),
        elapsed_ms = started.elapsed().as_millis() as u64,
        request_id = heard.request_id.as_deref().unwrap_or(""),
        should_retry = ?heard.should_retry,
        retry_after = ?heard.retry_after,
        remaining_requests = ?heard.remaining_requests,
        remaining_tokens = ?heard.remaining_tokens,
        "provider response"
    );
    if status.is_success()
        && (heard.remaining_requests == Some(0) || heard.remaining_tokens == Some(0))
    {
        tracing::warn!(
            provider = who,
            remaining_requests = ?heard.remaining_requests,
            remaining_tokens = ?heard.remaining_tokens,
            "provider rate-limit headroom exhausted"
        );
    }
}

/// What the four ways of sending below share: the request sent, the answer's status and headers
/// read and logged, and a failure turned into an error as the engine handles it.
struct Answered {
    status: StatusCode,
    heard: Heard,
    who: &'static str,
    /// Whether the answer's headers say a proxy answered it.
    proxied: bool,
}

impl Answered {
    /// Sends `request` and returns its response, not yet read, with what its status and headers
    /// say; logged ([`log_response`]) whatever the status. A request that got no answer is
    /// [`network`]'s error.
    async fn send(request: RequestBuilder) -> Result<(Response, Self), ProviderError> {
        let started = Instant::now();
        let response = request.send().await.map_err(network)?;
        let answered = Answered {
            status: response.status(),
            heard: Heard::from(&response),
            who: answered_by(response.url()),
            proxied: proxy_headers(&response),
        };
        log_response(answered.who, answered.status, &answered.heard, started);
        Ok((response, answered))
    }

    fn succeeded(&self) -> bool {
        self.status.is_success()
    }

    /// The failure a body read whole says, as [`failed`] reads it.
    fn failure(&self, body: &str) -> ProviderError {
        failed(self.status, &self.heard, body, self.who, self.proxied)
    }
}

/// A response's body read whole; a connection lost on the way is [`network`]'s error.
async fn whole(response: Response) -> Result<String, ProviderError> {
    response.text().await.map_err(network)
}

/// Sends a request and returns the body of a successful response as text, for the JSON Lines
/// files batch services answer with.
pub(crate) async fn send_text(request: RequestBuilder) -> Result<String, ProviderError> {
    let (response, answered) = Answered::send(request).await?;
    let body = whole(response).await?;
    if answered.succeeded() {
        return Ok(body);
    }
    Err(answered.failure(&body))
}

/// Sends a request and returns the header `name` of a successful response, for an upload
/// session that answers with where to send the bytes.
pub(crate) async fn send_for_header(
    request: RequestBuilder,
    name: &str,
) -> Result<Option<String>, ProviderError> {
    let (response, answered) = Answered::send(request).await?;
    let value = response
        .headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let body = whole(response).await?;
    if answered.succeeded() {
        return Ok(value);
    }
    Err(answered.failure(&body))
}

/// Sends a request and returns the JSON body of a successful response, or `None` when the
/// provider answers that what was asked for does not exist (404): a batch it no longer knows,
/// a file already deleted.
pub(crate) async fn send_json_if_found(
    request: RequestBuilder,
) -> Result<Option<Value>, ProviderError> {
    let (response, answered) = Answered::send(request).await?;
    let body = whole(response).await?;
    if answered.status == StatusCode::NOT_FOUND && !answered.proxied {
        return Ok(None);
    }
    if !answered.succeeded() {
        return Err(answered.failure(&body));
    }
    if body.trim().is_empty() {
        return Ok(Some(Value::Null));
    }
    serde_json::from_str(&body)
        .map(Some)
        .map_err(|e| ProviderError::Other(format!("invalid JSON: {e}")))
}

/// Sends a request whose answer is streamed and returns the response once its status says it
/// succeeded, for the caller to read as it comes ([`next_chunk`]); a failure is read whole and
/// turned into an error as [`send_text`] turns one.
pub(crate) async fn send_streamed(request: RequestBuilder) -> Result<Response, ProviderError> {
    let (response, answered) = Answered::send(request).await?;
    if answered.succeeded() {
        return Ok(response);
    }
    let body = whole(response).await?;
    Err(answered.failure(&body))
}

/// The next bytes of a streamed answer, or `None` at its end; a connection lost on the way is
/// the same error as for a request answered whole.
pub(crate) async fn next_chunk(
    response: &mut Response,
) -> Result<Option<impl AsRef<[u8]> + use<>>, ProviderError> {
    response.chunk().await.map_err(network)
}

/// Reassembles a provider's server-sent events into the JSON message a non-streamed response
/// would have returned. A provider says where its bytes wait ([`SseCollector::frames`]), what one
/// event's data changes ([`SseCollector::event`]) and what the events read make
/// ([`SseCollector::end`]); cutting the bytes into events and reading their `data:` lines is
/// written once, here.
pub(crate) trait SseCollector: Default {
    /// The bytes received and not yet read as a whole event.
    fn frames(&mut self) -> &mut Frames;

    /// One event's data, its `data:` lines joined.
    fn event(&mut self, data: &str) -> Result<(), ProviderError>;

    /// The provider has said that the answer is finished: whatever becomes of the connection
    /// after that, the answer is whole, and billed.
    fn finished(&self) -> bool;

    /// The message the events read make, or the error of a stream that ended too soon.
    fn end(self) -> Result<Value, ProviderError>;

    /// Reads the bytes received, event by event; an incomplete event waits for the next bytes.
    fn feed(&mut self, bytes: &[u8]) -> Result<(), ProviderError> {
        self.frames().push(bytes);
        while let Some(event) = self.frames().next(EVENT) {
            if let Some(data) = Frames::data(&event) {
                self.event(&data)?;
            }
        }
        Ok(())
    }

    /// The message once the stream has ended, a last event without its blank line read first,
    /// unless the answer was finished before it: then it adds nothing, and may be cut.
    fn finish(mut self) -> Result<Value, ProviderError> {
        if !self.finished()
            && let Some(rest) = self.frames().rest()
            && let Some(data) = Frames::data(&rest)
        {
            self.event(&data)?;
        }
        self.end()
    }
}

/// Sends a streamed request and reassembles its answer through `S`, failing after
/// [`STREAMED_IDLE`] with nothing received. An answer the provider has said is finished is kept
/// even if the connection is lost before the stream's own end. A server that answers with the
/// whole message rather than a stream (a proxy that buffers it, a test's stand-in) is read as it
/// is. Any mid-stream error carries the provider's request id from the HTTP response headers when
/// present.
pub(crate) async fn receive_streamed<S: SseCollector>(
    request: RequestBuilder,
    who: &str,
) -> Result<Value, ProviderError> {
    let stalled = || ProviderError::Transient(format!("{who} sent nothing for ten minutes"));
    let mut response = tokio::time::timeout(STREAMED_IDLE, send_streamed(request))
        .await
        .map_err(|_| stalled())??;
    let request_id = Heard::from(&response).request_id;
    let attach = |err: ProviderError| match request_id.as_deref() {
        Some(id) => with_request_id(err, id),
        None => err,
    };
    let events = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|t| t.to_ascii_lowercase().starts_with("text/event-stream"));
    if !events {
        tracing::debug!(
            provider = who,
            "response was not event-stream; reading whole body"
        );
        let body = tokio::time::timeout(STREAMED_IDLE, response.text())
            .await
            .map_err(|_| attach(stalled()))?
            .map_err(|e| attach(ProviderError::Transient(e.to_string())))?;
        return serde_json::from_str(&body)
            .map_err(|e| attach(ProviderError::Other(format!("invalid JSON: {e}"))));
    }
    let mut read = S::default();
    loop {
        let idle = if read.finished() {
            LAST_BYTES
        } else {
            STREAMED_IDLE
        };
        match tokio::time::timeout(idle, next_chunk(&mut response)).await {
            Ok(Ok(Some(chunk))) => read.feed(chunk.as_ref()).map_err(attach)?,
            Ok(Ok(None)) => break,
            _ if read.finished() => {
                tracing::debug!(provider = who, "the stream did not end after its answer");
                break;
            }
            Ok(Err(lost)) => return Err(attach(lost)),
            Err(_) => return Err(attach(stalled())),
        }
    }
    read.finish().map_err(attach)
}

/// What came back for a request, whatever its status: for a provider that names who answered
/// itself and reads some failures in its own words (a server of the researcher's own), before
/// handing the rest to [`status_error`].
pub(crate) struct Exchange {
    pub status: StatusCode,
    /// What the answer's headers say about a failure.
    pub heard: Heard,
    /// Whether they say that a proxy on the way answered.
    pub proxied: bool,
    pub body: String,
}

/// Sends a request and returns what came back, failed or not; a failure to reach the address
/// is left to the caller to word.
pub(crate) async fn exchange(request: RequestBuilder) -> Result<Exchange, reqwest::Error> {
    exchanged(request.send().await?).await
}

/// What came back, read whole from a response already received: for a streamed request whose
/// answer turned out to be a failure.
pub(crate) async fn exchanged(response: Response) -> Result<Exchange, reqwest::Error> {
    let status = response.status();
    let heard = Heard::from(&response);
    let proxied = proxy_headers(&response);
    let body = response.text().await?;
    Ok(Exchange {
        status,
        heard,
        proxied,
        body,
    })
}

/// `data[].id`, the list shape Anthropic, OpenAI and Mistral share.
pub(crate) fn ids(response: &Value) -> Vec<String> {
    response
        .get("data")
        .and_then(Value::as_array)
        .map(|models| {
            models
                .iter()
                .filter_map(|m| m.get("id").and_then(Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_s_bytes_are_shared_with_the_request_not_copied() {
        let bytes: Arc<[u8]> = b"OggS a recording".to_vec().into();
        let body = shared(&bytes);
        assert_eq!(body.as_ptr(), bytes.as_ptr(), "the same allocation");
        assert_eq!(&body[..], &bytes[..]);
    }

    #[test]
    fn an_upload_has_time_in_proportion_to_its_size() {
        assert_eq!(upload_timeout(0), Duration::from_secs(300));
        let mb = |n: usize| upload_timeout(n * 1_000_000).as_secs();
        assert_eq!(mb(64), 300 + 488);
        assert_eq!(mb(200), 300 + 1525);
        assert!(
            mb(200) > 900,
            "longer than the fixed fifteen minutes it replaces"
        );
    }

    /// Nothing listens on the address: the request never left, which the engine waits out
    /// rather than counting as an attempt.
    #[tokio::test]
    async fn a_connection_not_made_is_unreachable() {
        let closed = std::net::TcpListener::bind("127.0.0.1:0")
            .and_then(|l| l.local_addr())
            .unwrap_or_else(|e| panic!("{e}"));
        // The listener is dropped: the port refuses.
        let url = format!("http://{closed}/v1/models");
        let client = Client::builder().no_proxy().build().unwrap_or_default();
        let err = send_text(client.get(url)).await.err();
        assert!(
            matches!(err, Some(ProviderError::Unreachable(_))),
            "{err:?}"
        );
    }
}
