//! Servers of the researcher's own: the entries the researcher added in Settings (*Other
//! servers*), kept by the shell in `servers.json` beside the cached model list and never
//! refreshed, and [`Catalog::with_servers`], which adds them to a catalogue as providers and
//! models ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
//!
//! A model is offered only for what it did in its trial: its entry is written from
//! [`OwnModel::reads_pages`], [`OwnModel::places_text`] and [`OwnModel::fills_forms`], so New
//! job, workflows and every dialog obey it through the rules the bundled models already obey (`does`, `inputs`). The
//! researcher's entries are checked by [`OwnServers::problems`], never by the checks a
//! downloaded list goes through, and a downloaded list may never name a server of one's own.

mod draft;
mod embedding;
mod found;
pub(crate) mod here;
mod problems;
pub(crate) mod suggested;
mod thinking;

use std::collections::{BTreeMap, BTreeSet};

use kalamu_core::{ProviderId, Task};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::{
    Catalog, LanguageHints, LanguageSupport, Limits, ModelInfo, ModelStatus, Pricing, ProviderInfo,
    Tier,
};

pub use draft::{
    Apart, DraftError, FoundServer, FoundServerModel, ModelDraft, ModelTrial, OwnTrial, Saved,
    ServerDraft, TrialModel, TrialReason, TrialServer, Trials,
};
pub use problems::ServerProblem;

/// What every server's provider id starts with: `own-` and eight hexadecimal digits.
pub const ID_PREFIX: &str = "own-";

/// Where the key a request to a server carries comes from ([`OwnServers::key_from`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyFrom {
    /// *This server asks for a key* is off: no key is sent.
    NotAsked,
    /// The key typed in the form, trimmed.
    Typed(String),
    /// The key saved in the system's keychain for this server, at this very address.
    Saved(ProviderId),
    /// The server asks for a key, and none is typed or saved for this address: refused before
    /// anything is sent.
    Missing,
}

/// The most requests a server is sent at the same time.
pub const MOST_AT_ONCE: u32 = 8;

/// The longest side, in pixels, of a picture sent to a server's model unless the researcher
/// sets another under *More choices*, and what an entry saved before the setting existed takes:
/// enough for a page's print and handwriting, far less than a page drawn at 300 dpi
/// ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
pub const DEFAULT_IMAGE_SIDE: u32 = 2_048;
/// The bounds of that setting: smaller, a page's writing is lost; larger, no page Kalamu
/// prepares is made smaller (a photograph is kept up to 7,680 pixels).
pub const IMAGE_SIDES: std::ops::RangeInclusive<u32> = 512..=7_680;

/// The bounds of a server's memory, in GB, as the researcher may give it for a server on
/// another computer ([`OwnServer::memory_gb`]): a figure outside them is a typing slip, not a
/// computer's memory.
pub const SERVER_MEMORY_GB: std::ops::RangeInclusive<u32> = 1..=4_096;

/// The mime types a model that reads pages is sent: a page drawn as a picture, as the engine
/// and media make them for every model that reads images.
const PICTURES: [&str; 2] = ["image/png", "image/jpeg"];

/// Audio mime types sent to an OpenAI-style server's `/audio/transcriptions` endpoint.
const AUDIO: [&str; 6] = [
    "audio/ogg",
    "audio/mpeg",
    "audio/wav",
    "audio/mp4",
    "audio/flac",
    "audio/webm",
];

/// How a server is spoken to, one type with the provider's (`"ollama"`, `"open_ai"`).
pub use kalamu_core::Dialect;

