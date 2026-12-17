//! A server's embedding model as the catalogue lists it for the search by meaning (#373): one
//! length of vector, the one its trial returned, never declared; its longest text from its
//! context, as every embedder counts it (two tokens a character, `providers::embed`); on this
//! computer, nothing is sent and nothing paid; on the network, consent asked and not priced.

use kalamu_core::EmbeddingModel;

use super::{OwnModel, OwnServer};

/// The most tokens one character is assumed to make, in any script: the embedders' rule, so the
/// catalogue's longest text never passes the embedder's own.
const TOKENS_PER_CHAR: u32 = 2;

impl OwnModel {
    /// It only embeds: it neither reads pages, fills forms, transcribes audio nor decides, and
    /// writes no answer.
    pub fn embeds_only(&self) -> bool {
        self.embeds.is_some_and(|d| d > 0)
            && !self.reads_pages
            && !self.fills_forms
            && !self.transcribes_audio
            && !self.decides
    }

    /// The model as a catalogue's embedding model of `server`: offered for the search by
    /// meaning at the length its trial returned; none for a model that did not embed or an
    /// OpenAI-style server.
    pub fn embedding_model(&self, server: &OwnServer) -> Option<EmbeddingModel> {
        if server.dialect != super::Dialect::Ollama {
            return None;
        }
        let dimensions = self.embeds.filter(|d| *d > 0)?;
        Some(EmbeddingModel {
            id: self.id.clone(),
            provider: server.id.clone(),
            name: self.id.clone(),
            dimensions: vec![dimensions],
            max_chars: ((self.context.max(200) / TOKENS_PER_CHAR) / 100 * 100).max(100),
            input_price: None,
            // Decided by the one rule, as everything a server sends: a server whose address is
            // this computer but which the researcher said leads to another is not local.
            local: server.on_this_computer(),
            // Its server does not say; the interface says nothing of its languages.
            multilingual: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Dialect, OwnServers};
    use crate::Catalog;
    use kalamu_core::ProviderId;

    fn servers(address: &str) -> OwnServers {
        OwnServers::from_json(&format!(
            r#"{{"servers": [{{
                "id": "own-0000abcd", "name": "Office Mac", "address": "{address}",
                "dialect": "ollama",
                "models": [
                    {{"id": "embeddinggemma:latest", "context": 2048, "max_output": 0,
                      "embeds": 768, "tried_at": "2026-12-10"}},
                    {{"id": "gemma3:4b", "fills_forms": true, "context": 16384,
                      "max_output": 4096, "tried_at": "2026-12-10"}}
                ]
            }}]}}"#
        ))
        .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn an_embedding_model_is_offered_for_the_search_by_meaning_only() {
        let merged = Catalog::bundled().with_servers(&servers("http://localhost:11434"));
        let server = ProviderId::new("own-0000abcd");
        let embedding = merged
            .embedding_model(&server, "embeddinggemma:latest")
            .unwrap_or_else(|| panic!("listed"));
        assert_eq!(embedding.dimensions, [768]);
        assert_eq!(embedding.max_chars, 1000);
        assert!(embedding.local, "on this computer");
        assert_eq!(embedding.input_price, None);
        // Not a model for jobs; the model that answers is not an embedding model.
        assert!(merged.model(&server, "embeddinggemma:latest").is_none());
        assert!(merged.model(&server, "gemma3:4b").is_some());
        assert!(merged.embedding_model(&server, "gemma3:4b").is_none());
        // Merged again, or into a list without the servers, nothing is left twice or behind.
        assert_eq!(
            merged.with_servers(&servers("http://localhost:11434")),
            merged
        );
        assert_eq!(
            merged.with_servers(&OwnServers::default()),
            Catalog::bundled()
        );

        let away = Catalog::bundled().with_servers(&servers("http://192.168.1.20:11434"));
        assert!(
            !away
                .embedding_model(&server, "embeddinggemma:latest")
                .unwrap_or_else(|| panic!("listed"))
                .local
        );
        assert_eq!(
            servers("http://localhost:11434").servers[0].dialect,
            Dialect::Ollama
        );

        // Through an SSH tunnel, said to lead to another computer: not local, consent asked.
        let mut tunnel = servers("http://localhost:11435");
        tunnel.servers[0].another_computer = true;
        assert!(
            !Catalog::bundled()
                .with_servers(&tunnel)
                .embedding_model(&server, "embeddinggemma:latest")
                .unwrap_or_else(|| panic!("listed"))
                .local
        );
    }

    #[test]
    fn a_model_that_only_embeds_needs_no_answer_and_an_old_entry_embeds_nothing() {
        // `max_output: 0` would be refused for a model that answers.
        assert!(servers("http://localhost:11434").problems().is_empty());
        let old = OwnServers::from_json(
            r#"{"servers": [{"id": "own-0000abcd", "name": "Office Mac",
                "address": "http://localhost:11434", "dialect": "ollama",
                "models": [{"id": "gemma3:4b", "fills_forms": true, "context": 16384,
                            "max_output": 4096}]}]}"#,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(old.servers[0].models[0].embeds, None);
        assert!(
            OwnServers::from_json(
                r#"{"servers": [{"id": "own-0000abcd", "name": "Office Mac",
                    "address": "http://localhost:11434", "dialect": "ollama",
                    "models": [{"id": "gemma3:4b", "fills_forms": true, "context": 16384,
                                "max_output": 0}]}]}"#,
            )
            .is_err()
        );
        // Embedding-only models still need positive context, positive vector length, and Ollama.
        for bad in [
            r#"{"servers": [{"id": "own-0000abcd", "name": "Office Mac",
                "address": "http://localhost:11434", "dialect": "ollama",
                "models": [{"id": "embeddinggemma:latest", "context": 0, "max_output": 0,
                            "embeds": 768}]}]}"#,
            r#"{"servers": [{"id": "own-0000abcd", "name": "Office Mac",
                "address": "http://localhost:11434", "dialect": "ollama",
                "models": [{"id": "embeddinggemma:latest", "context": 2048, "max_output": 0,
                            "embeds": 0}]}]}"#,
            r#"{"servers": [{"id": "own-0000abcd", "name": "Office Mac",
                "address": "http://localhost:8000", "dialect": "open_ai",
                "models": [{"id": "embeddinggemma:latest", "context": 2048, "max_output": 0,
                            "embeds": 768}]}]}"#,
        ] {
            assert!(OwnServers::from_json(bad).is_err(), "{bad}");
        }
    }
}
