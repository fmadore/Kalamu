//! `about`: what Settings › About says. This version, the data folder and the app's logs, and a
//! newer release when the model list in use names one (`Catalog::newer_release`, as the app
//! asks it). Nothing is asked of the network: `models --refresh` brings the newest list, which
//! names the newest release. The command line is never in a store's package, which keeps its
//! own copy up to date and must not offer one
//! ([decision](../../../docs/decisions/2026-12-15-the-command-line-in-the-app.md)).

use serde_json::json;

use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::Shell;

pub fn about(shell: &Shell, logs: &std::path::Path, out: Out) -> Result<Code, CliError> {
    let version = env!("CARGO_PKG_VERSION");
    let release = shell.engine.catalog().newer_release(version);
    out.say(
        format!(
            "Kalamu {version} (command line)\nData folder: {}\nLogs: {}",
            shell.data.display(),
            logs.display()
        ),
        json!({
            "event": "about",
            "version": version,
            "data_dir": shell.data,
            "logs_dir": logs,
            "newer_release": release,
        }),
    );
    if let Some(release) = &release {
        out.note(format!(
            "Kalamu {} is available: {}",
            release.version, release.url
        ));
    }
    Ok(Code::Done)
}
