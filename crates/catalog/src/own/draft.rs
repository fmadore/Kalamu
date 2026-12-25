//! What Settings (*Ollama and other servers*) sends and receives while a server is added or
//! changed: the server found at an address, a model's trial, and the draft saved. A draft is
//! applied to the list by [`OwnServers::apply`], which takes each model's abilities from its trial
//! (one made in this session, at this address, or the one stored for it), never from the draft: the
//! researcher cannot tick an ability.

use std::collections::BTreeMap;

use kalamu_core::address::{checked_address, host_of, on_this_computer, server_on_this_computer};
use kalamu_core::{Dialect, ProviderId};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::problems::ServerProblem;
use super::{OwnModel, OwnServer, OwnServers};

/// A server found at an address, as Settings shows it before anything is saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FoundServer {
    pub dialect: Dialect,
    /// The address to keep, which the draft saved carries: as typed and checked, or with `/v1`
    /// where an OpenAI-style server answered only there.
    pub address: String,
    /// Ollama's version; none for an OpenAI-style server.
    pub version: Option<String>,
    /// The address's host, in lower case, as consent names it.
    pub host: String,
    /// The server is on this computer: its address is, and the researcher has not said it leads
    /// to another computer (`kalamu_core::address::server_on_this_computer`). Nothing leaves
    /// it, no consent is asked.
    pub this_computer: bool,
    /// The address alone is this computer (`localhost`, `127.0.0.1`, `::1`): the connection is
    /// made here, so nothing travels the network unencrypted, and *This address leads to
    /// another computer* means something.
    #[serde(default)]
    pub address_here: bool,
    /// *This address leads to another computer*, as it was asked with.
    #[serde(default)]
    pub another_computer: bool,
    pub models: Vec<FoundServerModel>,
}

/// A model of a server found, with what the server says of it (`None` where it does not say)
/// and the limits Kalamu fills.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FoundServerModel {
    /// The server's own name for the model (`gemma3:12b`).
    pub id: String,
    /// Reads pictures, as the server says; its trial decides in the end.
    pub vision: Option<bool>,
    pub audio: Option<bool>,
    /// The context the model was trained for, or the one the server gives it, in tokens.
    pub trained_context: Option<u32>,
    /// Where it runs when not on this server (a model Ollama runs at ollama.com): shown, and
    /// never ticked.
    pub elsewhere: Option<String>,
    #[ts(type = "number | null")]
    pub size_bytes: Option<u64>,
    /// The digest the server gives for the model, passed back with its trial.
    pub digest: Option<String>,
    /// The `think` its requests would carry, from what the server says of its thinking
    /// ([`OwnModel::think`]), passed back with its trial.
    pub think: Option<bool>,
    /// The values of `think` the server lists for it ([`OwnModel::think_values`]), passed back
    /// with its trial.
    #[serde(default)]
    pub think_values: Vec<String>,
    /// Its size in parameters, as the server writes it (`3.9B`, `268.10M`).
    pub parameter_size: Option<String>,
    /// How its weights are stored, as the server writes it (`Q4_K_M`, `BF16`).
    pub quantisation: Option<String>,
    /// What it is when it cannot write an answer, as the server says: shown apart, never
    /// ticked. None for a model that may be tried, an embedding model included.
    pub apart: Option<Apart>,
    /// The server says it turns texts into vectors (Ollama's `embedding`): tried, and offered,
    /// for the search by meaning (#373).
    #[serde(default)]
    pub embeds: bool,
    /// The length of its vectors, as the server says (`*.embedding_length`), passed back with
    /// its trial, which must return a vector of that length.
    #[serde(default)]
    pub vector_length: Option<u32>,
    /// *Reads up to*, as Kalamu fills it, or as the researcher set it for a model already added.
    pub context: u32,
    /// *Longest answer*, likewise.
    pub max_output: u32,
    /// *Largest side of a picture*, likewise.
    pub image_max_side: u32,
    /// Already one of the server's models (the server edited, or a saved one at this address).
    pub added: bool,
    /// Whether the server says the model is currently loaded in memory (`None` where the server
    /// does not say).
    #[serde(default)]
    pub loaded: Option<bool>,
    /// The server says it is a decision model (Ollama's `decision`, llama.cpp's `decisions`):
    /// it is given a quick decision's trial too, which alone decides whether it is offered for
    /// one.
    #[serde(default)]
    pub decides: bool,
}

