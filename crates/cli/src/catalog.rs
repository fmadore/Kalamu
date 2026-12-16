//! `models --refresh`: the model list checked for an update as Settings' *Check for an updated
//! model list* checks it (`headless::catalog`), kept in the data folder when it is newer than the
//! one in use, and handed to the engine with the researcher's servers merged in, so the models
//! listed after it are the new list's. Only Kalamu's repository is asked; nothing of the
//! researcher's is sent.

use serde_json::json;

use crate::exit::{CliError, Code};
use crate::headless::{self, catalog::RefreshError};
use crate::output::Out;
use crate::shell::Shell;

/// The list at `url` (the repository's, [`kalamu_catalog::UPDATE_URL`]) downloaded, checked and
/// kept when newer.
pub async fn refresh(shell: &Shell, url: &str, out: Out) -> Result<Code, CliError> {
    let http = kalamu_providers::client();
    let (text, downloaded) = match headless::catalog::download(&http, url).await {
        Ok(fetched) => fetched,
        Err(e @ RefreshError::Download(_)) => return Err(CliError::Other(e.to_string())),
        Err(e @ RefreshError::TooNew(_)) => {
            return Err(CliError::Other(format!(
                "the latest model list is for a newer version of Kalamu ({e}): update Kalamu to \
                 use it"
            )));
        }
        Err(e) => {
            tracing::warn!(error = %e, "the downloaded model list is set aside");
            return Err(CliError::Other(format!(
                "the latest model list from Kalamu's repository failed Kalamu's checks, so it is \
                 not used ({e}); the list in use stays"
            )));
        }
    };
    let current = shell.engine.catalog();
    let newer = downloaded.is_newer_than(&current);
    if newer {
        headless::catalog::keep(&shell.data.join("catalog.json"), &text);
        let servers = headless::servers::load(&shell.data.join("servers.json"));
        shell.engine.set_catalog(downloaded.with_servers(&servers));
    }
    let list = shell.engine.catalog();
    out.say(
        if newer {
            format!(
                "Model list updated: revision {}, from {}",
                list.revision, list.updated
            )
        } else {
            format!(
                "The model list is up to date: revision {}, from {}",
                list.revision, list.updated
            )
        },
        json!({
            "event": "catalog",
            "updated": newer,
            "revision": list.revision,
            "date": list.updated,
        }),
    );
    Ok(Code::Done)
}
