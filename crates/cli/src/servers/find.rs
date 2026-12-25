//! A server asked what it is and what models it has (`servers find`), with the key typed or
//! saved, as Settings' *Find the models* asks it.

use std::time::Duration;

use kalamu_providers::own::Patience;

use super::*;

/// The key typed for a server, checked as Settings checks one; never said back.
pub(super) fn read_key(reach: &Reach<'_>, name: &str) -> Result<String, CliError> {
    let typed = (reach.typed)(name)?;
    let key = keychain::checked(&typed)
        .map_err(|refused| CliError::Usage(format!("the key is refused: {refused}")))?;
    Ok(key.to_string())
}

/// How long a server is waited for before the terminal is told why it takes long.
const IN_SILENCE: Duration = Duration::from_secs(10);

/// The server at `address`, the models already added marked, with the key it was given, said
/// on another computer when `another_computer`. One that starts only when it is asked is waited
/// for, until Ctrl+C.
pub(super) async fn found_at(
    servers: &OwnServers,
    editing: Option<&ProviderId>,
    address: &str,
    key: Option<&ApiKey>,
    another_computer: bool,
    reach: &Reach<'_>,
    out: Out,
) -> Result<FoundServer, CliError> {
    let asked = shared::find(
        reach.http,
        address,
        key,
        another_computer,
        Patience::ASKED_FOR,
    );
    tokio::pin!(asked);
    let found = unless_stopped(async {
        if let Ok(found) = tokio::time::timeout(IN_SILENCE, &mut asked).await {
            return found;
        }
        out.note(
            "No answer yet: a server that starts only when it is asked can take a few minutes. \
             Ctrl+C stops.",
        );
        asked.await
    })
    .await?
    .map_err(refused)?;
    Ok(servers.found(editing, found))
}

pub(super) fn say_found(found: &FoundServer, out: Out) {
    out.say(
        format!(
            "{} at {}{}{}",
            match found.dialect {
                kalamu_core::Dialect::Ollama => "Ollama",
                kalamu_core::Dialect::OpenAi => "An OpenAI-style server",
            },
            found.address,
            found
                .version
                .as_deref()
                .map_or_else(String::new, |v| format!(" (version {v})")),
            if found.this_computer {
                ", on this computer"
            } else if found.another_computer && found.address_here {
                ", on another computer"
            } else {
                ""
            }
        ),
        json!({
            "event": "server_found",
            "dialect": found.dialect,
            "address": found.address,
            "version": found.version,
            "host": found.host,
            "this_computer": found.this_computer,
            "another_computer": found.another_computer,
        }),
    );
    for model in &found.models {
        let mut words = Vec::new();
        if model.embeds {
            words.push("embeds texts".to_string());
        }
        if model.vision == Some(true) {
            words.push("says it reads pictures".to_string());
        }
        if model.decides {
            words.push("says it is a decision model".to_string());
        }
        if let Some(apart) = model.apart {
            words.push(format!("cannot be tried ({apart:?})").to_lowercase());
        }
        if let Some(elsewhere) = &model.elsewhere {
            words.push(format!("runs at {elsewhere}, cannot be tried"));
        }
        if model.added {
            words.push("already added".into());
        }
        let mut line = json!({ "event": "found_model" });
        if let (Some(line), Ok(Value::Object(model))) =
            (line.as_object_mut(), serde_json::to_value(model))
        {
            line.extend(model);
        }
        out.say(
            format!(
                "  {}{}",
                model.id,
                if words.is_empty() {
                    String::new()
                } else {
                    format!(": {}", words.join(", "))
                }
            ),
            line,
        );
    }
}

/// `servers find`: what the server says, nothing tried, nothing saved.
pub(super) async fn find(
    shell: &Shell,
    args: FindArgs,
    reach: &Reach<'_>,
    out: Out,
) -> Result<Code, CliError> {
    let servers = servers(shell)?;
    let address = checked_address(&args.address).map_err(|e| refused(e.into()))?;
    // A server saved at this address with its key is asked with it.
    let editing = servers
        .servers
        .iter()
        .find(|s| s.address == address)
        .map(|s| s.id.clone());
    let typed = if args.asks_key
        && !editing
            .as_ref()
            .is_some_and(|id| servers.saved_key_goes_to(id, &address))
    {
        Some(read_key(reach, "server")?)
    } else {
        None
    };
    let key = shared::key_for(
        &servers,
        args.asks_key,
        typed.as_deref(),
        editing.as_ref(),
        &address,
        |p| reach.places.keys.key(p),
    )
    .map_err(refused)?;
    // Where a server saved at this address leads, as its box says.
    let another_computer = editing
        .as_ref()
        .and_then(|id| servers.server(id))
        .is_some_and(|s| s.another_computer);
    let found = found_at(
        &servers,
        editing.as_ref(),
        &address,
        key.as_ref(),
        another_computer,
        reach,
        out,
    )
    .await?;
    say_found(&found, out);
    Ok(Code::Done)
}
