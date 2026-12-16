//! Requests to a library, polite and bounded. A few at a time for the whole app
//! ([`AT_ONCE`]); a server that answers 429 or 503 is waited for as long as its `Retry-After`
//! asks, up to [`LONGEST_WAIT`], then asked again, a few times; a server that refuses (401,
//! 403) or has nothing (404, 410) is said so plainly. Every answer is read up to a bound and
//! no further. Only addresses [`library_address`] takes are asked, redirects included, and a
//! name is resolved only to public addresses, so nothing on this computer or the local
//! network is ever reached.
//!
//! Through a proxy (the system's, or `HTTPS_PROXY`), the proxy resolves the name, not
//! [`PublicOnly`]: so every name is also looked up here before it is asked ([`leads_here`]),
//! and refused when it leads to this computer or the local network, as an intranet's names do.
//! A name this computer cannot look up is left to the proxy, where only the proxy can.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use kalamu_core::StopSignal;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::header::{CONTENT_TYPE, LOCATION, RETRY_AFTER};
use reqwest::{Client, StatusCode, redirect};
use tokio::sync::Semaphore;
use url::{Host, Url};

use crate::address::{library_address, public_ip};
use crate::{IiifError, LibraryRead, manifest};

/// Requests to libraries at the same time, for the whole app.
pub const AT_ONCE: usize = 3;
/// The longest wait a server may ask for before Kalamu gives up for now.
pub const LONGEST_WAIT: Duration = Duration::from_secs(120);
/// Times a request is sent when the server asks to wait or fails for a moment.
const TRIES: u32 = 4;
/// The largest manifest Kalamu reads.
pub const MANIFEST_BYTES: u64 = 30 * 1024 * 1024;
/// The largest page image Kalamu keeps.
pub const PAGE_BYTES: u64 = 40 * 1024 * 1024;
/// The largest thumbnail or `info.json`.
pub const SMALL_BYTES: u64 = 2 * 1024 * 1024;

/// The most redirects one request follows.
const MOST_REDIRECTS: usize = 5;

/// The client every request to a library goes through.
#[derive(Clone)]
pub struct Library {
    /// The client, or why it could not be made: then every request is refused, never sent by
    /// a client without the rules below.
    client: Result<Client, String>,
    gate: Arc<Semaphore>,
    /// The address rule; only tests reach a server on this computer.
    check: fn(&str) -> Result<Url, IiifError>,
    /// How long one second of `Retry-After` lasts: shortened in tests.
    second: Duration,
}

/// Resolves a name only to public addresses: a public name that leads to this computer or the
/// local network is refused when it is resolved, not after.
struct PublicOnly;

impl Resolve for PublicOnly {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_string();
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|a| public_ip(a.ip()))
                .collect();
            if found.is_empty() {
                return Err(format!("{host} leads to no public address").into());
            }
            let addrs: Addrs = Box::new(found.into_iter());
            Ok(addrs)
        })
    }
}

/// How long a name's look-up before a request may take; past it, the name is left to the
/// proxy, as one this computer cannot look up.
const LOOK_UP: Duration = Duration::from_secs(5);

/// Whether the host of `url`, a name, leads to this computer or the local network as this
/// computer looks it up: any of its addresses not public. A name that cannot be looked up here
/// (a network reached only through a proxy) does not: the proxy resolves it.
async fn leads_here(url: &Url) -> bool {
    let Some(Host::Domain(name)) = url.host() else {
        return false;
    };
    match tokio::time::timeout(LOOK_UP, tokio::net::lookup_host((name, 0))).await {
        Ok(Ok(found)) => found.into_iter().any(|a| !public_ip(a.ip())),
        _ => false,
    }
}

/// The body read so far and what the server said it is.
pub struct Fetched {
    pub bytes: Vec<u8>,
    pub content_type: Option<String>,
}

impl Fetched {
    /// The kind of picture a thumbnail is, from its first bytes rather than what the server
    /// says: JPEG, PNG, WebP or GIF, the kinds a window shows from a `data:` address.
    pub fn image_mime(&self) -> Option<&'static str> {
        match self.bytes.as_slice() {
            [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
            [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
            [
                b'R',
                b'I',
                b'F',
                b'F',
                _,
                _,
                _,
                _,
                b'W',
                b'E',
                b'B',
                b'P',
                ..,
            ] => Some("image/webp"),
            [b'G', b'I', b'F', ..] => Some("image/gif"),
            _ => None,
        }
    }

    /// The thumbnail's kind and bytes; refused when it is no picture a window shows, naming
    /// what the server said it is.
    pub fn into_image(self) -> Result<(&'static str, Vec<u8>), IiifError> {
        match self.image_mime() {
            Some(mime) => Ok((mime, self.bytes)),
            None => Err(IiifError::NotAnImage(self.content_type.unwrap_or_default())),
        }
    }
}

impl Library {
    /// The client of the app, `version` naming Kalamu's in its requests.
    pub fn new(version: &str) -> Self {
        let client = Client::builder()
            .user_agent(format!(
                "Kalamu/{version} (IIIF; +https://github.com/fmadore/Kalamu)"
            ))
            .https_only(true)
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(120))
            .dns_resolver(PublicOnly)
            // Followed by [`Library::once`], each hop checked as the first address is: by the
            // address rule and looked up here, which a redirect policy, being synchronous,
            // cannot do.
            .redirect(redirect::Policy::none())
            .build()
            .map_err(|e| {
                tracing::error!(error = %e, "the client to libraries could not be made");
                e.to_string()
            });
        Self {
            client,
            gate: Arc::new(Semaphore::new(AT_ONCE)),
            check: library_address,
            second: Duration::from_secs(1),
        }
    }

