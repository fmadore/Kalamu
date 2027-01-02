//! Failures on their way to the interface, as in Live Translation: the core names the failure
//! with a stable id, the interface words it from its translation files. The detail is the
//! untranslated technical text (a provider's message, a path), shown after the sentence.

use std::collections::BTreeMap;

use kalamu_core::{ProviderError, WorkflowError};
use kalamu_engine::{EngineError, SharedDocument};
use kalamu_prompts::PromptError;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, PartialEq, Eq, TS)]
#[ts(export)]
pub struct AppError {
    /// `job.not_found`, `provider.auth`…; the interface looks up the sentence.
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub detail: Option<String>,
    /// The step of a workflow at fault, numbered from 1: the interface names it before the
    /// sentence, and clears the message once that step is changed.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub step: Option<u32>,
    /// The values the sentence names, by name (`server`, `host`, `model`): a server of the
    /// researcher's own, the address it was looked for at. The interface puts them in the
    /// sentence it looks up, so no English reaches it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub params: Option<BTreeMap<String, String>>,
}

impl AppError {
    pub fn new(id: &str, detail: impl std::fmt::Display) -> Self {
        Self {
            id: id.to_string(),
            detail: Some(format!("{detail:#}")),
            step: None,
            params: None,
        }
    }

