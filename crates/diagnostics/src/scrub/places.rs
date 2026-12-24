//! The first two steps of cutting a line down: where things are. A web address and a path are
//! kept as far as they say where Kalamu failed, and no further.

const SERVER: &str = "(a server's address)";
const USER: &str = "(user)";

/// Folders whose next part is a user's name.
const HOME_PARENTS: &[&str] = &["users", "home", "documents and settings"];

// ---- 1. Addresses ----

pub(super) fn addresses(line: &str, private: &[String]) -> String {
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len());
    let mut from = 0;
    while let Some(at) = ["https://", "http://"]
        .iter()
        .filter_map(|scheme| lower[from..].find(scheme).map(|i| from + i))
        .min()
    {
        out.push_str(&line[from..at]);
        let tail = &line[at..];
        let end = tail
            .find(|c: char| {
                c.is_whitespace()
                    || matches!(
                        c,
                        '"' | '\'' | '`' | '<' | '>' | ')' | ']' | '}' | '|' | ','
                    )
            })
            .unwrap_or(tail.len());
        let url = tail[..end].trim_end_matches(['.', ':', ';']);
        out.push_str(&shown_address(url, private));
        from = at + url.len().max(1);
    }
    out.push_str(&line[from..]);
    out
}

/// A web address as the log keeps it.
fn shown_address(url: &str, private: &[String]) -> String {
    let Some((scheme, rest)) = url.split_once("://") else {
        return url.to_owned();
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let host_port = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    let host = if host_port.starts_with('[') {
        host_port
    } else {
        host_port.split(':').next().unwrap_or(host_port)
    };
    if is_private_host(host)
        || private.iter().any(|word| {
            word.eq_ignore_ascii_case(host)
                || url
                    .to_ascii_lowercase()
                    .contains(&word.to_ascii_lowercase())
        })
    {
        return SERVER.to_owned();
    }
    let after = &rest[authority_end..];
    let path_end = after.find(['?', '#']).unwrap_or(after.len());
    let more = if path_end < after.len() { "?…" } else { "" };
    format!(
        "{}://{}{}{more}",
        scheme.to_ascii_lowercase(),
        host.to_ascii_lowercase(),
        &after[..path_end]
    )
}

/// A host on this computer or the local network, which says where the researcher works.
fn is_private_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host.is_empty()
        || host.starts_with('[')
        || host == "localhost"
        || host.ends_with(".localhost")
        || !host.contains('.')
        || host.chars().all(|c| c.is_ascii_digit() || c == '.')
        || [
            ".local",
            ".lan",
            ".home",
            ".internal",
            ".home.arpa",
            ".intranet",
        ]
        .iter()
        .any(|end| host.ends_with(end))
}

// ---- 2. Paths ----

pub(super) fn paths(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < line.len() {
        if let Some(len) = path_at(line, i) {
            out.push_str(&shortened_path(&line[i..i + len]));
            i += len;
        } else {
            let Some(c) = line[i..].chars().next() else {
                break;
            };
            out.push(c);
            i += c.len_utf8();
        }
    }
    out
}

/// Characters after which a path may start.
fn opens_path(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '"' | '\'' | '`' | '=' | '(' | '[' | '<' | '{' | ',' | ':'
        )
}

/// The length of the path that starts at byte `i`, if one does.
fn path_at(line: &str, i: usize) -> Option<usize> {
    let before = line[..i].chars().next_back();
    if before.is_some_and(|c| !opens_path(c)) {
        return None;
    }
    let rest = &line[i..];
    let bytes = rest.as_bytes();
    let starts = match bytes {
        // A drive: `C:\` or `C:/`.
        [d, b':', b'\\' | b'/', ..] if d.is_ascii_alphabetic() => true,
        // A share: `\\server\…`, written `\\\\server` in a value's debug form.
        [b'\\', b'\\', ..] => rest
            .trim_start_matches('\\')
            .starts_with(|c: char| c.is_alphanumeric()),
        // A Unix path of two parts or more: `/Users/…`, `/home/…`, `/Volumes/…`.
        [b'/', next, ..] if next.is_ascii_alphanumeric() || *next == b'.' || *next == b'_' => true,
        _ => false,
    };
    if !starts {
        return None;
    }
    let len = path_end(rest, before == Some('\''));
    let path = &rest[..len];
    let parts = path
        .split(['\\', '/'])
        .filter(|part| !part.is_empty())
        .count();
    // `/x` alone is no path worth shortening, nor a drive with nothing after it.
    (parts >= 2).then_some(len)
}

/// Where a path ends: at a quotation mark or bracket, a line's end, `: ` or ` (` (where a
/// message goes on), `, ` or ` field=` (where a log line's next field starts). An apostrophe is
/// part of a name (`N'Diaye`, `L'enquête`), except the one that closes a path written between
/// two (`quoted`), which no letter follows.
fn path_end(rest: &str, quoted: bool) -> usize {
    let mut chars = rest.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        if matches!(
            c,
            '"' | '`' | ')' | ']' | '>' | '<' | '|' | '\n' | '\r' | '\t'
        ) {
            return i;
        }
        // A quotation mark escaped in a value's debug form: `\"`.
        if c == '\\' && rest[i + 1..].starts_with('"') {
            return i;
        }
        let next = chars.peek().map(|&(_, n)| n);
        if c == '\'' && quoted && !next.is_some_and(char::is_alphanumeric) {
            return i;
        }
        if (c == ':' || c == ',') && i > 2 && next.is_some_and(char::is_whitespace) {
            return i;
        }
        if c == ' ' && (next == Some('(') || field_follows(&rest[i + 1..])) {
            return i;
        }
    }
    rest.len()
}

/// Whether `rest` opens with a log field, `name=`.
pub(super) fn field_follows(rest: &str) -> bool {
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.')
        .collect();
    !name.is_empty() && rest[name.len()..].starts_with('=')
}

/// `…\parent\name`: the path's last two parts, the user's folder named `(user)`.
fn shortened_path(path: &str) -> String {
    let separator = path
        .chars()
        .find(|c| matches!(c, '\\' | '/'))
        .unwrap_or('/');
    let mut parts: Vec<String> = path
        .split(['\\', '/'])
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect();
    for i in 1..parts.len() {
        if HOME_PARENTS.contains(&parts[i - 1].to_ascii_lowercase().as_str()) {
            parts[i] = USER.to_owned();
        }
    }
    let kept = parts.len().min(2);
    let last = parts[parts.len() - kept..].join(&separator.to_string());
    format!("…{separator}{last}")
}