/// A server the researcher added: one provider, under an id made once and kept through a
/// rename or a changed address, so that results, the cache, consent and the key hang on it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnServer {
    /// `own-` and eight hexadecimal digits ([`OwnServers::new_id`]).
    pub id: ProviderId,
    /// The researcher's name for it, shown wherever a provider's name is.
    pub name: String,
    /// `http://` or `https://`, as `kalamu_core::address::checked_address` keeps it, with
    /// `/v1` where an OpenAI-style server answered only there (`http://localhost:11434`).
    pub address: String,
    pub dialect: Dialect,
    /// A key is saved for it in the system's keychain.
    #[serde(default)]
    pub key: bool,
    /// Requests sent at the same time, from 1 to [`MOST_AT_ONCE`].
    #[serde(default = "one")]
    pub at_once: u32,
    /// The models ticked and tried, in the order they were added.
    #[serde(default)]
    pub models: Vec<OwnModel>,
    /// *This address leads to another computer (for example an SSH tunnel)*: the researcher's
    /// word that an address on this computer (`localhost`, an SSH tunnel's end) leads to
    /// another one. Such a server is on the network for every rule that asks
    /// ([`Self::on_this_computer`]). False for an entry saved before it existed.
    #[serde(default)]
    pub another_computer: bool,
    /// The server's memory in GB, as the researcher typed it for a server on another computer,
    /// which Ollama's API does not report: the models Kalamu suggests are chosen for it. Kept
    /// only with [`Self::another_computer`] ([`Self::memory`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub memory_gb: Option<u32>,
}

fn one() -> u32 {
    1
}

/// `think` for an entry saved before the server's word on thinking was kept: `false`, as every
/// request carried until then, so nothing an existing entry sends changes.
#[allow(clippy::unnecessary_wraps)]
fn think_as_before() -> Option<bool> {
    Some(false)
}

fn default_image_side() -> u32 {
    DEFAULT_IMAGE_SIDE
}

/// A model of a server, as its trial left it and the researcher set it under *More choices*.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnModel {
    /// The server's own name for the model (`gemma3:12b`).
    pub id: String,
    /// Its trial's picture was read: offered for reading pages.
    #[serde(default)]
    pub reads_pages: bool,
    /// Its trial's page came back in blocks, each where it stands ([`kalamu_core::page_blocks`]):
    /// asked so for every page, and offered the formats that need places (ALTO, PAGE XML, a
    /// searchable PDF). Only a model that filled no form is shown that page. False for an entry
    /// tried before the page was part of the trial, until it is tried again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub places_text: bool,
    /// Its trial's form came back filled: offered for analyses, contents, corrections and
    /// translations.
    #[serde(default)]
    pub fills_forms: bool,
    /// Its trial's audio clip was transcribed (`/audio/transcriptions` on OpenAI-style servers):
    /// offered for audio transcription (#283 / #466).
    #[serde(default)]
    pub transcribes_audio: bool,
    /// *Reads up to*: the context it is run with, in tokens, the answer included.
    pub context: u32,
    /// *Longest answer*, in tokens.
    pub max_output: u32,
    /// *Price* per million tokens read and written; none, the default, reads as not priced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub input_per_mtok: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub output_per_mtok: Option<f64>,
    /// The day of its last trial, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub tried_at: Option<String>,
    /// The digest the server gave for the model at its trial (Ollama's), to tell a model
    /// updated under the same name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub digest: Option<String>,
    /// The `think` its requests carry, from what the server said at its trial: `false` for a
    /// model that thinks and takes `false`, none (written `null`) for one that does not think
    /// or cannot be told not to. An entry saved before the field reads as `false`, as it was
    /// sent.
    #[serde(default = "think_as_before")]
    pub think: Option<bool>,
    /// The values of `think` its server listed at its trial (`true`, `false`, `low`…), from
    /// which its reasoning levels are written; empty where the server listed none. Absent for
    /// an entry tried before they were kept, which has no levels and is sent its `think` until
    /// it is tried again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub think_values: Option<Vec<String>>,
    /// *Largest side of a picture*, in pixels: a page is made smaller to fit before it is sent.
    /// An entry saved before the setting takes [`DEFAULT_IMAGE_SIDE`].
    #[serde(default = "default_image_side")]
    pub image_max_side: u32,
    /// The length of the vector it gave in its trial, an embedding model's: offered for the
    /// search by meaning, at that length (#373). None for a model that does not embed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub embeds: Option<u32>,
    /// It answered its quick decision's trial as known (System One, on llama.cpp's server or
    /// Ollama): offered for quick decisions on texts. False for an entry tried before the trial
    /// existed, until it is tried again.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub decides: bool,
    /// …and it answered the trial's picture as known too: offered for pictures and PDF pages.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub decides_pictures: bool,
}

