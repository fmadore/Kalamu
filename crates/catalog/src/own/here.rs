//! Ollama found on this computer (#374): what Settings › *Ollama and other servers* is told when
//! Ollama answers at its usual address and no server the researcher added is that Ollama. Whether a
//! saved server is that Ollama is asked through the one address rule
//! (`kalamu_core::address::same_server`), so `http://127.0.0.1:11434` saved counts as
//! `http://localhost:11434` found.

use kalamu_core::address::same_server;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::OwnServers;

/// Ollama answering on this computer, not yet added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OllamaHere {
    /// The address it answered at, which the form is filled with.
    pub address: String,
    /// Ollama's version, as it gave it.
    pub version: String,
}

impl OwnServers {
    /// Whether a server the researcher added is the one at `address`, however either address
    /// names this computer.
    pub fn added_at(&self, address: &str) -> bool {
        self.servers
            .iter()
            .any(|s| same_server(&s.address, address))
    }

    /// What Settings is told of Ollama on this computer: `version`, the answer it gave at
    /// `address`, unless a server added is already that Ollama; nothing when it gave none.
    pub fn ollama_here(&self, address: &str, version: Option<String>) -> Option<OllamaHere> {
        let version = version?;
        (!self.added_at(address)).then(|| OllamaHere {
            address: address.to_string(),
            version,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn saved(address: &str) -> OwnServers {
        OwnServers::from_json(&format!(
            r#"{{"servers": [{{"id": "own-0000abcd", "name": "Ollama", "address": "{address}",
                "dialect": "ollama", "models": []}}]}}"#
        ))
        .unwrap()
    }

    #[test]
    fn ollama_here_is_said_until_it_is_added_under_any_spelling_of_this_computer() {
        let here = "http://localhost:11434";
        let none = OwnServers::default();
        assert_eq!(
            none.ollama_here(here, Some("0.40.21".into())),
            Some(OllamaHere {
                address: here.into(),
                version: "0.40.21".into()
            })
        );
        assert_eq!(none.ollama_here(here, None), None, "nothing answered");
        for added in [
            "http://localhost:11434",
            "http://127.0.0.1:11434",
            "http://[::1]:11434",
        ] {
            assert_eq!(
                saved(added).ollama_here(here, Some("0.40.21".into())),
                None,
                "{added}"
            );
        }
        // Another server, on the network or at another port, is not this Ollama.
        for other in ["http://192.168.1.20:11434", "http://localhost:8080"] {
            assert!(
                saved(other)
                    .ollama_here(here, Some("0.40.21".into()))
                    .is_some(),
                "{other}"
            );
        }
    }
}