    /// A client for a stand-in server on this computer, in `http`: tests only, this crate's and,
    /// through the `test-support` feature, a shell's.
    #[cfg(any(test, feature = "test-support"))]
    pub fn for_tests() -> Self {
        fn any(input: &str) -> Result<Url, IiifError> {
            Url::parse(input.trim()).map_err(|_| IiifError::AddressUnreadable)
        }
        Self {
            client: Client::builder()
                .no_proxy()
                .redirect(redirect::Policy::none())
                .build()
                .map_err(|e| e.to_string()),
            gate: Arc::new(Semaphore::new(AT_ONCE)),
            check: any,
            second: Duration::from_millis(5),
        }
    }

    /// The address a request would go to: what the address rule makes of `input`.
    pub fn address(&self, input: &str) -> Result<Url, IiifError> {
        (self.check)(input)
    }

    /// The manifest or collection at `address`, its labels in the first of `languages`.
    pub async fn read(
        &self,
        address: &str,
        languages: &[String],
    ) -> Result<LibraryRead, IiifError> {
        let url = self.address(address)?;
        let fetched = self.get(&url, MANIFEST_BYTES).await?;
        manifest::read(&fetched.bytes, url.as_str(), languages)
    }

    /// A small image or `info.json`.
    pub async fn small(&self, address: &str) -> Result<Fetched, IiifError> {
        let url = self.address(address)?;
        self.get(&url, SMALL_BYTES).await
    }

    /// The body at `url`, at most `limit` bytes, waiting when the server asks and trying again
    /// when it fails for a moment.
    pub async fn get(&self, url: &Url, limit: u64) -> Result<Fetched, IiifError> {
        self.get_unless_stopped(url, limit, &StopSignal::default())
            .await
    }

    /// [`Library::get`], given up once `stop` is raised: while waiting for its turn among the
    /// few requests at a time, and while waiting as the server asked. A request already sent
    /// finishes. A volume's pages all wait for their turn at once, so a stop that was looked at
    /// only before the wait would let every page through (rc1's Stop, which did nothing).
    pub async fn get_unless_stopped(
        &self,
        url: &Url,
        limit: u64,
        stop: &StopSignal,
    ) -> Result<Fetched, IiifError> {
        let mut pause = Duration::from_secs(2);
        let mut last = IiifError::Busy;
        for attempt in 1..=TRIES {
            let wait = {
                let _turn = self.gate.acquire().await.map_err(|_| IiifError::Stopped)?;
                if stop.is_stopped() {
                    return Err(IiifError::Stopped);
                }
                match self.once(url, limit).await {
                    Ok(fetched) => return Ok(fetched),
                    Err(Attempt::Final(e)) => return Err(e),
                    Err(Attempt::Later { error, wait }) => {
                        last = error;
                        wait
                    }
                }
            };
            if attempt == TRIES {
                break;
            }
            let wait = match wait {
                Some(seconds) => self.second * seconds,
                None => {
                    let p = pause;
                    pause *= 2;
                    p.mul_f64(self.second.as_secs_f64())
                }
            };
            if wait > LONGEST_WAIT.mul_f64(self.second.as_secs_f64()) {
                return Err(IiifError::Busy);
            }
            tracing::info!(url = %url, ?wait, "the library asked to wait");
            let until = tokio::time::Instant::now() + wait;
            while tokio::time::Instant::now() < until {
                if stop.is_stopped() {
                    return Err(IiifError::Stopped);
                }
                let left = until - tokio::time::Instant::now();
                tokio::time::sleep(left.min(Duration::from_millis(200))).await;
            }
        }
        Err(last)
    }

