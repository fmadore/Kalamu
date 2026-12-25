//! The analyses the app starts from somewhere other than New job, made by the same code
//! (`kalamu_engine::interview_job` and `screening_job`, through `crates/shell/src/starts.rs`):
//! *Analyse this interview* on a finished job's transcript (`kalamu-cli interview`) or on a
//! document's pseudonymised copy (`projects pseudonyms <project> analyse`), and *Which of these
//! speak of my question?* on a project's documents (`projects screen`). Each is refused as the
//! app refuses it: a project kept on this computer first, then a text too long for the model,
//! then consent for this run, and the job stops at its ceiling.

use clap::Args;
use kalamu_catalog::{Catalog, ModelInfo, SetupChoice};
use kalamu_core::{INTERVIEW_PRESETS, LanguageChoice, ProjectId, SourceFile, Task};
use kalamu_engine::{InterviewAsk, NewJob, ScreeningAsk};
use serde_json::json;

use crate::choose;
use crate::commands::{self, Begin, TextOf, Unreachable};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::shell::Shell;

/// What `interview` takes.
#[derive(Args)]
pub struct InterviewArgs {
    /// The finished job whose transcript to analyse, by its id or its first characters as
    /// `jobs` lists them.
    job: String,
    /// The set-up of a comparison whose text to read, by label or id.
    #[arg(long, value_name = "SETUP")]
    setup: Option<String>,
    /// Only this file of the job, by its name as `status` lists it.
    #[arg(long, value_name = "FILE")]
    source: Option<String>,
    /// The project the analysis is made for and tied to, as when the app's dialog is opened
    /// from it: by name (any case) or the first characters of its id.
    #[arg(long, value_name = "PROJECT")]
    project: Option<String>,
    #[command(flatten)]
    how: InterviewHow,
}

/// How an interview is analysed, as the app's *Analyse this interview* dialog asks it.
#[derive(Args, Debug, Default, Clone)]
pub struct InterviewHow {
    /// The research question the analysis reads the interview for.
    #[arg(long)]
    pub question: Option<String>,
    /// A theme you already have in mind, repeated for each.
    #[arg(long = "theme", value_name = "THEME")]
    pub themes: Vec<String>,
    /// The prompt: a ready-made interview prompt (interview, interview_emic,
    /// interview_interactional, interview_life_history, interview_focus_group,
    /// quasi_identifiers) or a description you kept, by id or name; the interview prompt
    /// otherwise.
    #[arg(long, value_name = "PROMPT")]
    pub prompt: Option<String>,
    /// Also look for what goes against the analysis's own reading.
    #[arg(long)]
    pub counter_reading: bool,
    #[command(flatten)]
    pub go: Go,
}

/// The model, the languages, the job's name and how it is started, as each start takes them.
#[derive(Args, Debug, Default, Clone)]
pub struct Go {
    /// The model, as `models` lists it; the one the app's dialog starts with otherwise.
    #[arg(long, value_name = "MODEL")]
    pub model: Option<String>,
    /// The languages to answer in (fr, ar…), repeated or separated by commas; the text's own
    /// otherwise.
    #[arg(long = "language", value_name = "CODE", value_delimiter = ',')]
    pub languages: Vec<String>,
    /// The job's name; the app's otherwise.
    #[arg(long)]
    pub name: Option<String>,
    /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    pub ceiling: Option<f64>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the text to the model's provider.
    #[arg(long, visible_alias = "yes", short = 'y')]
    pub allow_send: bool,
    /// Say the estimate, then stop: no job is made and nothing is sent.
    #[arg(long)]
    pub dry_run: bool,
}

/// `kalamu-cli interview`: a finished job's transcript, frozen as the app's dialog freezes it,
/// analysed with the interview prompt and the researcher's question.
pub async fn interview_of_job(
    shell: &Shell,
    asked: InterviewArgs,
    out: Out,
) -> Result<Code, CliError> {
    let project = match &asked.project {
        Some(p) => Some(project_id(shell, p)?),
        None => None,
    };
    let sources = commands::frozen(
        shell,
        &TextOf {
            job: asked.job,
            setup: asked.setup,
            source: asked.source,
        },
        out,
    )?;
    interview(
        shell,
        sources,
        asked.how,
        project,
        kalamu_core::INTERVIEW_PRESET,
        out,
    )
    .await
}