    /// A failure the interface words whole from `id` and the values `params` gives, with no
    /// English detail; none given leaves `params` out.
    pub fn with(id: &str, params: impl IntoIterator<Item = (&'static str, String)>) -> Self {
        let params: BTreeMap<String, String> = params
            .into_iter()
            .map(|(name, value)| (name.to_string(), value))
            .collect();
        Self {
            id: id.to_string(),
            detail: None,
            step: None,
            params: (!params.is_empty()).then_some(params),
        }
    }

    /// Work refused for a project kept on this computer: the interface words it, naming the
    /// project and the provider and, for a text of another project, the document both have and
    /// how many more.
    fn kept_here(project: String, provider: String, document: Option<SharedDocument>) -> Self {
        let shared = document
            .into_iter()
            .flat_map(|d| [("document", d.title), ("others", d.others.to_string())]);
        Self::with(
            id::KEPT_HERE,
            [("project", project), ("provider", provider)]
                .into_iter()
                .chain(shared),
        )
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.detail {
            Some(d) => write!(f, "{}: {d}", self.id),
            None => f.write_str(&self.id),
        }
    }
}

impl From<EngineError> for AppError {
    fn from(e: EngineError) -> Self {
        match e {
            // The step is the interface's to word; the detail is what went wrong in it.
            EngineError::Step { step, source } => Self {
                step: Some(step),
                ..Self::from(*source)
            },
            EngineError::Workflow(e) | EngineError::Prompt(PromptError::Workflow(e)) => e.into(),
            // A server's id names no provider once the server is removed; saying "unknown
            // provider" would leave the researcher guessing which.
            EngineError::UnknownProvider(provider) if kalamu_catalog::is_own_id(&provider) => {
                Self::with(id::SERVER_REMOVED, [])
            }
            // Refused for want of consent: the provider's id, which the interface asks about.
            EngineError::Consent { provider, .. } => Self::new(id::CONSENT, provider),
            // Pages chosen that cannot be read: the sentence names the file and the pages.
            EngineError::ChosenPages {
                ref file,
                ref pages,
            } => Self::with(
                e.code(),
                [("file", file.clone()), ("pages", pages.written().into())],
            ),
            EngineError::ReadWhole(ref file) => Self::with(e.code(), [("file", file.clone())]),
            // A subtitle file that is not imported: the sentence names it, and the first subtitle
            // at fault with its line.
            EngineError::Captions {
                ref file,
                ref refused,
            } => {
                let at = refused.at().into_iter().flat_map(|(subtitle, line)| {
                    [
                        ("subtitle", subtitle.to_string()),
                        ("line", line.to_string()),
                    ]
                });
                Self::with(e.code(), at.chain([("file", file.clone())]))
            }
            EngineError::OcrXml {
                ref file,
                ref refused,
            } => {
                let mut err = Self::with(
                    e.code(),
                    [("file", file.clone()), ("line", refused.line.to_string())]
                        .into_iter()
                        .chain(refused.element.clone().map(|el| ("element", el))),
                );
                err.detail = Some(refused.message.clone());
                err
            }
            EngineError::Imported(ref name)
            | EngineError::NotImported(ref name)
            | EngineError::NotImportedOcr(ref name)
            | EngineError::NoRecording(ref name)
            | EngineError::NotARecording(ref name)
            | EngineError::NotAScan(ref name) => Self::with(e.code(), [("name", name.clone())]),
            // A project kept on this computer: the interface words it, naming both.
            EngineError::KeptHere {
                project,
                provider,
                document,
            } => Self::kept_here(project, provider, document),
            e => Self::new(e.code(), e),
        }
    }
}

/// A workflow refused: the sentence and the step say it all, so no English detail repeats them.
impl From<WorkflowError> for AppError {
    fn from(e: WorkflowError) -> Self {
        Self {
            id: e.code().to_string(),
            detail: None,
            step: e.step(),
            params: None,
        }
    }
}

/// A library's address or page that could not be read: the sentence says why, the detail only
/// the technical part, such as the server's status (`HTTP 403`), never the sentence again.
impl From<kalamu_iiif::IiifError> for AppError {
    fn from(e: kalamu_iiif::IiifError) -> Self {
        Self {
            id: e.code().to_string(),
            detail: e.detail(),
            step: None,
            params: None,
        }
    }
}

/// A file that could not be read as a bibliography: the sentence says why, the detail only
/// where the JSON broke.
impl From<kalamu_references::ReferenceError> for AppError {
    fn from(e: kalamu_references::ReferenceError) -> Self {
        Self {
            id: e.code().to_string(),
            detail: e.detail(),
            step: None,
            params: None,
        }
    }
}

/// An address the researcher typed for a server, refused: the sentence says why.
impl From<kalamu_core::address::AddressError> for AppError {
    fn from(e: kalamu_core::address::AddressError) -> Self {
        Self::with(e.code(), [])
    }
}

/// No server found at an address: the sentence names the host; only a failure the server
/// worded itself carries its words as the detail.
impl From<kalamu_providers::own::DiscoverError> for AppError {
    fn from(e: kalamu_providers::own::DiscoverError) -> Self {
        let mut error = Self::with(e.code(), e.host().map(|host| ("host", host.to_string())));
        if let kalamu_providers::own::DiscoverError::Other { message, .. } = e {
            error.detail = Some(message);
        }
        error
    }
}

/// A server not saved: the sentence names the server, the model or the name at fault.
impl From<kalamu_catalog::DraftError> for AppError {
    fn from(e: kalamu_catalog::DraftError) -> Self {
        Self::with(e.code(), e.params())
    }
}

/// Work refused before it wrote anything, for want of room: the sentence gives both sizes, in
/// the interface's own units.
impl From<kalamu_core::disk::TooLittleRoom> for AppError {
    fn from(e: kalamu_core::disk::TooLittleRoom) -> Self {
        Self::with(
            kalamu_core::disk::SHORT_CODE,
            [
                ("free", e.free.to_string()),
                ("needed", e.needed.to_string()),
            ],
        )
    }
}

impl From<ProviderError> for AppError {
    fn from(e: ProviderError) -> Self {
        Self::new(e.code(), e)
    }
}

/// A model download or removal refused: the sentence says why, the detail only what the
/// network or the disk said, never the English message again.
impl From<kalamu_offline::OfflineError> for AppError {
    fn from(e: kalamu_offline::OfflineError) -> Self {
        Self {
            id: e.code().to_string(),
            detail: e.detail(),
            step: None,
            params: None,
        }
    }
}

impl From<PromptError> for AppError {
    fn from(e: PromptError) -> Self {
        match e {
            PromptError::Workflow(e) => e.into(),
            // The interface asks whether to replace it, by the name it is saved under.
            PromptError::PipelineTaken(name) => Self::with(id::PIPELINE_TAKEN, [("name", name)]),
            e => Self::new(e.code(), e),
        }
    }
}

impl From<kalamu_core::ProjectError> for AppError {
    fn from(e: kalamu_core::ProjectError) -> Self {
        Self::new(e.code(), e)
    }
}

impl From<kalamu_core::ProjectFileError> for AppError {
    fn from(e: kalamu_core::ProjectFileError) -> Self {
        Self::new(e.code(), e)
    }
}

impl From<kalamu_core::DictionaryError> for AppError {
    fn from(e: kalamu_core::DictionaryError) -> Self {
        Self::new(e.code(), e)
    }
}

impl From<kalamu_search::SearchError> for AppError {
    fn from(e: kalamu_search::SearchError) -> Self {
        use kalamu_search::SearchError;
        let code = e.code();
        match e {
            SearchError::Date(date) => Self::with(code, [("date", date)]),
            SearchError::PassageShort { words, least } => Self::with(
                code,
                [("words", words.to_string()), ("least", least.to_string())],
            ),
            SearchError::Undecided | SearchError::NoText | SearchError::PassageGone => {
                Self::with(code, [])
            }
            e => Self::new(code, e),
        }
    }
}

impl From<kalamu_engine::MeaningError> for AppError {
    fn from(e: kalamu_engine::MeaningError) -> Self {
        match e {
            kalamu_engine::MeaningError::KeptHere {
                project,
                provider,
                document,
            } => Self::kept_here(project, provider, document),
            kalamu_engine::MeaningError::Consent { provider, .. } => {
                Self::new(id::CONSENT, provider)
            }
            e => Self::new(e.code(), e),
        }
    }
}

impl From<kalamu_catalog::CatalogError> for AppError {
    fn from(e: kalamu_catalog::CatalogError) -> Self {
        match e {
            kalamu_catalog::CatalogError::Refused(_) => Self::new(id::CATALOG_REFUSED, e),
            e => Self::new(id::CATALOG_INVALID, e),
        }
    }
}

/// Every id the app can send besides the engine's and providers' own; the front end has a test
/// that each has a sentence.
pub mod id {
    pub const KEYCHAIN: &str = "keys.keychain";
    /// No keychain to keep keys in: on Linux, no keyring open in the desktop's Secret Service.
    pub const NO_KEYCHAIN: &str = "keys.no_keychain";
    pub const KEY_FORMAT: &str = "keys.format";
    pub const SETTINGS: &str = "settings.write";
    pub const CATALOG_DOWNLOAD: &str = "catalog.download";
    /// A model list read but failing its checks of sense, or too large: set aside.
    pub const CATALOG_REFUSED: &str = "catalog.refused";
    pub const FILE: &str = "file.read";
    /// A result file that could not be opened: moved, deleted, or no app for it.
    pub const OPEN: &str = "file.open";
    /// A job's source file that is no longer where it was added, so its pages cannot be shown.
    pub const FILE_MISSING: &str = "file.missing";
    /// A job's source of a kind Kalamu does not read: never handed to the system to open.
    pub const OTHER_KIND: &str = "file.other_kind";
    pub const INTERNAL: &str = "app.internal";
    /// Work that would send a project kept on this computer elsewhere (#282).
    pub const KEPT_HERE: &str = "project.kept_here";
    /// A quick decision applied to a job none of whose files is a project's document.
    pub const DECISIONS_NO_PROJECT: &str = "decisions.no_project";
    /// A colleague's calibration sample CSV/TSV could not be parsed.
    pub const DECISIONS_SAMPLE_SHEET: &str = "decisions.sample_sheet";
    /// A reviewed selection approved that cannot go on now: its preview says what keeps it.
    pub const HANDOFF_BLOCKED: &str = "handoff.blocked";
    /// One approved whose documents kept are not all read, without agreeing to leave them.
    pub const HANDOFF_LEFT_BEHIND: &str = "handoff.left_behind";
    /// A YouTube video that is private, so no one outside its owner can read it.
    pub const SOURCE_PRIVATE: &str = "source.private";
    /// A YouTube video that was removed, or a link to none.
    pub const SOURCE_MISSING: &str = "source.not_found";
    /// Work sent to a cloud provider the researcher has not agreed to send their files to.
    pub const CONSENT: &str = "provider.consent";
    /// Work that waits until no job runs, such as clearing unused results.
    pub const JOBS_RUNNING: &str = "app.jobs_running";
    /// The list of the researcher's servers could not be written.
    pub const SERVERS_WRITE: &str = "server.write";
    /// *This server asks for a key* ticked, with no key typed and none saved; names `server`.
    pub const SERVER_KEY_MISSING: &str = "server.key_missing";
    /// Connecting or trying a model with *This server asks for a key* ticked and no key typed
    /// or saved for the address: refused before anything is sent.
    pub const SERVER_KEY_EMPTY: &str = "server.key_empty";
    /// A server's key is set in Settings › Ollama and other servers, with the server, not among the
    /// providers' keys.
    pub const SERVER_KEY_ELSEWHERE: &str = "server.key_elsewhere";
    /// A trial stopped by the researcher before it ended; names `model`.
    pub const TRIAL_STOPPED: &str = "server.trial_stopped";
    pub const SEARCH_STOPPED: &str = "server.search_stopped";
    /// A server changed (another address or way of speaking, a model in use unticked) or
    /// removed while a job or workflow run that sends to it runs; names `server`.
    pub const SERVER_IN_USE: &str = "server.in_use";
    /// A pipeline saved under the name of another; names it (`name`).
    pub const PIPELINE_TAKEN: &str = "prompt.pipeline_taken";
    /// Work that names a server removed in Settings › Ollama and other servers: a server added
    /// again is a new one, under a new id, which the work does not name.
    pub const SERVER_REMOVED: &str = "server.removed";
    /// A job, or a source within one, that is not in the database (also the engine's id).
    pub const JOB_NOT_FOUND: &str = "job.not_found";
    /// A source's page or piece that could not be read for the review (also the media's id).
    pub const MEDIA_READ: &str = "media.read";
    /// No key saved for a provider (also the engine's id).
    pub const MISSING_KEY: &str = "provider.missing_key";
    /// A library's volume of many pages, fetched only once the researcher confirms.
    pub const LIBRARY_CONFIRM_MANY: &str = "library.confirm_many";
    /// A model to download with Ollama that is not among those Kalamu suggests.
    pub const OLLAMA_PULL_NOT_SUGGESTED: &str = "ollama.pull_not_suggested";
    /// A model download with Ollama asked while another is under way.
    pub const OLLAMA_PULL_BUSY: &str = "ollama.pull_busy";
    /// A server on another computer (*This address leads to another computer*) whose Ollama
    /// could not look up ollama.com by name: on the server's side; names `model`, Ollama's own
    /// words the detail. On this computer, the providers' `ollama.pull_registry_lookup`.
    pub const OLLAMA_PULL_SERVER_REGISTRY_LOOKUP: &str = "ollama.pull_server_registry_lookup";
    /// Such a server's Ollama could not connect to ollama.com; names `model`. On this computer,
    /// `ollama.pull_registry_unreachable`.
    pub const OLLAMA_PULL_SERVER_REGISTRY_UNREACHABLE: &str =
        "ollama.pull_server_registry_unreachable";
    /// A model list that could not be read.
    pub const CATALOG_INVALID: &str = "catalog.invalid";
    /// A destination for the data folder that the check refuses (the interface checks first).
    pub const MOVE_REFUSED: &str = "storage.refused";
    /// A move asked while another's copy is under way.
    pub const MOVE_BUSY: &str = "storage.busy";
    /// The Mac App Store's build, whose data folder the sandbox keeps in its container.
    pub const MOVE_STORE_BUILD: &str = "storage.store_build";
    /// The command line cannot be made reachable, or unreachable, here: a store's build, a name
    /// taken by another program, a system where the package decides.
    pub const COMMAND_LINE_UNAVAILABLE: &str = "command_line.unavailable";
    /// The system refused to change the `PATH` or the link; the detail is its own words.
    pub const COMMAND_LINE_REFUSED: &str = "command_line.refused";
}

pub type CmdResult<T> = Result<T, AppError>;

/// A file the researcher asked to write that could not be: a full disk told by the error's
/// kind, in the one message every full disk gets (#288); anything else as a file's failure.
pub fn file_error(e: std::io::Error) -> AppError {
    if kalamu_core::disk::is_full(&e) {
        return AppError::new(kalamu_core::disk::FULL_CODE, e);
    }
    AppError::new(id::FILE, e)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_workflow_names_its_step_once() {
        let refused: AppError = PromptError::Workflow(WorkflowError::NoLanguage { step: 2 }).into();
        assert_eq!(
            refused,
            AppError {
                id: "job.no_language".into(),
                detail: None,
                step: Some(2),
                params: None,
            }
        );
    }

    /// A second model download refused says so in the interface's words, without the English
    /// message in brackets after them (#388); a network failure keeps what the network said.
    #[test]
    fn a_model_download_refused_carries_no_english_sentence() {
        use kalamu_offline::OfflineError;

        let busy: AppError = OfflineError::Busy.into();
        assert_eq!(busy.id, "offline.busy");
        assert_eq!(busy.detail, None);
        let failed: AppError = OfflineError::Download("HTTP 503".into()).into();
        assert_eq!(failed.detail.as_deref(), Some("HTTP 503"));
    }

    /// A server's failures reach the interface as ids with their values, never as English.
    #[test]
    fn a_server_s_failures_carry_their_values_not_sentences() {
        use kalamu_providers::own::DiscoverError;

        let nothing: AppError = DiscoverError::NothingAnswers {
            host: "192.168.1.20:11434".into(),
        }
        .into();
        assert_eq!(nothing.id, "server.nothing_answers");
        assert_eq!(nothing.detail, None);
        assert_eq!(
            nothing.params,
            Some(BTreeMap::from([(
                "host".to_string(),
                "192.168.1.20:11434".to_string()
            )]))
        );
        let other: AppError = DiscoverError::Other {
            host: "h".into(),
            message: "TLS handshake failed".into(),
        }
        .into();
        assert_eq!(other.detail.as_deref(), Some("TLS handshake failed"));

        let address: AppError = kalamu_core::address::AddressError::Scheme.into();
        assert_eq!(address.id, "server.address_scheme");
        assert_eq!(address.params, None);
        let json = serde_json::to_value(&address).unwrap_or_default();
        assert_eq!(json, serde_json::json!({ "id": "server.address_scheme" }));

        let untried: AppError = kalamu_catalog::DraftError::NotTried {
            model: "gemma3:12b".into(),
        }
        .into();
        assert_eq!(untried.id, "server.not_tried");
        assert_eq!(
            untried.params,
            Some(BTreeMap::from([(
                "model".to_string(),
                "gemma3:12b".to_string()
            )]))
        );
    }

    #[test]
    fn a_removed_server_is_said_as_removed_and_any_other_provider_as_unknown() {
        let removed: AppError = EngineError::UnknownProvider("own-0000abcd".into()).into();
        assert_eq!(removed, AppError::with(id::SERVER_REMOVED, []));
        let unknown: AppError = EngineError::UnknownProvider("acme".into()).into();
        assert_eq!(unknown.id, "provider.unknown");
    }

    #[test]
    fn a_step_that_cannot_run_keeps_its_detail() {
        let refused: AppError = EngineError::Step {
            step: 3,
            source: Box::new(EngineError::MissingKey("gemini".into())),
        }
        .into();
        assert_eq!(refused.id, "provider.missing_key");
        assert_eq!(refused.step, Some(3));
        assert_eq!(
            refused.detail.as_deref(),
            Some("No API key saved for gemini")
        );
    }
}
