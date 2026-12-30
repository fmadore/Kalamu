//! Building a job from what the user chose: set-ups get their prompt frozen and checked against
//! the catalogue.

use kalamu_catalog::Catalog;
use kalamu_core::{
    InputKind, Job, JobId, JobSettings, JobStatus, LanguageChoice, MergeModel, MergeStep,
    OutputDestination, OutputSettings, PagesPerCall, PromptSnapshot, ProviderId, Setup, SetupId,
    SetupOptions, SetupRequest, SourceFile, Task, Timestamp,
};
use kalamu_prompts::{Preset, RenderContext};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Engine, EngineError};

/// What a quick decision's record gives as its prompt's name when its questions came from no
/// saved set.
pub(crate) const UNNAMED_QUESTIONS: &str = "None (a quick decision sends its questions)";
/// What a record gives as the prompt's name for a model read in blocks ([`reads_in_blocks`]).
pub(crate) const BLOCKS_PROMPT: &str = "Pages in blocks (the model's own prompt)";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct NewJob {
    pub name: String,
    pub task: Task,
    pub sources: Vec<SourceFile>,
    pub setups: Vec<SetupRequest>,
    #[serde(default)]
    pub settings: JobSettings,
    #[serde(default)]
    pub output: OutputSettings,
}

impl NewJob {
    /// A job of `sources` made from a saved pipeline, as a workflow's step is made from its
    /// pipeline and as `kalamu-cli run --pipeline` makes one: its task, set-ups, settings,
    /// formats and destination; the files' other choices at their defaults.
    pub fn from_pipeline(pipeline: &kalamu_prompts::Pipeline, sources: Vec<SourceFile>) -> Self {
        Self {
            name: pipeline.name.clone(),
            task: pipeline.task,
            sources,
            setups: pipeline.setups.clone(),
            settings: JobSettings {
                pipeline: (!pipeline.id.is_empty()).then(|| pipeline.id.clone()),
                ..pipeline.settings.clone()
            },
            output: OutputSettings {
                formats: pipeline.formats.clone(),
                destination: pipeline.destination.clone(),
                ..Default::default()
            },
        }
    }

    /// Whether its results would go beside files that have no folder of their own: a video, or
    /// text frozen from a video's transcript; pages fetched from a library, which lie in
    /// Kalamu's data folder.
    pub fn needs_folder(&self) -> bool {
        let online = |s: &SourceFile| {
            s.kind == InputKind::YouTube
                || s.from_library()
                || s.derived_from
                    .as_ref()
                    .is_some_and(|d| d.original_path.starts_with("http"))
        };
        self.output.destination == OutputDestination::BesideSources
            && self.sources.iter().any(online)
    }

    /// The providers new work's set-ups send to, the step that combines included, in order
    /// (repeats kept): what consent is asked for before the work is made.
    pub fn providers_of<'a>(setups: impl IntoIterator<Item = &'a SetupRequest>) -> Vec<ProviderId> {
        setups
            .into_iter()
            .flat_map(|s| {
                std::iter::once(s.provider.clone())
                    .chain(s.merge.as_ref().map(|m| m.provider.clone()))
            })
            .collect()
    }
}

/// Images made one document of pages for New job: the source in natural order, what each
/// page's name says of its number, and the checks of every page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImageDocument {
    pub source: SourceFile,
    pub notes: Vec<kalamu_core::PageNote>,
    pub warnings: Vec<kalamu_core::InputWarning>,
}

/// How the text `source` is read, found now for a document added to its project before Kalamu
/// kept it, and for the pages of an item cut from a PDF ([`Engine::unit_sources`]), so that new
/// work reads it in full, and an answer made from a text read otherwise is not given for this
/// one. A text Kalamu wrote is read as it wrote it.
pub(crate) fn settle_reading(source: &mut SourceFile) {
    let written = source.derived_from.is_some() && source.kind != InputKind::Pdf;
    if source.read_as.is_none() && !written {
        source.read_as = kalamu_media::text_reading(source.kind, source.path.as_ref());
    }
}

