//! `run`: what it is asked, and a job made of it as New job makes one, refused as the app
//! refuses it, started and followed. It reads files (which `--project` makes a project's
//! documents), a finished job's text, a project's documents (`--project` with no file, as the
//! *Projects* page's *New job with these*) or a library's volume (`--library`, as New job's *Add
//! from a digital library*).

use std::path::PathBuf;

use kalamu_core::{ExportFormat, OutputDestination, ProviderId, SourceFile};
use kalamu_engine::{NewJob, Unplaced};
use kalamu_iiif::Library;
use serde_json::json;

use super::sources::one_document;
use super::{
    Begin, Unreachable, agree, beside_agreed, estimate_only, estimate_usd, follow, frozen,
    frozen_units, inspect, inspect_new,
};
use crate::exit::{CliError, Code};
use crate::output::{Out, short, usd};
use crate::projects::chosen::{self, Goes};
use crate::shell::Shell;

/// What `run` takes.
#[derive(clap::Args)]
#[command(group = clap::ArgGroup::new("read_with").args(["pipeline", "like"]))]
pub struct RunArgs {
    /// The saved pipeline, by name (any case) or id. Without it, the set-up is made of
    /// --task, --model, --prompt and the rest, as `pipelines new` takes them.
    #[arg(long, short, conflicts_with_all = ["pipeline_file", "task", "models", "prompts", "reasoning", "languages", "pace", "formats", "questions", "questions_file", "question_set", "resolution", "labels", "vocabulary", "vocabulary_file", "translate", "diarize", "no_diarize", "no_timestamps", "speakers", "page_before", "with_page", "glossary"])]
    pipeline: Option<String>,
    /// Run straight from an exported pipeline JSON file (as `pipelines export` writes) without
    /// saving it into your pipelines library (#345).
    #[arg(long, value_name = "FILE", conflicts_with_all = ["pipeline", "task", "models", "prompts", "reasoning", "languages", "pace", "formats", "questions", "questions_file", "question_set", "resolution", "labels", "vocabulary", "vocabulary_file", "translate", "diarize", "no_diarize", "no_timestamps", "speakers", "page_before", "with_page", "glossary"])]
    pipeline_file: Option<PathBuf>,
    /// Read the files as this job read its own: its task, models, prompt, settings, formats and
    /// where its results go, as the app's New job does for a project's new files. The job is
    /// named by the first characters of its id, as `jobs` lists it.
    #[arg(long, value_name = "JOB", conflicts_with_all = ["pipeline_file", "task", "models", "prompts", "reasoning", "languages", "pace", "formats", "questions", "questions_file", "question_set", "resolution", "labels", "vocabulary", "vocabulary_file", "translate", "diarize", "no_diarize", "no_timestamps", "speakers", "page_before", "with_page", "glossary"])]
    like: Option<String>,
    #[command(flatten)]
    choices: crate::pipelines::Choices,
    /// The files to read, folders of them (walked as New job walks a folder dropped on it), or
    /// public YouTube videos by their https:// link (results then need --out or a pipeline that
    /// names a folder).
    #[arg(
        value_name = "FILE",
        required_unless_present_any = ["files_from", "text_of", "units", "project", "address"],
        conflicts_with_all = ["text_of", "units", "address"]
    )]
    files: Vec<PathBuf>,
    #[command(flatten)]
    listed: crate::listed::FilesFrom,
    /// Read a finished job's text instead of files: its corrected text, frozen as the app's
    /// *Use this text* freezes it, so later corrections do not change what this job reads.
    #[arg(
        long,
        value_name = "JOB",
        conflicts_with_all = ["files_from", "units", "project", "address", "turn", "split_double_pages"]
    )]
    text_of: Option<String>,
    /// Read a table of contents job's analytic items (PDF units) instead of files, frozen as
    /// *Items › Extract the text / Analyse* freezes them (#345).
    #[arg(
        long,
        value_name = "JOB",
        conflicts_with_all = ["files_from", "text_of", "project", "address", "turn", "fold"]
    )]
    units: Option<String>,
    /// With --units: only this item, by its number in the list, its title or the first characters
    /// of its id (`title:1957`, `id:3012` for one made of figures); repeated for several.
    #[arg(long = "unit", value_name = "ITEM", requires = "units")]
    unit: Vec<String>,
    #[command(flatten)]
    project: crate::projects::chosen::FromProject,
    #[command(flatten)]
    library: crate::library::FromLibrary,
    /// With --text-of or --units: the set-up of a comparison whose output to read, by label or id.
    #[arg(long, value_name = "SETUP")]
    setup: Option<String>,
    /// With --text-of or --units: only this file of the job, by its name as `status` lists it.
    #[arg(long, value_name = "FILE")]
    source: Option<String>,
    /// Group the image files given into one naturally ordered multi-page document, as New job's
    /// *Read as one document* does (#52, #345).
    #[arg(long, conflicts_with_all = ["text_of", "units", "address"])]
    as_one_document: bool,
    /// With --as-one-document: the grouped document's name (the images' folder name otherwise).
    #[arg(long, value_name = "NAME", requires = "as_one_document")]
    document_name: Option<String>,
    /// With --as-one-document: label for the first page (e.g. `f. 1r`, `p. 12`), counted on across
    /// the remaining pages.
    #[arg(long, value_name = "LABEL", requires = "as_one_document")]
    first_label: Option<String>,
    #[command(flatten)]
    pages: super::Pages,
    #[command(flatten)]
    chosen_pages: super::ChosenPages,
    /// The job's name; by default the pipeline's, or with --like the one its files suggest.
    #[arg(long)]
    name: Option<String>,
    /// Write the results into this folder, rather than where the pipeline says.
    #[arg(long, value_name = "FOLDER")]
    out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling otherwise.
    #[arg(long, value_name = "USD")]
    ceiling: Option<f64>,
    /// Agree, for this run only, to send to providers you have not agreed to in the app. It sends
    /// the files to the providers the pipeline names.
    #[arg(long, visible_alias = "yes", short = 'y')]
    allow_send: bool,
    /// Read the files and say their warnings and the estimate, then stop: no job is made and
    /// nothing is sent.
    #[arg(long)]
    dry_run: bool,
    /// Try a sample first: only this many pages of each document, then `kalamu-cli sample
    /// rest` reads the rest without paying for them again.
    #[arg(long, value_name = "PAGES")]
    sample: Option<u32>,
    /// With --sample: pages spread through each document rather than the first ones.
    #[arg(long, requires = "sample")]
    spread: bool,
    /// Leave out the files this pipeline (or, with --like, this job's set-up) has been given
    /// already, whatever they are called now, and those Kalamu wrote from them: run again on a
    /// folder, only what is new in it is read.
    #[arg(
        long,
        requires = "read_with",
        conflicts_with_all = ["text_of", "units", "address", "as_one_document", "sample"]
    )]
    only_new: bool,
    /// When the provider cannot be reached, wait and go on once it can, as the app does, rather
    /// than end with the job paused.
    #[arg(long)]
    wait_for_connection: bool,
    /// Providers agreed to already, for the run `watch` starts: any other is asked about.
    #[arg(long, hide = true, value_name = "PROVIDER")]
    agreed: Vec<String>,
}

