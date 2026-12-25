//! The researcher's servers (`servers.json`, Settings › *Ollama and other servers*) as each shell
//! starts with them: read, and handed to the providers; and what both shells do when a server is
//! found, a model tried, a server saved or removed, around the catalogue's checks
//! ([`OwnServers::apply`]) and the providers' requests (`own::discover`, `own::try_model`): the
//! key a request carries, a trial kept until the server is saved, the keychain kept in step and
//! the consent withdrawn when the address changes or *This address leads to another computer*
//! is ticked or unticked ([`Saved::consent_lapses`]). The app's Settings and `kalamu-cli servers`
//! both go through here; each keeps only how it waits and words a refusal.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use kalamu_catalog::{
    DraftError, FoundServer, KeyFrom, ModelTrial, OwnServer, OwnServers, OwnTrial, Saved,
    ServerDraft, TrialModel, TrialReason, TrialServer, Trials,
};
use kalamu_core::address::AddressError;
use kalamu_core::{ApiKey, Provider, ProviderId, Timestamp};
use kalamu_providers::own::{self, ModelConfig, ServerConfig};

/// The servers `servers.json` holds, none when there is no such file; or why it cannot be read
/// or fails its checks. The file stays where it is: for the command line, which stops rather
/// than set aside what the app will say.
pub fn read(path: &Path) -> Result<OwnServers, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => OwnServers::from_json(&text).map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(OwnServers::default()),
        Err(e) => Err(e.to_string()),
    }
}

/// The servers the app starts with. A file that cannot be read or fails its checks does not
/// block the launch and is never overwritten: it is moved aside, as the settings are
/// (`servers.json.bad`), the app starts with no servers, and where the file went is returned
/// for the interface to say once.
pub fn load(path: &Path) -> (OwnServers, Option<PathBuf>) {
    let failure = match read(path) {
        Ok(servers) => return (servers, None),
        Err(failure) => failure,
    };
    let aside = super::settings::set_aside_name(path, |p| p.symlink_metadata().is_ok());
    match std::fs::rename(path, &aside) {
        Ok(()) => {
            tracing::warn!(
                error = %failure,
                "your servers could not be read: none is in use, the file is kept as {}",
                aside.display()
            );
            (OwnServers::default(), Some(aside))
        }
        Err(e) => {
            tracing::warn!(
                error = %failure,
                "your servers could not be read, nor moved aside ({e}): none is in use"
            );
            (OwnServers::default(), None)
        }
    }
}

/// The researcher's stored entries as the providers take them.
pub fn configs(servers: &OwnServers) -> Vec<ServerConfig> {
    servers
        .servers
        .iter()
        .map(|server| ServerConfig {
            id: server.id.clone(),
            name: server.name.clone(),
            address: server.address.clone(),
            dialect: server.dialect,
            key: server.key,
            at_once: usize::try_from(server.at_once).unwrap_or(1).max(1),
            models: server
                .models
                .iter()
                .map(|model| ModelConfig {
                    id: model.id.clone(),
                    context: model.context,
                })
                .collect(),
            another_computer: server.another_computer,
        })
        .collect()
}