impl Engine {
    /// A job's set-up as a pipeline that is not saved, for other files to be read as its own
    /// were: its task, its set-ups as they were asked for, its settings, formats and
    /// destination. Its sample's few pages, and what ties it to an earlier job or to a saved
    /// pipeline, are its own.
    pub fn pipeline_of(&self, job: JobId) -> Result<kalamu_prompts::Pipeline, EngineError> {
        let job = self.job(job)?;
        crate::imported::read_by_a_model(&job)?;
        let setups = job.setups.iter();
        Ok(kalamu_prompts::Pipeline {
            id: String::new(),
            name: job.name,
            task: job.task,
            setups: setups
                .map(|setup| crate::rest::request_of(job.task, setup))
                .collect(),
            settings: JobSettings {
                sample_pages: None,
                sample_spread: false,
                pipeline: None,
                answers_of: None,
                ..job.settings
            },
            formats: job.output.formats,
            destination: job.output.destination,
            updated_at: Timestamp(0),
        })
    }

    pub fn create_job(&self, new: NewJob) -> Result<Job, EngineError> {
        self.create_job_for(new, None)
    }

    /// Creates a job, made for `project` when it is named (New job opened from a project, its
    /// dictionary): refused when a set-up would send the files of a project kept on this
    /// computer elsewhere ([`Engine::check_kept_new`]), whether the project is named or its
    /// documents are among the files.
    pub fn create_job_for(
        &self,
        mut new: NewJob,
        project: Option<kalamu_core::ProjectId>,
    ) -> Result<Job, EngineError> {
        self.check_kept_new(&new, project)?;
        // Then the researcher's consent to every provider the job would send to.
        self.check_consent(&NewJob::providers_of(&new.setups))?;
        // Settings copied from a job do not make this one its rest or its comparison: only
        // those take the answers that came in a project file with it ([`crate::brought`]).
        new.settings.answers_of = None;
        // A document of pages as the researcher ordered it: its hash, count and place follow
        // from its pages, worked out here rather than trusted from the interface.
        // And each photograph's pages read as their preparations kept now say (#53), frozen
        // into the job whatever the interface sent.
        for source in &mut new.sources {
            source.settle_pages();
            self.attach_preparations(source)?;
            settle_reading(source);
            // Of the pages chosen, those it has, in order.
            source
                .settle_chosen_pages()
                .map_err(|pages| EngineError::ChosenPages {
                    file: source.file_name.clone(),
                    pages,
                })?;
        }
        let catalog = self.current_catalog();
        self.check_new(&catalog, &new)?;
        self.check_length(&catalog, &new)?;
        crate::rules::writable_formats(
            &catalog,
            new.task,
            &new.sources,
            &new.setups,
            self.reads_references(new.task, &new.setups),
            &mut new.output.formats,
        );
        let setups = self.freeze_setups(&catalog, new.task, &new.settings, &new.setups)?;
        self.insert_job(
            new.name,
            new.task,
            new.sources,
            setups,
            new.settings,
            new.output,
        )
    }

    /// The fingerprint of the prompt each set-up of `new` would freeze, in order
    /// ([`PromptSnapshot::fingerprint`]), nothing created: for a question asked again to say,
    /// before it starts, that its prompt changed since it was first asked, so its answers will
    /// not join the earlier ones.
    pub fn prompt_fingerprints(&self, new: &NewJob) -> Result<Vec<String>, EngineError> {
        let catalog = self.current_catalog();
        let setups = self.freeze_setups(&catalog, new.task, &new.settings, &new.setups)?;
        Ok(setups.iter().map(|s| s.prompt.fingerprint()).collect())
    }

    /// Whether a job can be made of what was chosen: files and set-ups, a folder for what has
    /// none to write beside, sources the task reads and models that do it and can read them.
    pub(crate) fn check_new(&self, catalog: &Catalog, new: &NewJob) -> Result<(), EngineError> {
        if new.sources.is_empty() || new.setups.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        if new.needs_folder() {
            return Err(EngineError::LinkNeedsFolder);
        }
        let by_page = self.reads_by_page(new)?;
        Self::check_job(catalog, new, by_page)?;
        self.check_chosen_pages(new)?;
        self.check_cited(new)?;
        self.check_reading(catalog, new, by_page)
    }