impl RunArgs {
    /// Whether it may make a project.
    pub fn makes_project(&self) -> bool {
        self.project.make_project
    }

    pub fn asked(self) -> Result<RunAsked, CliError> {
        if self.pipeline.is_none()
            && self.pipeline_file.is_none()
            && self.like.is_none()
            && !self.choices.any()
        {
            return Err(CliError::Usage(
                "name a saved pipeline with --pipeline, a file with --pipeline-file, a job whose \
                 set-up to take with --like, or the task with --task (and the model with --model)"
                    .into(),
            ));
        }
        if (self.setup.is_some() || self.source.is_some())
            && self.text_of.is_none()
            && self.units.is_none()
        {
            return Err(CliError::Usage(
                "--setup and --source are used with --text-of or --units".into(),
            ));
        }
        let given = self.listed.with(self.files)?;
        if given.files.is_empty() {
            // A project's documents then, or what an earlier job read: never images to group.
            self.project.reads_documents()?;
            if self.as_one_document {
                return Err(CliError::Usage(
                    "--as-one-document groups image files: name them".into(),
                ));
            }
        }
        Ok(RunAsked {
            pipeline: self.pipeline.unwrap_or_default(),
            pipeline_file: self.pipeline_file,
            like: self.like,
            choices: self.choices,
            files: given.files,
            titles: given.titles,
            list: given.list,
            project: self.project,
            library: self.library,
            text_of: self.text_of.map(|job| TextOf {
                job,
                setup: self.setup.clone(),
                source: self.source.clone(),
            }),
            units_of: self.units.map(|job| UnitsOf {
                job,
                setup: self.setup,
                source: self.source,
                units: self.unit,
            }),
            as_one_document: self.as_one_document,
            document_name: self.document_name,
            first_label: self.first_label,
            pages: self.pages,
            chosen_pages: self.chosen_pages,
            name: self.name,
            out: self.out,
            ceiling: crate::checked_ceiling(self.ceiling)?,
            allow_send: self.allow_send,
            dry_run: self.dry_run,
            sample: crate::sample::pages(self.sample, self.spread)?,
            only_new: self.only_new,
            wait_for_connection: self.wait_for_connection,
            agreed: self.agreed.iter().map(ProviderId::new).collect(),
        })
    }
}

