//! What a watch makes sure of before it waits for files, in a `kalamu-cli` of its own as each of
//! its readings is (`watch --check`): the pipeline is there and can read now, and the researcher
//! agrees to where it sends. Asked again when a reading could not start, which tells a file
//! that cannot be read from a pipeline that no longer can.

use kalamu_catalog::CannotRun;
use kalamu_core::{OutputDestination, Pace, ProviderError, ProviderId, Reach, Task};
use kalamu_engine::{EngineError, NewJob};
use serde::{Deserialize, Serialize};

use super::WatchArgs;
use crate::commands::{beside_agreed, confirmed, provider_names};
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::session;
use crate::shell::Shell;

/// What the watch needs to know of its pipeline. The check writes it as one line of JSON for
/// the watch that started it: none of the events a script reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(crate) struct Plan {
    pub pipeline: String,
    pub name: String,
    pub task: Task,
    /// The models it reads with, by name.
    pub models: Vec<String>,
    /// The folder every result goes to; none when each goes beside what it was read from.
    pub results: Option<String>,
    /// Who its files leave this computer for, by name.
    pub sends_to: Vec<String>,
    /// Those the researcher agreed to for this watch only.
    pub agreed: Vec<ProviderId>,
    /// The most all its readings may spend.
    pub ceiling_usd: Option<f64>,
    /// Whether its models cost nothing, being on this computer.
    pub free: bool,
}

pub(crate) fn check(shell: &Shell, asked: &WatchArgs, out: Out) -> Result<Code, CliError> {
    let engine = &shell.engine;
    let pipeline = crate::pipelines::find(shell, &asked.pipeline)?;
    let setups = NewJob::from_pipeline(&pipeline, Vec::new()).setups;
    let catalog = engine.catalog();
    let (mut models, mut away) = (Vec::new(), Vec::new());
    for setup in &setups {
        let provider = engine.provider(&setup.provider)?;
        let model = catalog
            .model(&setup.provider, &setup.model)
            .map_or_else(|| setup.model.clone(), |model| model.name.clone());
        match engine.why_not(&setup.provider, &setup.model) {
            None => {}
            Some(CannotRun::KeyMissing) => {
                return Err(EngineError::MissingKey(setup.provider.to_string()).into());
            }
            Some(CannotRun::NotDownloaded) => {
                return Err(EngineError::NotReady(ProviderError::NotInstalled(model)).into());
            }
            Some(CannotRun::Unavailable) => {
                return Err(CliError::Other(format!("{model} cannot run here now")));
            }
        }
        if pipeline.settings.pace == Pace::Economy && provider.batches(pipeline.task, &setup.model)
        {
            return Err(CliError::Usage(format!(
                "“{}” reads at the economy pace, whose answers can take up to a day, and a watch \
                 waits for one reading before the next: give it a pipeline at the usual pace, or \
                 come back for the whole folder with `run --only-new`",
                pipeline.name
            )));
        }
        models.push(model);
    }
    let providers = NewJob::providers_of(&setups);
    for provider in &providers {
        if engine.provider(provider)?.reach() != Reach::ThisComputer && !away.contains(provider) {
            away.push(provider.clone());
        }
    }
    let results = match (&asked.out, &pipeline.destination) {
        (Some(folder), _) => Some(crate::kept_path(folder)?),
        (None, OutputDestination::Folder(folder)) => Some(folder.clone()),
        (None, OutputDestination::BesideSources) => None,
    };
    let plan = Plan {
        agreed: agreed(shell, providers, asked, out)?,
        pipeline: pipeline.id,
        name: pipeline.name,
        task: pipeline.task,
        models,
        results,
        free: away.is_empty(),
        sends_to: away
            .iter()
            .map(|id| provider_names(engine, std::slice::from_ref(id)))
            .collect(),
        ceiling_usd: crate::checked_ceiling(asked.ceiling)?.or(shell.settings.default_ceiling_usd),
    };
    let line = serde_json::to_string(&plan).map_err(|e| CliError::Other(e.to_string()))?;
    session::write_stdout_line(&line);
    Ok(Code::Done)
}

/// The providers the researcher agrees to for as long as the watch runs, beside those agreed to
/// in the app: said before (`--agreed`), or now, once for every file to come.
fn agreed(
    shell: &Shell,
    providers: Vec<ProviderId>,
    asked: &WatchArgs,
    out: Out,
) -> Result<Vec<ProviderId>, CliError> {
    let mut agreed: Vec<ProviderId> = asked.agreed.iter().map(ProviderId::new).collect();
    let others = beside_agreed(shell, providers, &agreed);
    let ask = kalamu_shell::consent::to_ask(&shell.engine, others)?;
    if !ask.is_empty() && !asked.allow_send {
        let names = provider_names(&shell.engine, &ask);
        if !confirmed(
            out,
            &format!(
                "Each new file in this folder will be sent to {names}. Agree for as long as this \
                 watch runs? [y/N] "
            ),
        ) {
            return Err(CliError::SendRefused(format!(
                "this watch sends each new file to {names}, which you have not agreed to in \
                 Kalamu: run again with --allow-send to agree for as long as it runs"
            )));
        }
    }
    agreed.extend(ask);
    Ok(agreed)
}
