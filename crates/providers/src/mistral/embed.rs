//! Mistral's embeddings endpoint, in OpenAI's shape: the texts as `input`, a shorter length
//! through `output_dimension` where a model offers one; Mistral Embed gives 1,024 numbers, no
//! other length, and refuses the field, which the engine leaves out for a model of one length. Its vectors come back of length 1; Kalamu checks it. The role is not sent:
//! Mistral Embed embeds a question and a passage alike.

use async_trait::async_trait;
use kalamu_core::{
    ApiKey, EmbedLimits, EmbedRequest, Embedded, Embedder, ProviderError, ProviderId,
};

use super::Mistral;
use crate::embed::{chars_for, check, embeddings_endpoint};

/// Mistral Embed reads 8,000 tokens in one text, and clients keep a whole call below 16,384
/// tokens. Allowing up to 16 texts per call with a total budget of 8,000 characters (~16,000
/// tokens even in worst-case 2-tokens-per-char scripts) lets typical short chunks batch 5–10 per
/// HTTP request while never exceeding the per-call token ceiling.
const TOKENS_PER_TEXT: usize = 8_000;
const TEXTS_PER_CALL: usize = 16;
const CHARS_PER_CALL: usize = 8_000;

#[async_trait]
impl Embedder for Mistral {
    fn id(&self) -> ProviderId {
        ProviderId::new("mistral")
    }

    fn limits(&self, _model: &str) -> EmbedLimits {
        EmbedLimits {
            texts: TEXTS_PER_CALL,
            chars: chars_for(TOKENS_PER_TEXT, 0),
        }
    }

    fn call_chars(&self, _model: &str) -> Option<usize> {
        Some(CHARS_PER_CALL)
    }

    async fn embed(
        &self,
        key: Option<&ApiKey>,
        request: EmbedRequest<'_>,
    ) -> Result<Embedded, ProviderError> {
        if let Some(nothing) = check(&request, self.limits(request.model))? {
            return Ok(nothing);
        }
        let total_chars: usize = request.texts.iter().map(|t| t.chars().count()).sum();
        if total_chars > CHARS_PER_CALL {
            return Err(ProviderError::InvalidRequest(format!(
                "the texts together are {total_chars} characters; {} takes at most {CHARS_PER_CALL} in one call",
                request.model
            )));
        }
        embeddings_endpoint(
            &self.client,
            &self.base_url,
            key,
            &request,
            "output_dimension",
        )
        .await
    }
}