/// What `run` was asked.
#[derive(Default)]
pub struct RunAsked {
    /// The saved pipeline's name (any case) or id; none (empty) for a file or set-up made of
    /// `choices`.
    pub pipeline: String,
    /// An exported pipeline JSON file to run straight without saving it into the pipelines
    /// library.
    pub pipeline_file: Option<PathBuf>,
    /// A job whose set-up reads these files too.
    pub like: Option<String>,
    /// The set-up's choices when no pipeline is named, as `pipelines new` takes them.
    pub choices: crate::pipelines::Choices,
    /// Files, folders and YouTube links; none with `text_of`, `units_of` or `library`, nor when
    /// `project`'s documents are what is read.
    pub files: Vec<PathBuf>,
    /// The titles their documents take in `project`.
    pub titles: crate::listed::Titles,
    /// The name of the list that gave them.
    pub list: Option<String>,
    /// The project the job is tied to, whose documents it reads when no file is named.
    pub project: crate::projects::chosen::FromProject,
    /// A library's volume to read instead of files.
    pub library: crate::library::FromLibrary,
    /// A finished job's corrected text to read instead of files.
    pub text_of: Option<TextOf>,
    /// A table of contents job's analytic items (PDF units) to read instead of files.
    pub units_of: Option<UnitsOf>,
    /// Group image files into one naturally ordered multi-page document.
    pub as_one_document: bool,
    pub document_name: Option<String>,
    pub first_label: Option<String>,
    /// Every page turned, or its double pages split, before it is read.
    pub pages: super::Pages,
    /// The pages to read of each file, or to fetch of a library's volume.
    pub chosen_pages: super::ChosenPages,
    /// The job's name; the pipeline's when absent.
    pub name: Option<String>,
    /// Results into this folder rather than where the pipeline says.
    pub out: Option<PathBuf>,
    /// The most the job may spend, in US dollars; Settings' default ceiling when absent.
    pub ceiling: Option<f64>,
    pub allow_send: bool,
    /// The warnings and the estimate only: nothing made, nothing sent.
    pub dry_run: bool,
    /// A sample of so many pages of each document, spread through it when `true`.
    pub sample: Option<(u32, bool)>,
    /// Only the files the saved pipeline, or the job's set-up, has not been given yet.
    pub only_new: bool,
    /// A lost connection waited out rather than ended on.
    pub wait_for_connection: bool,
    /// Providers agreed to for the watch this run is of.
    pub agreed: Vec<ProviderId>,
}