/// The search by meaning's embedders of the servers, one per server that can embed (#373).
pub fn embedders(
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn kalamu_core::Embedder>> {
    own::embedders(http.clone(), &configs(servers))
}

/// The providers the engine is handed: the fixed ones, then one per server.
pub fn providers(
    fixed: &[Arc<dyn Provider>],
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn Provider>> {
    let mut all = fixed.to_vec();
    all.extend(own::providers(http.clone(), &configs(servers)));
    all
}

/// Writes `servers.json`, whole, as both shells write it.
pub fn write(path: &Path, servers: &OwnServers) -> std::io::Result<()> {
    super::settings::write_json(path, servers)
}

/// Why a server was not found, a model not tried, a server not saved or not removed. Each shell
/// words it: the app by an id its interface translates, the command line in English.
#[derive(Debug)]
pub enum ServerRefused {
    /// The address typed is refused before anything is sent.
    Address(AddressError),
    /// No server answered at the address as one Kalamu speaks to.
    Discover(own::DiscoverError),
    /// The catalogue's checks refused the server as it would be saved.
    Draft(DraftError),
    /// *This server asks for a key*, with no key typed and none saved for this address: refused
    /// before anything is sent (`server.key_empty`).
    KeyEmpty,
    /// Saving a server that asks for a key, with none typed and none kept for its address
    /// (`server.key_missing`); names the server.
    KeyMissing { server: String },
    /// Running work sends to the server, which may not change under it or go
    /// (`server.in_use`); names the server as it stood.
    InUse { server: String },
}

impl std::fmt::Display for ServerRefused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Address(e) => write!(f, "{e}"),
            Self::Discover(e) => write!(f, "{e}"),
            Self::Draft(e) => write!(f, "{e}"),
            Self::KeyEmpty => f.write_str(
                "this server asks for a key, and none is given or saved for this address",
            ),
            Self::KeyMissing { server } => write!(
                f,
                "“{server}” asks for a key, and none is given or saved for its address"
            ),
            Self::InUse { server } => write!(
                f,
                "work running now sends to “{server}”: pause it or let it end first"
            ),
        }
    }
}

impl From<AddressError> for ServerRefused {
    fn from(e: AddressError) -> Self {
        Self::Address(e)
    }
}

impl From<own::DiscoverError> for ServerRefused {
    fn from(e: own::DiscoverError) -> Self {
        Self::Discover(e)
    }
}

impl From<DraftError> for ServerRefused {
    fn from(e: DraftError) -> Self {
        Self::Draft(e)
    }
}

/// The key a request to `address` carries: none when *This server asks for a key* is off; else
/// the one typed, or the one saved for the server `id` names when it was saved for this very
/// address ([`OwnServers::key_from`]), read through `saved`: a key never follows a server to
/// another address. Asked for, with no key typed and none saved here, the request is refused
/// before anything is sent (#388).
pub fn key_for(
    servers: &OwnServers,
    asks_key: bool,
    typed: Option<&str>,
    id: Option<&ProviderId>,
    address: &str,
    saved: impl FnOnce(&ProviderId) -> Option<ApiKey>,
) -> Result<Option<ApiKey>, ServerRefused> {
    match servers.key_from(asks_key, typed, id, address) {
        KeyFrom::NotAsked => Ok(None),
        KeyFrom::Typed(typed) => Ok(Some(ApiKey::new(typed))),
        KeyFrom::Saved(server) => saved(&server).map(Some).ok_or(ServerRefused::KeyEmpty),
        KeyFrom::Missing => Err(ServerRefused::KeyEmpty),
    }
}

/// The server at `address` (already checked) and the models it has, with the limits Kalamu
/// fills, said on another computer when the researcher ticked *This address leads to another
/// computer* (`another_computer`); the models already added are marked by
/// [`OwnServers::found`], which the caller asks of the list it holds. `patience` is how long the
/// server is waited for: [`own::Patience::ASKED_FOR`] when the researcher asked, who may stop it.
pub async fn find(
    http: &reqwest::Client,
    address: &str,
    key: Option<&ApiKey>,
    another_computer: bool,
    patience: own::Patience,
) -> Result<FoundServer, ServerRefused> {
    let found = own::discover(http, address, key, patience).await?;
    Ok(FoundServer::from_found(found, own::suggested_limits).leading_to(another_computer))
}

/// The provider a model is tried on, the draft as it stands, at `address` (already checked).
/// A draft not saved has no id yet; the provider tried is never handed to the engine.
pub fn trial_config(server: &TrialServer, address: &str, keyed: bool) -> ServerConfig {
    ServerConfig {
        id: server
            .id
            .clone()
            .unwrap_or_else(|| ProviderId::new("own-trial")),
        name: server.name.trim().to_string(),
        address: address.to_string(),
        dialect: server.dialect,
        key: keyed,
        at_once: 1,
        models: Vec::new(),
        // A trial keeps no model loaded and asks no consent: where the address leads changes
        // nothing it sends.
        another_computer: false,
    }
}

