//! A server's models tried (`servers try`, and each model `servers add` is given): the
//! small requests of the app's trial, their outcome said, and what a model earned kept.

use super::find::{found_at, read_key, say_found};
use super::save::{draft_of_found, draft_of_saved, save};
use super::*;

/// What a trial is handed of a model found.
pub(super) fn trial_model(model: &FoundServerModel) -> TrialModel {
    TrialModel {
        id: model.id.clone(),
        vision: model.vision,
        audio: model.audio,
        digest: model.digest.clone(),
        think: model.think,
        embeds: model.embeds,
        vector_length: model.vector_length,
        context: Some(model.context),
        think_values: model.think_values.clone(),
        decides: model.decides,
    }
}

/// Whether a model may be tried: one that writes answers, embeds or decides, run on this
/// server.
pub(super) fn triable(model: &FoundServerModel) -> bool {
    model.apart.is_none() && model.elsewhere.is_none()
}

/// Tries each of `models` in turn, saying what each did, until Ctrl+C; the trials are kept in
/// `trials`.
pub(super) async fn try_each(
    server: &TrialServer,
    models: &[&FoundServerModel],
    key: Option<&ApiKey>,
    trials: &mut Trials,
    reach: &Reach<'_>,
    out: Out,
) -> Result<(), CliError> {
    let config = shared::trial_config(server, &server.address, key.is_some());
    for model in models {
        out.note(format!(
            "Trying {} (this may take minutes while the server loads it)…",
            model.id
        ));
        let asked = trial_model(model);
        let tried = unless_stopped(shared::run_trial(
            reach.http.clone(),
            config.clone(),
            asked.clone(),
            key.cloned(),
        ))
        .await?;
        let trial = shared::trial_outcome(trials, &server.address, &asked, tried);
        say_trial(&model.id, &trial, out);
    }
    Ok(())
}

pub(super) fn say_trial(model: &str, trial: &ModelTrial, out: Out) {
    // What the server or the model said, which may run over several lines.
    let on_one_line = |words: &str| words.split_whitespace().collect::<Vec<_>>().join(" ");
    let human = match (&trial.failure, &trial.words) {
        (Some(code), words) => format!(
            "  {model}: did not answer ({code}{})",
            words
                .as_deref()
                .map_or_else(String::new, |w| format!(": {}", on_one_line(w)))
        ),
        (None, _) => {
            let reasons: Vec<String> = trial
                .reasons
                .iter()
                .map(|r| match &r.words {
                    Some(w) => format!("{}: {}", r.code, on_one_line(w)),
                    None => r.code.clone(),
                })
                .collect();
            format!(
                "  {model}: {}{}",
                abilities(Does {
                    reads: trial.reads_pages,
                    places: trial.places_text == Some(true),
                    fills: trial.fills_forms,
                    hears: trial.transcribes_audio,
                    embeds: trial.embeds,
                    decides: trial.decides.then_some(trial.decides_pictures),
                }),
                if reasons.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", reasons.join("; "))
                }
            )
        }
    };
    let mut line = json!({ "event": "model_tried", "model": model });
    if let (Some(line), Ok(Value::Object(trial))) =
        (line.as_object_mut(), serde_json::to_value(trial))
    {
        line.extend(trial);
    }
    out.say(human, line);
}

/// Whether what a trial kept (this run's or the one stored) earns the model a task.
pub(super) fn earned(trials: &Trials, address: &str, id: &str, stored: Option<&OwnModel>) -> bool {
    match trials.get(address, id) {
        Some(t) => {
            t.reads_pages || t.fills_forms || t.transcribes_audio || t.embeds.is_some() || t.decides
        }
        None => stored.is_some_and(|m| {
            m.tried_at.is_some()
                && (m.reads_pages
                    || m.fills_forms
                    || m.transcribes_audio
                    || m.embeds.is_some()
                    || m.decides)
        }),
    }
}