/// An interview's analysis of `sources`, made by the engine of what was chosen, refused,
/// started and followed; tied to `project` when it was made for one.
pub async fn interview(
    shell: &Shell,
    sources: Vec<SourceFile>,
    how: InterviewHow,
    project: Option<ProjectId>,
    default_prompt: &str,
    out: Out,
) -> Result<Code, CliError> {
    let (prompt, kept) = interview_prompt(shell, how.prompt.as_deref(), default_prompt)?;
    if kept && how.question.is_some() {
        return Err(CliError::Usage(
            "a kept description holds its own question: leave out --question, or use a \
             ready-made prompt"
                .into(),
        ));
    }
    let languages = choose::languages(&how.go.languages)?;
    let catalog = shell.engine.catalog();
    let setup = setup_for(
        shell,
        &catalog,
        &prompt,
        how.go.model.as_deref(),
        &sources,
        &languages,
    )?;
    let ask = InterviewAsk {
        sources,
        setup,
        prompt,
        question: how.question.unwrap_or_default(),
        themes: how.themes.join("\n"),
        counter_reading: how.counter_reading,
        languages,
        name: None,
    };
    let new = kalamu_shell::starts::interview_job(&shell.engine, &shell.settings, &ask);
    start(shell, new, project, how.go, out).await
}

/// *Which of these speak of my question?* on `sources`, the texts of a project's documents: a
/// text too long for the model is left out and said, as the app's dialog leaves it out.
pub async fn screening(
    shell: &Shell,
    sources: Vec<SourceFile>,
    question: &str,
    go: Go,
    project: ProjectId,
    out: Out,
) -> Result<Code, CliError> {
    if question.trim().is_empty() {
        return Err(CliError::Usage(
            "say what you are looking for with --question".into(),
        ));
    }
    let languages = choose::languages(&go.languages)?;
    let catalog = shell.engine.catalog();
    let setup = setup_for(
        shell,
        &catalog,
        kalamu_core::SCREENING_PRESET,
        go.model.as_deref(),
        &sources,
        &languages,
    )?;
    let mut ask = ScreeningAsk {
        sources,
        setup,
        question: question.to_string(),
        languages,
    };
    let new = kalamu_shell::starts::screening_job(&shell.engine, &shell.settings, &ask);
    let estimate = commands::estimate(shell, &new);
    let long: Vec<_> = estimate.rows.iter().flat_map(|r| &r.too_long).collect();
    if !long.is_empty() {
        for l in &long {
            out.say(
                format!("“{}” is too long for {}: left out", l.file, ask.setup.model),
                json!({ "event": "left_out", "file": l.file, "why": "too_long" }),
            );
        }
        ask.sources
            .retain(|s| !long.iter().any(|l| l.source == s.id));
        if ask.sources.is_empty() {
            return Err(CliError::Usage(format!(
                "every text is too long for {}: choose another with --model",
                ask.setup.model
            )));
        }
    }
    let new = kalamu_shell::starts::screening_job(&shell.engine, &shell.settings, &ask);
    start(shell, new, Some(project), go, out).await
}

/// The prompt an interview runs with, and whether it is a description the researcher kept: a
/// ready-made interview prompt, or one of the researcher's own analysis prompts.
fn interview_prompt(
    shell: &Shell,
    asked: Option<&str>,
    default: &str,
) -> Result<(String, bool), CliError> {
    let Some(asked) = asked else {
        return Ok((default.to_string(), false));
    };
    let prompts: Vec<_> = shell
        .engine
        .with_prompts(|p| p.list(Some(Task::Analysis)))
        .into_iter()
        .filter(|p| !p.builtin || INTERVIEW_PRESETS.contains(&p.id.as_str()))
        .collect();
    let chosen = choose::prompt(&prompts, asked, &[Task::Analysis])?;
    Ok((chosen.id, !chosen.builtin))
}

