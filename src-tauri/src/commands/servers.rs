//! Servers of the researcher's own (Settings › *Other servers*): `servers.json` read and
//! written, a server found and each model tried before it is saved, and the one place the
//! engine is handed its providers and its catalogue, the servers merged in
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
//!
//! What a model does comes from its trial, kept here until the server is saved
//! ([`kalamu_catalog::Trials`]); the checks and the merging are the catalogue's, the finding and
//! the trial the providers'. Only the downloaded model list is ever written to its cache: the
//! catalogue with the servers merged in is never stored as one.

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};

use kalamu_catalog::{
    Apart, Catalog, DEFAULT_IMAGE_SIDE, DraftError, FoundServer, FoundServerModel, KeyFrom,
    ModelTrial, OwnServer, OwnServers, OwnTrial, ServerDraft, TrialModel, TrialReason, TrialServer,
};
use kalamu_core::address::checked_address;
use kalamu_core::{ApiKey, Provider, ProviderId, Timestamp};
use kalamu_engine::KeySource;
use kalamu_providers::own::{self, ModelConfig, ServerConfig};
use tauri::{AppHandle, Emitter, State};

use super::AppState;
use crate::CATALOG_CHANGED_EVENT;
use crate::errors::{AppError, CmdResult, id};

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|p| p.into_inner())
}

/// The servers `servers.json` holds, or none. A file that cannot be read or fails its checks
/// does not block the launch and is never overwritten: it is moved aside, as the settings are
/// (`servers.json.bad`), and the app starts with no servers.
pub(crate) fn load(path: &Path) -> OwnServers {
    let failure = match std::fs::read_to_string(path) {
        Ok(text) => match OwnServers::from_json(&text) {
            Ok(servers) => return servers,
            Err(e) => e.to_string(),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return OwnServers::default(),
        Err(e) => e.to_string(),
    };
    let aside = crate::settings::set_aside_name(path, |p| p.symlink_metadata().is_ok());
    match std::fs::rename(path, &aside) {
        Ok(()) => tracing::warn!(
            error = %failure,
            "your servers could not be read: none is in use, the file is kept as {}",
            aside.display()
        ),
        Err(e) => tracing::warn!(
            error = %failure,
            "your servers could not be read, nor moved aside ({e}): none is in use"
        ),
    }
    OwnServers::default()
}

/// The catalogue the engine is handed: `list`, the model list in use (bundled, kept or
/// downloaded), with the researcher's servers merged in.
pub(crate) fn catalogue(list: &Catalog, servers: &OwnServers) -> Catalog {
    list.with_servers(servers)
}

/// THE ONE PLACE the engine is handed a catalogue once it runs: `list` with the servers
/// merged in. Merging again replaces what an earlier merge added, so the catalogue in use can
/// be handed back. Returns what the engine now holds, for the interface.
pub(crate) fn use_catalog(state: &AppState, list: &Catalog) -> Catalog {
    let merged = catalogue(list, &lock(&state.servers));
    state.engine.set_catalog(merged.clone());
    // The search by meaning's models with it: a server's embedding models come and go too.
    state.meaning.set_models(merged.embedding_models().to_vec());
    merged
}

/// The providers the engine is handed: the fixed ones, then one per server.
pub(crate) fn providers(
    fixed: &[Arc<dyn Provider>],
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn Provider>> {
    let mut all = fixed.to_vec();
    all.extend(own::providers(http.clone(), &configs(servers)));
    all
}

/// The search by meaning's embedders of the servers, one per server that can embed (#373).
pub(crate) fn embedders(
    http: &reqwest::Client,
    servers: &OwnServers,
) -> Vec<Arc<dyn kalamu_core::Embedder>> {
    own::embedders(http.clone(), &configs(servers))
}

/// The researcher's stored entries as the providers take them.
pub(crate) fn configs(servers: &OwnServers) -> Vec<ServerConfig> {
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
        })
        .collect()
}