/// A model its server says writes no answer, so neither reads a page nor fills a form: shown
/// apart in Settings with what it is, and never tried.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Apart {
    /// It turns texts into vectors and nothing else. On Ollama, such a model is tried for the
    /// search by meaning instead ([`FoundServerModel::embeds`]); on OpenAI-style servers without
    /// an embedder yet, it stays apart.
    Embeddings,
    /// It hears recordings and writes no answer (`audio` without `completion`).
    Speech,
    /// Neither, and still no `completion`.
    Other,
}

impl Apart {
    /// What a model is, from what its server says it can do: none for one that writes answers
    /// or whose server does not say (`completion` unknown), which its trial decides, and none
    /// for an embedding model on Ollama, which is tried for the search by meaning.
    pub fn of(
        dialect: Dialect,
        completion: Option<bool>,
        embedding: Option<bool>,
        audio: Option<bool>,
        decides: bool,
    ) -> Option<Self> {
        // A decision model writes no answer, and is tried for quick decisions.
        if completion != Some(false) || decides {
            return None;
        }
        if embedding == Some(true) {
            // Embedding models are tried for the search by meaning on Ollama alone (#373);
            // OpenAI-style servers have no embedder yet, so theirs are shown apart.
            return (dialect != Dialect::Ollama).then_some(Self::Embeddings);
        }
        if audio == Some(true) {
            // Speech models are tried on `/audio/transcriptions` on OpenAI-style servers
            // (#283 / #466); Ollama has no transcription endpoint, so its speech models stay apart.
            return (dialect != Dialect::OpenAi).then_some(Self::Speech);
        }
        Some(Self::Other)
    }
}

impl FoundServer {
    /// A server found at `address`, with where the address leads.
    pub fn new(
        dialect: Dialect,
        address: String,
        version: Option<String>,
        models: Vec<FoundServerModel>,
    ) -> Self {
        Self {
            dialect,
            host: host_of(&address),
            this_computer: on_this_computer(&address),
            address_here: on_this_computer(&address),
            another_computer: false,
            address,
            version,
            models,
        }
    }

    /// The server as the researcher says where its address leads: on another computer
    /// (`another_computer`), it is not on this computer whatever its address.
    #[must_use]
    pub fn leading_to(mut self, another_computer: bool) -> Self {
        self.another_computer = another_computer;
        self.this_computer = server_on_this_computer(&self.address, another_computer);
        self
    }
}

/// The server a model is tried on, as the draft stands: it need not be saved yet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrialServer {
    /// The server edited, if it is saved: its key is used when none is typed.
    #[serde(default)]
    pub id: Option<ProviderId>,
    pub name: String,
    /// [`FoundServer::address`].
    pub address: String,
    pub dialect: Dialect,
    /// *This server asks for a key*.
    #[serde(default)]
    pub asks_key: bool,
}

/// The model tried, as found and as the draft sets it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrialModel {
    pub id: String,
    /// [`FoundServerModel::vision`]: where the server says no, the picture is not sent; where
    /// it says yes, a model that does not answer the text question is still shown the picture.
    #[serde(default)]
    pub vision: Option<bool>,
    /// [`FoundServerModel::audio`]: where an OpenAI-style server declares a speech model, it is
    /// tried directly on `/audio/transcriptions`.
    #[serde(default)]
    #[ts(optional)]
    pub audio: Option<bool>,
    /// [`FoundServerModel::digest`], kept with the trial.
    #[serde(default)]
    pub digest: Option<String>,
    /// [`FoundServerModel::think`]: sent with the trial's requests, and kept with the trial.
    #[serde(default)]
    pub think: Option<bool>,
    /// [`FoundServerModel::embeds`]: tried for the search by meaning.
    #[serde(default)]
    pub embeds: bool,
    /// [`FoundServerModel::vector_length`].
    #[serde(default)]
    pub vector_length: Option<u32>,
    /// [`FoundServerModel::context`]: used to cap an embedding trial's `num_ctx` to the model's
    /// own context window so smaller models are not sent a larger context than they support.
    #[serde(default)]
    #[ts(optional)]
    pub context: Option<u32>,
    /// [`FoundServerModel::think_values`], kept with the trial: the model's reasoning levels.
    #[serde(default)]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub think_values: Vec<String>,
    /// [`FoundServerModel::decides`]: tried for quick decisions too.
    #[serde(default)]
    #[ts(optional, as = "Option<bool>")]
    pub decides: bool,
}

