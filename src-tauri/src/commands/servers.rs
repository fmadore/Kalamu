//! Servers of the researcher's own (Settings › *Ollama and other servers*): `servers.json` read and
//! written, a server found and each model tried before it is saved, and the one place the engine is
//! handed its providers and its catalogue, the servers merged in
//! ([decision](../../../docs/decisions/2026-11-26-a-server-of-the-researchers-own.md)).
//!
//! What a model does comes from its trial, kept here until the server is saved
//! ([`kalamu_catalog::Trials`]); the checks and the merging are the catalogue's, the finding and
//! the trial the providers', and what a shell does around them (the key a request carries, a
//! trial's outcome kept, a save or removal prepared, consent withdrawn) is `kalamu_shell::servers`'s,
//! which `kalamu-cli servers` runs too. Here: the window's thread, its stop of a trial, the
//! keychain written, the engine handed the servers and every open screen told. Only the
//! downloaded model list is ever written to its cache: the catalogue with the servers merged in
//! is never stored as one.

use kalamu_catalog::{Catalog, FoundServer, ModelTrial, OwnServer, OwnServers, ServerDraft};
use kalamu_catalog::{TrialModel, TrialServer};
use kalamu_core::ApiKey;
use kalamu_core::ProviderId;
use kalamu_core::address::checked_address;
use kalamu_engine::KeySource;
use kalamu_providers::own::Patience;
use tauri::{AppHandle, Emitter, Manager, State};

use super::AppState;
use crate::errors::{AppError, CmdResult, id};
use crate::{CATALOG_CHANGED_EVENT, lock};
use kalamu_shell::servers::{self as shared, ConsentKept, KeyStep, ServerRefused};

// Read at launch by both shells (`kalamu-shell`): the file, and the entries as the providers take
// them.
pub(crate) use kalamu_shell::servers::{configs, embedders, load, providers};