/// After any change to the servers: the engine is handed the providers and the catalogue
/// anew, and every open screen told, so a server added is offered at once and one removed is
/// gone.
fn hand_over(app: &AppHandle, state: &AppState) {
    let servers = lock(&state.servers).clone();
    state
        .engine
        .set_providers(providers(&state.fixed_providers, &state.http, &servers));
    state
        .meaning
        .set_server_embedders(embedders(&state.http, &servers));
    use_catalog(state, &state.engine.catalog());
    let _ = app.emit(CATALOG_CHANGED_EVENT, ());
}

fn write(state: &AppState, servers: &OwnServers) -> CmdResult<()> {
    crate::settings::write_json(&state.paths.servers, servers)
        .map_err(|e| AppError::new(id::SERVERS_WRITE, e))
}

/// The key a request to `address` carries: none when *This server asks for a key* is off;
/// else the one typed, or the one saved for the server `id` names when it was saved for this
/// very address ([`OwnServers::key_from`]): a key never follows a server to another address.
/// Ticked with no key typed and none saved here, the request is refused before anything is
/// sent (`server.key_empty`), as saving is (#388).
async fn key_for(
    state: &AppState,
    asks_key: bool,
    typed: Option<String>,
    id: Option<&ProviderId>,
    address: &str,
) -> CmdResult<Option<ApiKey>> {
    let from = lock(&state.servers).key_from(asks_key, typed.as_deref(), id, address);
    match from {
        KeyFrom::NotAsked => Ok(None),
        KeyFrom::Typed(typed) => Ok(Some(ApiKey::new(typed))),
        KeyFrom::Saved(server) => {
            let keys = state.keys.clone();
            let saved = super::off_thread(move || Ok(keys.key(&server))).await?;
            saved
                .map(Some)
                .ok_or_else(|| AppError::with(id::SERVER_KEY_EMPTY, []))
        }
        KeyFrom::Missing => Err(AppError::with(id::SERVER_KEY_EMPTY, [])),
    }
}

/// Withdraws the consent given to send files to `provider`, a server whose address changed or
/// that was removed: it is asked again before anything is sent there.
fn forget_consent(state: &AppState, provider: &ProviderId) -> CmdResult<()> {
    // Each project's consent to send its text there for the search by meaning, too.
    state.meaning.forget_consent(provider)?;
    let mut settings = lock(&state.settings);
    if settings.ai_consent.contains(provider) {
        settings.ai_consent.retain(|p| p != provider);
        settings
            .save(&state.paths.settings)
            .map_err(|e| AppError::new(id::SETTINGS, e))?;
    }
    Ok(())
}

/// The models of `provider` running work uses: a job's or workflow run's, and a preparation
/// for the search by meaning embedding with one (#373).
fn models_in_use(state: &AppState, provider: &ProviderId) -> CmdResult<Vec<String>> {
    let mut models = state.engine.models_in_use(provider)?;
    models.extend(state.meaning.models_in_use(provider));
    Ok(models)
}

/// A server changed or removed under running work: refused, naming it by the researcher's name
/// as it stood.
fn in_use(server: &OwnServer) -> AppError {
    AppError::with(id::SERVER_IN_USE, [("server", server.name.clone())])
}

/// The researcher's servers, in the order they were added.
#[tauri::command]
pub fn list_servers(state: State<'_, AppState>) -> Vec<OwnServer> {
    lock(&state.servers).servers.clone()
}

