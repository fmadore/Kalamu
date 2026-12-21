//! What a request asks of the model beyond the prompt.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What a request asks of the model beyond the prompt, per model: how much to think, how long
/// its answer may be, and what the model is where that shapes the request. The engine fills it
/// from the catalogue and the set-up, so a provider never decides by a model's name. A provider
/// falls back to its own setting where a field is `None` for a model the catalogue lacks, and
/// such a model has none of the abilities below.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Tuning {
    /// The reasoning level, in the provider's words; `None` for a model that does not reason.
    pub reasoning: Option<String>,
    /// The model's output limit; `None` when its provider documents none.
    pub max_output_tokens: Option<u32>,
    /// A refusal may be answered again by another of the provider's models, on the provider's
    /// side (Claude's server-side fallback): the catalogue's `refusal_fallback`.
    #[serde(default)]
    pub refusal_fallback: bool,
    /// Labels who speaks, which a provider may ask for in a response format of its own (OpenAI's
    /// diarizing model): the catalogue's `speakers`.
    #[serde(default)]
    pub speakers: bool,
    /// Takes no instructions: a dedicated OCR or speech-to-text model, to which a provider may
    /// send the input alone (Gemini's speech-to-text request). The catalogue's `accepts_prompt`
    /// turned round, so that a model the catalogue lacks is sent the ordinary request.
    #[serde(default)]
    pub no_prompt: bool,
    /// How finely a page sent as a picture is read, in the provider's words (OpenAI's
    /// `original`): the catalogue's `image_detail`; for a decision model, the resolution the
    /// set-up settled ([`crate::SetupOptions::resolution`]), else its default. `None`: the
    /// provider's own setting.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_detail: Option<String>,
    /// Its API is told only languages with a two-letter ISO 639-1 code, and those of
    /// [`Self::language_codes`]: the catalogue's `two_letter_codes`.
    #[serde(default)]
    pub two_letter_codes: bool,
    /// The longer codes such a model's API is documented to take as well (`yue`, `zh-tw`): the
    /// catalogue's `language_codes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub language_codes: Vec<String>,
    /// The value of `think` a server of the researcher's own is sent for a model without
    /// reasoning levels (one tried before they were read): `false` for a model its server says
    /// thinks and takes `false`; `None`, nothing sent, for one that does not think or cannot be
    /// told not to. The catalogue's `think`, written from what the server said. A model with
    /// levels is sent the one in [`Self::reasoning`] instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub think: Option<bool>,
    /// The server takes the reasoning level's own name as `think` (`low`, `medium`, `high`);
    /// otherwise `none` is sent as `false` and any other level as `true`. The catalogue's
    /// `think_levels`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub think_levels: bool,
    /// The longest side, in pixels, of a picture the model is sent: the engine makes a page
    /// smaller to fit before it is sent, and the provider records it. The catalogue's
    /// `image_max_side`; `None`, the picture as prepared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_max_side: Option<u32>,
    /// Opt out of automatic prompt-cache writes (`cacheControl.mode = "OFF"` on Gemini 4), so
    /// single-turn requests with unique pages or documents are billed at the base input rate
    /// rather than 1.25×: the catalogue's `disable_cache_writes`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub disable_cache_writes: bool,
}

impl Tuning {
    /// Whether the model's API may be told the language `code`: any code, unless it takes only
    /// two-letter codes and those the catalogue lists.
    pub fn takes_language(&self, code: &str) -> bool {
        !self.two_letter_codes
            || code.len() == 2
            || self
                .language_codes
                .iter()
                .any(|c| c.eq_ignore_ascii_case(code))
    }
}
