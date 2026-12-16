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

mod about;
mod catalog;
mod choose;
mod commands;
mod copies;
mod diagnostics;
mod exit;
mod jobs;
mod keys;
mod output;
mod pipelines;
mod projects;
mod prompts;
mod settings;
mod shell;
mod spending;
mod storage;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};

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
    /// Run a saved pipeline on files, folders or a finished job's text, and follow the job
    /// until it ends; or, with --dry-run, only say what it would cost.
    Run(commands::RunArgs),
    /// Go on with a paused or interrupted job where it stopped.
    Resume(commands::ResumeArgs),
    /// Put a job's failed pieces back and follow it until it ends.
    Retry(commands::ResumeArgs),
    /// Give a job another name; the files it wrote keep theirs.
    Rename {
        /// The job's id, or its first characters as `jobs` lists them.
        job: String,
        /// Its new name.
        name: String,
    },
    /// Delete jobs and their results from Kalamu; the files they wrote stay on the disk.
    Delete(jobs::DeleteArgs),
    /// Write a job's text on the standard output, corrections included: what its .txt files
    /// hold.
    Text(jobs::TextArgs),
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
        /// Only this file of the job, by its name as `status` lists it.
        #[arg(long, value_name = "FILE")]
        source: Option<String>,
    },
    /// List the models Kalamu offers, your servers' among them, with their reasoning levels.
    Models {
        /// Only those for this task (text_extraction, audio_transcription, analysis…); the
        /// level a job of it starts at is starred.
        #[arg(long)]
        task: Option<String>,
        /// Check Kalamu's repository for an updated model list first, and keep it when newer.
        #[arg(long)]
        refresh: bool,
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
    /// List the projects, or show, make, change or delete one; its documents, collections,
    /// tags, memos, ties to jobs, project file and exports.
    Projects(projects::ProjectsArgs),
    /// List the settings, the app's, or change one.
    Settings {
        #[command(subcommand)]
        action: Option<settings::SettingsAction>,
    },
    /// What your work cost, by month, provider, model and project; or the ledger exported.
    Spending {
        #[command(subcommand)]
        action: Option<spending::SpendingAction>,
        /// Only this year.
        #[arg(long)]
        year: Option<i32>,
    },
    /// Which providers have a key, and where it comes from; or save, test or remove one.
    Keys {
        #[command(subcommand)]
        action: Option<keys::KeysAction>,
    },
    /// What the data folder takes, part by part; or unused answers and listening copies cleared.
    Storage {
        #[command(subcommand)]
        action: Option<storage::StorageAction>,
    },
    /// What a diagnostics file for a bug report holds; or the file saved.
    Diagnostics {
        #[command(subcommand)]
        action: Option<diagnostics::DiagnosticsAction>,
    },
    /// The job database's safety copies and their second place; or a copy brought in.
    Copies {
        #[command(subcommand)]
        action: Option<copies::CopiesAction>,
    },
    /// This version, its folders, and a newer release when the model list names one.
    About,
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

/// The stack the command line runs on. The system's own for a program's first thread (1 MB on
/// Windows) is too small for reading the arguments of this many subcommands and for the future
/// that holds each of them: `kalamu-cli --version` ended there with a stack overflow.
const STACK: usize = 16 * 1024 * 1024;

fn main() -> ExitCode {
    let ran = std::thread::Builder::new()
        .name("kalamu-cli".into())
        .stack_size(STACK)
        .spawn(|| {
            let runtime = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .thread_stack_size(STACK)
                .build()?;
            Ok::<_, std::io::Error>(runtime.block_on(Box::pin(run())))
        })
        .map(std::thread::JoinHandle::join);
    match ran {
        Ok(Ok(Ok(code))) => code,
        Ok(Ok(Err(e))) | Err(e) => {
            eprintln!("kalamu-cli could not start: {e}");
            ExitCode::from(Code::Error.number())
        }
        // A panic has already said what it was.
        Ok(Err(_)) => ExitCode::from(Code::Error.number()),
    }
}

async fn run() -> ExitCode {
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
    let keychain = !cli.no_keychain;
    let mut shell = Shell::open(&Choices {
        data_dir: cli.data_dir,
        keychain: !cli.no_keychain,
    })?;
    match cli.command {
        Command::Run(args) => commands::run(&shell, args.asked()?, out).await,
        Command::Resume(args) => commands::resume(&shell, args.asked()?, out).await,
        Command::Retry(args) => commands::retry(&shell, args.asked()?, out).await,
        Command::Rename { job, name } => jobs::rename(&shell, &job, &name, out),
        Command::Delete(args) => jobs::delete(&shell, args, out).await,
        Command::Text(args) => jobs::text(&shell, args, out),
        Command::Jobs => jobs::jobs(&shell, out),
        Command::Status { job } => jobs::status(&shell, &job, out),
        Command::Export {
            job,
            format,
            to,
            source,
        } => jobs::export(&shell, &job, &format, &to, source.as_deref(), out),
        Command::Models { task, refresh } => {
            if refresh {
                catalog::refresh(&shell, kalamu_catalog::UPDATE_URL, out).await?;
            }
            commands::models(&shell, task.as_deref(), out)
        }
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
        Command::Projects(asked) => projects::dispatch(&shell, asked, out),
        Command::Settings { action } => settings::dispatch(&mut shell, action, out),
        Command::Spending { action, year } => spending::dispatch(&shell, action, year, out),
        Command::Keys { action } => {
            let system = keys::SystemKeychain;
            let env = |name: &str| std::env::var(name).ok();
            let read = keys::CliKeys::new(keychain);
            let places = keys::KeyPlaces {
                keychain: keychain.then_some(&system as &dyn keys::Keychain),
                env: &env,
                keys: &read,
            };
            keys::dispatch(&shell, action, &places, &keys::read_typed, out).await
        }
        Command::Storage { action } => storage::dispatch(&shell, action, out),
        Command::Diagnostics { action } => {
            diagnostics::dispatch(&shell, action, &diagnostics::app_logs(&shell), out)
        }
        Command::Copies { action } => copies::dispatch(&shell, action, out),
        Command::About => about::about(&shell, &diagnostics::app_logs(&shell), out),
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