/// The finished job whose corrected text a new job reads (`run --text-of`).
#[derive(Default)]
pub struct TextOf {
    pub job: String,
    /// A comparison's set-up, by its label; the job's only one otherwise.
    pub setup: Option<String>,
    /// One of its files, by name; all of them otherwise.
    pub source: Option<String>,
}

/// The table of contents job whose analytic items a new job reads (`run --units`).
#[derive(Default)]
pub struct UnitsOf {
    pub job: String,
    pub setup: Option<String>,
    pub source: Option<String>,
    /// Specific items by 1-based number, title or id prefix; all of them when empty.
    pub units: Vec<String>,
}

/// A saved pipeline, or a set-up made of what was typed, run on `files` (or on a finished
/// job's text, a project's documents, a library's volume): a job made as New job makes one,
/// refused as the app refuses it, started, and followed until it ends. With `dry_run`, only what
/// New job shows before Start: each file's warnings and the estimate (a library's pages are
/// fetched first, as the app fetches them before its estimate).
pub async fn run(shell: &Shell, asked: RunAsked, out: Out) -> Result<Code, CliError> {
    run_with(shell, asked, &crate::library::client(), out).await
}

/// [`run`], a library's volume fetched through `library`.
pub async fn run_with(
    shell: &Shell,
    asked: RunAsked,
    library: &Library,
    out: Out,
) -> Result<Code, CliError> {
    let mut brought = Brought {
        shell,
        prompts: Vec::new(),
    };
    let saved = if let Some(file) = &asked.pipeline_file {
        let json = crate::pipelines::read_file(file)?;
        let parsed = kalamu_prompts::PipelineFile::parse(&json).map_err(|e| {
            CliError::Usage(format!(
                "{} cannot be read as a pipeline: {e}",
                file.display()
            ))
        })?;
        let (pipeline, added) = shell
            .engine
            .with_prompts(|prompts| parsed.into_pipeline(prompts))
            .map_err(|e| CliError::Other(format!("{} cannot be prepared: {e}", file.display())))?;
        brought.prompts = added;
        Some(pipeline)
    } else if let Some(like) = &asked.like {
        let job = crate::jobs::find_job(&shell.engine, like)?;
        Some(shell.engine.pipeline_of(job)?)
    } else {
        match asked.pipeline.trim() {
            "" => None,
            name => Some(crate::pipelines::find(shell, name)?),
        }
    };
    let task = match &saved {
        Some(pipeline) => pipeline.task,
        None => crate::pipelines::task_of(shell, &asked.choices)?,
    };
    // Said before the pages are fetched: the engine refuses it when the job is made. Without a
    // pipeline, the destination is Settings', as `pipelines::made` takes it.
    let destination = match &saved {
        Some(pipeline) => &pipeline.destination,
        None => &shell.settings.destination,
    };
    if asked.library.address.is_some()
        && asked.out.is_none()
        && *destination == OutputDestination::BesideSources
    {
        return Err(CliError::Usage(
            "a library's pages are kept in Kalamu's data folder, so their results need a folder \
             of your choice: give --out"
                .into(),
        ));
    }
    // The project's documents, when they are what is read, or the project the files go to.
    let (chosen, goes) = match (&asked.project.project, asked.files.is_empty()) {
        (None, _) => (None, None),
        (Some(_), true) => (Some(chosen::chosen(shell, &asked.project, out)?), None),
        (Some(_), false) => (None, Some(Goes::to(shell, &asked.project)?)),
    };
    let mut pages = asked.pages.of(&shell.engine, task);
    // New files that cannot be read, with `--only-new`.
    let mut not_read = 0;
    let mut read = |files: &[PathBuf]| match &saved {
        Some(pipeline) if asked.only_new => {
            let (sources, others) = inspect_new(&shell.engine, pipeline, files, &mut pages, out)?;
            not_read = others;
            Ok(sources)
        }
        _ => inspect(&shell.engine, files, task, &mut pages, out),
    };
    let sources = if let Some(of) = &asked.text_of {
        frozen(shell, of, out)?
    } else if let Some(of) = &asked.units_of {
        frozen_units(shell, of, &mut pages, out)?
    } else if let Some(chosen) = &chosen {
        read(&chosen.files)?
    } else if asked.library.address.is_some() {
        let name = asked.name.as_deref();
        let volume = (&asked.library, asked.chosen_pages.of_volume()?);
        let fetched = crate::library::sources(shell, library, volume, name, &mut pages, out);
        match fetched.await? {
            Some(sources) => sources,
            None => return Ok(Code::Interrupted),
        }
    } else {
        let inspected = read(&asked.files)?;
        if asked.as_one_document {
            one_document(&shell.engine, inspected, task, &asked, &pages)?
        } else {
            inspected
        }
    };
    let project = match &goes {
        Some(goes) => goes.project(),
        None => chosen.as_ref().map(|c| c.place.project),
    };
    let from_text = asked.text_of.is_some() || asked.units_of.is_some();
    let list = asked.list.as_deref();
    let pipeline = match saved {
        Some(pipeline) => pipeline,
        None => {
            let needs = kalamu_catalog::needs_of(task, &sources);
            let mut made = crate::pipelines::made(shell, &asked.choices, &needs)?;
            made.name = suggested_name((&asked.files, list), &sources, from_text);
            made
        }
    };
    let what = with_what(&pipeline);
    let mut new = NewJob::from_pipeline(&pipeline, sources);
    if asked.library.address.is_none() {
        not_read += asked
            .chosen_pages
            .apply(&shell.engine, &mut new, asked.only_new, out)?;
    }
    if asked.only_new && new.sources.is_empty() {
        if not_read > 0 {
            return Ok(Code::Unfinished);
        }
        out.say("Nothing new to read.", json!({ "event": "nothing_new" }));
        return Ok(Code::Done);
    }
    // The export choices New job takes from Settings › Export.
    new.output.options = shell.settings.export_options.clone();
    if let Some(name) = asked.name.filter(|n| !n.trim().is_empty()) {
        new.name = name;
    } else if asked.only_new {
        // The pipeline's would be that of every job of the folder.
        new.name = name_of_new(&new.sources);
    } else if asked.like.is_some() {
        // The other job's names its own files.
        new.name = suggested_name((&asked.files, list), &new.sources, from_text);
    }
    if let Some(folder) = &asked.out {
        new.output.destination = OutputDestination::Folder(crate::kept_path(folder)?);
    }
    crate::sample::apply(shell, &mut new, asked.sample)?;
    asked.pages.check(&shell.engine, [&new])?;
    pages.say(out);
    // A project kept on this computer first: its refusal says more than the consent's.
    shell.engine.check_kept_new(&new, project)?;
    // Nor is consent asked for a scan given to a prompt that quotes: it has no words yet; nor
    // for pages chosen in a file that is read whole.
    shell.engine.check_cited(&new)?;
    shell.engine.check_chosen_pages(&new)?;
    let pipeline_id = (!pipeline.id.is_empty()).then_some(pipeline.id.as_str());
    if asked.dry_run {
        return estimate_only(shell, &new, (&what, pipeline_id), out);
    }
    let providers = beside_agreed(shell, NewJob::providers_of(&new.setups), &asked.agreed);
    agree(shell, providers, asked.allow_send, out)?;
    let estimate_usd = estimate_usd(shell, &new);
    let formats = new.output.formats.clone();
    let place = match goes {
        Some(goes) => Some(goes.made(shell, out)?),
        None => chosen.map(|c| c.place),
    };
    let job = shell
        .engine
        .create_job_for(new, place.as_ref().map(|p| p.project))
        .inspect_err(|_| {
            if let Some(place) = &place {
                place.take_back(shell);
            }
        })?;
    brought.prompts.clear();
    pages.keep();
    if asked.ceiling.is_some() {
        shell.engine.set_job_ceiling(job.id, asked.ceiling)?;
    }
    out.say(
        format!(
            "Job {} “{}”: {} file(s) with {what}, estimated {}",
            short(job.id),
            job.name,
            job.sources.len(),
            usd(estimate_usd)
        ),
        json!({
            "event": "job_created",
            "job": job.id,
            "name": job.name,
            "pipeline": pipeline_id,
            "files": job.sources.len(),
            "estimate_usd": estimate_usd,
        }),
    );
    // Asked for, and left out of the job as nothing in it says where its text sits: New job
    // does not offer them then.
    let dropped = |f: &ExportFormat| f.needs_layout() && !job.output.formats.contains(f);
    let left = Unplaced {
        formats: formats.into_iter().filter(dropped).collect(),
        ..Unplaced::default()
    };
    if !left.formats.is_empty() {
        crate::jobs::say_unplaced(&job, &left, out);
    }
    // Tied before it starts, as the app's Start ties it.
    if let Some(place) = &place {
        let documents = chosen::tie(shell, place, job.id, out);
        let documents = documents.into_iter().zip(&job.sources);
        chosen::entitle(shell, place.project, documents, &asked.titles, out)?;
    } else if !asked.titles.is_empty() {
        out.note("The list's titles are given to a project's documents: name one with --project.");
    }
    let unreachable = Unreachable::from(asked.wait_for_connection);
    let code = follow(shell, &job, Begin::Start, unreachable, out).await?;
    // A quick decision's answers, file by file, once it has ended.
    super::say_decisions(shell, job.id, out)?;
    Ok(match code {
        Code::Done if not_read > 0 => Code::Unfinished,
        code => code,
    })
}