    /// Whether a new analysis reads page by page, its presets' fields one repeating group each
    /// ([`crate::plan::reads_by_page`] for a job made); refused when some set-ups would and
    /// others would not, as their results would not line up.
    pub fn reads_by_page(&self, new: &NewJob) -> Result<bool, EngineError> {
        self.rows_by_page(new.task, &new.setups)
    }

    /// [`Engine::reads_by_page`] of a job of these set-ups.
    pub(crate) fn rows_by_page(
        &self,
        task: Task,
        setups: &[SetupRequest],
    ) -> Result<bool, EngineError> {
        if task != Task::Analysis {
            return Ok(false);
        }
        let mut records = Vec::new();
        for request in setups {
            let preset = match request.preset_id.as_deref() {
                Some(id) => self.with_prompts(|p| p.get(id))?,
                None => self.with_prompts(|p| p.default_for(task)),
            };
            records.push(
                preset
                    .schema
                    .as_ref()
                    .is_some_and(kalamu_core::records::is_records),
            );
        }
        match (records.iter().all(|r| *r), records.iter().any(|r| *r)) {
            (true, _) => Ok(!records.is_empty()),
            (false, true) => Err(EngineError::MixedReading),
            (false, false) => Ok(false),
        }
    }

    /// The set-ups as a job runs them: each prompt rendered with the job's settings and frozen,
    /// labels made distinct for file names, a table of contents' second step settled.
    pub(crate) fn freeze_setups(
        &self,
        catalog: &Catalog,
        task: Task,
        settings: &JobSettings,
        requests: &[SetupRequest],
    ) -> Result<Vec<Setup>, EngineError> {
        let mut setups = Vec::new();
        let mut labels: Vec<String> = Vec::new();
        for request in requests {
            let provider = self.provider(&request.provider)?;
            if provider.accepted_inputs(task).is_empty() {
                return Err(EngineError::UnsupportedModel(request.model.clone()));
            }
            let (prompt, preset) = self.frozen_prompt(
                catalog,
                task,
                settings,
                &request.provider,
                &request.model,
                request.preset_id.as_deref(),
                &request.options,
                request.question_set.as_deref(),
            )?;
            let mut label = request
                .label
                .clone()
                .filter(|l| !l.trim().is_empty())
                .unwrap_or_else(|| request.model.clone());
            label = kalamu_core::file_names::label(&label);
            // Two set-ups with the same model (different prompts) need distinct file names.
            let base = label.clone();
            let mut n = 2;
            while labels.contains(&label) {
                label = format!("{base}-{n}");
                n += 1;
            }
            labels.push(label.clone());
            let dense = preset.is_dense();
            // The question kept with the prompt is settled into the set-up as if it had been
            // typed, so the job, its cache keys and provenance hold the one sent, and the same
            // words cost nothing twice whichever way they came.
            let mut options = with_preset_question(task, &request.options, &preset);
            // Themes that are only blank lines are none, as an empty box is.
            if options.theme_lines().is_empty() {
                options.themes = None;
            }
            // The page before is for records alone, whose pages it reads one after another:
            // dropped for any other set-up, so its requests and keys stay as they were. A
            // bibliography is always read so: an entry cut by a page break is then one entry.
            options.page_before = crate::page_before::reads_with_page_before(task, &prompt)
                && (options.page_before || crate::references::of_bibliography(&prompt));
            // A quick decision's questions, keys given and checked, within what one request to
            // its model takes; dropped for any other task, so its keys stay as they were.
            options.questions = if task == Task::QuickDecision {
                Some(questions_for(catalog, request, options.questions.take())?)
            } else {
                None
            };
            // The resolution its pictures and pages are read at, settled as the reasoning level
            // is: the choice when its model offers it, else the model's default; none for a
            // model that offers no choice, and for every other task.
            options.resolution = catalog
                .model(&request.provider, &request.model)
                .filter(|_| task == Task::QuickDecision)
                .and_then(|m| m.resolution(options.resolution.as_deref()));
            // A translation's glossary, its terms tidied; dropped for any other task.
            options.glossary = options
                .glossary
                .as_deref()
                .filter(|_| task == Task::Translation)
                .and_then(kalamu_core::glossary::settled);
            let merge = if task == Task::Contents {
                Some(self.merge_step(catalog, settings, request, preset.clone())?)
            } else {
                None
            };
            // The reasoning level is settled now, so the job, its cache keys and provenance
            // hold the one sent: the choice, the nearest the model has, or the suggestion.
            if let Some(model) = catalog.model(&request.provider, &request.model) {
                options.reasoning = model.tuning(task, options.reasoning.as_deref()).reasoning;
                // Names to spell and translation only for a model that uses them, so another
                // model's results and cache keys are not changed by what it ignores.
                let terms = options.vocabulary_terms();
                options.vocabulary =
                    (model.vocabulary && !terms.is_empty()).then(|| terms.join("\n"));
                options.translate &= model.translates;
            }
            // Pages in blocks, for a model of the researcher's own server whose trial showed it:
            // read at the temperature it is read at offline, and settled now, as the prompt
            // is. One tried again since and no longer read so is sent no temperature left over.
            let in_blocks = reads_in_blocks(catalog, task, &request.provider, &request.model);
            if in_blocks {
                options.temperature = Some(kalamu_core::page_blocks::TEMPERATURE);
            } else if options.page_blocks {
                options.temperature = None;
            }
            options.page_blocks = in_blocks;
            // An analysis that cites the text reads one too long for its model in parts, then
            // brings them together on the same model: settled now from the catalogue's limit,
            // used only for a text that does not fit.
            let windows = (task == Task::Analysis)
                .then(|| catalog.model(&request.provider, &request.model))
                .flatten()
                .and_then(crate::windows::windows_for);
            let together = windows
                .and_then(|_| {
                    preset.consolidation_snapshot(&Self::render_context(
                        catalog, task, settings, &options,
                    ))
                })
                .filter(|_| prompt.preset_id.is_some());
            let mut setup = Setup {
                id: SetupId::new(),
                label,
                provider: request.provider.clone(),
                // An id the catalogue once gave the model is sent as it is now.
                model: catalog
                    .canonical_id(&request.provider, &request.model)
                    .to_string(),
                prompt,
                options,
                merge,
                pages_cap: None,
                windows: None,
            };
            if let Some(mut step) = together {
                step.user_prompt = setup.options.with_question(&step.user_prompt);
                setup.merge = Some(MergeStep {
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                    prompt: step,
                });
                setup.windows = windows;
            }
            // Settled now, as the reasoning level is, so a catalogue refreshed before the job
            // resumes never regroups pages already read.
            let several = !matches!(settings.pages_per_call, None | Some(PagesPerCall::One));
            if task.groups_pages() && several {
                setup.pages_cap = Some(crate::group::pages_cap(
                    catalog,
                    provider.as_ref(),
                    &setup,
                    dense,
                ));
            }
            setups.push(setup);
        }
        Ok(setups)
    }