/// The most questions one System One request to a server's decision model is sent: Ollama's
/// documented limit, and Kalamu's for llama.cpp's server, which names none, so a question set
/// runs on both.
pub const DECISION_QUESTIONS: u32 = 64;

/// What `servers.json` holds.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnServers {
    #[serde(default)]
    pub servers: Vec<OwnServer>,
}

/// What a catalogue says of a provider that is a server of the researcher's own, for the
/// interface: where it is and how it is reached. Never in a list the app ships or downloads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OwnInfo {
    pub address: String,
    /// The address's host, in lower case (`localhost`, `192.168.1.20`).
    pub host: String,
    /// The server is on this computer ([`OwnServer::on_this_computer`]): nothing leaves it, no
    /// consent is asked.
    pub this_computer: bool,
    /// Its address is on this computer and the researcher said it leads to another computer
    /// (an SSH tunnel): the interface says "on another computer" rather than naming the host.
    #[serde(default)]
    pub another_computer: bool,
    /// A key is saved for it.
    pub key: bool,
    pub dialect: Dialect,
    /// It may be asked what it holds with nobody asking for it ([`OwnServer::asked_in_passing`]).
    #[serde(default)]
    pub asked_in_passing: bool,
}

/// Why the list of servers was not used. The whole file is refused; the shell decides what to
/// do with it.
#[derive(Debug, Error)]
pub enum OwnServersError {
    #[error("The list of your servers could not be read: {0}")]
    Invalid(String),
    #[error("The list of your servers was refused: {0}")]
    Refused(String),
}