/// Asks the server at `address` what it is and what models it has, with the key typed, or the
/// one saved for the server `id` when it is being changed and its address is the same; with no
/// key when `asks_key` (*This server asks for a key*) is off. Each model comes with the limits
/// Kalamu fills, and those already added with the researcher's; one that writes no answer (an
/// embedding or speech model) with what it is, to be shown apart.
#[tauri::command]
pub async fn find_server(
    state: State<'_, AppState>,
    address: String,
    key: Option<String>,
    id: Option<ProviderId>,
    asks_key: bool,
) -> CmdResult<FoundServer> {
    let address = checked_address(&address)?;
    let key = key_for(&state, asks_key, key, id.as_ref(), &address).await?;
    let found = own::discover(&state.http, &address, key.as_ref()).await?;
    let models = found
        .models
        .into_iter()
        .map(|model| {
            let (context, max_output) = own::suggested_limits(model.context, model.serving_context);
            FoundServerModel {
                think: model.think(),
                think_values: model.think_values.clone(),
                apart: Apart::of(model.completion, model.embedding, model.audio),
                // An embedding model is offered for the search by meaning alone (#373).
                embeds: model.embedding == Some(true) && model.completion != Some(true),
                vector_length: model.vector_length,
                id: model.id,
                vision: model.vision,
                audio: model.audio,
                trained_context: model.context,
                elsewhere: model.elsewhere,
                size_bytes: model.size_bytes,
                digest: model.digest,
                parameter_size: model.parameter_size,
                quantisation: model.quantisation,
                context,
                max_output,
                image_max_side: DEFAULT_IMAGE_SIDE,
                added: false,
            }
        })
        .collect();
    let found = FoundServer::new(found.dialect, found.address, found.version, models);
    Ok(lock(&state.servers).found(id.as_ref(), found))
}

/// Tries `model` on `server` as the draft stands, saved or not (*Try and add*, *Try again*):
/// an answer at all, the bundled picture read, the form filled. May take minutes while the
/// server loads the model; [`cancel_server_trial`] with the same `trial` stops it. What it did
/// is kept until the server is saved, and decides what the model is offered for.
#[tauri::command]
pub async fn try_server_model(
    state: State<'_, AppState>,
    trial: String,
    server: TrialServer,
    model: TrialModel,
    key: Option<String>,
) -> CmdResult<ModelTrial> {
    let address = checked_address(&server.address)?;
    let key = key_for(&state, server.asks_key, key, server.id.as_ref(), &address).await?;
    let config = ServerConfig {
        // A draft not saved has no id yet; the provider tried is never handed to the engine.
        id: server
            .id
            .clone()
            .unwrap_or_else(|| ProviderId::new("own-trial")),
        name: server.name.trim().to_string(),
        address: address.clone(),
        dialect: server.dialect,
        key: key.is_some(),
        at_once: 1,
        models: Vec::new(),
    };
    // Tried at the trial's own context, whatever *Reads up to* will be.
    let tried = model.id.trim().to_string();
    let http = state.http.clone();
    let (vision, think) = (model.vision, model.think);
    let (embeds, said, context) = (model.embeds, model.vector_length, model.context);
    let running = tokio::spawn(async move {
        if embeds {
            // An embedding model earns the search by meaning alone: one vector (#373).
            let trial =
                own::try_embedding(&http, &config, &tried, said, context, key.as_ref()).await;
            return Tried::Embeds(trial.embeds);
        }
        Tried::Answers(own::try_model(&http, &config, &tried, vision, think, key.as_ref()).await)
    });
    lock(&state.trials_running).insert(trial.clone(), running.abort_handle());
    let outcome = running.await;
    lock(&state.trials_running).remove(&trial);
    let result = match outcome {
        Ok(result) => result,
        Err(e) if e.is_cancelled() => {
            return Err(AppError::with(
                id::TRIAL_STOPPED,
                [("model", model.id.clone())],
            ));
        }
        Err(e) => return Err(AppError::new(id::INTERNAL, e)),
    };
    let tried_at = Timestamp::now().utc_date();
    let result = match result {
        Tried::Answers(result) => result,
        Tried::Embeds(embeds) => {
            return Ok(embedding_trial(&state, &address, &model, embeds, tried_at));
        }
    };
    // What went wrong in the picture or the form goes to the log, for a report, and to
    // Settings by its reasons' codes, which the interface words (#372).
    if let Some(note) = &result.note {
        tracing::info!(model = %model.id, "model trial: {note}");
    }
    let (failure, words) = match result.answers {
        Ok(()) => {
            // A model that did not answer leaves its earlier trial as it was: a server that
            // was down for a moment takes nothing from it.
            lock(&state.trials).record(
                &address,
                &model.id,
                OwnTrial {
                    reads_pages: result.reads_pages,
                    fills_forms: result.fills_forms,
                    embeds: None,
                    digest: model.digest.clone(),
                    think: model.think,
                    think_values: Some(model.think_values.clone()),
                    tried_at: tried_at.clone(),
                },
            );
            (None, None)
        }
        Err(failed) => (Some(failed.code), Some(failed.words)),
    };
    Ok(ModelTrial {
        load: result.load,
        reads_pages: result.reads_pages,
        fills_forms: result.fills_forms,
        embeds: None,
        failure,
        words,
        tried_at,
        reasons: result
            .reasons
            .into_iter()
            .map(|r| TrialReason {
                code: r.code,
                words: r.words,
            })
            .collect(),
    })
}

