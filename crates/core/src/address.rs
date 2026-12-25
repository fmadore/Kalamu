//! What an address the researcher typed says about where it leads: whether Kalamu takes it
//! ([`checked_address`]), its host, and whether that host is this computer. One rule, read by
//! the catalogue (what `servers.json` may hold, what the interface shows) and by the providers
//! (what discovery accepts, what consent asks), so the two can never disagree
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
//!
//! The host is read by hand, without a URL library: only the host is wanted, and every doubt is
//! resolved towards "on the network", which asks consent, never towards "on this computer",
//! which does not. An address a URL library would read as a loopback address in an unusual
//! spelling (`127.1`, a host written in percent escapes) is therefore taken for the network:
//! consent is asked where it was not needed, never skipped where it was. [`checked_address`]
//! writes such an address as the URL library reads it (`127.1` becomes `127.0.0.1`), so the
//! address kept is the one requests go to.

use std::net::{Ipv4Addr, Ipv6Addr};

use thiserror::Error;
use url::Url;

/// Why an address typed by the researcher is not taken. Each has a stable [`code`](Self::code)
/// the interface words.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AddressError {
    #[error("Type the server's address, such as http://localhost:11434")]
    Empty,
    #[error("This is not an address Kalamu can read; write it as http://localhost:11434")]
    NotAnAddress,
    #[error("The address must start with http:// or https://")]
    Scheme,
    #[error(
        "Leave the user name and password out of the address; if the server asks for a key, \
         tick “This server asks for a key”"
    )]
    Credentials,
    #[error("Leave out what follows ? or # in the address")]
    Query,
}

impl AddressError {
    /// The id the interface looks the sentence up by.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Empty => "server.address_empty",
            Self::NotAnAddress => "server.address_unreadable",
            Self::Scheme => "server.address_scheme",
            Self::Credentials => "server.address_credentials",
            Self::Query => "server.address_query",
        }
    }
}

/// An address as Kalamu keeps it: trimmed, `http` or `https` only, with a host, without a user
/// name or password, a query or a fragment, without a space, a control character or a
/// backslash inside it, and without a trailing slash. A path is kept, since a gateway may live
/// under one. The host is written as the URL library reads it (in lower case, an IPv4 address
/// in its usual form), the address requests go to.
///
/// What it returns, it takes again unchanged; and an address `servers.json` holds is refused
/// by the catalogue exactly when this refuses it.
pub fn checked_address(input: &str) -> Result<String, AddressError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(AddressError::Empty);
    }
    // The URL library would drop a tab or a line break, and turn a backslash into a slash:
    // what is kept must be what was typed.
    if input
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(AddressError::NotAnAddress);
    }
    let url = Url::parse(input).map_err(|_| AddressError::NotAnAddress)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(AddressError::Scheme);
    }
    if url.host_str().is_none_or(str::is_empty) {
        return Err(AddressError::NotAnAddress);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(AddressError::Credentials);
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(AddressError::Query);
    }
    Ok(url.as_str().trim_end_matches('/').to_string())
}

/// The host of an address, in lower case, without the brackets of an IPv6 address, its port, a
/// user name before it or a path after it: `http://User@LocalHost:11434/v1` gives `localhost`,
/// `http://[::1]:8080` gives `::1`. An address without a scheme is read from its start. Empty
/// when the address names no host.
pub fn host_of(address: &str) -> String {
    let address = address.trim();
    let rest = match address.find("://") {
        Some(at) => &address[at + 3..],
        None => address,
    };
    // A backslash ends the authority too, as browsers and URL libraries read `http` addresses.
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let host = if let Some(bracketed) = host_port.strip_prefix('[') {
        bracketed.split(']').next().unwrap_or_default()
    } else {
        host_port.split(':').next().unwrap_or_default()
    };
    host.to_ascii_lowercase()
}