/// What a trial did: a model that writes answers, with its quick decision's trial where its
/// server says it is a decision model; or one that embeds.
pub enum Tried {
    Answers(own::TrialResult, Option<Box<own::DecisionTrial>>),
    Embeds(Result<u32, own::TrialFailure>),
}

/// Tries `model` on the server `config` says, as Settings' *Try and add* does: an answer at
/// all, the bundled picture read, the form filled, else the bundled page read in blocks, and for
/// a model its server says decides, a quick decision of known answers; an embedding model, one
/// vector (#373). Tried at the trial's
/// own context, whatever *Reads up to* will be. May take minutes while the server loads the
/// model: each shell decides how it is stopped.
pub async fn run_trial(
    http: reqwest::Client,
    config: ServerConfig,
    model: TrialModel,
    key: Option<ApiKey>,
) -> Tried {
    let tried = model.id.trim().to_string();
    if model.embeds {
        let trial = own::try_embedding(
            &http,
            &config,
            &tried,
            model.vector_length,
            model.context,
            key.as_ref(),
        )
        .await;
        return Tried::Embeds(trial.embeds);
    }
    // A decision model is tried for quick decisions first: one that writes no answer then
    // fails the questions below at once, which takes nothing from what it decided.
    let decided = if model.decides {
        Some(Box::new(
            own::try_decision(&http, &config, &tried, model.vision, key.as_ref()).await,
        ))
    } else {
        None
    };
    let answers = own::try_model(
        &http,
        &config,
        &tried,
        model.vision,
        model.audio,
        model.think,
        key.as_ref(),
    )
    .await;
    Tried::Answers(answers, decided)
}

/// What a trial showed, for the screen, kept in `trials` until the server is saved: what it
/// did decides what the model is offered for. A model that did not answer leaves its earlier
/// trial as it was, so a server down for a moment takes nothing from it.
pub fn trial_outcome(
    trials: &mut Trials,
    address: &str,
    model: &TrialModel,
    tried: Tried,
) -> ModelTrial {
    let tried_at = Timestamp::now().utc_date();
    let (result, decided) = match tried {
        Tried::Answers(result, decided) => (result, decided),
        Tried::Embeds(embeds) => {
            return embedding_outcome(trials, address, model, embeds, tried_at);
        }
    };
    // What went wrong in the picture or the form goes to the log, for a report, and to the
    // screen by its reasons' codes (#372).
    if let Some(note) = &result.note {
        tracing::info!(model = %model.id, "model trial: {note}");
    }
    let decides = decided.as_ref().is_some_and(|d| d.decides);
    let decides_pictures = decides && decided.as_ref().is_some_and(|d| d.pictures);
    let mut reasons: Vec<TrialReason> = Vec::new();
    // A model that decided needs no word on the questions it could not answer: a decision
    // model writes no answer.
    let answered = result.answers.is_ok();
    if answered {
        reasons.extend(result.reasons.into_iter().map(|r| TrialReason {
            code: r.code,
            words: r.words,
        }));
    }
    if let Some(decided) = decided {
        if let Some(failed) = &decided.failure {
            tracing::info!(model = %model.id, "decision trial: {}", failed.words);
            reasons.push(TrialReason {
                code: "decision_failed".into(),
                words: Some(failed.words.clone()),
            });
        }
        reasons.extend(decided.reasons.into_iter().map(|r| TrialReason {
            code: r.code,
            words: r.words,
        }));
    }
    let (failure, words) = match result.answers {
        Ok(()) => (None, None),
        Err(_) if decides => (None, None),
        Err(failed) => (Some(failed.code), Some(failed.words)),
    };
    let reads_pages = answered && result.reads_pages;
    let places_text = result.places_text.filter(|_| answered);
    let fills_forms = answered && result.fills_forms;
    let transcribes_audio = answered && result.transcribes_audio;
    if answered || decides {
        trials.record(
            address,
            &model.id,
            OwnTrial {
                reads_pages,
                places_text: places_text == Some(true),
                fills_forms,
                transcribes_audio,
                embeds: None,
                decides,
                decides_pictures,
                digest: model.digest.clone(),
                think: model.think,
                think_values: Some(model.think_values.clone()),
                tried_at: tried_at.clone(),
            },
        );
    }
    ModelTrial {
        load: result.load,
        reads_pages,
        places_text,
        fills_forms,
        transcribes_audio,
        embeds: None,
        decides,
        decides_pictures,
        failure,
        words,
        tried_at,
        reasons,
    }
}

