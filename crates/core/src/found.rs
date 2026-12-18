//! What a server of the researcher's own is and the models it lists, as finding it showed
//! (`kalamu_providers::own::discover`): one type for the provider that finds it and the
//! catalogue that offers its models in Settings, as [`Dialect`] is.

use serde::{Deserialize, Serialize};

use crate::Dialect;

/// What a server is and the models it lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub dialect: Dialect,
    /// The address to keep, requests being written after it: the one typed, checked, or with
    /// `/v1` where an OpenAI-style server answered only there.
    pub address: String,
    /// Ollama's version; `None` for an OpenAI-style server.
    pub version: Option<String>,
    pub models: Vec<FoundModel>,
}

/// A model as the server describes it. `None` wherever the server does not say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundModel {
    pub id: String,
    /// Writes an answer (Ollama's `completion`). A model known not to is not tried: an
    /// embedding or speech model, shown apart.
    pub completion: Option<bool>,
    /// Reads pictures, as the server says (Ollama's `vision`, an OpenAI-style list's input
    /// modalities); the trial decides in the end.
    pub vision: Option<bool>,
    pub audio: Option<bool>,
    /// Turns texts into vectors (Ollama's `embedding`).
    pub embedding: Option<bool>,
    /// The length of the vectors it gives, as the server says (`*.embedding_length_out`,
    /// `details.embedding_length`, or `*.embedding_length` in Ollama's `/api/show` and `/api/tags`),
    /// for an embedding model's trial (#373).
    pub vector_length: Option<u32>,
    /// Thinks before it answers (Ollama's `thinking`).
    pub thinking: Option<bool>,
    /// The values of `think` the model takes, as `/api/show`'s `thinking.values` lists them
    /// (`true`, `false`, or levels such as `high`), each as JSON writes it, a word without its
    /// quotes; empty where the server does not say.
    pub think_values: Vec<String>,
    /// The context the model was trained for, or the one the server gives it, in tokens.
    pub context: Option<u32>,
    /// The context the server already runs the model with: `num_ctx` among `/api/show`'s
    /// `parameters`, where its owner set one.
    pub serving_context: Option<u32>,
    /// Its size in parameters, as the server writes it (`3.9B`).
    pub parameter_size: Option<String>,
    /// How its weights are stored, as the server writes it (`Q4_K_M`).
    pub quantisation: Option<String>,
    /// Where it runs when not on this server: Ollama's `remote_host`, a model run at
    /// ollama.com. Such a model is shown but cannot be ticked.
    pub elsewhere: Option<String>,
    pub size_bytes: Option<u64>,
    pub digest: Option<String>,
    /// Whether the server says the model is currently loaded in memory; `None` where the server
    /// does not say.
    pub loaded: Option<bool>,
    /// A decision model, as the server says (Ollama's `decision` among its `capabilities`,
    /// llama.cpp's `decisions` among `architecture.output_modalities`): such a model is given a
    /// quick decision's trial, which alone decides whether it is offered for one.
    #[serde(default)]
    pub decides: bool,
}

impl FoundModel {
    /// The `think` the model's requests carry: `false` for a model its server says thinks,
    /// unless the server lists what it takes and `false` is not among them (a model that
    /// cannot stop thinking, which ignores `false`); none for any other model: one without
    /// thinking refuses `true` and needs nothing.
    pub fn think(&self) -> Option<bool> {
        if self.thinking != Some(true) {
            return None;
        }
        let takes_false =
            self.think_values.is_empty() || self.think_values.iter().any(|v| v == "false");
        takes_false.then_some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(thinking: Option<bool>, values: &[&str]) -> FoundModel {
        FoundModel {
            id: "m".into(),
            completion: Some(true),
            vision: None,
            audio: None,
            embedding: None,
            vector_length: None,
            thinking,
            think_values: values.iter().map(|v| v.to_string()).collect(),
            context: None,
            serving_context: None,
            parameter_size: None,
            quantisation: None,
            elsewhere: None,
            size_bytes: None,
            digest: None,
            loaded: None,
            decides: false,
        }
    }

    #[test]
    fn think_is_sent_only_where_the_server_says_the_model_takes_it() {
        // No thinking, or the server does not say: nothing sent.
        assert_eq!(model(Some(false), &[]).think(), None);
        assert_eq!(model(None, &[]).think(), None);
        // A model that thinks and takes false, or whose server does not say what it takes.
        assert_eq!(model(Some(true), &[]).think(), Some(false));
        assert_eq!(model(Some(true), &["true", "false"]).think(), Some(false));
        // One that cannot stop (the recorded qwen3:4b, `values: [true]`), or takes levels only.
        assert_eq!(model(Some(true), &["true"]).think(), None);
        assert_eq!(model(Some(true), &["low", "medium", "high"]).think(), None);
    }
}
