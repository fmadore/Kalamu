//! The few HTTP requests Kalamu sends its own `llama-server`, on this computer only: a request
//! written by hand on a socket to `127.0.0.1`, its answer read to the end. No client library: the
//! server is Kalamu's own, on the loopback address, and a blocking socket lets the wait look at
//! the job's stop signal and at the server itself between reads, as every other offline run
//! does on its thread. Nothing here can reach another computer: the address is fixed.

use std::io::{ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use crate::llama::RunError;

/// How often a wait looks at the stop signal and the server.
const POLL: Duration = Duration::from_millis(100);
/// How long connecting may take: the server is on this computer, and listens before it is asked.
const CONNECT: Duration = Duration::from_secs(5);

/// How long an answer may take before the server is given up as hung.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Wait {
    /// The whole answer, for a request the server answers in one go.
    Answer(Duration),
    /// A silence, for an answer the server writes piece by piece (`"stream": true`): the clock
    /// starts again at each piece, so a slow computer that keeps writing is never cut off. The
    /// comments the server sends to keep the connection open (`:`) are no piece: a graphics
    /// driver that hung goes on sending them.
    Silence(Duration),
}

impl Wait {
    fn limit(self) -> Duration {
        match self {
            Self::Answer(limit) | Self::Silence(limit) => limit,
        }
    }
}

/// What opens each piece of a streamed answer.
const PIECE: &[u8] = b"data:";

/// What the server answered: its status and its body.
#[derive(Debug)]
pub(crate) struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
}

/// One request to the server on `port` of this computer: `GET` without a body, `POST` with a
/// JSON one, with `key` as its bearer token. Between reads `between` is asked whether to go on
/// (the job's stop signal, the server still running); past `wait` the request is given up as
/// hung.
pub(crate) fn exchange(
    label: &str,
    port: u16,
    path: &str,
    key: &str,
    body: Option<&[u8]>,
    wait: Wait,
    between: &mut dyn FnMut() -> Result<(), RunError>,
) -> Result<Reply, RunError> {
    let limit = wait.limit();
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let lost = |e: std::io::Error| RunError::Failed(format!("The {label} stopped answering: {e}"));
    let mut stream = TcpStream::connect_timeout(&address, CONNECT).map_err(lost)?;
    stream.set_read_timeout(Some(POLL)).map_err(lost)?;
    stream.set_write_timeout(Some(limit)).map_err(lost)?;
    let method = if body.is_some() { "POST" } else { "GET" };
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nAuthorization: Bearer {key}\r\n"
    );
    if let Some(body) = body {
        head.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            body.len()
        ));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).map_err(lost)?;
    if let Some(body) = body {
        stream.write_all(body).map_err(lost)?;
    }
    stream.flush().map_err(lost)?;

    let mut heard = Instant::now();
    let mut looked = heard;
    let mut received = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                // A piece's opening may straddle two reads.
                let from = received.len().saturating_sub(PIECE.len() - 1);
                received.extend_from_slice(&chunk[..n]);
                if matches!(wait, Wait::Silence(_))
                    && received[from..].windows(PIECE.len()).any(|w| w == PIECE)
                {
                    heard = Instant::now();
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) => {}
            Err(e) => return Err(lost(e)),
        }
        // Looked at by the clock, not only when a read waited: a streamed answer can come
        // without a pause, and a stop must not wait for its end.
        if looked.elapsed() >= POLL {
            looked = Instant::now();
            between()?;
            if heard.elapsed() > limit {
                return Err(RunError::Hung(limit));
            }
        }
    }
    parse(&received)
        .ok_or_else(|| RunError::Failed(format!("The {label} sent an answer that cannot be read")))
}

/// A whole HTTP/1.1 response: its status and its body, read by its `Content-Length`, in chunks,
/// or to the end, as it says. `None` when it is not one.
pub(crate) fn parse(received: &[u8]) -> Option<Reply> {
    let end = received.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = std::str::from_utf8(&received[..end]).ok()?;
    let rest = &received[end + 4..];
    let mut lines = head.split("\r\n");
    let status = lines.next()?.split_whitespace().nth(1)?.parse().ok()?;
    let mut length = None;
    let mut chunked = false;
    for line in lines {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        if name.eq_ignore_ascii_case("content-length") {
            length = value.parse::<usize>().ok();
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            chunked = value.eq_ignore_ascii_case("chunked");
        }
    }
    let body = if chunked {
        unchunk(rest)?
    } else if let Some(length) = length {
        rest.get(..length)?.to_vec()
    } else {
        rest.to_vec()
    };
    Some(Reply { status, body })
}