/// Whether an address leads to this computer: the host `localhost` (with or without a final
/// dot), any address of `127.0.0.0/8`, or `::1` (also written as an IPv4 address in IPv6,
/// `::ffff:127.0.0.1`). Anything else, a name that happens to lead back here included, is taken
/// for the network. An address holding a space or a control character is never this computer.
pub fn on_this_computer(address: &str) -> bool {
    if address
        .trim()
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let host = host_of(address);
    let name = host.strip_suffix('.').unwrap_or(&host);
    if name == "localhost" {
        return true;
    }
    if let Ok(v4) = host.parse::<Ipv4Addr>() {
        return v4.is_loopback();
    }
    if let Ok(v6) = host.parse::<Ipv6Addr>() {
        return v6.is_loopback() || v6.to_ipv4_mapped().is_some_and(|v4| v4.is_loopback());
    }
    false
}

/// Whether a server the researcher added is on this computer: its address is this computer
/// ([`on_this_computer`]) and the researcher has not said it leads to another computer
/// (`elsewhere`, *This address leads to another computer*, for an SSH tunnel or the like). The
/// one rule every question about a *server* asks: where its files go, what consent and a
/// project kept on this computer ask, what the interface says of it. Kalamu cannot see a tunnel
/// and never guesses one from the port: only the researcher's word moves a `localhost` server
/// onto the network
/// ([decision](../../../docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)).
/// What asks about the connection itself (no proxy for this computer, two spellings of one
/// server) still reads the address alone.
pub fn server_on_this_computer(address: &str, elsewhere: bool) -> bool {
    !elsewhere && on_this_computer(address)
}

/// Whether an address leads no further than this computer or the network it is on: an address
/// kept for such networks (`192.168.1.20`, `fd00::1`, or `100.64.0.7` as Tailscale gives one), a
/// name without a dot (`lab-ollama`), or one that ends as the names of such networks do
/// (`gpu.local`). Asking such a server something costs nothing. One on the internet may sleep
/// until it is asked, and be paid for while it is awake (#606), so that every doubt is resolved
/// towards the internet.
pub fn on_this_network(address: &str) -> bool {
    if on_this_computer(address) {
        return true;
    }
    if address
        .trim()
        .chars()
        .any(|c| c.is_whitespace() || c.is_control())
    {
        return false;
    }
    let host = host_of(address);
    let name = host.strip_suffix('.').unwrap_or(&host);
    if let Ok(v4) = name.parse::<Ipv4Addr>() {
        return private_v4(v4);
    }
    if let Ok(v6) = name.parse::<Ipv6Addr>() {
        return v6.is_unique_local()
            || v6.is_unicast_link_local()
            || v6.to_ipv4_mapped().is_some_and(private_v4);
    }
    // A number where an address was meant (`192.168.1.300`) is no name of a network's.
    let named = name
        .rsplit('.')
        .next()
        .is_some_and(|last| last.chars().any(|c| c.is_ascii_alphabetic()));
    named && (!name.contains('.') || PRIVATE_ENDINGS.iter().any(|end| name.ends_with(end)))
}

/// What the names given on a private network end with, and no name on the internet does.
const PRIVATE_ENDINGS: [&str; 6] = [
    ".local",
    ".lan",
    ".home",
    ".home.arpa",
    ".internal",
    ".intranet",
];

/// An address of a private network, a link of its own, or the range shared behind a provider's
/// own network (`100.64.0.0/10`), which Tailscale gives out.
fn private_v4(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    ip.is_private() || ip.is_link_local() || (a == 100 && (64..128).contains(&b))
}