/// What a model did in its trial, for Settings: *Reads pages*, *Says where its text sits* and
/// *Fills an analysis's form*.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelTrial {
    pub reads_pages: bool,
    /// The trial's page came back in blocks, each where it stands: its pages are read so, and
    /// can be written as ALTO, PAGE XML and a searchable PDF. None when it was not shown the
    /// page, as a model that fills a form is not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub places_text: Option<bool>,
    pub fills_forms: bool,
    /// Answered `/audio/transcriptions`: offered for audio transcription (#283 / #466).
    #[serde(default)]
    pub transcribes_audio: bool,
    /// The length of the vector it gave, an embedding model's: offered for the search by
    /// meaning (#373).
    #[serde(default)]
    pub embeds: Option<u32>,
    /// It answered a quick decision's trial as known: offered for quick decisions on texts.
    #[serde(default)]
    pub decides: bool,
    /// …and on pictures and PDF pages too.
    #[serde(default)]
    pub decides_pictures: bool,
    /// When it did not answer at all: the failure's id (`provider.invalid_request`,
    /// `provider.transient`…, as for every provider)…
    pub failure: Option<String>,
    /// …and the server's own words, shortened.
    pub words: Option<String>,
    /// The day of the trial, `YYYY-MM-DD`.
    pub tried_at: String,
    /// Why it was not found to do what was asked, or did it only in part, for the screen:
    /// a model a trial leaves out is said why (#372).
    #[serde(default)]
    #[ts(optional, as = "Option<Vec<TrialReason>>")]
    pub reasons: Vec<TrialReason>,
    /// How the model runs on the server once the trial loaded it, where the server says
    /// (Ollama's `/api/ps`, #375): Settings says when it is not wholly in graphics memory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub load: Option<kalamu_core::ModelLoad>,
}

/// One reason of [`ModelTrial::reasons`]: a code the interface words (`no_pictures`,
/// `picture_misread`, `picture_failed`, `form_wrong`, `form_failed`, `text_failed`) and the
/// model's or the server's own words, shortened, where there are some.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TrialReason {
    pub code: String,
    pub words: Option<String>,
}

/// A trial as the list keeps it until the draft is saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnTrial {
    pub reads_pages: bool,
    /// [`ModelTrial::places_text`].
    pub places_text: bool,
    pub fills_forms: bool,
    /// [`ModelTrial::transcribes_audio`].
    pub transcribes_audio: bool,
    /// [`ModelTrial::embeds`].
    pub embeds: Option<u32>,
    /// [`ModelTrial::decides`] and [`ModelTrial::decides_pictures`].
    pub decides: bool,
    pub decides_pictures: bool,
    pub digest: Option<String>,
    /// The `think` the trial was sent, which the model's requests then carry.
    pub think: Option<bool>,
    /// The values of `think` the server listed, from which the model's reasoning levels are
    /// written; none for a stored trial made before they were kept.
    pub think_values: Option<Vec<String>>,
    pub tried_at: String,
}

/// The trials made in this session, by the address tried and the model's name. Only these, and
/// the trials a saved server's models already hold, give a model its abilities.
#[derive(Debug, Clone, Default)]
pub struct Trials {
    made: BTreeMap<(String, String), OwnTrial>,
}

impl Trials {
    /// Keeps a trial of `model` at `address`, replacing an earlier one. An address
    /// `checked_address` refuses keeps nothing.
    pub fn record(&mut self, address: &str, model: &str, trial: OwnTrial) {
        if let Ok(address) = checked_address(address) {
            self.made.insert((address, model.trim().to_string()), trial);
        }
    }

    pub fn get(&self, address: &str, model: &str) -> Option<&OwnTrial> {
        let address = checked_address(address).ok()?;
        self.made.get(&(address, model.trim().to_string()))
    }
}

/// A server as Settings saves it: new when `id` is none, else the server of that id changed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServerDraft {
    #[serde(default)]
    pub id: Option<ProviderId>,
    pub name: String,
    /// [`FoundServer::address`].
    pub address: String,
    pub dialect: Dialect,
    /// *This server asks for a key*: off, any key saved for it is removed.
    #[serde(default)]
    pub asks_key: bool,
    /// *Requests at the same time*.
    pub at_once: u32,
    /// The models ticked, each tried.
    pub models: Vec<ModelDraft>,
    /// *This address leads to another computer* ([`OwnServer::another_computer`]).
    #[serde(default)]
    pub another_computer: bool,
    /// *The server's memory*, in GB, for a server on another computer; dropped when the box is
    /// not ticked ([`OwnServer::memory_gb`]).
    #[serde(default)]
    #[ts(optional)]
    pub memory_gb: Option<u32>,
}

/// A model as Settings saves it: what the researcher sets under *More choices*. What it does
/// comes from its trial.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ModelDraft {
    pub id: String,
    pub context: u32,
    pub max_output: u32,
    #[serde(default)]
    pub input_per_mtok: Option<f64>,
    #[serde(default)]
    pub output_per_mtok: Option<f64>,
    /// *Largest side of a picture*; none, [`super::DEFAULT_IMAGE_SIDE`].
    #[serde(default)]
    pub image_max_side: Option<u32>,
}

