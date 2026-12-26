//! A server added, saved and removed (`servers add`, `servers remove`): the draft made from
//! what was found and tried, the consent given to a changed destination withdrawn first, the
//! key and the list published in `kalamu_shell::servers`'s order.

use super::find::{found_at, read_key, say_found};
use super::trial::{earned, triable, try_each};
use super::*;

pub(super) fn draft_of_found(model: &FoundServerModel) -> ModelDraft {
    ModelDraft {
        id: model.id.clone(),
        context: model.context,
        max_output: model.max_output,
        input_per_mtok: None,
        output_per_mtok: None,
        image_max_side: Some(model.image_max_side),
    }
}

pub(super) fn draft_of_saved(model: &OwnModel) -> ModelDraft {
    ModelDraft {
        id: model.id.clone(),
        context: model.context,
        max_output: model.max_output,
        input_per_mtok: model.input_per_mtok,
        output_per_mtok: model.output_per_mtok,
        image_max_side: Some(model.image_max_side),
    }
}

/// `servers add`: found, each model tried, the server saved with those that earned a task.
pub(super) async fn add(
    shell: &mut Shell,
    args: AddArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell)?;
    let address = checked_address(&args.address).map_err(|e| refused(e.into()))?;
    if args.asks_key && reach.places.keychain.is_none() {
        return Err(CliError::Usage(
            "--no-keychain never touches the system keychain, where a server's key is saved: \
             run servers add without it"
                .into(),
        ));
    }
    let typed = if args.asks_key {
        Some(read_key(reach, &args.name)?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        args.asks_key,
        typed.as_deref(),
        None,
        &address,
        |_| None,
    )
    .map_err(refused)?;
    let found = found_at(
        &servers,
        None,
        &address,
        key.as_ref(),
        args.another_computer,
        reach,
        out,
    )
    .await?;
    say_found(&found, out);
    let chosen = chosen(&found, &args.models)?;
    let server = TrialServer {
        id: None,
        name: args.name.trim().to_string(),
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key: args.asks_key,
    };
    let mut trials = Trials::default();
    try_each(&server, &chosen, key.as_ref(), &mut trials, reach, out).await?;
    let models: Vec<ModelDraft> = chosen
        .iter()
        .filter(|m| earned(&trials, &found.address, &m.id, None))
        .map(|m| draft_of_found(m))
        .collect();
    if models.is_empty() {
        return Err(CliError::Other(
            "no model earned a task in its trial: nothing is saved".into(),
        ));
    }
    let draft = ServerDraft {
        id: None,
        name: args.name,
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key: args.asks_key,
        at_once: args.at_once,
        models,
        another_computer: args.another_computer,
        memory_gb: args.memory,
    };
    save(shell, &servers, draft, typed, &trials, reach, out)
}

/// The models of `found` to try: those named, each on the server and triable, or every
/// triable one.
pub(super) fn chosen<'a>(
    found: &'a FoundServer,
    named: &[String],
) -> Result<Vec<&'a FoundServerModel>, CliError> {
    if named.is_empty() {
        let all: Vec<&FoundServerModel> = found.models.iter().filter(|m| triable(m)).collect();
        if all.is_empty() {
            return Err(CliError::Other(
                "the server lists no model Kalamu can try: nothing is saved".into(),
            ));
        }
        return Ok(all);
    }
    named
        .iter()
        .map(|name| {
            let model = found
                .models
                .iter()
                .find(|m| m.id == name.trim())
                .ok_or_else(|| {
                    CliError::NotFound(format!(
                        "the server has no model named {name}: `kalamu-cli servers find` lists \
                         them"
                    ))
                })?;
            if triable(model) {
                Ok(model)
            } else {
                Err(CliError::Usage(format!(
                    "{} writes no answer Kalamu can use and embeds no text: it cannot be tried",
                    model.id
                )))
            }
        })
        .collect()
}

/// The models of `provider` work running now sends to: a job's or a workflow run's, and a
/// preparation for the search by meaning embedding with one. Standing alone, the command line
/// runs no job while it changes a server, so this is nothing; handed to the open app, it is
/// what the app's engine and its search by meaning run, as the app's own *Save* asks.
pub(super) fn in_use(shell: &Shell, provider: &ProviderId) -> Result<Vec<String>, CliError> {
    let mut models = shell.engine.models_in_use(provider)?;
    if let Some(meaning) = &shell.meaning {
        models.extend(meaning.models_in_use(provider));
    }
    Ok(models)
}