/// `servers try`: the server found again (at its new address, if one is given), the models
/// asked tried, and the server saved with every model whose trial, this one or the one
/// stored, earned it a task.
pub(super) async fn try_again(
    shell: &mut Shell,
    args: TryArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell)?;
    let current = saved(&servers, &args.server)?.clone();
    let address = match &args.address {
        Some(a) => checked_address(a).map_err(|e| refused(e.into()))?,
        None => current.address.clone(),
    };
    let asks_key = !args.no_key && (args.asks_key || args.new_key || current.key);
    let must_type = asks_key && (args.new_key || !servers.saved_key_goes_to(&current.id, &address));
    if must_type && reach.places.keychain.is_none() {
        return Err(CliError::Usage(
            "--no-keychain never touches the system keychain, where a server's key is saved: \
             run servers try without it"
                .into(),
        ));
    }
    let typed = if must_type {
        Some(read_key(reach, &current.name)?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        asks_key,
        typed.as_deref(),
        Some(&current.id),
        &address,
        |p| reach.places.keys.key(p),
    )
    .map_err(refused)?;
    let another_computer = if args.another_computer {
        true
    } else if args.this_computer {
        false
    } else {
        current.another_computer
    };
    let memory_gb = if args.no_memory {
        None
    } else {
        args.memory.or(current.memory_gb)
    };
    if args.memory.is_some() && !another_computer {
        return Err(CliError::Usage(
            "--memory is the memory of a server on another computer: add --another-computer".into(),
        ));
    }
    let found = found_at(
        &servers,
        Some(&current.id),
        &address,
        key.as_ref(),
        another_computer,
        reach,
        out,
    )
    .await?;
    say_found(&found, out);
    let dropped: BTreeSet<&str> = args.drop.iter().map(|m| m.trim()).collect();
    let kept: Vec<&OwnModel> = current
        .models
        .iter()
        .filter(|m| !dropped.contains(m.id.as_str()))
        .collect();
    let same_place = found.address == current.address && found.dialect == current.dialect;
    // Every model kept is tried at a new address, its stored trial being another place's.
    let mut asked: Vec<String> = args.models.iter().map(|m| m.trim().to_string()).collect();
    if asked.is_empty() || !same_place {
        for model in &kept {
            if !asked.contains(&model.id) {
                asked.push(model.id.clone());
            }
        }
    }
    let mut to_try = Vec::new();
    for name in &asked {
        match found.models.iter().find(|m| &m.id == name) {
            Some(model) if triable(model) => to_try.push(model),
            Some(model) => {
                return Err(CliError::Usage(format!(
                    "{} writes no answer Kalamu can use and embeds no text: it cannot be tried",
                    model.id
                )));
            }
            None if kept.iter().any(|m| &m.id == name) => out.say(
                format!("  {name}: no longer on the server, taken off"),
                json!({ "event": "model_gone", "model": name }),
            ),
            None => {
                return Err(CliError::NotFound(format!(
                    "the server has no model named {name}: `kalamu-cli servers find` lists them"
                )));
            }
        }
    }
    let name = args.name.unwrap_or_else(|| current.name.clone());
    let server = TrialServer {
        id: Some(current.id.clone()),
        name: name.clone(),
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key,
    };
    let mut trials = Trials::default();
    try_each(&server, &to_try, key.as_ref(), &mut trials, reach, out).await?;
    let stored = |id: &str| {
        same_place
            .then(|| kept.iter().find(|m| m.id == id).copied())
            .flatten()
    };
    let mut models = Vec::new();
    for model in &kept {
        if found.models.iter().any(|m| m.id == model.id)
            && earned(&trials, &found.address, &model.id, stored(&model.id))
        {
            models.push(draft_of_saved(model));
        } else if found.models.iter().any(|m| m.id == model.id) {
            out.say(
                format!("  {}: earned no task in its trial, taken off", model.id),
                json!({ "event": "model_left_out", "model": model.id }),
            );
        }
    }
    for model in &to_try {
        if !kept.iter().any(|m| m.id == model.id)
            && earned(&trials, &found.address, &model.id, None)
        {
            models.push(draft_of_found(model));
        }
    }
    if models.is_empty() {
        return Err(CliError::Other(
            "no model would be left on the server: nothing is saved (`kalamu-cli servers \
             remove` removes it)"
                .into(),
        ));
    }
    let draft = ServerDraft {
        id: Some(current.id.clone()),
        name,
        address: found.address.clone(),
        dialect: found.dialect,
        asks_key,
        at_once: args.at_once.unwrap_or(current.at_once),
        models,
        another_computer,
        memory_gb,
    };
    save(shell, &servers, draft, typed, &trials, reach, out)
}