/// Why a draft was not saved, each with a stable id and the values it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DraftError {
    /// The server changed is no longer in the list.
    NotFound { id: String },
    /// A model without a trial at this address.
    NotTried { model: String },
    /// A model whose trial showed it neither reads pages, fills a form, transcribes, embeds nor
    /// decides: it is not listed.
    DidNothing { model: String },
    /// The list, with the draft in it, would have this problem.
    Problem(ServerProblem),
}

impl DraftError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotFound { .. } => "server.not_found",
            Self::NotTried { .. } => "server.not_tried",
            Self::DidNothing { .. } => "server.did_nothing",
            Self::Problem(problem) => problem.code(),
        }
    }

    pub fn params(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::NotFound { id } => vec![("id", id.clone())],
            Self::NotTried { model } | Self::DidNothing { model } => {
                vec![("model", model.clone())]
            }
            Self::Problem(problem) => problem.params(),
        }
    }
}

impl std::fmt::Display for DraftError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound { id } => write!(f, "the server {id} is no longer in the list"),
            Self::NotTried { model } => write!(f, "“{model}” has not been tried at this address"),
            Self::DidNothing { model } => write!(
                f,
                "“{model}” neither read the picture, filled the form, transcribed audio, \
                 embedded a text nor answered a quick decision in its trial"
            ),
            Self::Problem(problem) => problem.fmt(f),
        }
    }
}

impl std::error::Error for DraftError {}

/// A draft applied: the server as saved, and as it stood before (none for a new server).
#[derive(Debug, Clone, PartialEq)]
pub struct Saved {
    pub server: OwnServer,
    pub previous: Option<OwnServer>,
}

impl Saved {
    /// The server existed at another address: its saved key stays behind, and consent to send
    /// to it is asked again.
    pub fn address_changed(&self) -> bool {
        self.previous
            .as_ref()
            .is_some_and(|p| p.address != self.server.address)
    }

    /// Where the server leads changed: another address, or *This address leads to another
    /// computer* ticked or unticked. Every consent given to it is withdrawn and asked again
    /// ([decision](../../../../docs/decisions/2026-12-16-a-server-reached-through-a-tunnel.md)).
    /// Its memory alone changes nothing of where its files go.
    pub fn consent_lapses(&self) -> bool {
        self.address_changed()
            || self
                .previous
                .as_ref()
                .is_some_and(|p| p.another_computer != self.server.another_computer)
    }

    /// Whether saving would change what running work sends to, given the models of this server
    /// it uses (`in_use`, from the engine): another address or way of speaking, the box *This
    /// address leads to another computer* changed (what a project kept on this computer may
    /// send), or a model in use no longer listed. A rename, new limits or prices, or a model added change nothing a
    /// job relies on. A new server is used by nothing.
    pub fn changes_under(&self, in_use: &[String]) -> bool {
        let Some(previous) = &self.previous else {
            return false;
        };
        !in_use.is_empty()
            && (previous.address != self.server.address
                || previous.another_computer != self.server.another_computer
                || previous.dialect != self.server.dialect
                || in_use
                    .iter()
                    .any(|m| !self.server.models.iter().any(|o| &o.id == m)))
    }
}

impl OwnModel {
    /// A model as its trial left it on `today` (`YYYY-MM-DD`), with the limits it is run with
    /// and no price.
    pub fn tried(
        id: &str,
        reads_pages: bool,
        fills_forms: bool,
        context: u32,
        max_output: u32,
        digest: Option<String>,
        today: &str,
    ) -> Self {
        Self {
            id: id.trim().to_string(),
            reads_pages,
            places_text: false,
            fills_forms,
            transcribes_audio: false,
            context,
            max_output,
            input_per_mtok: None,
            output_per_mtok: None,
            tried_at: Some(today.to_string()),
            digest,
            think: None,
            think_values: None,
            image_max_side: super::DEFAULT_IMAGE_SIDE,
            embeds: None,
            decides: false,
            decides_pictures: false,
        }
    }

    fn trial(&self) -> Option<OwnTrial> {
        Some(OwnTrial {
            reads_pages: self.reads_pages,
            places_text: self.places_text,
            fills_forms: self.fills_forms,
            transcribes_audio: self.transcribes_audio,
            embeds: self.embeds,
            decides: self.decides,
            decides_pictures: self.decides_pictures,
            digest: self.digest.clone(),
            think: self.think,
            think_values: self.think_values.clone(),
            tried_at: self.tried_at.clone()?,
        })
    }
}