/// The name of a job of what was new in a folder: its file's, or its first and last.
fn name_of_new(sources: &[SourceFile]) -> String {
    match sources {
        [] => String::new(),
        [file] => file.file_name.clone(),
        [first, .., last] => format!("{} … {}", first.file_name, last.file_name),
    }
}

/// The prompts a pipeline's file added to *Prompts*: taken back when no job was made with them
/// (a dry run, a refusal, a stop).
struct Brought<'a> {
    shell: &'a Shell,
    prompts: Vec<String>,
}

impl Drop for Brought<'_> {
    fn drop(&mut self) {
        if !self.prompts.is_empty() {
            self.shell
                .engine
                .with_prompts(|p| p.take_back(self.prompts.iter().map(String::as_str)));
        }
    }
}

/// What a job runs with, in words: a saved pipeline's name, or its models.
fn with_what(pipeline: &kalamu_prompts::Pipeline) -> String {
    if !pipeline.id.is_empty() {
        return format!("“{}”", pipeline.name);
    }
    pipeline
        .setups
        .iter()
        .map(|s| format!("{}/{}", s.provider.as_str(), s.model))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// The name New job suggests for what was added: a folder's name when one folder gave several
/// files, or the list's when a list did, else the first file's (a video's title, a frozen text's
/// name without its `.txt` or `.pdf`).
fn suggested_name(
    (added, list): (&[PathBuf], Option<&str>),
    sources: &[SourceFile],
    frozen: bool,
) -> String {
    if sources.len() > 1 {
        if let [folder] = added
            && crate::session::resolve(folder).is_dir()
            && let Some(name) = folder.file_name()
        {
            return name.to_string_lossy().into_owned();
        }
        if let Some(list) = list {
            return list.to_string();
        }
    }
    let Some(first) = sources.first() else {
        return String::new();
    };
    if let Some(title) = first.title.as_deref().filter(|t| !t.is_empty()) {
        return title.to_string();
    }
    let name = first.file_name.as_str();
    if frozen {
        for end in [".txt", ".pdf"] {
            if let Some(stem) = name.strip_suffix(end) {
                return stem.to_string();
            }
        }
    }
    name.to_string()
}
