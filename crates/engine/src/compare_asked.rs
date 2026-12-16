//! What the researcher chose in *Compare with another model* (#361), made into the request the
//! engine reads ([`CompareRequest`]), once for both shells: the app's dialog sends its choices to
//! `compare_estimate` and `compare_job`, and `kalamu-cli compare with`, `sample compare` and
//! `projects compare` send theirs here too, so the same choices make the same comparison, its
//! cache keys included. Only the choices are read here; [`CompareRequest`]'s own rules (the
//! earlier prompt and options kept when none are given) stay in [`crate::compare_with`].

use kalamu_core::{Job, JobId, ProviderId, SetupOptions, SourceId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{CompareRequest, Engine, EngineError, ReviewedSource};

/// What the researcher chose for a comparison made from finished work.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CompareAsked {
    /// The earlier job.
    pub job: JobId,
    /// The model chosen, on its provider.
    pub provider: ProviderId,
    pub model: String,
    /// The prompt chosen: sent only when it is another than the earlier job's and the model
    /// takes one; none, or the earlier one, keeps the earlier job's.
    pub preset_id: Option<String>,
    /// The thinking level chosen, sent with the earlier first set-up's options; none keeps them
    /// and leaves the level to the new model.
    pub reasoning: Option<String>,
    /// Which of the earlier job's documents are compared.
    pub documents: CompareDocuments,
    /// The comparison's name.
    pub name: String,
}

/// Which of the earlier job's documents a comparison reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CompareDocuments {
    /// Those with a page corrected or marked reviewed, as the dialog offers first; every one
    /// when there are none.
    Reviewed,
    /// Every one.
    All,
    /// These, as a project's selection or the command line's `--file` names them.
    Chosen { sources: Vec<SourceId> },
}

impl CompareRequest {
    /// The request `asked` makes of `earlier`: the model chosen; its prompt only when another
    /// than the earlier one was chosen and the model takes one (`takes_prompt`); the earlier
    /// first set-up's options with the thinking level chosen, only when one was; the documents
    /// chosen, `reviewed` being those with a reference.
    pub fn of_choice(
        earlier: &Job,
        asked: CompareAsked,
        takes_prompt: bool,
        reviewed: &[ReviewedSource],
    ) -> Self {
        let earlier_preset = earlier
            .setups
            .iter()
            .find_map(|s| s.prompt.preset_id.as_deref().filter(|p| !p.is_empty()));
        let preset_id = asked
            .preset_id
            .filter(|p| takes_prompt && !p.is_empty() && Some(p.as_str()) != earlier_preset);
        let options = match (asked.reasoning, earlier.setups.first()) {
            (Some(level), Some(first)) => Some(SetupOptions {
                reasoning: Some(level),
                ..first.options.clone()
            }),
            _ => None,
        };
        let sources = match asked.documents {
            CompareDocuments::Chosen { sources } => Some(sources),
            CompareDocuments::Reviewed if !reviewed.is_empty() => {
                Some(reviewed.iter().map(|r| r.source_id).collect())
            }
            CompareDocuments::Reviewed | CompareDocuments::All => None,
        };
        CompareRequest {
            job: earlier.id,
            provider: asked.provider,
            model: asked.model,
            preset_id,
            options,
            sources,
            name: asked.name,
        }
    }
}

impl Engine {
    /// The request `asked` makes ([`CompareRequest::of_choice`]), read against the earlier job,
    /// the catalogue (whether the model takes a prompt: one it does not list is taken to) and
    /// the earlier job's documents with a reference.
    pub fn compare_request(&self, asked: CompareAsked) -> Result<CompareRequest, EngineError> {
        let earlier = self.store.job(asked.job)?;
        let takes_prompt = self
            .current_catalog()
            .model(&asked.provider, &asked.model)
            .is_none_or(|m| m.accepts_prompt);
        let reviewed = match asked.documents {
            CompareDocuments::Reviewed => self.reviewed_sources(asked.job)?,
            CompareDocuments::All | CompareDocuments::Chosen { .. } => Vec::new(),
        };
        Ok(CompareRequest::of_choice(
            &earlier,
            asked,
            takes_prompt,
            &reviewed,
        ))
    }
}