/// Withdraw any lapsed consent before saving the key and publishing the change in `servers.json`.
pub(super) fn save(
    shell: &mut Shell,
    current: &OwnServers,
    draft: ServerDraft,
    typed: Option<String>,
    trials: &Trials,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let mut busy = Ok(Vec::new());
    let prepared = shared::prepare_save(current, draft, typed, trials, |id| {
        busy = in_use(shell, id);
        busy.as_ref().cloned().unwrap_or_default()
    });
    busy?;
    let prepared = prepared.map_err(refused)?;
    let provider = prepared.saved.server.id.clone();
    // The shell is borrowed twice, in turn: by the consent withdrawn, then by the list written.
    let shell = std::cell::RefCell::new(shell);
    let keys = || {
        reach.places.keychain.ok_or_else(|| {
            CliError::Usage(
                "--no-keychain never touches the system keychain, where a server's key is saved"
                    .into(),
            )
        })
    };
    let failed = |e: String| {
        CliError::Other(format!(
            "the server's keychain entry could not be updated: {e}"
        ))
    };
    prepared.publish(
        || forget_consent(&mut shell.borrow_mut(), &provider),
        || keys()?.read(&provider).map_err(failed),
        || keys()?.remove(&provider).map_err(failed),
        |key| keys()?.save(&provider, key).map_err(failed),
        |next| shell.borrow().publish_servers(current, next),
    )?;
    if prepared.key == KeyStep::Clear {
        clear_key(&provider, reach, out);
    }
    if prepared.saved.consent_lapses() {
        out.note(if prepared.saved.address_changed() {
            "The address changed: Kalamu asks again before sending anything there."
        } else {
            "Where the address leads changed: Kalamu asks again before sending anything there."
        });
    }
    tracing::info!(server = %provider, "a server of the researcher's own saved");
    say_server(&prepared.saved.server, "server_saved", out);
    Ok(Code::Done)
}

/// A server's key removed from the keychain; one that cannot be is said, not fatal.
pub(super) fn clear_key(provider: &ProviderId, reach: &Reach<'_>, out: Out) {
    let cleared = match reach.places.keychain {
        Some(keychain) => keychain.remove(provider),
        None => Err("--no-keychain".into()),
    };
    if let Err(e) = cleared {
        tracing::warn!(server = %provider, error = %e, "a server key was left in the keychain");
        out.note(format!(
            "Its key could not be removed from the system keychain ({e}): remove it there."
        ));
    }
}

/// The consent given to send to `provider` withdrawn, files and the search by meaning's text.
pub(super) fn forget_consent(shell: &mut Shell, provider: &ProviderId) -> Result<(), CliError> {
    // The search by meaning's first, as `kalamu_shell::servers::forget_consent` orders them:
    // the open app's own, so that what another command was agreed to for now goes with it.
    match &shell.meaning {
        Some(meaning) => {
            meaning
                .forget_consent(provider)
                .map_err(|e| CliError::Other(e.to_string()))?;
        }
        None => {
            shell.store.withdraw_consent(provider)?;
        }
    }
    // Inside the open app the settings in hand may already be behind the app's: asked of the
    // settings as they are in its turn. Standing alone, nothing is written for nothing.
    if shell.host.is_none() && !shell.settings.ai_consent.contains(provider) {
        return Ok(());
    }
    shell.change_settings(|now| {
        let mut next = now.clone();
        next.ai_consent.retain(|p| p != provider);
        Ok(next)
    })
}

/// `servers remove`: asked at a terminal, `--yes` in a script.
pub(super) fn remove(
    shell: &mut Shell,
    asked: &str,
    yes: bool,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell)?;
    let server = saved(&servers, asked)?.clone();
    if !yes
        && !crate::commands::confirmed(
            out,
            &format!(
                "Remove “{}”, its key and the consent given to it? Its jobs and results stay. \
                 [y/N] ",
                server.name
            ),
        )
    {
        return Err(CliError::Usage(format!(
            "“{}” not removed: run again with --yes to remove it",
            server.name
        )));
    }
    let mut busy = Ok(Vec::new());
    let removed = shared::prepare_remove(&servers, &server.id, |id| {
        busy = in_use(shell, id);
        busy.as_ref().cloned().unwrap_or_default()
    });
    busy?;
    let to_remove = removed.map_err(refused)?;
    let removed = &to_remove.removed;
    {
        let shell = std::cell::RefCell::new(&mut *shell);
        to_remove.publish(
            || forget_consent(&mut shell.borrow_mut(), &removed.id),
            |next| shell.borrow().publish_servers(&servers, next),
        )?;
    }
    if removed.key {
        clear_key(&removed.id, reach, out);
    }
    tracing::info!(server = %removed.id, "a server of the researcher's own removed");
    out.say(
        format!("Removed “{}”; its jobs and results stay", removed.name),
        json!({ "event": "server_removed", "id": removed.id, "name": removed.name }),
    );
    Ok(Code::Done)
}