/// A body sent in chunks, put back together.
fn unchunk(mut rest: &[u8]) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line_end = rest.windows(2).position(|w| w == b"\r\n")?;
        let size = std::str::from_utf8(&rest[..line_end]).ok()?;
        let size = usize::from_str_radix(size.split(';').next()?.trim(), 16).ok()?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            return Some(body);
        }
        body.extend_from_slice(rest.get(..size)?);
        rest = rest.get(size + 2..)?;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_response_is_read_by_its_length_in_chunks_or_to_the_end() {
        let sized = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nContent-Type: application/json\r\n\r\n{}{}trailing";
        let reply = parse(sized).unwrap();
        assert_eq!((reply.status, reply.body.as_slice()), (200, &b"{}{}"[..]));
        let chunked = b"HTTP/1.1 400 Bad Request\r\nTransfer-Encoding: chunked\r\n\r\n3\r\n{\"a\r\n4;x=1\r\n\":1}\r\n0\r\n\r\n";
        let reply = parse(chunked).unwrap();
        assert_eq!(
            (reply.status, reply.body.as_slice()),
            (400, &b"{\"a\":1}"[..])
        );
        let open = b"HTTP/1.1 503 Service Unavailable\r\n\r\nloading";
        assert_eq!(parse(open).unwrap().body, b"loading");
        assert!(parse(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort").is_none());
        assert!(parse(b"not an answer").is_none());
    }

    /// A server on this computer that answers one request with `parts`, each after its pause.
    fn answering(parts: Vec<(u64, &'static [u8])>) -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let (mut client, _) = listener.accept().unwrap();
            // The whole request, its body too: a connection closed on bytes left unread is
            // reset, and the answer lost with it.
            let mut request = Vec::new();
            let mut some = [0u8; 4096];
            let whole = |request: &[u8]| {
                let text = String::from_utf8_lossy(request);
                text.split_once("\r\n\r\n").is_some_and(|(head, body)| {
                    !head.starts_with("POST") || body.len() >= b"{}".len()
                })
            };
            while !whole(&request) {
                match client.read(&mut some) {
                    Ok(n) if n > 0 => request.extend_from_slice(&some[..n]),
                    _ => return,
                }
            }
            for (pause, part) in parts {
                std::thread::sleep(Duration::from_millis(pause));
                if client.write_all(part).is_err() {
                    return;
                }
            }
        });
        port
    }

    fn asked(port: u16, wait: Wait) -> Result<Reply, RunError> {
        exchange(
            "engine",
            port,
            "/",
            "key",
            Some(b"{}"),
            wait,
            &mut || Ok(()),
        )
    }

    const HEAD: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\r\n";

    #[test]
    fn an_answer_written_piece_by_piece_may_take_longer_than_the_silence_allowed() {
        let mut parts = vec![(0, HEAD)];
        parts.extend(std::iter::repeat_n((250, &b"data: {}\n\n"[..]), 8));
        let limit = Duration::from_millis(900);
        let reply = asked(answering(parts.clone()), Wait::Silence(limit)).unwrap();
        assert_eq!(reply.body.len(), 8 * 10);
        // The same answer, waited for as one, is past its limit.
        assert_eq!(
            asked(answering(parts), Wait::Answer(limit)).unwrap_err(),
            RunError::Hung(limit)
        );
    }

    #[test]
    fn a_server_that_only_keeps_the_connection_open_is_hung() {
        let mut parts = vec![(0, HEAD)];
        parts.extend(std::iter::repeat_n((200, &b":\n\n"[..]), 15));
        let limit = Duration::from_millis(900);
        assert_eq!(
            asked(answering(parts), Wait::Silence(limit)).unwrap_err(),
            RunError::Hung(limit)
        );
    }

    #[test]
    fn a_stop_is_seen_while_an_answer_comes_without_a_pause() {
        let mut parts = vec![(0, HEAD)];
        parts.extend(std::iter::repeat_n((10, &b"data: {}\n\n"[..]), 400));
        let started = Instant::now();
        let stopped = exchange(
            "engine",
            answering(parts),
            "/",
            "key",
            None,
            Wait::Silence(Duration::from_secs(60)),
            &mut || Err(RunError::Stopped),
        );
        assert_eq!(stopped.unwrap_err(), RunError::Stopped);
        assert!(started.elapsed() < Duration::from_secs(2));
    }
}
