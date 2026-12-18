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

/// What the server answered: its status and its body.
#[derive(Debug)]
pub(crate) struct Reply {
    pub status: u16,
    pub body: Vec<u8>,
}

/// One request to the server on `port` of this computer: `GET` without a body, `POST` with a
/// JSON one, with `key` as its bearer token. Between reads `between` is asked whether to go on
/// (the job's stop signal, the server still running); after `limit` without an answer the
/// request is given up as hung.
pub(crate) fn exchange(
    port: u16,
    path: &str,
    key: &str,
    body: Option<&[u8]>,
    limit: Duration,
    between: &mut dyn FnMut() -> Result<(), RunError>,
) -> Result<Reply, RunError> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let lost = |e: std::io::Error| {
        RunError::Failed(format!(
            "The offline decision model's engine stopped answering: {e}"
        ))
    };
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

    let started = Instant::now();
    let mut received = Vec::new();
    let mut chunk = [0u8; 64 * 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => received.extend_from_slice(&chunk[..n]),
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {
                between()?;
                if started.elapsed() > limit {
                    return Err(RunError::Hung(limit));
                }
            }
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(lost(e)),
        }
    }
    parse(&received).ok_or_else(|| {
        RunError::Failed(
            "The offline decision model's engine sent an answer that cannot be read".into(),
        )
    })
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
}