    /// Records a new job with set-ups already frozen, its file names settled against the jobs
    /// kept ([`Engine::settle_labels`]).
    pub(crate) fn insert_job(
        &self,
        name: String,
        task: Task,
        sources: Vec<SourceFile>,
        setups: Vec<Setup>,
        settings: JobSettings,
        output: OutputSettings,
    ) -> Result<Job, EngineError> {
        self.insert_job_continuing(name, task, sources, setups, settings, output, None)
    }

    /// [`Engine::insert_job`] for a job that carries on `continues` (the rest of a sample),
    /// whose file names it may take over.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn insert_job_continuing(
        &self,
        name: String,
        task: Task,
        sources: Vec<SourceFile>,
        setups: Vec<Setup>,
        settings: JobSettings,
        output: OutputSettings,
        continues: Option<JobId>,
    ) -> Result<Job, EngineError> {
        let mut job = build_job(name, task, sources, setups, settings, output);
        self.settle_labels(&mut job, continues)?;
        self.store.create_job(&job)?;
        Ok(job)
    }

    /// English names of the chosen languages, as prompts state them; none for auto-detection.
    pub(crate) fn language_names(catalog: &Catalog, settings: &JobSettings) -> Vec<String> {
        if matches!(settings.languages, LanguageChoice::Auto) {
            return Vec::new();
        }
        settings
            .languages
            .codes()
            .iter()
            .map(|c| catalog.language_name(c))
            .collect()
    }

    /// The prompt a set-up sends, with the job's languages, line breaks and speakers filled in,
    /// and the preset it came from. A model that takes no prompt gets an empty one.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frozen_prompt(
        &self,
        catalog: &Catalog,
        task: Task,
        settings: &JobSettings,
        provider: &ProviderId,
        model: &str,
        preset_id: Option<&str>,
        options: &SetupOptions,
        question_set: Option<&str>,
    ) -> Result<(PromptSnapshot, Preset), EngineError> {
        let accepts_prompt = catalog
            .model(provider, model)
            .is_none_or(|m| m.accepts_prompt);
        let preset = match preset_id {
            Some(id) => self.with_prompts(|p| p.get(id))?,
            None => self.with_prompts(|p| p.default_for(task)),
        };
        let ctx = Self::render_context(catalog, task, settings, options);
        let mut prompt = preset.snapshot(&ctx);
        // The researcher's question goes with an analysis's request: the one typed for the
        // set-up, or else the one its prompt keeps.
        if task == Task::Analysis {
            let options = with_preset_question(task, options, &preset);
            prompt.user_prompt = options.with_question(&prompt.user_prompt);
        }
        if !accepts_prompt || task == Task::QuickDecision {
            // Dedicated OCR and speech models take no instructions, and a quick decision sends
            // its questions instead; recording none keeps provenance and the cache honest.
            prompt.text = String::new();
            prompt.user_prompt = String::new();
            prompt.template = String::new();
            prompt.preset_id = None;
            // A quick decision's record names the saved set its questions came from: the
            // prompt's name is in no cache key, so the same questions named otherwise are not
            // asked again.
            let named = question_set.map(str::trim).filter(|n| !n.is_empty());
            prompt.preset_name = if task == Task::QuickDecision {
                named.unwrap_or(UNNAMED_QUESTIONS).to_string()
            } else {
                "None (this model takes no prompt)".into()
            };
        }
        // …but one that writes its pages in blocks is asked for them in the words it was trained
        // with, recorded as sent.
        if reads_in_blocks(catalog, task, provider, model) {
            prompt.template = kalamu_core::page_blocks::SYSTEM_PROMPT.to_string();
            prompt.text = prompt.template.clone();
            prompt.user_prompt = kalamu_core::page_blocks::INSTRUCTION.to_string();
            prompt.preset_name = BLOCKS_PROMPT.into();
        }
        Ok((prompt, preset))
    }

    /// The values a preset's variables take for a job; line breaks only where text is written
    /// out page by page.
    fn render_context(
        catalog: &Catalog,
        task: Task,
        settings: &JobSettings,
        options: &SetupOptions,
    ) -> RenderContext {
        RenderContext {
            languages: settings.languages.clone(),
            language_names: Self::language_names(catalog, settings),
            speakers: options.speakers,
            line_breaks: settings.line_breaks.filter(|_| task.has_line_breaks()),
            answers: task.answers_in_language(),
        }
    }

    /// A table of contents' second step: the chosen model, or the pages' own, with the preset's
    /// instructions for combining the pages, frozen.
    pub(crate) fn merge_step(
        &self,
        catalog: &Catalog,
        settings: &JobSettings,
        request: &SetupRequest,
        preset: Preset,
    ) -> Result<MergeStep, EngineError> {
        let mut chosen = request.merge.clone().unwrap_or_else(|| MergeModel {
            provider: request.provider.clone(),
            model: request.model.clone(),
        });
        chosen.model = catalog
            .canonical_id(&chosen.provider, &chosen.model)
            .to_string();
        let provider = self.provider(&chosen.provider)?;
        let reads_text = catalog
            .model(&chosen.provider, &chosen.model)
            .is_none_or(|m| m.does(Task::Analysis) && Task::merges(m.inputs_for(Task::Analysis)));
        if !provider
            .accepted_inputs(Task::Contents)
            .contains(&"text/plain")
            || !reads_text
        {
            return Err(EngineError::UnsupportedModel(chosen.model));
        }
        let ctx = Self::render_context(catalog, Task::Contents, settings, &request.options);
        let prompt = preset
            .merge_snapshot(&ctx)
            .ok_or(EngineError::Prompt(kalamu_prompts::PromptError::Incomplete))?;
        Ok(MergeStep {
            provider: chosen.provider,
            model: chosen.model,
            prompt,
        })
    }
}

