//! Embeddings: a text turned into a list of numbers by a model, so that texts that mean alike
//! lie close together. The project's search by meaning and its map of documents are made from
//! them.
//!
//! An [`Embedder`] is to embeddings what a [`Provider`](crate::Provider) is to a job's pieces:
//! one implementation per cloud provider in `providers`, one for the models run on this
//! computer in `offline`. The engine never matches on an embedder's name: what a model needs
//! (its size, its limits, its price) is a catalogue field. Nothing here does I/O.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ApiKey, ProviderError, ProviderId, Reach, StopSignal};

/// What a text is embedded as. Most models embed a question and the passages that answer it
/// differently; an embedder whose model does not tell them apart ignores it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EmbedRole {
    /// A stretch of a document, kept in the index.
    Passage,
    /// What the researcher looks for.
    Query,
}

/// One call: some texts, embedded with one model.
#[derive(Debug)]
pub struct EmbedRequest<'a> {
    pub model: &'a str,
    pub role: EmbedRole,
    /// At most [`EmbedLimits::texts`] texts, each of at most [`EmbedLimits::chars`]
    /// characters: the caller cuts longer texts before it asks.
    pub texts: &'a [String],
    /// The length of the vectors asked for, where the model offers several; none for its own.
    pub dimensions: Option<u32>,
    pub stop: &'a StopSignal,
}

/// One non-text item to embed with a multimodal embedding model: an image (JPEG or PNG bytes),
/// an audio clip (16 kHz mono WAV bytes) or a sequence of sampled video frames (JPEG or PNG bytes).
#[derive(Debug, Clone)]
pub enum MediaEmbedItem {
    /// One image (JPEG or PNG bytes), shared with the prepared piece it was read from
    /// ([`crate::PreparedInput`]) rather than copied.
    Image { bytes: std::sync::Arc<[u8]> },
    /// One audio clip as WAV bytes (16 kHz mono PCM, as produced by bundled FFmpeg).
    Audio { wav_bytes: Vec<u8> },
    /// Sampled frames of one video segment (each JPEG or PNG bytes).
    Frames(Vec<Vec<u8>>),
}

/// One multimodal embedding call: images, audio clips or video frame sequences embedded with one
/// model into the same vector space as [`EmbedRequest`].
#[derive(Debug)]
pub struct MediaEmbedRequest<'a> {
    pub model: &'a str,
    pub items: &'a [MediaEmbedItem],
    /// The length of the vectors asked for, where the model offers several; none for its own.
    pub dimensions: Option<u32>,
    pub stop: &'a StopSignal,
}

/// What one call may hold, for one model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmbedLimits {
    /// The most texts in one call.
    pub texts: usize,
    /// The most characters in one text, set low enough that the model's own limit, counted in
    /// tokens, is not passed in any script.
    pub chars: usize,
}

/// The answer to one call.
#[derive(Debug, Clone, PartialEq)]
pub struct Embedded {
    /// One vector for each text, in the order asked, all of one length, each of length 1
    /// (normalised), so that a dot product is a cosine.
    pub vectors: Vec<Vec<f32>>,
    /// The tokens billed, where the provider says; 0 for a model run on this computer.
    pub input_tokens: u64,
}

/// A provider of embeddings, cloud or local.
#[async_trait]
pub trait Embedder: Send + Sync {
    /// The provider's id, as in the catalogue and the keychain.
    fn id(&self) -> ProviderId;

    /// Whether a call needs an API key; a model run on this computer needs none.
    fn needs_key(&self) -> bool {
        true
    }

    /// Where the texts go: asked, never [`needs_key`](Self::needs_key), wherever the question
    /// is whether work leaves this computer (a project kept on it, #282). Follows
    /// `needs_key` by default, as [`crate::Provider::reach`] does.
    fn reach(&self) -> Reach {
        if self.needs_key() {
            Reach::Cloud
        } else {
            Reach::ThisComputer
        }
    }

    /// Whether `model` can run now: for a local model, that its file is downloaded and its
    /// engine shipped with this copy.
    fn check_ready(&self, model: &str) -> Result<(), ProviderError> {
        let _ = model;
        Ok(())
    }

