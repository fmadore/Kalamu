//! A server found ([`kalamu_core::found::Found`]) as Settings shows it: each model with what
//! its server says of it, set apart when it writes no answer, offered for the search by meaning
//! when it embeds on Ollama, and the limits Kalamu fills. The trial decides the rest.

use kalamu_core::Dialect;
use kalamu_core::found::{Found, FoundModel};

use super::DEFAULT_IMAGE_SIDE;
use super::draft::{Apart, FoundServer, FoundServerModel};

impl FoundServer {
    /// `found` as Settings shows it, `limits` giving *Reads up to* and *Longest answer* from a
    /// model's trained and serving contexts (the providers' `own::suggested_limits`). No model
    /// is marked added: [`OwnServers::found`](super::OwnServers::found) does.
    pub fn from_found(
        found: Found,
        limits: impl Fn(Option<u32>, Option<u32>) -> (u32, u32),
    ) -> Self {
        let dialect = found.dialect;
        let models = found
            .models
            .into_iter()
            .map(|model| FoundServerModel::from_found(dialect, model, &limits))
            .collect();
        Self::new(dialect, found.address, found.version, models)
    }
}

impl FoundServerModel {
    fn from_found(
        dialect: Dialect,
        model: FoundModel,
        limits: impl Fn(Option<u32>, Option<u32>) -> (u32, u32),
    ) -> Self {
        let (context, max_output) = limits(model.context, model.serving_context);
        Self {
            think: model.think(),
            apart: Apart::of(
                dialect,
                model.completion,
                model.embedding,
                model.audio,
                model.decides,
            ),
            decides: model.decides,
            embeds: embeds(dialect, &model),
            think_values: model.think_values,
            vector_length: model.vector_length,
            id: model.id,
            vision: model.vision,
            audio: model.audio,
            trained_context: model.context,
            elsewhere: model.elsewhere,
            size_bytes: model.size_bytes,
            digest: model.digest,
            parameter_size: model.parameter_size,
            quantisation: model.quantisation,
            context,
            max_output,
            image_max_side: DEFAULT_IMAGE_SIDE,
            added: false,
            loaded: model.loaded,
        }
    }
}

/// An embedding model is offered for the search by meaning on Ollama alone (#373), and only one
/// that does not also write answers.
fn embeds(dialect: Dialect, model: &FoundModel) -> bool {
    dialect == Dialect::Ollama && model.embedding == Some(true) && model.completion != Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str) -> FoundModel {
        FoundModel {
            id: id.into(),
            completion: Some(true),
            vision: Some(true),
            audio: None,
            embedding: None,
            vector_length: None,
            thinking: Some(true),
            think_values: vec!["true".into(), "false".into()],
            context: Some(131_072),
            serving_context: Some(8_192),
            parameter_size: Some("3.9B".into()),
            quantisation: Some("Q4_K_M".into()),
            elsewhere: None,
            size_bytes: Some(3_300_000_000),
            digest: Some("sha256:abc".into()),
            loaded: Some(true),
            decides: false,
        }
    }

    fn embedder(id: &str, completion: Option<bool>) -> FoundModel {
        FoundModel {
            completion,
            vision: None,
            embedding: Some(true),
            vector_length: Some(768),
            thinking: None,
            think_values: Vec::new(),
            ..model(id)
        }
    }

    fn found(dialect: Dialect, models: Vec<FoundModel>) -> FoundServer {
        FoundServer::from_found(
            Found {
                dialect,
                address: "http://localhost:11434".into(),
                version: Some("0.40.21".into()),
                models,
            },
            // As the limits asked: the serving context, and a quarter of it.
            |trained, serving| {
                let context = serving.or(trained).unwrap_or(4_096);
                (context, context / 4)
            },
        )
    }

    #[test]
    fn a_model_comes_with_what_its_server_says_and_the_limits_filled() {
        let server = found(Dialect::Ollama, vec![model("gemma3:4b")]);
        assert_eq!(server.dialect, Dialect::Ollama);
        assert_eq!(server.address, "http://localhost:11434");
        assert_eq!(server.version.as_deref(), Some("0.40.21"));
        assert!(server.this_computer);
        let m = &server.models[0];
        assert_eq!(m.id, "gemma3:4b");
        assert_eq!(m.vision, Some(true));
        assert_eq!(m.trained_context, Some(131_072));
        assert_eq!((m.context, m.max_output), (8_192, 2_048));
        assert_eq!(m.image_max_side, DEFAULT_IMAGE_SIDE);
        assert_eq!(m.think, Some(false));
        assert_eq!(m.think_values, ["true", "false"]);
        assert_eq!(m.parameter_size.as_deref(), Some("3.9B"));
        assert_eq!(m.quantisation.as_deref(), Some("Q4_K_M"));
        assert_eq!(m.size_bytes, Some(3_300_000_000));
        assert_eq!(m.digest.as_deref(), Some("sha256:abc"));
        assert_eq!(m.loaded, Some(true));
        assert_eq!(m.apart, None);
        assert!(!m.embeds);
        assert!(!m.added);
    }

    #[test]
    fn an_embedding_model_is_offered_on_ollama_and_shown_apart_elsewhere() {
        let models = vec![
            embedder("nomic-embed-text", Some(false)),
            embedder("unsaid", None),
            // Writes answers too: tried as any other model, never offered to embed.
            embedder("both", Some(true)),
        ];
        let ollama = found(Dialect::Ollama, models.clone());
        let offered: Vec<_> = ollama.models.iter().map(|m| (m.embeds, m.apart)).collect();
        assert_eq!(offered, [(true, None), (true, None), (false, None)]);
        assert_eq!(ollama.models[0].vector_length, Some(768));

        let open_ai = found(Dialect::OpenAi, models);
        let offered: Vec<_> = open_ai.models.iter().map(|m| (m.embeds, m.apart)).collect();
        assert_eq!(
            offered,
            [
                (false, Some(Apart::Embeddings)),
                (false, None),
                (false, None)
            ]
        );
    }

    #[test]
    fn a_model_that_writes_no_answer_is_shown_apart_with_what_it_is() {
        let speech = FoundModel {
            completion: Some(false),
            audio: Some(true),
            ..model("whisper")
        };
        let other = FoundModel {
            completion: Some(false),
            ..model("reranker")
        };
        let server = found(Dialect::Ollama, vec![speech, other]);
        let apart: Vec<_> = server.models.iter().map(|m| m.apart).collect();
        assert_eq!(apart, [Some(Apart::Speech), Some(Apart::Other)]);
    }

    #[test]
    fn a_decision_model_is_tried_rather_than_set_apart() {
        // Ollama lists a decision model with no `completion`: tried for quick decisions.
        let decider = FoundModel {
            completion: Some(false),
            decides: true,
            ..model("nimble")
        };
        let server = found(Dialect::Ollama, vec![decider.clone()]);
        assert_eq!(server.models[0].apart, None);
        assert!(server.models[0].decides);
        let server = found(Dialect::OpenAi, vec![decider]);
        assert_eq!(server.models[0].apart, None);
    }
}
