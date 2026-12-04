//! Which addresses Kalamu asks a library for. A manifest is untrusted input: whatever it names,
//! Kalamu only ever sends a request to an `https` address on a public host. Nothing on this
//! computer or the local network, no file path, no user name or password in the address.
//!
//! - `http://` is never sent: the address is asked in `https` instead, the same host and path.
//!   An unencrypted request would show anyone on the network what the researcher reads, could
//!   be altered on the way, and is refused by macOS's App Transport Security anyway. Many older
//!   manifests name their images in `http` while serving them in `https` too.
//! - The host must be public: not `localhost`, not a name of the local network (a name without
//!   a dot, `.local`, `.lan`, `.internal`, `.home.arpa`…), not an address of a private,
//!   loopback, link-local or shared range. A name that resolves to such an address is refused
//!   when it is resolved ([`public_ip`], used by the client's resolver), so a manifest cannot
//!   reach the local network through a public name either.
//!
//! The rule is apart from `core`'s [`kalamu_core::address`], which takes a server of the
//! researcher's own, often on this computer: here this computer is exactly what is refused.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use url::{Host, Url};

use crate::IiifError;

/// The address Kalamu sends a request to for `input`: trimmed, `https`, a public host, without
/// a user name, a password or a fragment. A query is kept: some servers need one.
pub fn library_address(input: &str) -> Result<Url, IiifError> {
    let input = input.trim();
    if input.is_empty() {
        return Err(IiifError::AddressEmpty);
    }
    if input
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return Err(IiifError::AddressUnreadable);
    }
    let mut url = Url::parse(input).map_err(|_| IiifError::AddressUnreadable)?;
    match url.scheme() {
        "https" => {}
        "http" => {
            url.set_scheme("https")
                .map_err(|_| IiifError::AddressUnreadable)?;
            // `http://host:80` asked in https keeps no port of plain http.
            if url.port() == Some(80) {
                url.set_port(None)
                    .map_err(|_| IiifError::AddressUnreadable)?;
            }
        }
        _ => return Err(IiifError::AddressScheme),
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(IiifError::AddressCredentials);
    }
    url.set_fragment(None);
    match url.host() {
        None => return Err(IiifError::AddressUnreadable),
        Some(Host::Domain(name)) => {
            if !public_name(name) {
                return Err(IiifError::AddressLocal);
            }
        }
        Some(Host::Ipv4(ip)) => {
            if !public_ip(IpAddr::V4(ip)) {
                return Err(IiifError::AddressLocal);
            }
        }
        Some(Host::Ipv6(ip)) => {
            if !public_ip(IpAddr::V6(ip)) {
                return Err(IiifError::AddressLocal);
            }
        }
    }
    Ok(url)
}

/// Whether a host name may be public: it has a dot, and is not one of the names local networks
/// use. Whether it leads to a public address is known only when it is resolved.
fn public_name(name: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    if name.is_empty() || !name.contains('.') {
        return false;
    }
    const LOCAL: [&str; 9] = [
        "localhost",
        "local",
        "lan",
        "home",
        "internal",
        "intranet",
        "corp",
        "home.arpa",
        "test",
    ];
    !LOCAL
        .iter()
        .any(|suffix| name == *suffix || name.ends_with(&format!(".{suffix}")))
}

/// Whether an address is on the public internet: not this computer, a private or shared range,
/// a link-local, multicast, documentation or reserved address.
pub fn public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => public_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped().or_else(|| carried_v4(v6)) {
                return public_v4(v4) && public_v6(v6);
            }
            public_v6(v6)
        }
    }
}

fn public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        // Shared address space (carrier-grade NAT), 100.64.0.0/10.
        || (a == 100 && (64..128).contains(&b))
        // Benchmarking, 198.18.0.0/15.
        || (a == 198 && (b == 18 || b == 19))
        // IETF protocol assignments, 192.0.0.0/24.
        || (a == 192 && b == 0 && c == 0)
        // Reserved, 240.0.0.0/4.
        || a >= 240)
}

/// The IPv4 address an IPv6 address of a translation range leads to, which decides where it
/// goes: NAT64's well-known prefix, `64:ff9b::/96` (the last 32 bits), and 6to4, `2002::/16`
/// (the 32 bits after the prefix). `64:ff9b::c0a8:101` is 192.168.1.1 through a NAT64 gateway.
fn carried_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = ip.segments();
    let o = ip.octets();
    if s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] {
        return Some(Ipv4Addr::new(o[12], o[13], o[14], o[15]));
    }
    if s[0] == 0x2002 {
        return Some(Ipv4Addr::new(o[2], o[3], o[4], o[5]));
    }
    None
}