/// Whether a model is asked for its pages in blocks, each with its place, with the prompt it was
/// trained with ([`kalamu_core::page_blocks`]): a model of the researcher's own server whose
/// trial showed it, as its entry says.
pub(crate) fn reads_in_blocks(
    catalog: &Catalog,
    task: Task,
    provider: &ProviderId,
    model: &str,
) -> bool {
    task == Task::TextExtraction
        && catalog
            .model(provider, model)
            .is_some_and(|m| m.page_blocks)
}

/// A quick decision's questions as a set-up freezes them: each question given a key from its
/// text where it has none, the set checked ([`kalamu_core::QuestionSet::validate`]), and held
/// to the most questions one request to the model takes, as the catalogue says. A set-up with
/// no questions is refused as a set without any.
fn questions_for(
    catalog: &Catalog,
    request: &SetupRequest,
    questions: Option<kalamu_core::QuestionSet>,
) -> Result<kalamu_core::QuestionSet, EngineError> {
    let mut questions = questions.unwrap_or_default();
    questions.assign_keys();
    questions.validate()?;
    let limits = kalamu_core::DecisionLimits {
        max_questions: catalog
            .model(&request.provider, &request.model)
            .and_then(|m| m.limits.max_questions),
    };
    questions.check_limits(limits)?;
    Ok(questions)
}