/// An embedding model's trial: the length of the vector it gave, kept until the server is
/// saved; one that gave none leaves its earlier trial as it was.
fn embedding_outcome(
    trials: &mut Trials,
    address: &str,
    model: &TrialModel,
    embeds: Result<u32, own::TrialFailure>,
    tried_at: String,
) -> ModelTrial {
    let (embeds, failure, words) = match embeds {
        Ok(length) => {
            trials.record(
                address,
                &model.id,
                OwnTrial {
                    reads_pages: false,
                    places_text: false,
                    fills_forms: false,
                    transcribes_audio: false,
                    embeds: Some(length),
                    decides: false,
                    decides_pictures: false,
                    digest: model.digest.clone(),
                    // An embedding model has no reasoning to choose: none sent, none kept.
                    think: None,
                    think_values: None,
                    tried_at: tried_at.clone(),
                },
            );
            (Some(length), None, None)
        }
        Err(failed) => (None, Some(failed.code), Some(failed.words)),
    };
    ModelTrial {
        load: None,
        reads_pages: false,
        places_text: None,
        fills_forms: false,
        transcribes_audio: false,
        embeds,
        decides: false,
        decides_pictures: false,
        failure,
        words,
        tried_at,
        // Where it gives no vector, `failure` and `words` say why.
        reasons: Vec::new(),
    }
}

/// What the keychain must do for a server saved, decided before anything is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyStep {
    /// Save this key, typed for the server.
    Save(String),
    /// Nothing: the key saved stays (same address), or none is asked and none was saved.
    Keep,
    /// The server no longer asks for a key: the one saved before is removed, once the list is
    /// written.
    Clear,
}

/// A server ready to be saved: the list as it will be written, the server as saved and as it
/// stood, and what the keychain must do.
pub struct ToSave {
    pub next: OwnServers,
    pub saved: Saved,
    pub key: KeyStep,
}

impl ToSave {
    /// THE ONE ORDER a saved server is published in, for both shells. A changed destination
    /// never inherits consent, even across a crash: when where the server leads changed
    /// ([`Saved::consent_lapses`]), `forget_consent` withdraws it first, and nothing is
    /// written when it cannot be.
    ///
    /// An address change reuses the provider id, hence the same keychain entry. Leave
    /// that entry empty across the switch, including if the process stops mid-save.
    /// On a failed file write the old destination is still authoritative. Only there
    /// may its key be restored. Once published, a failed key save leaves the new
    /// destination asking for a key, never using the old one.
    pub fn publish<E>(
        &self,
        forget_consent: impl FnOnce() -> Result<(), E>,
        read: impl FnOnce() -> Result<Option<String>, E>,
        clear: impl FnOnce() -> Result<(), E>,
        set: impl Fn(&str) -> Result<(), E>,
        publish: impl FnOnce(&OwnServers) -> Result<(), E>,
    ) -> Result<(), E> {
        if self.saved.consent_lapses() {
            forget_consent()?;
        }
        let KeyStep::Save(typed) = &self.key else {
            return publish(&self.next);
        };
        if !self.saved.address_changed() {
            set(typed)?;
            return publish(&self.next);
        }

        // Even a previously keyless server may have an orphaned entry if removal failed.
        let previous = read()?;
        clear()?;
        if let Err(error) = publish(&self.next) {
            if let Some(old) = previous {
                set(&old)?;
            }
            return Err(error);
        }
        set(typed)
    }
}