    /// One request to `url`, its redirects followed: each address it is sent to taken by the
    /// address rule and refused when it leads to this computer or the local network as looked
    /// up here ([`leads_here`]), the first and every one a library redirects to alike.
    async fn once(&self, url: &Url, limit: u64) -> Result<Fetched, Attempt> {
        let client = self
            .client
            .as_ref()
            .map_err(|e| Attempt::Final(IiifError::Unreachable(e.clone())))?;
        let mut url = url.clone();
        let mut hops = 0;
        loop {
            if leads_here(&url).await {
                return Err(Attempt::Final(IiifError::AddressLocal));
            }
            let response = client.get(url.clone()).send().await.map_err(|e| {
                // A name that resolves only to this computer or the local network: refused,
                // and asking again will not change that.
                if e.is_builder() || says(&e, "public address") {
                    Attempt::Final(IiifError::AddressLocal)
                } else {
                    Attempt::Later {
                        error: IiifError::Unreachable(e.to_string()),
                        wait: None,
                    }
                }
            })?;
            let Some(next) = redirected(&response, &url) else {
                return Self::body(response, limit).await;
            };
            hops += 1;
            if hops > MOST_REDIRECTS {
                return Err(Attempt::Final(IiifError::Unreachable(
                    "too many redirects".into(),
                )));
            }
            url =
                (self.check)(next.as_str()).map_err(|_| Attempt::Final(IiifError::AddressLocal))?;
        }
    }

    /// What a library answered, read up to `limit` bytes.
    async fn body(response: reqwest::Response, limit: u64) -> Result<Fetched, Attempt> {
        let status = response.status();
        if !status.is_success() {
            let wait = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .and_then(retry_after);
            return Err(match status {
                StatusCode::TOO_MANY_REQUESTS | StatusCode::SERVICE_UNAVAILABLE => Attempt::Later {
                    error: IiifError::Busy,
                    wait: Some(wait.unwrap_or(5)),
                },
                StatusCode::INTERNAL_SERVER_ERROR
                | StatusCode::BAD_GATEWAY
                | StatusCode::GATEWAY_TIMEOUT => Attempt::Later {
                    error: IiifError::Failed(status.as_u16()),
                    wait,
                },
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                    Attempt::Final(IiifError::Refused(status.as_u16()))
                }
                StatusCode::NOT_FOUND | StatusCode::GONE => {
                    Attempt::Final(IiifError::NotFound(status.as_u16()))
                }
                other => Attempt::Final(IiifError::Failed(other.as_u16())),
            });
        }
        if response.content_length().is_some_and(|n| n > limit) {
            return Err(Attempt::Final(IiifError::TooLarge(limit / (1024 * 1024))));
        }
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.split(';').next().unwrap_or(v).trim().to_ascii_lowercase());
        let mut response = response;
        let mut bytes = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) => {
                    if bytes.len() as u64 + chunk.len() as u64 > limit {
                        return Err(Attempt::Final(IiifError::TooLarge(limit / (1024 * 1024))));
                    }
                    bytes.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                Err(e) => {
                    return Err(Attempt::Later {
                        error: IiifError::Unreachable(e.to_string()),
                        wait: None,
                    });
                }
            }
        }
        Ok(Fetched {
            bytes,
            content_type,
        })
    }
}

/// Where a redirect leads, read against the address asked: none for any other answer, and for
/// a redirect that names nowhere readable (then read as the failure it is).
fn redirected(response: &reqwest::Response, asked: &Url) -> Option<Url> {
    let redirect = matches!(
        response.status(),
        StatusCode::MOVED_PERMANENTLY
            | StatusCode::FOUND
            | StatusCode::SEE_OTHER
            | StatusCode::TEMPORARY_REDIRECT
            | StatusCode::PERMANENT_REDIRECT
    );
    if !redirect {
        return None;
    }
    let location = response.headers().get(LOCATION)?.to_str().ok()?;
    asked.join(location).ok()
}

/// Whether an error or one of its causes says `needle`: the resolver's refusal reaches here
/// wrapped as a connection error.
fn says(error: &(dyn std::error::Error + 'static), needle: &str) -> bool {
    let mut current = Some(error);
    while let Some(e) = current {
        if e.to_string().contains(needle) {
            return true;
        }
        current = e.source();
    }
    false
}

enum Attempt {
    /// Asking again will not help.
    Final(IiifError),
    /// The server asked to wait (seconds), or failed for a moment.
    Later { error: IiifError, wait: Option<u32> },
}

/// A `Retry-After` in seconds: a number of seconds, or an HTTP date read as the time from now.
fn retry_after(value: &str) -> Option<u32> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u32>() {
        return Some(seconds);
    }
    let at = http_date(value)?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    Some(u32::try_from((at - now).max(0)).unwrap_or(u32::MAX))
}

/// An IMF-fixdate (`Sun, 06 Nov 1994 08:49:37 GMT`) as seconds since 1970.
fn http_date(value: &str) -> Option<i64> {
    let parts: Vec<&str> = value.split_whitespace().collect();
    let [_, day, month, year, time, "GMT"] = parts.as_slice() else {
        return None;
    };
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| m == month)? as i64
        + 1;
    let (day, year): (i64, i64) = (day.parse().ok()?, year.parse().ok()?);
    let hms: Vec<i64> = time.split(':').filter_map(|p| p.parse().ok()).collect();
    let [h, m, s] = hms.as_slice() else {
        return None;
    };
    // Days from 1970 to the date (civil calendar, proleptic Gregorian).
    let (y, mo) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * mo + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + m * 60 + s)
}

#[cfg(test)]
#[path = "fetch/tests.rs"]
mod tests;
