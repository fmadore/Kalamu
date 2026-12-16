//! Ollama on this computer, found without a terminal (#374): when Settings › *Ollama and other
//! servers* opens, Ollama's usual address on this computer is asked its version once, briefly,
//! through the client that never goes through a proxy. Nothing leaves the computer; no other
//! address or port is ever tried, and the network is never searched.

use std::time::Duration;

use reqwest::Client;
use serde_json::Value;

use super::address::client_for;
use crate::http::exchange;

/// Where Ollama answers on the computer it runs on, unless its owner set `OLLAMA_HOST`.
pub const OLLAMA_HERE: &str = "http://localhost:11434";

/// How long the question waits: Ollama on this computer answers its version at once, and a
/// computer without it refuses the connection at once; anything slower is not worth waiting
/// for while Settings opens.
const BRIEFLY: Duration = Duration::from_secs(2);

/// Ollama's version, when Ollama answers at [`OLLAMA_HERE`]; `None` when nothing answers there,
/// or something that is not Ollama.
pub async fn ollama_here(client: &Client) -> Option<String> {
    version_at(client, OLLAMA_HERE).await
}

/// Ollama's version at `address`, asked as [`ollama_here`] asks it at its usual address: for a
/// shell told another address on this computer (`kalamu-cli`'s tests give a stand-in's).
pub async fn ollama_version_at(client: &Client, address: &str) -> Option<String> {
    version_at(client, address).await
}

/// The version Ollama at `address` gives, asked once and briefly.
pub(super) async fn version_at(client: &Client, address: &str) -> Option<String> {
    let client = client_for(client, address);
    let url = format!("{}/api/version", address.trim_end_matches('/'));
    let answer = exchange(client.get(url).timeout(BRIEFLY)).await.ok()?;
    if !answer.status.is_success() {
        return None;
    }
    let value: Value = serde_json::from_str(&answer.body).ok()?;
    value
        .get("version")
        .and_then(Value::as_str)
        .filter(|v| !v.trim().is_empty())
        .map(str::to_string)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn the_usual_address_is_this_computer() {
        assert!(super::super::on_this_computer(OLLAMA_HERE));
        assert_eq!(
            super::super::checked_address(OLLAMA_HERE).as_deref(),
            Ok(OLLAMA_HERE)
        );
    }

    #[tokio::test]
    async fn ollama_answering_gives_its_version_and_anything_else_nothing() {
        let ollama = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/version"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                include_str!("../../tests/fixtures/own/ollama_version.json"),
                "application/json",
            ))
            .expect(1)
            .mount(&ollama)
            .await;
        assert_eq!(
            version_at(&crate::client(), &ollama.uri()).await.as_deref(),
            Some("0.40.21")
        );

        // Something that is not Ollama: a web page, or a server without the address.
        let web = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string("<html></html>"))
            .mount(&web)
            .await;
        assert_eq!(version_at(&crate::client(), &web.uri()).await, None);
        let other = MockServer::start().await;
        assert_eq!(version_at(&crate::client(), &other.uri()).await, None);

        // Nothing at all: a port where nothing listens.
        let closed = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            drop(listener);
            format!("http://127.0.0.1:{port}")
        };
        assert_eq!(version_at(&crate::client(), &closed).await, None);
    }
}
