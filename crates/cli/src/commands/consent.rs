//! Consent to send, asked for one run, and a question asked at a terminal.

use std::io::{BufRead, IsTerminal, Write};

use kalamu_core::ProviderId;
use kalamu_engine::Engine;

use crate::exit::CliError;
use crate::output::Out;
use crate::shell::Shell;

/// Whether the researcher, asked `question` at a terminal, says yes; never asked of a script
/// (`--json`, or no terminal), which says so with a flag instead.
pub(crate) fn confirmed(out: Out, question: &str) -> bool {
    if out.json || !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return false;
    }
    eprint!("{question}");
    let _ = std::io::stderr().flush();
    let mut answer = String::new();
    let _ = std::io::stdin().lock().read_line(&mut answer);
    matches!(answer.trim(), "y" | "Y" | "yes" | "Yes")
}

/// Refuses work that would send files to a provider the researcher has not agreed to, unless
/// `allow_send` (`--allow-send`, `--yes`) or, at a terminal, their answer agrees for this run;
/// or that names a provider the engine does not know (a server since removed). Consent given in
/// the app's Settings counts here too; consent given here is for this run only, and never
/// written.
pub(crate) fn agree(
    shell: &Shell,
    providers: Vec<ProviderId>,
    allow_send: bool,
    out: Out,
) -> Result<(), CliError> {
    for provider in &providers {
        shell.engine.provider(provider)?;
    }
    let ask = shell
        .engine
        .unconsented(&shell.settings.ai_consent, providers);
    if ask.is_empty() || allow_send {
        return Ok(());
    }
    let names = provider_names(&shell.engine, &ask);
    if confirmed(
        out,
        &format!("This job sends your files to {names}. Send them? [y/N] "),
    ) {
        return Ok(());
    }
    Err(CliError::Consent(names))
}

/// The providers' names as the catalogue gives them, a server of one's own by its name.
pub(super) fn provider_names(engine: &Engine, ids: &[ProviderId]) -> String {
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
