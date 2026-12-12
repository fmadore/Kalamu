//! `kalamu-cli`: Kalamu without its window, for power users who script around it (#345). A
//! second shell beside the app, wired as the app is (`src-tauri/src/headless`, compiled into
//! both), on the same data folder and job database by default: jobs made here appear in the app
//! and the other way round. Everything goes through the engine, so a project kept on this
//! computer, consent to send, the spending ceilings and resuming hold here as in the app
//! ([decision](../../../docs/decisions/2026-12-12-a-command-line-beside-the-app.md)).
//!
//! Not shipped in the installers yet: built and tested on every system CI builds.

// The app's own launch code that needs no window, shared rather than copied.
#[path = "../../../src-tauri/src/headless/mod.rs"]
mod headless;

mod commands;
mod exit;
mod keys;
mod output;
mod shell;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use crate::commands::{ResumeAsked, RunAsked};
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::shell::{Choices, Shell};

/// Kalamu's command line: run a saved pipeline on files, list jobs, export results.
///
/// It uses the app's data folder and job database, and refuses to start while Kalamu (or another
/// kalamu-cli) is using them. Keys come from KALAMU_<PROVIDER>_API_KEY, then the system keychain
/// where Kalamu's Settings saved them.
#[derive(Parser)]
#[command(name = "kalamu-cli", version, about)]
struct Cli {
    /// Use this data folder instead of the app's.
    #[arg(long, global = true, value_name = "FOLDER")]
    data_dir: Option<PathBuf>,
    /// One JSON object a line, for scripts.
    #[arg(long, global = true)]
    json: bool,
    /// Read keys from the environment only, never from the system keychain.
    #[arg(long, global = true)]
    no_keychain: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run a saved pipeline on files, and follow the job until it ends.
    Run {
        /// The saved pipeline, by name (any case) or id.
        #[arg(long, short)]
        pipeline: String,
        /// The files to read.
        #[arg(required = true, value_name = "FILE")]
        files: Vec<PathBuf>,
        /// The job's name; the pipeline's by default.
        #[arg(long)]
        name: Option<String>,
        /// Write the results into this folder, rather than where the pipeline says.
        #[arg(long, value_name = "FOLDER")]
        out: Option<PathBuf>,
        /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
        #[arg(long, value_name = "USD")]
        ceiling: Option<f64>,
        /// Agree, for this run, to send the files to the providers the pipeline names.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// Go on with a paused or interrupted job where it stopped.
    Resume {
        /// The job's id, or its first characters as `jobs` lists them.
        job: String,
        /// A new ceiling for the job, in US dollars.
        #[arg(long, value_name = "USD")]
        ceiling: Option<f64>,
        /// Agree, for this run, to send the files to the job's providers.
        #[arg(long, visible_alias = "yes", short = 'y')]
        allow_send: bool,
    },
    /// List the jobs, newest first.
    Jobs,
    /// Say where one job stands.
    Status {
        /// The job's id, or its first characters as `jobs` lists them.
        job: String,
    },
    /// Write a job's results in one format, from what is stored: nothing is sent.
    Export {
        /// The job's id, or its first characters as `jobs` lists them.
        job: String,
        /// txt, markdown, docx, json, srt, vtt, csv, xlsx, searchable-pdf, alto or page-xml.
        format: String,
        /// The folder to write into; the current folder by default.
        #[arg(long, value_name = "FOLDER", default_value = ".")]
        to: PathBuf,
    },
    /// List the models Kalamu offers, your servers' among them.
    Models {
        /// Only those for this task (text_extraction, audio_transcription, analysis…).
        #[arg(long)]
        task: Option<String>,
    },
    /// List the saved pipelines.
    Pipelines,
}

#[tokio::main]
async fn main() -> ExitCode {
    // Errors on the standard error, never in the output a script reads; `RUST_LOG=warn` (or
    // `info`) says more, as the app's log does. What a command must say it says itself.
    let filter =
        tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "error".into());
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init();
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => {
            // `--help` and `--version` are not errors.
            let code = if e.use_stderr() {
                Code::Usage
            } else {
                Code::Done
            };
            let _ = e.print();
            return ExitCode::from(code.number());
        }
    };
    let out = Out { json: cli.json };
    match dispatch(cli, out).await {
        Ok(code) => ExitCode::from(code.number()),
        Err(e) => {
            let code = e.code().number();
            out.error(&e, code);
            ExitCode::from(code)
        }
    }
}

async fn dispatch(cli: Cli, out: Out) -> Result<Code, CliError> {
    let shell = Shell::open(&Choices {
        data_dir: cli.data_dir,
        keychain: !cli.no_keychain,
    })?;
    match cli.command {
        Command::Run {
            pipeline,
            files,
            name,
            out: folder,
            ceiling,
            allow_send,
        } => {
            commands::run(
                &shell,
                RunAsked {
                    pipeline,
                    files,
                    name,
                    out: folder,
                    ceiling: checked_ceiling(ceiling)?,
                    allow_send,
                },
                out,
            )
            .await
        }
        Command::Resume {
            job,
            ceiling,
            allow_send,
        } => {
            commands::resume(
                &shell,
                ResumeAsked {
                    job,
                    ceiling: checked_ceiling(ceiling)?,
                    allow_send,
                },
                out,
            )
            .await
        }
        Command::Jobs => commands::jobs(&shell, out),
        Command::Status { job } => commands::status(&shell, &job, out),
        Command::Export { job, format, to } => commands::export(&shell, &job, &format, &to, out),
        Command::Models { task } => commands::models(&shell, task.as_deref(), out),
        Command::Pipelines => commands::pipelines(&shell, out),
    }
}

/// A ceiling above nothing, as Start takes it.
fn checked_ceiling(ceiling: Option<f64>) -> Result<Option<f64>, CliError> {
    match ceiling {
        Some(c) if !(c.is_finite() && c > 0.0) => Err(CliError::Usage(
            "a ceiling is an amount above zero, in US dollars".into(),
        )),
        other => Ok(other),
    }
}