/// A set-up's options with the question and the themes its analysis prompt keeps
/// ([`Preset::question`], [`Preset::themes`]) when the researcher typed none for it: what is typed
/// replaces the prompt's. Unchanged for another task, or a prompt without them, so those cache
/// keys stay as they were.
pub(crate) fn with_preset_question(
    task: Task,
    options: &SetupOptions,
    preset: &Preset,
) -> SetupOptions {
    let mut out = options.clone();
    if task != Task::Analysis {
        return out;
    }
    let typed = |v: &Option<String>| v.as_deref().is_some_and(|q| !q.trim().is_empty());
    let kept = |v: &Option<String>| {
        v.as_deref()
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(str::to_string)
    };
    if !typed(&options.question)
        && let Some(question) = kept(&preset.question)
    {
        out.question = Some(question);
    }
    if !typed(&options.themes)
        && let Some(themes) = kept(&preset.themes)
    {
        out.themes = Some(themes);
    }
    out
}

/// A new job of set-ups already frozen, not yet recorded.
pub(crate) fn build_job(
    name: String,
    task: Task,
    sources: Vec<SourceFile>,
    setups: Vec<Setup>,
    settings: JobSettings,
    mut output: OutputSettings,
) -> Job {
    // Formats the task does not write (from a pipeline of another task) are left out, and
    // subtitles of a translation whose text has no times (`Task::writes`).
    output.formats.retain(|f| task.writes(*f, &sources));
    Job {
        id: JobId::new(),
        name,
        task,
        created_at: Timestamp::now(),
        sources,
        setups,
        settings,
        output,
        status: JobStatus::Pending,
    }
}