/// A server refused, by the id the interface words it with and the values it names.
impl From<ServerRefused> for AppError {
    fn from(e: ServerRefused) -> Self {
        match e {
            ServerRefused::Address(e) => e.into(),
            ServerRefused::Discover(e) => e.into(),
            ServerRefused::Draft(e) => e.into(),
            ServerRefused::KeyEmpty => Self::with(id::SERVER_KEY_EMPTY, []),
            ServerRefused::KeyMissing { server } => {
                Self::with(id::SERVER_KEY_MISSING, [("server", server)])
            }
            ServerRefused::InUse { server } => Self::with(id::SERVER_IN_USE, [("server", server)]),
        }
    }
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

/// After any change to the servers: the engine is handed the providers and the catalogue
/// anew, and every open screen told, so a server added is offered at once and one removed is
/// gone.
pub(crate) fn hand_over(app: &AppHandle, state: &AppState) {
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
    shared::write(&state.paths.servers, servers).map_err(|e| AppError::new(id::SERVERS_WRITE, e))
}

/// The key a request to `address` carries ([`shared::key_for`]), the keychain read off the
/// window's thread.
async fn key_for(
    state: &AppState,
    asks_key: bool,
    typed: Option<String>,
    id: Option<&ProviderId>,
    address: &str,
) -> CmdResult<Option<ApiKey>> {
    let servers = lock(&state.servers).clone();
    let keys = state.keys.clone();
    let (id, address) = (id.cloned(), address.to_string());
    super::off_thread(move || {
        Ok(shared::key_for(
            &servers,
            asks_key,
            typed.as_deref(),
            id.as_ref(),
            &address,
            |server| keys.key(server),
        )?)
    })
    .await
}

/// Withdraws the consent given to send files to `provider`, a server whose address changed or
/// that was removed ([`shared::forget_consent`]): it is asked again before anything is sent
/// there.
fn forget_consent(state: &AppState, provider: &ProviderId) -> CmdResult<()> {
    let mut settings = lock(&state.settings);
    shared::forget_consent(
        provider,
        |p| state.meaning.forget_consent(p).map(|_| ()),
        &mut settings,
        &state.paths.settings,
    )
    .map_err(|e| match e {
        ConsentKept::Meaning(e) => e.into(),
        ConsentKept::Settings(e) => AppError::new(id::SETTINGS, e),
    })
}

/// The models of `provider` running work uses: a job's or workflow run's, and a preparation
/// for the search by meaning embedding with one (#373).
fn models_in_use(state: &AppState, provider: &ProviderId) -> CmdResult<Vec<String>> {
    let mut models = state.engine.models_in_use(provider)?;
    models.extend(state.meaning.models_in_use(provider));
    Ok(models)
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
/// embedding or speech model) with what it is, to be shown apart. With `another_computer`
/// (*This address leads to another computer*), it is said not to be on this computer. `search`
/// names a search the researcher asked for: a server that starts only when it is asked is waited
/// for, for a few minutes, and [`cancel_server_trial`] stops it. With none, as Settings opens or
/// before a job starts, no server is waited for more than a moment.
#[tauri::command]
pub async fn find_server(
    state: State<'_, AppState>,
    address: String,
    key: Option<String>,
    id: Option<ProviderId>,
    asks_key: bool,
    another_computer: bool,
    search: Option<String>,
) -> CmdResult<FoundServer> {
    let address = checked_address(&address)?;
    let key = key_for(&state, asks_key, key, id.as_ref(), &address).await?;
    let http = state.http.clone();
    let asked = move |patience| async move {
        shared::find(&http, &address, key.as_ref(), another_computer, patience).await
    };
    let found = match search {
        Some(search) => stoppable(&state, search, asked(Patience::ASKED_FOR))
            .await?
            .ok_or_else(|| AppError::with(id::SEARCH_STOPPED, []))?,
        None => asked(Patience::IN_PASSING).await,
    };
    Ok(lock(&state.servers).found(id.as_ref(), found?))
}

/// What `work` gives, run under `name`, by which [`cancel_server_trial`] stops it: none then.
async fn stoppable<T: Send + 'static>(
    state: &AppState,
    name: String,
    work: impl Future<Output = T> + Send + 'static,
) -> CmdResult<Option<T>> {
    let running = tokio::spawn(work);
    lock(&state.trials_running).insert(name.clone(), running.abort_handle());
    let outcome = running.await;
    lock(&state.trials_running).remove(&name);
    match outcome {
        Ok(done) => Ok(Some(done)),
        Err(e) if e.is_cancelled() => Ok(None),
        Err(e) => Err(AppError::new(id::INTERNAL, e)),
    }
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
    let config = shared::trial_config(&server, &address, key.is_some());
    let running = shared::run_trial(state.http.clone(), config, model.clone(), key);
    let tried = stoppable(&state, trial, running)
        .await?
        .ok_or_else(|| AppError::with(id::TRIAL_STOPPED, [("model", model.id.clone())]))?;
    Ok(shared::trial_outcome(
        &mut lock(&state.trials),
        &address,
        &model,
        tried,
    ))
}

/// Stops the trial `trial`, or the search for a server that has this name; its command then
/// fails as stopped.
#[tauri::command]
pub fn cancel_server_trial(state: State<'_, AppState>, trial: String) {
    if let Some(running) = lock(&state.trials_running).remove(&trial) {
        running.abort();
    }
}

/// Saves a server: a new one under a new id, or the server of the draft's id changed. Each
/// model does what its trial showed. A key typed is saved in the system's keychain; *This
/// server asks for a key* left off removes a key saved before. A server whose address changed,
/// or whose *This address leads to another computer* was ticked or unticked, is asked consent
/// for again. Refused while running work sends to the server, when its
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
    let current = lock(&state.servers).clone();
    // A job running on the server keeps sending to it page after page: its address, its way
    // of speaking and the models it uses stay until the job is paused or ends.
    let mut in_use = Ok(Vec::new());
    let prepared = {
        let trials = lock(&state.trials);
        shared::prepare_save(&current, server, key, &trials, |id| {
            in_use = models_in_use(&state, id);
            in_use.as_ref().cloned().unwrap_or_default()
        })
    };
    in_use?;
    let prepared = prepared?;
    let provider = prepared.saved.server.id.clone();
    let saved = super::off_thread(move || {
        let state = app.state::<AppState>();
        let provider = &prepared.saved.server.id;
        let keys = &state.keys;
        if let KeyStep::Save(typed) = &prepared.key {
            kalamu_shell::keychain::checked(typed)
                .map_err(|e| AppError::new(id::KEY_FORMAT, e))?;
        }
        prepared.publish(
            || forget_consent(&state, provider),
            || keys.before_replacement(provider),
            || keys.clear(provider),
            |key| keys.set(provider, key),
            |next| {
                write(&state, next)?;
                *lock(&state.servers) = next.clone();
                hand_over(&app, &state);
                Ok(())
            },
        )?;
        if prepared.key == KeyStep::Clear && let Err(e) = keys.clear(provider) {
            tracing::warn!(server = %provider, error = %e, "an old server key was left in the keychain");
        }
        Ok(prepared.saved.server)
    }).await?;
    tracing::info!(server = %provider, "a server of the researcher's own saved");
    Ok(saved)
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
    let current = lock(&state.servers).clone();
    let mut in_use = Ok(Vec::new());
    let removed = shared::prepare_remove(&current, &id, |id| {
        in_use = models_in_use(&state, id);
        in_use.as_ref().cloned().unwrap_or_default()
    });
    in_use?;
    let removed = removed?;
    removed.publish(
        || forget_consent(&state, &id),
        |next| {
            write(&state, next)?;
            *lock(&state.servers) = next.clone();
            Ok(())
        },
    )?;
    if removed.removed.key {
        let keys = state.keys.clone();
        let provider = id.clone();
        if let Err(e) = super::off_thread(move || keys.clear(&provider)).await {
            tracing::warn!(server = %id, error = %e, "a removed server's key left in the keychain");
        }
    }
    hand_over(&app, &state);
    tracing::info!(server = %id, "a server of the researcher's own removed");
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_providers::own::{ModelConfig, ServerConfig};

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
                another_computer: false,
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
        assert_eq!(load(&path), (OwnServers::default(), None));
        crate::settings::write_json(&path, &servers()).unwrap();
        assert_eq!(load(&path), (servers(), None));

        std::fs::write(&path, r#"{"servers": [{"id": "gemini"}]}"#).unwrap();
        // Where it went is returned, for the interface to say.
        let aside = dir.path().join("servers.json.bad");
        assert_eq!(load(&path), (OwnServers::default(), Some(aside.clone())));
        assert!(!path.exists());
        assert_eq!(
            std::fs::read_to_string(aside).unwrap(),
            r#"{"servers": [{"id": "gemini"}]}"#
        );
    }
}