    /// What one call may hold for `model`.
    fn limits(&self, model: &str) -> EmbedLimits;

    /// Optional cap on total characters across all texts in one call, for models whose per-call
    /// token budget is tighter than `limits.texts * limits.chars` (such as Mistral Embed's 16K
    /// per-call cap). `None` means `limits.texts` texts up to `limits.chars` each always fit.
    fn call_chars(&self, _model: &str) -> Option<usize> {
        None
    }

    /// What tells `model`'s vectors apart from those of another model given the same name
    /// later, as the provider says it now: a server's digest of the model, shortened
    /// ([`crate::EmbeddingSpace::versioned`]). None, the default, for a provider whose names
    /// stand for one model (a company's, Kalamu's own). Asked before each preparation and each
    /// question, so a model pulled again under its name never mixes its vectors with the old.
    async fn version(
        &self,
        key: Option<&ApiKey>,
        model: &str,
    ) -> Result<Option<String>, ProviderError> {
        let _ = (key, model);
        Ok(None)
    }

    /// Embeds the texts. `key` is none only where [`needs_key`](Self::needs_key) is false.
    /// Long local work checks `request.stop` between texts and returns
    /// [`ProviderError::Interrupted`] once it is set.
    async fn embed(
        &self,
        key: Option<&ApiKey>,
        request: EmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError>;

    /// Whether `model` can also embed non-text media (images, audio or video frames) into the
    /// same vector space as text.
    fn supports_media(&self, _model: &str) -> bool {
        false
    }

    /// Whether `model` is ready to embed media now (for a local model, that both its text weights
    /// and its optional multimodal projector are installed and its server engine is bundled).
    fn check_media_ready(&self, model: &str) -> Result<(), ProviderError> {
        Err(ProviderError::Unsupported(format!(
            "Model {model} does not embed images or audio"
        )))
    }

    /// Embeds images, audio clips or video frame sequences into the same normalised vector space
    /// as [`embed`](Self::embed).
    async fn embed_media(
        &self,
        _key: Option<&ApiKey>,
        request: MediaEmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError> {
        Err(ProviderError::Unsupported(format!(
            "Model {} does not embed images or audio",
            request.model
        )))
    }
}

/// One embedding model, as the catalogue lists it: what the engine and the interface need to
/// know to offer it, cut texts for it and say what it costs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmbeddingModel {
    /// The id sent to the provider, or a local model's id in the list of downloads.
    pub id: String,
    pub provider: ProviderId,
    /// The name shown.
    pub name: String,
    /// The lengths of vector it gives, the one used first. Vectors of two lengths, or of two
    /// models, are never compared.
    pub dimensions: Vec<u32>,
    /// The most characters sent as one text: [`EmbedLimits::chars`] for this model.
    pub max_chars: u32,
    /// US dollars for a million tokens; none for a model run on this computer.
    pub input_price: Option<f64>,
    /// Run on this computer: nothing is sent.
    pub local: bool,
    /// Whether its provider says it reads many languages, not English alone.
    pub multilingual: bool,
}

impl EmbeddingModel {
    /// The length to ask the provider for: none when the model gives one length only, as a
    /// provider may refuse to be asked (Mistral Embed refused `output_dimension`, 1.13.0-rc2's
    /// C13); `dimensions` where it offers several.
    pub fn length_asked(&self, dimensions: u32) -> Option<u32> {
        (self.dimensions.len() > 1).then_some(dimensions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(dimensions: Vec<u32>) -> EmbeddingModel {
        EmbeddingModel {
            id: "m".into(),
            provider: ProviderId::new("p"),
            name: "M".into(),
            dimensions,
            max_chars: 1000,
            input_price: None,
            local: false,
            multilingual: true,
        }
    }

    #[test]
    fn a_length_is_asked_only_of_a_model_that_offers_several() {
        assert_eq!(model(vec![1024]).length_asked(1024), None);
        assert_eq!(model(vec![3072, 768]).length_asked(768), Some(768));
    }
}