/// The set-up the app's dialog opens for `prompt`: the model named, or the one it starts with
/// (`Catalog::new_choice`, among the models that can run).
fn setup_for(
    shell: &Shell,
    catalog: &Catalog,
    prompt: &str,
    model: Option<&str>,
    sources: &[SourceFile],
    languages: &LanguageChoice,
) -> Result<SetupChoice, CliError> {
    let needs = kalamu_catalog::needs_of(Task::Analysis, sources);
    match model {
        Some(asked) => {
            let model = choose::model(catalog, asked)?;
            if !model.does(Task::Analysis) {
                return Err(CliError::Usage(format!(
                    "{} does not analyse texts: `kalamu-cli models --task analysis` lists those \
                     that do",
                    model.id
                )));
            }
            Ok(catalog.choice_of(Task::Analysis, &model.provider, &model.id, Some(prompt)))
        }
        None => {
            let usable = |m: &ModelInfo| shell.engine.can_run(&m.provider, &m.id, languages);
            let choice = catalog.new_choice(Task::Analysis, Some(prompt), &needs, &usable, &[]);
            if choice.model.is_empty() {
                return Err(CliError::Usage(
                    "no model analyses texts: `kalamu-cli models --task analysis` lists them"
                        .into(),
                ));
            }
            Ok(choice)
        }
    }
}

/// A start's job refused as the app refuses it, then made, tied to its project, started and
/// followed: a project kept on this computer first, then (past the estimate of `--dry-run`) a
/// text too long for the model, then consent for this run.
async fn start(
    shell: &Shell,
    mut new: NewJob,
    project: Option<ProjectId>,
    go: Go,
    out: Out,
) -> Result<Code, CliError> {
    let ceiling = crate::checked_ceiling(go.ceiling)?;
    if let Some(name) = go.name.filter(|n| !n.trim().is_empty()) {
        new.name = name;
    }
    shell.engine.check_kept_new(&new, project)?;
    let what = new
        .setups
        .iter()
        .map(|s| format!("{}/{}", s.provider.as_str(), s.model))
        .collect::<Vec<_>>()
        .join(" and ");
    if go.dry_run {
        return commands::estimate_only(shell, &new, (&what, None), out);
    }
    let estimate = commands::estimate(shell, &new);
    if let Some(row) = estimate.rows.iter().find(|r| !r.too_long.is_empty()) {
        let files: Vec<&str> = row.too_long.iter().map(|l| l.file.as_str()).collect();
        return Err(CliError::Usage(format!(
            "{} is too long for {}: choose another with --model",
            files.join(", "),
            row.model
        )));
    }
    commands::agree(shell, NewJob::providers_of(&new.setups), go.allow_send, out)?;
    let estimate_usd = commands::estimate_usd(shell, &new);
    let job = shell.engine.create_job_for(new, project)?;
    if ceiling.is_some() {
        shell.engine.set_job_ceiling(job.id, ceiling)?;
    }
    // Tied to the project it was made for, as the app's Start ties it.
    if let Some(project) = project {
        kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
            .link_job(project, job.id, None)
            .map_err(crate::projects::refused)?;
    }
    out.say(
        format!(
            "Job {} “{}”: {} text(s) with {what}, estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            usd(estimate_usd)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "project": project,
            "files": job.sources.len(),
            "estimate_usd": estimate_usd,
        }),
    );
    commands::follow(shell, &job, Begin::Start, Unreachable::Ends, out).await
}

/// A project by its name or id, as `projects` finds it.
fn project_id(shell: &Shell, asked: &str) -> Result<ProjectId, CliError> {
    let ctx = crate::projects::Ctx::new(shell);
    Ok(crate::projects::find_project(&ctx, asked)?.id)
}
