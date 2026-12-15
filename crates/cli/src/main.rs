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

mod choose;
mod commands;
mod exit;
mod jobs;
mod keys;
mod output;
mod pipelines;
mod prompts;
mod shell;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

use crate::commands::{ResumeAsked, RunAsked};
use crate::exit::{CliError, Code};
use crate::output::Out;
use crate::pipelines::NewPipeline;
use crate::prompts::NewPrompt;
use crate::shell::{Choices, Shell};

/// Kalamu's command line: make pipelines and prompts, run a pipeline on files, list jobs, export
/// results.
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
        /// The files to read, or public YouTube videos by their https:// link (results then
        /// need --out or a pipeline that names a folder).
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
    /// List the models Kalamu offers, your servers' among them, with their reasoning levels.
    Models {
        /// Only those for this task (text_extraction, audio_transcription, analysis…); the
        /// level a job of it starts at is starred.
        #[arg(long)]
        task: Option<String>,
    },
    /// List the saved pipelines, or show, make or delete one.
    Pipelines {
        #[command(subcommand)]
        action: Option<PipelinesAction>,
    },
    /// List the prompts, or show one, or make your own from a file.
    Prompts {
        #[command(subcommand)]
        action: Option<PromptsAction>,
        /// Only those for this task.
        #[arg(long)]
        task: Option<String>,
    },
}

#[derive(Subcommand)]
enum PipelinesAction {
    /// Show one pipeline: its model, prompt, reasoning, languages, formats and folder.
    Show {
        /// The pipeline, by name (any case) or id.
        pipeline: String,
    },
    /// Save a pipeline made of a model, a prompt and their settings, for `run`.
    New(Box<NewPipelineArgs>),
    /// Delete a saved pipeline; the jobs made with it keep what they ran.
    Delete {
        /// The pipeline, by name (any case) or id.
        pipeline: String,
    },
}

/// What `pipelines new` takes; boxed in [`PipelinesAction`], which is otherwise small.
#[derive(Args)]
struct NewPipelineArgs {
    /// The pipeline's name, as `run --pipeline` takes it.
    #[arg(long)]
    name: String,
    /// The model, as `models` lists it: its id, or provider/id.
    #[arg(long)]
    model: String,
    /// The task (text_extraction for OCR and HTR); the prompt's, or the model's only one,
    /// by default.
    #[arg(long)]
    task: Option<String>,
    /// The prompt, as `prompts` lists it: its id or name, or the end of a ready-made one's
    /// id (handwritten, printed, newspaper); the task's default otherwise.
    #[arg(long)]
    prompt: Option<String>,
    /// How much the model thinks, among the levels `models` lists for it; the task's
    /// suggestion otherwise.
    #[arg(long, value_name = "LEVEL")]
    reasoning: Option<String>,
    /// The document's languages (fr, ar…), repeated or separated by commas; detected
    /// otherwise.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    languages: Vec<String>,
    /// fast, or economy (batch) for the provider's batch service: about half the price,
    /// results within a day. Fast otherwise.
    #[arg(long, value_name = "PACE")]
    pace: Option<String>,
    /// The formats to write (txt, docx, alto, page-xml…), repeated or separated by commas;
    /// those New job ticks for the task otherwise.
    #[arg(long = "format", value_name = "FORMAT", value_delimiter = ',')]
    formats: Vec<String>,
    /// Write the results into this folder; beside the files read otherwise.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Replace the pipeline already saved under this name.
    #[arg(long)]
    replace: bool,
}

impl From<NewPipelineArgs> for NewPipeline {
    fn from(a: NewPipelineArgs) -> Self {
        Self {
            name: a.name,
            model: a.model,
            task: a.task,
            prompt: a.prompt,
            reasoning: a.reasoning,
            languages: a.languages,
            pace: a.pace,
            formats: a.formats,
            out: a.out,
            replace: a.replace,
        }
    }
}

#[derive(Subcommand)]
enum PromptsAction {
    /// Show a prompt's instructions and the message sent with each page.
    Show {
        /// The prompt: its id or name, or the end of a ready-made one's id.
        prompt: String,
        /// The task, when a name answers for several.
        #[arg(long)]
        task: Option<String>,
        /// Only the instructions, as `prompts new --from` reads them back.
        #[arg(long)]
        instructions: bool,
    },
    /// Save a prompt of your own, its instructions read from a text or Markdown file.
    New {
        /// The prompt's name, as `pipelines new --prompt` takes it.
        #[arg(long)]
        name: String,
        /// The task it is for (text_extraction for OCR and HTR).
        #[arg(long)]
        task: String,
        /// The file of instructions, sent as the system prompt; - for the standard input.
        #[arg(long, value_name = "FILE")]
        from: PathBuf,
        /// The prompt to start from, for the message sent with each page and an analysis's
        /// fields (handwritten for HTR); the task's default otherwise.
        #[arg(long, value_name = "PROMPT")]
        like: Option<String>,
        /// A file with the message sent with each page or segment; the starting prompt's
        /// otherwise.
        #[arg(long, value_name = "FILE")]
        request: Option<PathBuf>,
        /// A line saying what it is for, shown in the app's list.
        #[arg(long)]
        description: Option<String>,
        /// Replace your prompt already saved under this name.
        #[arg(long)]
        replace: bool,
    },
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
    let mut shell = Shell::open(&Choices {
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
        Command::Jobs => jobs::jobs(&shell, out),
        Command::Status { job } => jobs::status(&shell, &job, out),
        Command::Export { job, format, to } => jobs::export(&shell, &job, &format, &to, out),
        Command::Models { task } => commands::models(&shell, task.as_deref(), out),
        Command::Pipelines { action } => match action {
            None => pipelines::list(&shell, out),
            Some(PipelinesAction::Show { pipeline }) => pipelines::show(&shell, &pipeline, out),
            Some(PipelinesAction::New(asked)) => pipelines::new(&mut shell, (*asked).into(), out),
            Some(PipelinesAction::Delete { pipeline }) => {
                pipelines::delete(&mut shell, &pipeline, out)
            }
        },
        Command::Prompts { action, task } => match action {
            None => prompts::list(&shell, task.as_deref(), out),
            Some(PromptsAction::Show {
                prompt,
                task: t,
                instructions,
            }) => prompts::show(
                &shell,
                &prompt,
                t.as_deref().or(task.as_deref()),
                instructions,
                out,
            ),
            Some(PromptsAction::New {
                name,
                task,
                from,
                like,
                request,
                description,
                replace,
            }) => prompts::new(
                &shell,
                NewPrompt {
                    name,
                    task,
                    from,
                    like,
                    request,
                    description,
                    replace,
                },
                out,
            ),
        },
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