impl OwnServers {
    /// `found`, with each model already added marked and shown with the limits the researcher
    /// set: the models of the server `editing`, else of a saved server at the same address.
    pub fn found(&self, editing: Option<&ProviderId>, mut found: FoundServer) -> FoundServer {
        let server = match editing {
            Some(id) => self.server(id),
            None => self.servers.iter().find(|s| s.address == found.address),
        };
        let Some(server) = server else {
            return found;
        };
        for model in &mut found.models {
            if let Some(added) = server.models.iter().find(|m| m.id == model.id) {
                model.added = true;
                model.context = added.context;
                model.max_output = added.max_output;
                model.image_max_side = added.image_max_side;
            }
        }
        found
    }

    /// Saves `draft`: a new server under a new id, or the server of its id changed. Each model
    /// takes what it does from a trial at the draft's address, made in this session
    /// (`trials`) or, for a model the server already had at the same address and in the same
    /// way of speaking, the one stored; the key is saved as `asks_key` says, the shell keeping
    /// the keychain in step. Refused whole, the list unchanged, for the first problem found.
    pub fn apply(&mut self, draft: ServerDraft, trials: &Trials) -> Result<Saved, DraftError> {
        let label = || {
            let name = draft.name.trim();
            match (&draft.id, name.is_empty()) {
                (Some(id), true) => id.to_string(),
                _ => name.to_string(),
            }
        };
        let address = checked_address(&draft.address).map_err(|reason| {
            DraftError::Problem(ServerProblem::Address {
                server: label(),
                reason,
            })
        })?;
        let previous = match &draft.id {
            Some(id) => Some(
                self.server(id)
                    .cloned()
                    .ok_or_else(|| DraftError::NotFound { id: id.to_string() })?,
            ),
            None => None,
        };
        let same_place = previous
            .as_ref()
            .is_some_and(|p| p.address == address && p.dialect == draft.dialect);
        let mut models = Vec::new();
        for model in &draft.models {
            let id = model.id.trim();
            let stored = previous
                .as_ref()
                .filter(|_| same_place)
                .and_then(|p| p.models.iter().find(|m| m.id == id))
                .and_then(OwnModel::trial);
            let trial = trials.get(&address, id).cloned().or(stored);
            let Some(trial) = trial else {
                return Err(DraftError::NotTried {
                    model: id.to_string(),
                });
            };
            if !trial.reads_pages
                && !trial.fills_forms
                && !trial.transcribes_audio
                && trial.embeds.is_none()
                && !trial.decides
            {
                return Err(DraftError::DidNothing {
                    model: id.to_string(),
                });
            }
            // A model ticked twice is left to the list's checks, which name it.
            models.push(OwnModel {
                places_text: trial.places_text,
                transcribes_audio: trial.transcribes_audio,
                input_per_mtok: model.input_per_mtok,
                output_per_mtok: model.output_per_mtok,
                think: trial.think,
                think_values: trial.think_values,
                image_max_side: model.image_max_side.unwrap_or(super::DEFAULT_IMAGE_SIDE),
                embeds: trial.embeds,
                decides: trial.decides,
                decides_pictures: trial.decides && trial.decides_pictures,
                ..OwnModel::tried(
                    id,
                    trial.reads_pages,
                    trial.fills_forms,
                    model.context,
                    model.max_output,
                    trial.digest,
                    &trial.tried_at,
                )
            });
        }
        let server = OwnServer {
            id: previous
                .as_ref()
                .map_or_else(|| self.new_id(), |p| p.id.clone()),
            name: draft.name.trim().to_string(),
            address,
            dialect: draft.dialect,
            key: draft.asks_key,
            at_once: draft.at_once,
            models,
            another_computer: draft.another_computer,
            // Meaningful only for a server on another computer: cleared with the box.
            memory_gb: draft.memory_gb.filter(|_| draft.another_computer),
        };
        let mut next = self.clone();
        match next.servers.iter_mut().find(|s| s.id == server.id) {
            Some(slot) => *slot = server.clone(),
            None => next.servers.push(server.clone()),
        }
        if let Some(problem) = next.problems().into_iter().next() {
            return Err(DraftError::Problem(problem));
        }
        *self = next;
        Ok(Saved { server, previous })
    }

    /// Removes the server of `id`, and gives it back; its jobs and results stay.
    pub fn remove(&mut self, id: &ProviderId) -> Option<OwnServer> {
        let at = self.servers.iter().position(|s| &s.id == id)?;
        Some(self.servers.remove(at))
    }
}

#[cfg(test)]
#[path = "draft_tests.rs"]
mod tests;