/// Whether `id` has the form of a server's provider id: `own-` and eight lower-case
/// hexadecimal digits.
pub fn is_own_id(id: &str) -> bool {
    id.strip_prefix(ID_PREFIX).is_some_and(|hex| {
        hex.len() == 8
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

impl OwnServers {
    /// Reads `servers.json` and checks it ([`OwnServers::problems`]): refused whole when
    /// anything in it is wrong.
    pub fn from_json(json: &str) -> Result<Self, OwnServersError> {
        if json.len() > crate::MAX_BYTES {
            return Err(OwnServersError::Refused(format!(
                "the file is larger than {} bytes",
                crate::MAX_BYTES
            )));
        }
        let servers: Self =
            serde_json::from_str(json).map_err(|e| OwnServersError::Invalid(e.to_string()))?;
        let problems = servers.problems();
        if problems.is_empty() {
            Ok(servers)
        } else {
            let words: Vec<String> = problems.iter().map(ToString::to_string).collect();
            Err(OwnServersError::Refused(words.join("; ")))
        }
    }

    /// The file written back, indented for a person who opens it.
    pub fn to_json(&self) -> Result<String, OwnServersError> {
        serde_json::to_string_pretty(self).map_err(|e| OwnServersError::Invalid(e.to_string()))
    }

    pub fn server(&self, id: &ProviderId) -> Option<&OwnServer> {
        self.servers.iter().find(|s| &s.id == id)
    }

    /// Whether the key saved for the server `id` may go to `address`: the server saved with a
    /// key, at that very address. A key is given for one address: a server whose address is
    /// changed is sent no key until one is typed for the new address. Both addresses are
    /// compared as [`kalamu_core::address::checked_address`] writes them.
    pub fn saved_key_goes_to(&self, id: &ProviderId, address: &str) -> bool {
        let checked = |a: &str| kalamu_core::address::checked_address(a).ok();
        self.server(id).is_some_and(|s| {
            s.key && checked(&s.address).is_some_and(|saved| Some(saved) == checked(address))
        })
    }

    /// Where the key of a request to `address` comes from, as the form stands: none when
    /// *This server asks for a key* is off (`asks_key`); else the key `typed`, trimmed; else
    /// the key saved for the server `id` when it was saved for this very address
    /// ([`Self::saved_key_goes_to`]), so an empty field keeps the stored key; else missing,
    /// and nothing is sent until one is typed (#388).
    pub fn key_from(
        &self,
        asks_key: bool,
        typed: Option<&str>,
        id: Option<&ProviderId>,
        address: &str,
    ) -> KeyFrom {
        if !asks_key {
            return KeyFrom::NotAsked;
        }
        if let Some(typed) = typed.map(str::trim).filter(|k| !k.is_empty()) {
            return KeyFrom::Typed(typed.to_string());
        }
        match id.filter(|id| self.saved_key_goes_to(id, address)) {
            Some(id) => KeyFrom::Saved(id.clone()),
            None => KeyFrom::Missing,
        }
    }

    /// A new server's id: `own-` and eight random hexadecimal digits, none of those taken.
    pub fn new_id(&self) -> ProviderId {
        loop {
            let id = ProviderId::new(format!("{ID_PREFIX}{}", kalamu_core::ids::random_hex8()));
            if self.server(&id).is_none() {
                return id;
            }
        }
    }
}

impl OwnServer {
    /// Whether the server is on this computer: its address is, and the researcher has not said
    /// it leads to another computer (`kalamu_core::address::server_on_this_computer`, the one
    /// rule).
    pub fn on_this_computer(&self) -> bool {
        kalamu_core::address::server_on_this_computer(&self.address, self.another_computer)
    }

    /// Whether the server may be asked what it holds with nobody asking for it, as its list or a
    /// job's page opens, to say that a model changed since its trial: where the answer can tell (a
    /// digest was kept at a trial, as Ollama gives one) and asking wakes no server that is paid
    /// for while it is awake (`kalamu_core::address::on_this_network`).
    pub fn asked_in_passing(&self) -> bool {
        self.models.iter().any(|m| m.digest.is_some())
            && kalamu_core::address::on_this_network(&self.address)
    }

    /// The server's memory as typed, for a server on another computer only: none otherwise,
    /// whatever the file holds.
    pub fn memory(&self) -> Option<u32> {
        self.memory_gb.filter(|_| self.another_computer)
    }

    /// The server as a catalogue's provider: its name, no key page, and where it is.
    pub fn provider_info(&self) -> ProviderInfo {
        ProviderInfo {
            id: self.id.clone(),
            name: self.name.clone(),
            key_url: String::new(),
            key_prefix: None,
            local: false,
            translations: Default::default(),
            own: Some(OwnInfo {
                address: self.address.clone(),
                host: kalamu_core::address::host_of(&self.address),
                this_computer: self.on_this_computer(),
                another_computer: self.another_computer
                    && kalamu_core::address::on_this_computer(&self.address),
                key: self.key,
                dialect: self.dialect,
                asked_in_passing: self.asked_in_passing(),
            }),
        }
    }
}

impl OwnModel {
    /// It only transcribes recordings: it neither reads pages, fills forms, embeds nor decides,
    /// and writes no text-generation answer.
    pub fn audio_only(&self) -> bool {
        self.transcribes_audio
            && !self.reads_pages
            && !self.fills_forms
            && self.embeds.is_none()
            && !self.decides
    }

    /// It only answers quick decisions: it neither reads pages, fills forms, transcribes nor
    /// embeds, and writes no answer, so it has no *Longest answer*.
    pub fn decides_only(&self) -> bool {
        self.decides
            && !self.reads_pages
            && !self.fills_forms
            && !self.transcribes_audio
            && self.embeds.is_none()
    }

    /// Its prices as typed in Settings. A price typed is always used, so where one of the two is
    /// typed alone, the other counts as nothing.
    fn pricing(&self) -> Pricing {
        let typed = self.input_per_mtok.or(self.output_per_mtok).is_some();
        let price = |given: Option<f64>| given.or_else(|| typed.then_some(0.0));
        Pricing {
            input_per_mtok: price(self.input_per_mtok),
            output_per_mtok: price(self.output_per_mtok),
            ..Pricing::default()
        }
    }

    /// The model as a catalogue's model of `server`, offered for what it did in its trial:
    /// reading pages (a picture, one a call; in blocks, each with its place, where it placed
    /// the trial's), filling an analysis's form (text), transcribing
    /// recordings (`/audio/transcriptions`), or answering quick decisions (System One: texts,
    /// and pictures and PDF pages where it read the trial's picture, at most
    /// [`DECISION_QUESTIONS`] questions a request, no resolution to choose). `None` for a model
    /// that did none, or whose limits leave it nothing to read.
    pub fn model_info(&self, server: &ProviderId) -> Option<ModelInfo> {
        let reads = |texts: bool, pictures: bool| -> Vec<String> {
            let texts = texts.then_some("text/plain");
            let pictures = pictures.then_some(PICTURES).into_iter().flatten();
            texts
                .into_iter()
                .chain(pictures)
                .map(String::from)
                .collect()
        };
        // What it read in each task's own trial, never lent to another task: a model that
        // decides on pictures may have failed to read a page.
        let mut inputs_by_task = BTreeMap::new();
        if self.reads_pages {
            inputs_by_task.insert(Task::TextExtraction, reads(false, true));
        }
        if self.fills_forms {
            // Contents, corrections and translations are made of analyses, as for every model
            // (`Task::request_task`): a table of contents needs the pictures too.
            inputs_by_task.insert(Task::Analysis, reads(true, self.reads_pages));
        }
        if self.transcribes_audio {
            let recordings = AUDIO.iter().map(|m| m.to_string()).collect();
            inputs_by_task.insert(Task::AudioTranscription, recordings);
        }
        if self.decides {
            inputs_by_task.insert(Task::QuickDecision, reads(true, self.decides_pictures));
        }
        let tasks: Vec<Task> = [
            Task::TextExtraction,
            Task::Analysis,
            Task::AudioTranscription,
            Task::QuickDecision,
        ]
        .into_iter()
        .filter(|t| inputs_by_task.contains_key(t))
        .collect();
        // Everything it reads for one task or another, texts first.
        let inputs: Vec<String> = std::iter::once("text/plain")
            .chain(PICTURES)
            .chain(AUDIO)
            .filter(|mime| inputs_by_task.values().flatten().any(|i| i == mime))
            .map(String::from)
            .collect();
        // Said only where it differs: a model of one task, or that reads the same for each,
        // is written as every other model is.
        if inputs_by_task.values().all(|read| *read == inputs) {
            inputs_by_task.clear();
        }
        let audio_only = self.audio_only();
        let decides_only = self.decides_only();
        // A model that writes no answer reads its whole context; one that does, what its
        // longest answer leaves.
        let reads = if decides_only {
            Some(self.context).filter(|t| *t > 0)
        } else {
            self.context.checked_sub(self.max_output).filter(|t| *t > 0)
        };
        if tasks.is_empty()
            || (!audio_only && reads.is_none())
            || (!audio_only && !decides_only && self.max_output == 0)
        {
            return None;
        }
        let answers = !audio_only && !decides_only;
        // Read with the prompt it was trained with, never one of the researcher's: a model that
        // fills forms takes their prompts, and is asked for its pages as every other is.
        let page_blocks = self.reads_pages && self.places_text && !self.fills_forms;
        let thinks = if !answers {
            None
        } else {
            thinking::reasoning(self.think_values.as_deref(), self.think)
        };
        Some(ModelInfo {
            provider: server.clone(),
            id: self.id.clone(),
            name: self.id.clone(),
            // The interface words a server's models itself, from the provider's `own`.
            description: String::new(),
            summary: None,
            good_for: None,
            licence: None,
            tasks,
            only_for: Vec::new(),
            inputs,
            inputs_by_task,
            languages: LanguageSupport::Any("any".into()),
            status: ModelStatus::Stable,
            tier: Tier::Balanced,
            recommended_for: Vec::new(),
            provider_default_for: Vec::new(),
            accepts_prompt: answers && !page_blocks,
            speakers: false,
            timestamps: self.transcribes_audio,
            takes_language: !page_blocks,
            detects_language: true,
            language_hints: if self.transcribes_audio {
                LanguageHints::One
            } else {
                Default::default()
            },
            two_letter_codes: self.transcribes_audio,
            language_codes: Vec::new(),
            layout: page_blocks,
            page_blocks,
            vocabulary: self.transcribes_audio,
            translates: false,
            costly: false,
            refusal_fallback: false,
            disable_cache_writes: false,
            successor: None,
            retired: false,
            pricing: self.pricing(),
            limits: Limits {
                max_request_mb: None,
                max_pages: (!audio_only).then_some(1),
                max_audio_minutes: self.transcribes_audio.then_some(20),
                max_audio_minutes_without_speakers: None,
                max_output_tokens: answers.then_some(self.max_output),
                max_input_tokens: if audio_only { None } else { reads },
                max_questions: self.decides.then_some(DECISION_QUESTIONS),
            },
            // A model with levels is sent the one chosen, never the fixed `think`.
            think: if !answers || thinks.is_some() {
                None
            } else {
                self.think
            },
            think_levels: thinks.as_ref().is_some_and(|(_, by_name)| *by_name),
            reasoning: thinks.map(|(levels, _)| levels),
            recommended_memory_gb: None,
            page_thinking: None,
            image_detail: None,
            image_page_tokens: None,
            resolutions: Vec::new(),
            // Only a model that reads pictures is sent one.
            image_max_side: (self.reads_pages || self.decides_pictures)
                .then_some(self.image_max_side),
            translations: Default::default(),
        })
    }
}

impl Catalog {
    /// This catalogue with the researcher's servers added: each server a provider, each model
    /// that did something in its trial a model. What a catalogue held of servers before is
    /// replaced, so merging again, or merging into a refreshed list, gives the same result.
    /// A server whose id is not of the `own-` form or is already a listed provider's is left
    /// out, and so is a second entry under an id or a model's name already added. The result
    /// keeps the catalogue's own invariants but is never checked as a downloaded list is
    /// (its providers have no key page), so it must never be stored as one.
    pub fn with_servers(&self, servers: &OwnServers) -> Catalog {
        let mut merged = self.clone();
        let earlier: BTreeSet<ProviderId> = merged
            .providers
            .iter()
            .filter(|p| p.own.is_some())
            .map(|p| p.id.clone())
            .collect();
        merged.providers.retain(|p| p.own.is_none());
        merged.models.retain(|m| !earlier.contains(&m.provider));
        merged
            .embedding_models
            .retain(|m| !earlier.contains(&m.provider));
        merged
            .decision_models
            .retain(|m| !earlier.contains(&m.0.provider));
        for server in &servers.servers {
            if !is_own_id(server.id.as_str()) || merged.provider(&server.id).is_some() {
                continue;
            }
            merged.providers.push(server.provider_info());
            let mut added = BTreeSet::new();
            for model in &server.models {
                if !added.insert(model.id.as_str()) {
                    continue;
                }
                merged.models.extend(model.model_info(&server.id));
                merged
                    .embedding_models
                    .extend(model.embedding_model(server));
            }
        }
        merged
    }
}

#[cfg(test)]
mod decision_tests;
#[cfg(test)]
mod tests;
