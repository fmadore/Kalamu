//! What one request to an offline language model reads, what the server is asked for it, and what
//! its answers make: a text or a page image, asked once for its fields, or a text translated in
//! parts (`plain.rs`).

use kalamu_core::{AnalysisSchema, ProcessRequest, ProviderError, Usage, structured};
use serde_json::Value;

use super::command::{ChatAnswer, answer, chat_body, messages};
use super::models::Recipe;
use super::plain::Translation;
use crate::llama::page_image;

/// The most characters of text sent: what fits in the 32K context beside the answer and the
/// instructions at about three characters a token. The catalogue's `max_input_tokens` for these
/// models is this at four characters a token, so a text this long is refused before its job
/// starts (an engine test holds the two together).
pub const MAX_CHARS: usize = 66_000;
/// Characters taken for one word in the sentence a researcher reads, as the catalogue takes it.
pub const CHARS_PER_WORD: usize = 6;

/// What one request reads.
pub(super) enum Reading {
    Text {
        system: String,
        user: String,
    },
    /// A text to translate, asked for in plain text and in parts.
    Translation(Translation),
    /// A page image as it was given: sized for the model when the request is made, on the
    /// blocking thread ([`Reading::body`]).
    Page {
        system: String,
        user: String,
        bytes: std::sync::Arc<[u8]>,
        mime: String,
        /// The longest side the model reads, in pixels.
        max_side: u32,
    },
}

impl Reading {
    /// What `request` reads, refused at once when the model does not read it or it is too long.
    /// `fields` are those it asks for.
    pub fn of(
        request: &ProcessRequest<'_>,
        fields: &AnalysisSchema,
        recipe: &Recipe,
    ) -> Result<Self, ProviderError> {
        let system = request.prompt.to_owned();
        let input = request.input;
        if input.mime == "text/plain" {
            let text = structured::document_text(input);
            let chars = text.chars().count();
            if chars > MAX_CHARS {
                return Err(too_long(chars));
            }
            if let Some(translation) = Translation::of(request, fields, recipe) {
                return Ok(Self::Translation(translation));
            }
            let user = format!(
                "{}\n\n{}",
                structured::tagged_document(input),
                request.user_prompt
            );
            Ok(Self::Text { system, user })
        } else if input.mime.starts_with("image/") {
            let Some(pages) = recipe.pages else {
                return Err(ProviderError::Unsupported(format!(
                    "{} reads texts, not page images",
                    recipe.model
                )));
            };
            Ok(Self::Page {
                system,
                user: request.user_prompt.to_owned(),
                bytes: input.bytes.clone(),
                mime: input.mime.clone(),
                max_side: pages.max_side,
            })
        } else {
            Err(ProviderError::Unsupported(format!(
                "Offline language models read texts and page images, not {}",
                input.mime
            )))
        }
    }

    /// The body of the next request to the server, after those it has `said` its answers to;
    /// `None` when nothing is left to ask: only a translation in parts has more than one. A page
    /// is decoded and resized here to what the model reads: run on a blocking thread.
    pub fn body(
        &self,
        said: &[ChatAnswer],
        recipe: &Recipe,
        schema: &Value,
        limit: u32,
    ) -> Result<Option<Vec<u8>>, ProviderError> {
        let messages = match self {
            Self::Translation(translation) => {
                let next = translation.next(said);
                let body = next.map(|(messages, most)| {
                    chat_body(recipe.model, messages, None, most.min(limit))
                });
                return body.transpose();
            }
            _ if !said.is_empty() => return Ok(None),
            Self::Text { system, user } => messages(system, user, None),
            Self::Page {
                system,
                user,
                bytes,
                mime,
                max_side,
            } => {
                let (image, extension) = page_image(bytes, mime, *max_side)?;
                let mime = if extension == "png" {
                    "image/png"
                } else {
                    "image/jpeg"
                };
                messages(system, user, Some((image.as_slice(), mime)))
            }
        };
        chat_body(recipe.model, messages, Some(schema), limit).map(Some)
    }

    /// The text of the output, in the fields that were asked for, and what the answers used.
    pub fn answered(
        &self,
        said: &[ChatAnswer],
        limit: u32,
    ) -> Result<(String, Usage), ProviderError> {
        match (self, said) {
            (Self::Translation(translation), said) => translation.answered(said),
            // Greedy decoding writes the same again: an answer cut short is not worth retrying.
            (_, [cut]) if cut.truncated => Err(ProviderError::Other(format!(
                "The answer ran past the offline model's limit of {limit} tokens; ask for fewer \
                 or shorter fields, or choose a cloud model"
            ))),
            (_, [only]) => Ok((answer(&only.text).to_owned(), only.usage.clone())),
            _ => Err(ProviderError::Other(
                "The offline language model returned no answer".into(),
            )),
        }
    }
}

fn too_long(chars: usize) -> ProviderError {
    ProviderError::InvalidRequest(format!(
        "This text is too long for the offline language models: about {} words, where they read \
         at most about {} at once. Split it into shorter documents, or choose a cloud model.",
        chars / CHARS_PER_WORD,
        MAX_CHARS / CHARS_PER_WORD
    ))
}