fn public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    let second = ip.segments()[1];
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        // Unique local, fc00::/7.
        || (first & 0xfe00) == 0xfc00
        // Link-local, fe80::/10, and the old site-local, fec0::/10.
        || (first & 0xffc0) == 0xfe80
        || (first & 0xffc0) == 0xfec0
        // Documentation, 2001:db8::/32.
        || (first == 0x2001 && ip.segments()[1] == 0x0db8)
        // IPv4-compatible addresses (::a.b.c.d), deprecated and never public.
        || ip.segments()[..6].iter().all(|s| *s == 0)
        // Teredo, 2001::/32: the address it leads to is hidden in the bits, so never.
        || (first == 0x2001 && second == 0)
        // NAT64 for a local network's own use, 64:ff9b:1::/48.
        || (first == 0x64 && second == 0xff9b && ip.segments()[2] == 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_library_address_is_asked_in_https_without_its_fragment() {
        for (typed, asked) in [
            (
                " https://iiif.example.org/iiif/manifest/abc.json ",
                "https://iiif.example.org/iiif/manifest/abc.json",
            ),
            (
                "http://iiif.example.org/ark:/12148/btv1b123/manifest.json",
                "https://iiif.example.org/ark:/12148/btv1b123/manifest.json",
            ),
            (
                "http://iiif.example.org:80/m.json",
                "https://iiif.example.org/m.json",
            ),
            (
                "https://iiif.example.org/m.json#page=3",
                "https://iiif.example.org/m.json",
            ),
            (
                "https://iiif.example.org/m?id=7",
                "https://iiif.example.org/m?id=7",
            ),
            // The Internet Archive's image services carry an encoded slash, kept as it is.
            (
                "https://iiif.example.org/image/iiif/3/item%2fpage_0001.jp2",
                "https://iiif.example.org/image/iiif/3/item%2fpage_0001.jp2",
            ),
            (
                "https://93.184.215.14/m.json",
                "https://93.184.215.14/m.json",
            ),
        ] {
            assert_eq!(
                library_address(typed).map(|u| u.to_string()),
                Ok(asked.to_string()),
                "{typed}"
            );
        }
    }

    #[test]
    fn this_computer_the_local_network_and_files_are_refused() {
        for (typed, why) in [
            ("", IiifError::AddressEmpty),
            ("not an address", IiifError::AddressUnreadable),
            ("file:///etc/passwd", IiifError::AddressScheme),
            ("C:\\scans\\manifest.json", IiifError::AddressUnreadable),
            ("ftp://iiif.example.org/m.json", IiifError::AddressScheme),
            ("data:application/json,{}", IiifError::AddressScheme),
            (
                "https://me:pw@iiif.example.org/m",
                IiifError::AddressCredentials,
            ),
            ("https://localhost/m.json", IiifError::AddressLocal),
            ("https://images.localhost/m.json", IiifError::AddressLocal),
            ("https://127.0.0.1/m.json", IiifError::AddressLocal),
            ("https://127.1/m.json", IiifError::AddressLocal),
            ("https://[::1]/m.json", IiifError::AddressLocal),
            (
                "https://[::ffff:192.168.1.2]/m.json",
                IiifError::AddressLocal,
            ),
            ("https://[fd00::1]/m.json", IiifError::AddressLocal),
            ("https://[fe80::1]/m.json", IiifError::AddressLocal),
            ("https://10.0.0.5/m.json", IiifError::AddressLocal),
            ("https://172.16.3.4/m.json", IiifError::AddressLocal),
            ("https://192.168.1.20/m.json", IiifError::AddressLocal),
            ("https://169.254.169.254/latest", IiifError::AddressLocal),
            ("https://100.64.1.1/m.json", IiifError::AddressLocal),
            ("https://0.0.0.0/m.json", IiifError::AddressLocal),
            ("https://nas/m.json", IiifError::AddressLocal),
            ("https://scanner.local/m.json", IiifError::AddressLocal),
            ("https://files.lan/m.json", IiifError::AddressLocal),
            ("https://router.home.arpa/m.json", IiifError::AddressLocal),
            ("https://iiif.corp/m.json", IiifError::AddressLocal),
        ] {
            assert_eq!(library_address(typed), Err(why), "{typed:?}");
        }
    }

    #[test]
    fn only_public_addresses_pass_the_resolver() {
        for public in [
            "93.184.215.14",
            "2606:2800:21f:cb07:6820:80da:af6b:8b2c",
            // Through NAT64 or 6to4 to a public address.
            "64:ff9b::5db8:d70e",
            "2002:5db8:d70e::1",
        ] {
            assert!(
                public_ip(public.parse().unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED))),
                "{public}"
            );
        }
        for local in [
            "127.0.0.1",
            "10.1.2.3",
            "192.168.0.1",
            "172.31.255.255",
            "169.254.0.1",
            "100.100.100.100",
            "::1",
            "fc00::1",
            "fe80::abcd",
            "::ffff:10.0.0.1",
            "::",
            "224.0.0.1",
            // Translation ranges leading to this computer or the local network.
            "64:ff9b::c0a8:101",
            "64:ff9b::7f00:1",
            "2002:c0a8:101::1",
            "2002:a9fe:a9fe::",
            "2001:0:4136:e378:8000:63bf:3fff:fdd2",
            "64:ff9b:1::a00:1",
        ] {
            assert!(
                !public_ip(local.parse().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))),
                "{local}"
            );
        }
    }
}