/// Whether two addresses lead to the same server: both taken by [`checked_address`], with the
/// same scheme, port (the scheme's own where none is written) and path, and the same host, or
/// hosts that are both this computer ([`on_this_computer`]), so that `http://127.0.0.1:11434`
/// is the Ollama `http://localhost:11434` names (#374). An address Kalamu would not keep leads
/// to no server.
pub fn same_server(a: &str, b: &str) -> bool {
    let (Ok(a), Ok(b)) = (checked_address(a), checked_address(b)) else {
        return false;
    };
    let (Ok(url_a), Ok(url_b)) = (Url::parse(&a), Url::parse(&b)) else {
        return false;
    };
    let hosts = host_of(&a) == host_of(&b) || (on_this_computer(&a) && on_this_computer(&b));
    hosts
        && url_a.scheme() == url_b.scheme()
        && url_a.port_or_known_default() == url_b.port_or_known_default()
        && url_a.path().trim_end_matches('/') == url_b.path().trim_end_matches('/')
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Addresses as a researcher may type them, each with its host and whether it is this
    /// computer by the rule above. Settings shows its warning of an unencrypted address, and
    /// its *leads to another computer* box, as the address is typed, before anything is asked
    /// of the shell: its reading of an address (`src/lib/servers.ts`) is held to these cases,
    /// which `cargo test` keeps current in `src/lib/addressCases.json`, so the two cannot
    /// drift.
    #[test]
    fn export_address_cases_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
        let here = [
            "http://localhost:11434",
            "http://LOCALHOST.:11434",
            " http://127.0.0.1:11434/ ",
            "http://127.255.255.254",
            "http://[::1]:8080",
            "http://[0:0:0:0:0:0:0:1]:8080",
            "http://[0000:0000:0000:0000:0000:0000:0000:0001]",
            "http://[::0001]",
            "http://[::ffff:127.0.0.1]:11434",
            "http://[::FFFF:7f00:1]",
            "http://[0:0:0:0:0:ffff:127.8.9.10]",
            "https://user@localhost/v1",
            "http://localhost\\v1",
            "localhost:11434",
            "LocalHost",
            "ssh+http://localhost:1",
        ];
        let elsewhere = [
            "http://192.168.1.20:11434",
            "https://uni.example/v1",
            " HTTP://Uni.example/v1 ",
            "http://user@llm.example:8080/v1",
            "http://localhost@llm.example",
            "http://127.999.1.1",
            "http://127.0.0.256",
            "http://127.1:11434",
            "http://127.0.0.01",
            "http://127.0.0.1.",
            "http://0127.0.0.1",
            "http://128.0.0.1",
            "http://[::2]",
            "http://[::ffff:128.0.0.1]",
            "http://[::ffff:8000:1]",
            "http://[1::1]",
            "http://[::1%eth0]",
            "http://[0:0:0:0:0:0:0:0:1]",
            "http://[:::1]",
            "http://[::1::]",
            "http://[00001::1]",
            "http://::1",
            "http://localhost.example",
            "http://local host:11434",
            "http://localhost :11434",
            "http://localhost:11434/a b",
            "http://local\thost",
            "http://localhost\u{0}",
            "http://localhost..",
            "http://",
            "",
        ];
        let case = |address: &str| {
            serde_json::json!({
                "address": address,
                "host": host_of(address),
                "here": on_this_computer(address),
            })
        };
        for address in here {
            assert!(on_this_computer(address), "{address:?}");
        }
        for address in elsewhere {
            assert!(!on_this_computer(address), "{address:?}");
        }
        let cases: Vec<_> = here.iter().chain(&elsewhere).map(|a| case(a)).collect();
        crate::test_support::write_interface_json("src/lib/addressCases.json", &cases)
    }

    #[test]
    fn the_same_server_is_known_through_another_spelling_of_this_computer() {
        for (a, b) in [
            ("http://localhost:11434", "http://127.0.0.1:11434"),
            ("http://localhost:11434/", "HTTP://LOCALHOST:11434"),
            ("http://[::1]:11434", "http://localhost:11434"),
            ("http://127.1:11434", "http://localhost:11434"),
            ("https://gpu.example.edu", "https://gpu.example.edu:443/"),
            ("http://localhost", "http://127.0.0.1:80"),
        ] {
            assert!(same_server(a, b), "{a} and {b}");
        }
        for (a, b) in [
            ("http://localhost:11434", "http://localhost:11435"),
            ("http://localhost:11434", "https://localhost:11434"),
            ("http://localhost:11434", "http://localhost:11434/v1"),
            ("http://localhost:11434", "http://192.168.1.20:11434"),
            ("http://a.lan:11434", "http://b.lan:11434"),
            ("http://localhost:11434", "localhost:11434"),
            ("", ""),
        ] {
            assert!(!same_server(a, b), "{a} and {b}");
        }
    }

    #[test]
    fn an_address_is_kept_trimmed_without_its_last_slash_and_as_requests_read_it() {
        for (typed, kept) in [
            ("  http://localhost:11434/ ", "http://localhost:11434"),
            (
                "https://gpu.example.edu/llm/v1/",
                "https://gpu.example.edu/llm/v1",
            ),
            ("HTTP://LocalHost:11434", "http://localhost:11434"),
            ("http://[::1]:11434", "http://[::1]:11434"),
            ("http://127.1:11434", "http://127.0.0.1:11434"),
            ("https://host:443/v1", "https://host/v1"),
        ] {
            assert_eq!(checked_address(typed).as_deref(), Ok(kept), "{typed}");
        }
    }

    #[test]
    fn an_address_kalamu_cannot_keep_is_refused_for_its_reason() {
        for (typed, why) in [
            ("", AddressError::Empty),
            ("   ", AddressError::Empty),
            ("ftp://host", AddressError::Scheme),
            ("file:///etc/passwd", AddressError::Scheme),
            ("localhost:11434", AddressError::Scheme),
            ("http://me:secret@host:11434", AddressError::Credentials),
            ("http://me@host", AddressError::Credentials),
            ("http://host/?key=1", AddressError::Query),
            ("http://host/#x", AddressError::Query),
            ("not an address", AddressError::NotAnAddress),
            ("http://", AddressError::NotAnAddress),
            ("http://:11434", AddressError::NotAnAddress),
            ("http://host:99999", AddressError::NotAnAddress),
            ("http://server lan", AddressError::NotAnAddress),
            ("http://local\nhost", AddressError::NotAnAddress),
            ("http://server.lan\\@localhost/", AddressError::NotAnAddress),
        ] {
            assert_eq!(checked_address(typed), Err(why), "{typed:?}");
        }
    }

    #[test]
    fn what_is_kept_is_taken_again_unchanged_and_never_changes_where_it_leads() {
        for typed in [
            "http://localhost:11434/",
            "HTTP://LOCALHOST:11434",
            "http://127.1",
            "http://[0:0:0:0:0:0:0:1]:11434",
            "https://gpu.example.edu/llm/v1/",
            "http://192.168.1.20:11434",
        ] {
            let kept = checked_address(typed).unwrap_or_default();
            assert_eq!(
                checked_address(&kept).as_deref(),
                Ok(kept.as_str()),
                "{typed}"
            );
            assert!(!kept.is_empty() && !host_of(&kept).is_empty(), "{typed}");
        }
        // Read by hand, `127.1` is the network; kept, it is the loopback address it leads to.
        assert!(!on_this_computer("http://127.1"));
        assert!(on_this_computer(
            &checked_address("http://127.1").unwrap_or_default()
        ));
    }

    #[test]
    fn the_host_is_read_without_scheme_user_port_or_path() {
        assert_eq!(host_of("http://localhost:11434"), "localhost");
        assert_eq!(
            host_of("https://LLM.Uni-Example.org/v1/"),
            "llm.uni-example.org"
        );
        assert_eq!(host_of("http://user:secret@host.lan:80/x"), "host.lan");
        assert_eq!(host_of("http://[::1]:11434/api"), "::1");
        assert_eq!(host_of("http://[::1]"), "::1");
        assert_eq!(host_of("192.168.1.20:11434"), "192.168.1.20");
        assert_eq!(host_of("http://host?x=1"), "host");
        assert_eq!(host_of("http://host#part"), "host");
        assert_eq!(host_of("  http://host.lan  "), "host.lan");
        assert_eq!(host_of("http://"), "");
        assert_eq!(host_of(""), "");
    }

    #[test]
    fn this_computer_is_localhost_the_loopback_range_and_ipv6_loopback() {
        for local in [
            "http://localhost:11434",
            "http://LOCALHOST:11434",
            "http://localhost.:11434",
            "https://localhost/v1",
            "http://127.0.0.1:11434",
            "http://127.0.0.1",
            "http://127.255.10.2:8080",
            "http://[::1]:11434",
            "http://[0:0:0:0:0:0:0:1]:11434",
            "http://[::ffff:127.0.0.1]:11434",
            "localhost:11434",
            "http://user@localhost:11434",
        ] {
            assert!(on_this_computer(local), "{local}");
        }
    }

    #[test]
    fn every_other_address_is_the_network() {
        for network in [
            "http://192.168.1.20:11434",
            "http://10.0.0.2",
            "http://0.0.0.0:11434",
            "http://128.0.0.1",
            "https://llm.uni-example.org",
            "http://localhost.example.org",
            "http://mylocalhost",
            "http://localhost..",
            "http://127.0.0.1.nip.io",
            // Short and decimal spellings of 127.0.0.1 are left to the network: consent is
            // asked where it was not needed, never skipped.
            "http://127.1",
            "http://2130706433",
            "http://[::2]",
            "http://[fe80::1]",
            "http://[::ffff:10.0.0.1]",
            // The host after the user name is the one reached.
            "http://localhost@server.lan",
            "http://localhost:x@server.lan:11434",
            // A backslash ends the host, as URL libraries read it.
            "http://server.lan\\@localhost/",
            // Spaces and control characters are never this computer.
            "http://local host",
            "http://localhost\n.evil.org",
            "",
            "http://",
        ] {
            assert!(!on_this_computer(network), "{network:?}");
        }
    }

    #[test]
    fn a_private_network_s_addresses_and_names_are_told_from_the_internet_s() {
        for near in [
            "http://localhost:11434",
            "http://127.0.0.1:11434",
            "http://192.168.1.20:11434",
            "http://10.0.0.7",
            "http://172.16.0.1:8080/v1",
            "http://172.31.255.254",
            "http://169.254.7.7",
            "http://100.64.0.7:11434",
            "http://100.127.255.254",
            "http://[fd12:3456::1]:11434",
            "http://[fe80::1]",
            "http://[::ffff:192.168.1.20]:11434",
            "http://lab-ollama:11434",
            "http://LAB-OLLAMA",
            "https://gpu.local/v1",
            "https://GPU.Lan.:8443",
            "http://nas.home.arpa",
        ] {
            assert!(on_this_network(near), "{near}");
        }
        for far in [
            "https://api.runpod.ai/v2/abc/openai/v1",
            "https://ollama.uni.example",
            "http://172.15.0.1",
            "http://172.32.0.1",
            "http://100.63.0.1",
            "http://100.128.0.1",
            "http://8.8.8.8",
            "http://192.168.1.300",
            "http://192.168.1",
            "http://3232235796",
            "http://[2001:db8::1]",
            "http://[::ffff:8.8.8.8]",
            "http://local.example",
            "http://notlocal.example/gpu.local",
            "http://user@gpu.local@llm.example",
            "http://lab ollama",
            "http://",
            "",
        ] {
            assert!(!on_this_network(far), "{far}");
        }
    }

    #[test]
    fn a_server_said_to_lead_elsewhere_is_never_this_computer() {
        assert!(server_on_this_computer("http://localhost:11435", false));
        assert!(!server_on_this_computer("http://localhost:11435", true));
        assert!(!server_on_this_computer("http://127.0.0.1:11434", true));
        assert!(!server_on_this_computer("http://192.168.1.20:11434", false));
        assert!(!server_on_this_computer("http://192.168.1.20:11434", true));
    }
}
