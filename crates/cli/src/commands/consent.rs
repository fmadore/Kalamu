//! Consent to send, asked for one run, and a question asked at a terminal.

use kalamu_core::ProviderId;
use kalamu_engine::Engine;

use crate::exit::CliError;
use crate::output::Out;
use crate::session;
use crate::shell::Shell;

/// Whether the researcher, asked `question` at a terminal, says yes; never asked of a script
/// (`--json`, or no terminal), which says so with a flag instead.
pub(crate) fn confirmed(out: Out, question: &str) -> bool {
    if out.json || !session::stdin_is_tty() || !session::stderr_is_tty() {
        return false;
    }
    let Some(answer) = session::prompt_line(question, false) else {
        return false;
    };
    matches!(answer.trim(), "y" | "Y" | "yes" | "Yes")
}

/// Refuses to delete anything unless `yes` (`--yes`) or, at a terminal, the researcher's answer
/// to `question` agrees.
pub(crate) fn may_delete(out: Out, yes: bool, question: &str) -> Result<(), CliError> {
    if yes || confirmed(out, question) {
        return Ok(());
    }
    Err(CliError::Usage(
        "nothing deleted: run again with --yes to delete without being asked".into(),
    ))
}

/// Refuses work that would send files to a provider the researcher has not agreed to, unless
/// `allow_send` (`--allow-send`, `--yes`) or, at a terminal, their answer agrees for this run;
/// or that names a provider the engine does not know (a server since removed). Consent given in
/// the app's Settings counts here too; consent given here is for this run only, and never
/// written: the engine, which refuses the work itself without consent, is told it holds until
/// the command ends ([`Shell::agree_for_now`]). This asks first, to put the question at a
/// terminal and to say how to agree.
pub(crate) fn agree(
    shell: &Shell,
    providers: Vec<ProviderId>,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    let ask = kalamu_shell::consent::to_ask(&shell.engine, providers)?;
    if ask.is_empty() {
        return Ok(());
    }
    if !allow_send {
        let names = provider_names(&shell.engine, &ask);
        if !confirmed(
            out,
            &format!("This job sends your files to {names}. Send them? [y/N] "),
        ) {
            return Err(CliError::Consent(names));
        }
    }
    shell.agree_for_now(&ask);
    Ok(())
}

/// Of `providers`, those a watch was not agreed to when it started; what it was (`agreed`)
/// holds for this run of it too.
pub(crate) fn beside_agreed(
    shell: &Shell,
    mut providers: Vec<ProviderId>,
    agreed: &[ProviderId],
) -> Vec<ProviderId> {
    shell.agree_for_now(agreed);
    providers.retain(|provider| !agreed.contains(provider));
    providers
}

/// The providers' names as the catalogue gives them, a server of one's own by its name.
pub(crate) fn provider_names(engine: &Engine, ids: &[ProviderId]) -> String {
    let catalog = engine.catalog();
    ids.iter()
        .map(|id| {
            catalog
                .providers
                .iter()
                .find(|p| p.id == *id)
                .map_or_else(|| id.as_str().to_string(), |p| p.name.clone())
        })
        .collect::<Vec<_>>()
        .join(", ")
}
