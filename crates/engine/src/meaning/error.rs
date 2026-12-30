//! What can stop the search by meaning, each with the stable id the interface translates.

use kalamu_core::{ProviderError, StoreError};
use kalamu_search::SearchError;
use thiserror::Error;

use crate::SharedDocument;

#[derive(Debug, Error)]
pub enum MeaningError {
    #[error(transparent)]
    Search(#[from] SearchError),
    #[error(transparent)]
    Store(#[from] StoreError),
    /// The project has no model chosen for the search by meaning yet.
    #[error("Choose a model for the search by meaning first")]
    NoModel,
    /// A model not in the list offered (no longer in the catalogue, or its embedder missing).
    #[error("This model is not offered: {0}")]
    UnknownModel(String),
    /// A cloud model the researcher has not agreed to send the project's text to.
    #[error("Agree to send the project's text to {0} first")]
    NoConsent(String),
    #[error("No API key saved for {0}")]
    MissingKey(String),
    /// A model run on this computer not yet downloaded.
    #[error("{0}")]
    NotReady(ProviderError),
    /// A call that failed after its retries, or that cannot succeed (a refused key).
    #[error("{0}")]
    Provider(ProviderError),
    /// The project's model was pulled again on its server since the text was prepared: its
    /// vectors cannot be compared with the old ones, and the project's text is to be prepared
    /// again.
    #[error(
        "{0} changed on its server since this project's text was prepared: prepare the text \
         again to search it"
    )]
    ModelChanged(String),
    #[error("The project's text is already being prepared")]
    AlreadyRunning,
    /// The question is empty.
    #[error("Type a question or a description")]
    EmptyQuery,
    /// Vectors of another length than the model's, or not one per text.
    #[error("The model's answer could not be read")]
    BadAnswer,
    /// A model off this computer for a project kept on it (#282), or for text read from a
    /// document such a project has too: as [`crate::EngineError::KeptHere`].
    #[error(
        "{}",
        crate::kept::refusal(project, provider, document.as_ref(), "receive its text")
    )]
    KeptHere {
        project: String,
        provider: String,
        document: Option<SharedDocument>,
    },
    /// An answer asked of a search by meaning whose passages are no longer kept, or that listed
    /// none (#323).
    #[error("Search for this question again, then ask for an answer")]
    SearchFirst,
    /// A model that does not analyse text, is retired or is not offered.
    #[error("This model cannot write an answer from text: {0}")]
    CannotAnswer(String),
    /// An answer that would send the passages found to a provider off this computer without
    /// the researcher's consent to send it their files ([`crate::EngineError::Consent`]).
    #[error(
        "{name} would be sent the passages found, which you have not agreed to: agree in \
         Kalamu, or run kalamu-cli again with --allow-send to agree for one run"
    )]
    Consent {
        provider: kalamu_core::ProviderId,
        name: String,
    },
    /// This month's spending reached the ceiling set in Settings › Spending.
    #[error("This month's spending has reached the ceiling set in Settings › Spending")]
    MonthCeiling,
    /// A preparation stopped between two batches by the month's ceiling: what was embedded
    /// before is kept.
    #[error(
        "This month's spending reached the ceiling set in Settings › Spending: the preparation          stopped, and what it embedded is kept"
    )]
    PreparationAtCeiling,
}

impl MeaningError {
    /// What a run that ended with this keeps beside the error's id, which the interface has a
    /// sentence of its own for: the technical detail, or, for text of a kept project, the
    /// document that keeps it and that project, when it is another's.
    pub(super) fn detail(&self) -> Option<String> {
        match self {
            Self::KeptHere {
                project, document, ..
            } => document
                .as_ref()
                .map(|d| format!("“{}”, “{project}”", d.title)),
            e => Some(e.to_string()),
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Search(e) => e.code(),
            Self::Store(StoreError::NotFound) => "project.not_found",
            Self::Store(StoreError::Full) => kalamu_core::disk::FULL_CODE,
            Self::Store(_) => "job.database",
            Self::NoModel => "meaning.no_model",
            Self::UnknownModel(_) => "meaning.unknown_model",
            Self::NoConsent(_) => "meaning.no_consent",
            Self::MissingKey(_) => "provider.missing_key",
            Self::NotReady(e) | Self::Provider(e) => e.code(),
            Self::AlreadyRunning => "meaning.running",
            Self::ModelChanged(_) => "meaning.model_changed",
            Self::EmptyQuery => "meaning.empty_query",
            Self::BadAnswer => "provider.other",
            Self::KeptHere { .. } => "project.kept_here",
            Self::Consent { .. } => "provider.consent",
            Self::SearchFirst => "meaning.search_first",
            Self::CannotAnswer(_) => "meaning.cannot_answer",
            Self::MonthCeiling => "spending.month_ceiling",
            Self::PreparationAtCeiling => "meaning.month_ceiling",
        }
    }
}