/// Applies `draft` to `current` as Settings' *Save* does: each model takes what it does from a
/// trial in `trials` or the one stored ([`OwnServers::apply`]). Refused while running work
/// sends to the server (`in_use`, the models of the server it uses: the engine's and the
/// search by meaning's) when its address or way of speaking changes or a model it uses goes
/// ([`Saved::changes_under`]). A key typed is saved; asked for with none typed, the key saved
/// for the same address stays, and at another address it is asked for again, never sent on
/// there; *This server asks for a key* off removes one saved before.
pub fn prepare_save(
    current: &OwnServers,
    draft: ServerDraft,
    typed: Option<String>,
    trials: &Trials,
    in_use: impl FnOnce(&ProviderId) -> Vec<String>,
) -> Result<ToSave, ServerRefused> {
    let typed = typed
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty());
    let asks_key = draft.asks_key;
    let mut next = current.clone();
    let saved = next.apply(draft, trials)?;
    if let Some(previous) = &saved.previous
        && saved.changes_under(&in_use(&saved.server.id))
    {
        return Err(ServerRefused::InUse {
            server: previous.name.clone(),
        });
    }
    let had_key = saved.previous.as_ref().is_some_and(|p| p.key);
    let key_stays = had_key && !saved.address_changed();
    let key = match (asks_key, typed) {
        (true, Some(typed)) => KeyStep::Save(typed),
        (true, None) if key_stays => KeyStep::Keep,
        (true, None) => {
            return Err(ServerRefused::KeyMissing {
                server: saved.server.name.clone(),
            });
        }
        (false, _) if had_key => KeyStep::Clear,
        (false, _) => KeyStep::Keep,
    };
    Ok(ToSave { next, saved, key })
}

/// A server ready to be removed: the list without it, and the server as it stood.
pub struct ToRemove {
    pub next: OwnServers,
    pub removed: OwnServer,
}

impl ToRemove {
    /// THE ONE ORDER a removal is published in, for both shells: the consent given to the
    /// server withdrawn first, then the list written without it; nothing is written when the
    /// consent cannot be withdrawn. Its key is removed afterwards by the shell, where one left
    /// behind is said and never fatal.
    pub fn publish<E>(
        &self,
        forget_consent: impl FnOnce() -> Result<(), E>,
        publish: impl FnOnce(&OwnServers) -> Result<(), E>,
    ) -> Result<(), E> {
        forget_consent()?;
        publish(&self.next)
    }
}

/// The list without the server `id`, and the server removed, as Settings' *Remove* does;
/// refused while running work sends to it (`in_use`). Its jobs and results stay.
pub fn prepare_remove(
    current: &OwnServers,
    id: &ProviderId,
    in_use: impl FnOnce(&ProviderId) -> Vec<String>,
) -> Result<ToRemove, ServerRefused> {
    let mut next = current.clone();
    let Some(removed) = next.remove(id) else {
        return Err(DraftError::NotFound { id: id.to_string() }.into());
    };
    if !in_use(id).is_empty() {
        return Err(ServerRefused::InUse {
            server: removed.name,
        });
    }
    Ok(ToRemove { next, removed })
}

/// Withdraws the consent given to send to `provider`, a server whose address changed, whose box
/// *This address leads to another computer* was ticked or unticked, or that was removed: each project's consent to send its text there for the search by meaning
/// (`withdraw_meaning`, the job database's `EmbeddingLog`), and the consent to send files
/// there, saved in `settings` at `path`. It is asked again before anything more is sent there.
pub fn forget_consent<E>(
    provider: &ProviderId,
    withdraw_meaning: impl FnOnce(&ProviderId) -> Result<(), E>,
    settings: &mut super::settings::Settings,
    path: &Path,
) -> Result<(), ConsentKept<E>> {
    withdraw_meaning(provider).map_err(ConsentKept::Meaning)?;
    if settings.ai_consent.contains(provider) {
        // A failed write must leave the next attempt aware of the consent still on disk.
        let mut next = settings.clone();
        next.ai_consent.retain(|p| p != provider);
        next.save(path).map_err(ConsentKept::Settings)?;
        *settings = next;
    }
    Ok(())
}