/// What a trial did: a model that writes answers, or one that embeds.
enum Tried {
    Answers(own::TrialResult),
    Embeds(Result<u32, own::TrialFailure>),
}

/// An embedding model's trial: the length of the vector it gave, kept until the server is
/// saved; one that gave none leaves its earlier trial as it was, as for a model that answers.
fn embedding_trial(
    state: &AppState,
    address: &str,
    model: &TrialModel,
    embeds: Result<u32, own::TrialFailure>,
    tried_at: String,
) -> ModelTrial {
    let (embeds, failure, words) = match embeds {
        Ok(length) => {
            lock(&state.trials).record(
                address,
                &model.id,
                OwnTrial {
                    reads_pages: false,
                    fills_forms: false,
                    embeds: Some(length),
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
        fills_forms: false,
        embeds,
        failure,
        words,
        tried_at,
        // An embedding model is tried for one thing: where it gives no vector, `failure` and
        // `words` say why, as for a model that does not answer at all.
        reasons: Vec::new(),
    }
}

/// Stops the trial `trial`; the trial's command then fails as stopped.
#[tauri::command]
pub fn cancel_server_trial(state: State<'_, AppState>, trial: String) {
    if let Some(running) = lock(&state.trials_running).remove(&trial) {
        running.abort();
    }
}

/// Saves a server: a new one under a new id, or the server of the draft's id changed. Each
/// model does what its trial showed. A key typed is saved in the system's keychain; *This
/// server asks for a key* left off removes a key saved before. A server whose address changed
/// is asked consent for again. Refused while running work sends to the server, when its
/// address or way of speaking changes or a model that work uses is unticked
/// ([`kalamu_catalog::Saved::changes_under`]). The engine is handed the server at once, and
/// every open screen told.
#[tauri::command]
pub async fn save_server(
    app: AppHandle,
    state: State<'_, AppState>,
    server: ServerDraft,
    key: Option<String>,
) -> CmdResult<OwnServer> {
    let _edit = state.server_edits.lock().await;
    let typed = key.map(|k| k.trim().to_string()).filter(|k| !k.is_empty());
    let asks_key = server.asks_key;
    let mut next = lock(&state.servers).clone();
    let saved = {
        let trials = lock(&state.trials);
        next.apply(server, &trials)?
    };
    let provider = saved.server.id.clone();
    // A job running on the server keeps sending to it page after page: its address, its way
    // of speaking and the models it uses stay until the job is paused or ends.
    if let Some(previous) = &saved.previous
        && saved.changes_under(&models_in_use(&state, &provider)?)
    {
        return Err(in_use(previous));
    }
    let had_key = saved.previous.as_ref().is_some_and(|p| p.key);
    // The key saved was given for the address as it stood: at another address it is asked for
    // again, never sent on there.
    let key_stays = had_key && !saved.address_changed();
    let mut clear_old_key = false;
    match (asks_key, typed) {
        (true, Some(typed)) => {
            let keys = state.keys.clone();
            let provider = provider.clone();
            super::off_thread(move || keys.set(&provider, &typed)).await?;
        }
        (true, None) if key_stays => {}
        (true, None) => {
            return Err(AppError::with(
                id::SERVER_KEY_MISSING,
                [("server", saved.server.name.clone())],
            ));
        }
        (false, _) if had_key => {
            clear_old_key = true;
        }
        (false, _) => {}
    }
    write(&state, &next)?;
    *lock(&state.servers) = next;
    if clear_old_key {
        let keys = state.keys.clone();
        let target = provider.clone();
        if let Err(e) = super::off_thread(move || keys.clear(&target)).await {
            tracing::warn!(server = %provider, error = %e, "an old server key was left in the keychain");
        }
    }
    let consent = if saved.address_changed() {
        forget_consent(&state, &provider)
    } else {
        Ok(())
    };
    hand_over(&app, &state);
    consent?;
    tracing::info!(server = %provider, "a server of the researcher's own saved");
    Ok(saved.server)
}

/// Removes a server, its key and the consent given to it; refused while a job or workflow run
/// that sends to it runs. Its jobs and results stay; a job paused or interrupted on it cannot
/// be finished (`server.removed`), since a server added again is a new one under a new id.
#[tauri::command]
pub async fn remove_server(
    app: AppHandle,
    state: State<'_, AppState>,
    id: ProviderId,
) -> CmdResult<()> {
    let _edit = state.server_edits.lock().await;
    let mut next = lock(&state.servers).clone();
    let Some(removed) = next.remove(&id) else {
        return Err(DraftError::NotFound { id: id.to_string() }.into());
    };
    if !models_in_use(&state, &id)?.is_empty() {
        return Err(in_use(&removed));
    }
    write(&state, &next)?;
    *lock(&state.servers) = next;
    if removed.key {
        let keys = state.keys.clone();
        let provider = id.clone();
        if let Err(e) = super::off_thread(move || keys.clear(&provider)).await {
            tracing::warn!(server = %id, error = %e, "a removed server's key left in the keychain");
        }
    }
    let consent = forget_consent(&state, &id);
    hand_over(&app, &state);
    consent?;
    tracing::info!(server = %id, "a server of the researcher's own removed");
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn servers() -> OwnServers {
        OwnServers::from_json(
            r#"{"servers": [{
                "id": "own-0000abcd", "name": "Office Mac",
                "address": "http://192.168.1.20:11434", "dialect": "ollama", "at_once": 2,
                "models": [{"id": "gemma3:12b", "reads_pages": true, "context": 16384,
                            "max_output": 4096, "tried_at": "2026-11-26"}]
            }]}"#,
        )
        .unwrap()
    }

    #[test]
    fn the_stored_entries_become_what_the_providers_take() {
        assert_eq!(
            configs(&servers()),
            [ServerConfig {
                id: ProviderId::new("own-0000abcd"),
                name: "Office Mac".into(),
                address: "http://192.168.1.20:11434".into(),
                dialect: kalamu_core::Dialect::Ollama,
                key: false,
                at_once: 2,
                models: vec![ModelConfig {
                    id: "gemma3:12b".into(),
                    context: 16_384,
                }],
            }]
        );
        let all = providers(&[], &kalamu_providers::client(), &servers());
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id(), ProviderId::new("own-0000abcd"));
        assert_eq!(all[0].reach(), kalamu_core::Reach::Network);
    }

    #[test]
    fn the_catalogue_handed_over_holds_the_servers_and_merging_again_changes_nothing() {
        let merged = catalogue(&Catalog::bundled(), &servers());
        assert!(merged.provider(&ProviderId::new("own-0000abcd")).is_some());
        assert_eq!(catalogue(&merged, &servers()), merged);
        let none = catalogue(&merged, &OwnServers::default());
        assert_eq!(none, Catalog::bundled());
    }

    #[test]
    fn a_missing_file_is_no_servers_and_a_bad_one_is_kept_aside() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("servers.json");
        assert_eq!(load(&path), OwnServers::default());
        crate::settings::write_json(&path, &servers()).unwrap();
        assert_eq!(load(&path), servers());

        std::fs::write(&path, r#"{"servers": [{"id": "gemini"}]}"#).unwrap();
        assert_eq!(load(&path), OwnServers::default());
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(dir.path().join("servers.json.bad")).unwrap(),
            r#"{"servers": [{"id": "gemini"}]}"#
        );
    }
}
