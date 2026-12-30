//! `runs start`: a saved workflow started on files or on a project's documents, as the app's
//! *Run* starts it, then followed.

use std::path::PathBuf;

use clap::Args;
use kalamu_core::{OutputDestination, StepInput};
use kalamu_engine::{NewJob, StartRun};
use serde_json::json;

use super::follow;
use crate::commands::Pages;
use crate::exit::{CliError, Code};
use crate::listed::{FilesFrom, Titles};
use crate::output::{Out, short};
use crate::projects::chosen::{self, FromProject, Goes};
use crate::shell::Shell;

/// What `runs start` takes.
#[derive(Args)]
pub struct StartArgs {
    /// The workflow, by name (any case) or id.
    workflow: String,
    /// The files to read, or folders of them (walked as New job walks a folder dropped on it).
    #[arg(value_name = "FILE", required_unless_present_any = ["files_from", "project"])]
    files: Vec<PathBuf>,
    #[command(flatten)]
    listed: FilesFrom,
    #[command(flatten)]
    project: FromProject,
    #[command(flatten)]
    pages: Pages,
    /// The run's name, which names each step's job; the workflow's by default.
    #[arg(long)]
    name: Option<String>,
    /// Write every step's results into this folder, rather than where each step says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the files to the providers the steps name.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
}

impl StartArgs {
    /// Whether it may make a project.
    pub fn makes_project(&self) -> bool {
        self.project.make_project
    }

    pub fn asked(self) -> Result<StartAsked, CliError> {
        let given = self.listed.with(self.files)?;
        if given.files.is_empty() {
            self.project.reads_documents()?;
        }
        Ok(StartAsked {
            workflow: self.workflow,
            files: given.files,
            titles: given.titles,
            project: self.project,
            pages: self.pages,
            name: self.name,
            out: self.out,
            allow_send: self.allow_send,
        })
    }
}

/// What `runs start` was asked.
#[derive(Default)]
pub struct StartAsked {
    pub workflow: String,
    pub files: Vec<PathBuf>,
    /// The titles their documents take in `project`.
    pub titles: Titles,
    /// The project the run's jobs are tied to, whose documents it reads when no file is named.
    pub project: FromProject,
    /// Every page turned, or its double pages split, before it is read.
    pub pages: Pages,
    pub name: Option<String>,
    pub out: Option<PathBuf>,
    pub allow_send: bool,
}

/// A saved workflow started on files as the app's *Run* starts it, or on a project's documents
/// as its *Run a workflow with these* starts it: the files read as New job reads them, a project
/// kept on this computer refused, then consent asked for every provider its steps send to, the
/// workflow frozen and its first steps started; followed until nothing more runs on its own. A
/// run made for a project ties each step's job to it, and files named become its documents.
pub async fn start(shell: &Shell, asked: StartAsked, out: Out) -> Result<Code, CliError> {
    let mut workflow = crate::workflows::find(&crate::workflows::library(shell)?, &asked.workflow)?;
    if let Some(folder) = &asked.out {
        let folder = crate::kept_path(folder)?;
        for step in &mut workflow.steps {
            step.pipeline.destination = OutputDestination::Folder(folder.clone());
        }
    }
    // The files are walked for the first step that reads them, as Workflows' *Run* offers
    // the files that step reads.
    let task = workflow
        .steps
        .iter()
        .find(|s| s.input == StepInput::Sources)
        .map(|s| s.pipeline.task)
        .ok_or_else(|| {
            CliError::Usage(format!(
                "no step of “{}” reads the files it is started on",
                workflow.name
            ))
        })?;
    let (chosen, goes) = match (&asked.project.project, asked.files.is_empty()) {
        (None, _) => (None, None),
        (Some(_), true) => (Some(chosen::chosen(shell, &asked.project, out)?), None),
        (Some(_), false) => (None, Some(Goes::to(shell, &asked.project)?)),
    };
    let files = chosen.as_ref().map_or(&asked.files, |c| &c.files);
    let mut pages = asked.pages.of(&shell.engine, task);
    let sources = crate::commands::inspect(&shell.engine, files, task, &mut pages, out)?;
    let reading: Vec<NewJob> = workflow
        .steps
        .iter()
        .filter(|s| s.input == StepInput::Sources)
        .map(|s| NewJob::from_pipeline(&s.pipeline, Vec::new()))
        .collect();
    asked.pages.check(&shell.engine, &reading)?;
    pages.say(out);
    let mut start = StartRun {
        name: asked.name.unwrap_or_default(),
        sources,
        project: match &goes {
            Some(goes) => goes.project(),
            None => chosen.as_ref().map(|c| c.place.project),
        },
        collection: None,
        workflow,
    };
    // A project kept on this computer first: its refusal says more than the consent's.
    shell.engine.check_kept_start(&start)?;
    crate::commands::agree(
        shell,
        NewJob::providers_of(start.workflow.steps.iter().flat_map(|s| &s.pipeline.setups)),
        asked.allow_send,
        out,
    )?;
    let place = match goes {
        Some(goes) => Some(goes.made(shell, out)?),
        None => chosen.map(|c| c.place),
    };
    if let Some(place) = &place {
        start.project = Some(place.project);
        start.collection = place.collection;
    }
    // Subscribed before the start, so that no step's event is missed.
    let events = shell.engine.subscribe();
    let run = shell.engine.start_run(start).inspect_err(|_| {
        if let Some(place) = &place {
            place.take_back(shell);
        }
    })?;
    pages.keep();
    out.say(
        format!(
            "Run {} “{}” of “{}”: {} file(s), {} step(s)",
            short(run.id),
            run.name,
            run.workflow_name,
            run.sources.len(),
            run.steps.len()
        ),
        json!({
            "event": "run_started",
            "run": run.id,
            "name": run.name,
            "workflow": run.workflow_id,
            "version": run.version,
            "files": run.sources.len(),
            "steps": run.steps.len(),
            "project": run.project,
        }),
    );
    if let Some(place) = &place {
        // The first steps' jobs made documents of the files: found again by what they are.
        chosen::entitle_files(shell, place, &run.sources, &asked.titles, out)?;
    }
    follow(shell, run.id, events, out).await
}