/// Why a consent could not be withdrawn: the search by meaning's record, or the settings file.
#[derive(Debug)]
pub enum ConsentKept<E> {
    Meaning(E),
    Settings(std::io::Error),
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    fn servers(address: &str) -> OwnServers {
        OwnServers::from_json(&format!(
            r#"{{"servers": [{{
                "id": "own-0000abcd", "name": "Office Mac",
                "address": "{address}", "dialect": "ollama", "at_once": 2,
                "models": [{{"id": "gemma3:12b", "reads_pages": true, "context": 16384,
                            "max_output": 4096, "tried_at": "2026-11-26"}}]
            }}]}}"#
        ))
        .unwrap()
    }

    /// The server saved at `to`, having stood at `from`.
    fn to_save(from: &str, to: &str) -> ToSave {
        let next = servers(to);
        ToSave {
            saved: Saved {
                server: next.servers[0].clone(),
                previous: Some(servers(from).servers[0].clone()),
            },
            next,
            key: KeyStep::Keep,
        }
    }

    const OFFICE: &str = "http://192.168.1.20:11434";
    const ELSEWHERE: &str = "http://192.168.1.99:11434";

    #[test]
    fn consent_is_withdrawn_before_a_changed_address_is_written() {
        let steps = RefCell::new(Vec::new());
        to_save(OFFICE, ELSEWHERE)
            .publish(
                || {
                    steps.borrow_mut().push("consent");
                    Ok::<_, String>(())
                },
                || Ok(None),
                || Ok(()),
                |_| Ok(()),
                |_| {
                    steps.borrow_mut().push("written");
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(*steps.borrow(), ["consent", "written"]);
    }

    #[test]
    fn a_changed_address_is_not_written_while_its_consent_stands() {
        let written = RefCell::new(false);
        let refused = to_save(OFFICE, ELSEWHERE).publish(
            || Err("the settings cannot be written".to_string()),
            || Ok(None),
            || Ok(()),
            |_| Ok(()),
            |_| {
                *written.borrow_mut() = true;
                Ok(())
            },
        );
        assert!(refused.is_err());
        assert!(!*written.borrow());
    }

    #[test]
    fn consent_stays_when_the_server_leads_where_it_did() {
        let asked = RefCell::new(false);
        to_save(OFFICE, OFFICE)
            .publish(
                || {
                    *asked.borrow_mut() = true;
                    Ok::<_, String>(())
                },
                || Ok(None),
                || Ok(()),
                |_| Ok(()),
                |_| Ok(()),
            )
            .unwrap();
        assert!(!*asked.borrow());
    }

    #[test]
    fn a_removed_servers_consent_is_withdrawn_before_the_list_is_written() {
        let id = ProviderId::new("own-0000abcd");
        let to_remove = prepare_remove(&servers(OFFICE), &id, |_| Vec::new()).unwrap();
        assert!(to_remove.next.servers.is_empty());
        let steps = RefCell::new(Vec::new());
        to_remove
            .publish(
                || {
                    steps.borrow_mut().push("consent");
                    Ok::<_, String>(())
                },
                |_| {
                    steps.borrow_mut().push("written");
                    Ok(())
                },
            )
            .unwrap();
        assert_eq!(*steps.borrow(), ["consent", "written"]);
        // Its consent kept, the server stays in the list.
        let written = RefCell::new(false);
        let refused = to_remove.publish(
            || Err("the settings cannot be written".to_string()),
            |_| {
                *written.borrow_mut() = true;
                Ok(())
            },
        );
        assert!(refused.is_err() && !*written.borrow());
    }

    #[test]
    fn a_server_in_use_is_not_removed() {
        let id = ProviderId::new("own-0000abcd");
        let refused = prepare_remove(&servers(OFFICE), &id, |_| vec!["gemma3:12b".into()]);
        assert!(matches!(refused, Err(ServerRefused::InUse { .. })));
    }
}
