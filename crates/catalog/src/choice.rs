//! Which model a new set-up starts with, and what a set-up as chosen sends: the rules New job
//! follows (`newDraft`, `providerDefault`, `toRequest` in the interface), written once here so
//! `kalamu-cli` and the app's starts (an interview's analysis, a screening) choose and send as New
//! job does. Which models suit a task is the catalogue's to say ([`ModelInfo::does`], its
//! recommended and provider defaults); this module only picks among them.

use kalamu_core::{ProviderId, QuestionSet};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Catalog, ProviderInfo};

mod needs;
mod offered;
mod pick;
mod ready;
mod sent;
#[cfg(test)]
mod tests;

pub use needs::{AUDIOS, IMAGES, VIDEOS, merge_needs, needs_of, reads_input};
pub use offered::TaskChoices;
pub use ready::{
    Blocker, CannotRun, LastOfflineChoice, Readiness, ResolvedSetups, ResolvedSetupsAsk,
    SetupBlocker, TaskChoicesAsk,
};

/// One model set-up as the researcher chose it (New job's `Draft`): before it is turned into
/// what is sent ([`Catalog::request`]), which keeps of it only what the model takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct SetupChoice {
    pub provider: ProviderId,
    pub model: String,
    pub preset_id: Option<String>,
    pub label: String,
    pub diarize: bool,
    pub timestamps: bool,
    /// Names and words to spell as written, one per line, for a model that takes them.
    pub vocabulary: String,
    /// Write the speech in English, for a model that can.
    pub translate: bool,
    /// How much the model thinks; `None` for the level suggested for the task.
    pub reasoning: Option<String>,
    /// For a table of contents, the model that combines the pages: any provider's.
    pub merge_provider: ProviderId,
    pub merge_model: String,
    /// For records, each page read with the last entry of the page before (#54).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub page_before: bool,
    /// For *Does it speak of my question?* (#51), the researcher's question; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question: Option<String>,
    /// For a text correction, each page's image sent with its text (#262).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub with_page: bool,
    /// For a translation, its glossary (#167), one term a line with its translation; sent only
    /// with it, each page with the terms it holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub glossary: Option<String>,
    /// For a quick decision, the questions asked of each file; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub questions: Option<QuestionSet>,
    /// For a quick decision, how finely pictures and PDF pages are read, among the resolutions
    /// its model offers; `None` for the model's default. Sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub resolution: Option<String>,
    /// For a quick decision, the name of the saved question set the questions came from, kept
    /// for provenance; sent only with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub question_set: Option<String>,
}

impl ProviderInfo {
    /// Whether this provider runs on this computer without sending anything elsewhere: a built-in
    /// offline engine or a server of the researcher's own at a local address (not behind a tunnel).
    pub fn stays_here(&self) -> bool {
        self.local || self.own.as_ref().is_some_and(|o| o.this_computer)
    }
}

/// The names and words typed, one a line, without blank lines or repeats; commas and semicolons
/// separate them too.
pub fn vocabulary_of(text: &str) -> String {
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<&str> = Vec::new();
    for term in text.split(['\n', ',', ';']).map(str::trim) {
        let key = term.to_lowercase();
        if !term.is_empty() && !seen.contains(&key) {
            seen.push(key);
            out.push(term);
        }
    }
    out.join("\n")
}

impl Catalog {
    /// The catalogue restricted to providers that stay on this computer (for projects marked
    /// *Keep on this computer*, #282).
    pub fn on_this_computer(&self) -> Self {
        let kept = |provider: &ProviderId| {
            self.providers
                .iter()
                .any(|p| &p.id == provider && p.stays_here())
        };
        Self {
            providers: self
                .providers
                .iter()
                .filter(|p| p.stays_here())
                .cloned()
                .collect(),
            models: self
                .models
                .iter()
                .filter(|m| kept(&m.provider))
                .cloned()
                .collect(),
            decision_models: self
                .decision_models
                .iter()
                .filter(|m| kept(&m.0.provider))
                .cloned()
                .collect(),
            ..self.clone()
        }
    }
}
