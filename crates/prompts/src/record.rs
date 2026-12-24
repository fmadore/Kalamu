//! A pipeline as a file to share or cite: everything that decides its results, from the models
//! and the settings each provider sends to the full text of every prompt and its fields. The
//! JSON file can be imported into another Kalamu; the Markdown version reads as a methods
//! appendix. Both are built by the engine, which knows the catalogue and the providers.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::citation::{KALAMU_DOI, doi_url};
use kalamu_core::provenance::{GeneratorInfo, ProvenancePrompt};
use kalamu_core::{
    LanguageChoice, LineBreaks, OutputDestination, RequestSetting, Task, Timestamp, glossary,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{Pipeline, PipelineLibrary, Preset, PromptError, PromptLibrary};

mod tables;

use tables::{fenced, fields_table, glossary_table, questions};

const FILE_FORMAT: &str = "kalamu-pipeline";
/// Files exported before the app was renamed from Scriptorium.
const LEGACY_FILE_FORMAT: &str = "scriptorium-pipeline";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PipelineFile {
    pub format: String,
    pub version: u32,
    pub generator: GeneratorInfo,
    pub exported_at: Timestamp,
    /// Without its output folder, a local path that means nothing elsewhere.
    pub pipeline: Pipeline,
    /// English names of the chosen languages, as the prompts state them.
    pub language_names: Vec<String>,
    /// One per set-up, in the pipeline's order.
    pub setups: Vec<SetupRecord>,
    /// The presets the set-ups use, so the file runs the same prompts elsewhere.
    pub presets: Vec<Preset>,
}

/// What one set-up sends, in words a methods section can quote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SetupRecord {
    pub provider_name: String,
    pub model_name: String,
    /// Fixed settings the provider sends with every request.
    pub request: Vec<RequestSetting>,
    /// The prompt as sent, hashed as in each result's provenance. `None` for a model that
    /// takes no prompt.
    pub prompt: Option<ProvenancePrompt>,
    /// For a table of contents, the second step, which combines the pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge: Option<Box<SetupRecord>>,
}

impl PipelineFile {
    pub fn new(
        mut pipeline: Pipeline,
        app_version: &str,
        language_names: Vec<String>,
        setups: Vec<SetupRecord>,
        presets: Vec<Preset>,
    ) -> Self {
        pipeline.destination = OutputDestination::default();
        Self {
            format: FILE_FORMAT.into(),
            version: 1,
            generator: GeneratorInfo {
                name: "Kalamu".into(),
                version: app_version.into(),
                interface: None,
            },
            exported_at: Timestamp::now(),
            pipeline,
            language_names,
            setups,
            presets,
        }
    }

    pub fn to_json(&self) -> Result<String, PromptError> {
        serde_json::to_string_pretty(self).map_err(crate::io)
    }

    /// Parses and validates an exported pipeline JSON file (`kalamu-pipeline`, version 1) without
    /// importing it into the saved pipelines library (#345).
    pub fn parse(json: &str) -> Result<Self, PromptError> {
        let file: Self =
            serde_json::from_str(json).map_err(|e| PromptError::InvalidImport(e.to_string()))?;
        if (file.format != FILE_FORMAT && file.format != LEGACY_FILE_FORMAT) || file.version > 1 {
            return Err(PromptError::InvalidImport(file.format));
        }
        Ok(file)
    }

    /// Turns a parsed pipeline file into a runnable [`Pipeline`], matching or adding any bundled
    /// presets into `prompts` without saving the pipeline itself into [`PipelineLibrary`] (#345).
    /// With it, the ids of the presets added, for a caller that ends up not using it.
    pub fn into_pipeline(
        self,
        prompts: &mut PromptLibrary,
    ) -> Result<(Pipeline, Vec<String>), PromptError> {
        let received = import_presets(self.presets, &self.pipeline.name, prompts)?;
        let mut pipeline = self.pipeline;
        remap_presets(&mut pipeline, &received.ids);
        pipeline.id = String::new();
        pipeline.destination = OutputDestination::default();
        Ok((pipeline, received.added))
    }

    /// The record as Markdown, for a methods section or an appendix.
    pub fn to_markdown(&self) -> String {
        let p = &self.pipeline;
        let mut out = String::new();
        let _ = writeln!(out, "# {}\n", p.name);
        let _ = writeln!(
            out,
            "A Kalamu pipeline, exported on {} from {} {}. The JSON file exported with \
             it can be imported into Kalamu to run the same pipeline.\n",
            self.exported_at.utc_date(),
            self.generator.name,
            self.generator.version
        );
        cite_kalamu(&mut out, KALAMU_DOI);
        out.push_str(&self.sections(2));
        out
    }

    /// The record's sections, from *Task* on, under headings of `level`: a workflow's record has
    /// them a level down, under each step. What a prompt holds is never rewritten: it is the text
    /// its fingerprint is of, headings of its own included.
    pub(crate) fn sections(&self, level: usize) -> String {
        let p = &self.pipeline;
        let h = "#".repeat(level);
        let mut out = String::new();
        let _ = writeln!(out, "{h} Task\n");
        let _ = writeln!(out, "- Task: {}", task_name(p.task));
        // An analysis's, a table of contents' or a translation's language is the one its
        // answers are written in.
        let answers = p.task.answers_in_language();
        let languages = match &p.settings.languages {
            LanguageChoice::Explicit(_) if !self.language_names.is_empty() => {
                self.language_names.join(", ")
            }
            _ if answers => "the document's own".into(),
            _ => "detected automatically".into(),
        };
        if answers {
            let _ = writeln!(out, "- Language of the answers: {languages}");
        } else {
            let _ = writeln!(out, "- Languages: {languages}");
        }
        if matches!(p.task, Task::TextExtraction | Task::TextCorrection) {
            let lines = match p.settings.line_breaks {
                Some(LineBreaks::AsOnPage) => "kept as on the page",
                Some(LineBreaks::RunningText) => "joined into running text",
                None => "as the prompt says",
            };
            let _ = writeln!(out, "- Lines: {lines}");
        }
        match p.settings.pages_per_call {
            Some(kalamu_core::PagesPerCall::Several { pages }) => {
                let _ = writeln!(
                    out,
                    "- Pages per call: up to {pages}, as many as the model can write in one \
                     answer; each page split out at its mark, a page not marked read alone"
                );
            }
            Some(kalamu_core::PagesPerCall::Whole) => {
                let _ = writeln!(
                    out,
                    "- Pages per call: as many as the model can write in one answer; each page \
                     split out at its mark, a page not marked read alone"
                );
            }
            _ => {}
        }
        match p.settings.page_sample() {
            kalamu_core::PageSample::First(n) => {
                let _ = writeln!(out, "- Sample: the first {n} pages of each document only");
            }
            kalamu_core::PageSample::Spread(n) => {
                let _ = writeln!(
                    out,
                    "- Sample: {n} pages spread through each document, its first page left out"
                );
            }
            kalamu_core::PageSample::All => {}
        }
        if !p.formats.is_empty() {
            let formats: Vec<&str> = p.formats.iter().map(|f| f.extension()).collect();
            let _ = writeln!(out, "- Output formats: {}", formats.join(", "));
        }
        let several = self.setups.len() > 1;
        for (i, (setup, record)) in p.setups.iter().zip(&self.setups).enumerate() {
            let title = setup
                .label
                .clone()
                .filter(|l| !l.trim().is_empty())
                .unwrap_or_else(|| record.model_name.clone());
            if several {
                let _ = writeln!(out, "\n{h} Set-up {}: {title}\n", i + 1);
            } else {
                let _ = writeln!(out, "\n{h} Model and prompt\n");
            }
            if p.task == Task::Contents {
                out.push_str("Each page is read for the articles or items on it.\n\n");
            }
            let _ = writeln!(out, "- Provider: {}", record.provider_name);
            let _ = writeln!(out, "- Model: {} (`{}`)", record.model_name, setup.model);
            if p.task == Task::AudioTranscription {
                let yes_no = |b: bool| if b { "yes" } else { "no" };
                let _ = writeln!(out, "- Speaker labels: {}", yes_no(setup.options.diarize));
                let _ = writeln!(out, "- Timestamps: {}", yes_no(setup.options.timestamps));
                if let Some(n) = setup.options.speakers {
                    let _ = writeln!(out, "- Expected speakers: {n}");
                }
                let names = setup.options.vocabulary_terms();
                if !names.is_empty() {
                    let _ = writeln!(out, "- Names and words to spell: {}", names.join(", "));
                }
            }
            if setup.options.page_before {
                out.push_str("- Pages: each read with the last entry of the page before\n");
            }
            if setup.options.with_page {
                out.push_str("- Pages: each page's image sent beside its text\n");
            }
            request_settings(&mut out, record);
            let Some(prompt) = &record.prompt else {
                match &setup.options.questions {
                    Some(set) => questions(&mut out, &h, setup, &set.questions),
                    None => out.push_str("- Prompt: none, this model takes no instructions\n"),
                }
                continue;
            };
            let origin = self
                .presets
                .iter()
                .find(|preset| Some(&preset.id) == prompt.preset_id.as_ref())
                .map_or("", |preset| match (preset.builtin, preset.modified) {
                    (true, false) => " (built in)",
                    (true, true) => " (built in, edited)",
                    _ => " (the researcher's own)",
                });
            let _ = writeln!(out, "- Prompt: {}{origin}", prompt.preset_name);
            let _ = writeln!(out, "- Prompt SHA-256: `{}`", prompt.sha256);
            let _ = writeln!(out, "\n{h}# Instructions\n");
            fenced(&mut out, &prompt.text);
            let _ = writeln!(out, "\n{h}# Request sent with each piece\n");
            fenced(&mut out, &prompt.user_prompt);
            if let Some(text) = &setup.options.glossary {
                glossary_table(&mut out, &h, &glossary::terms(text));
            }
            if let Some(schema) = &prompt.schema {
                let _ = writeln!(out, "\n{h}# Fields\n");
                out.push_str("| Field | Answer | Instructions | Reason |\n");
                out.push_str("| --- | --- | --- | --- |\n");
                fields_table(&mut out, &schema.fields, "");
            }
            if let Some(merge) = &record.merge {
                let _ = writeln!(out, "\n{h}# Combining the pages\n");
                out.push_str(
                    "Each document's page readings are then combined into one entry per article \
                     or item, in one call.\n\n",
                );
                let _ = writeln!(out, "- Provider: {}", merge.provider_name);
                let model = setup.merge.as_ref().map_or("", |m| m.model.as_str());
                let _ = writeln!(out, "- Model: {} (`{model}`)", merge.model_name);
                request_settings(&mut out, merge);
                if let Some(prompt) = &merge.prompt {
                    let _ = writeln!(out, "- Prompt SHA-256: `{}`", prompt.sha256);
                    let _ = writeln!(out, "\n{h}## Instructions\n");
                    fenced(&mut out, &prompt.text);
                    let _ = writeln!(out, "\n{h}## Request\n");
                    fenced(&mut out, &prompt.user_prompt);
                }
            }
        }
        out
    }
}

fn request_settings(out: &mut String, record: &SetupRecord) {
    if record.request.is_empty() {
        out.push_str("- Request settings: the provider's defaults\n");
    } else {
        let settings: Vec<String> = record
            .request
            .iter()
            .map(|s| format!("`{}` = `{}`", s.name, s.value))
            .collect();
        let _ = writeln!(out, "- Request settings: {}", settings.join(", "));
    }
}

impl PipelineLibrary {
    /// Adds the pipeline in a shared file, with its presets. A preset identical to one already
    /// here is used as it is; any other becomes a new user preset, so an import never changes
    /// the user's own prompts or the defaults. A pipeline refused adds none of them.
    pub fn import(
        &mut self,
        json: &str,
        prompts: &mut PromptLibrary,
    ) -> Result<Pipeline, PromptError> {
        let (mut pipeline, added) = PipelineFile::parse(json)?.into_pipeline(prompts)?;
        // Never replace a pipeline of the same name.
        pipeline.name = self.free_name(&pipeline.name);
        self.save(pipeline)
            .inspect_err(|_| prompts.take_back(added.iter().map(String::as_str)))
    }
}

/// A shared file's presets as they are here.
pub(crate) struct Received {
    /// The id each preset of the file has here, by its id in the file.
    pub(crate) ids: BTreeMap<String, String>,
    /// The ids of those that were not here and were added.
    pub(crate) added: Vec<String>,
}

/// Adds a shared file's presets, all or none: one identical to a preset already here is used as
/// it is, whether it has the same id or came with an earlier import; any other becomes a new user
/// preset (a default's copy named after `owner`), so an import never changes the user's own
/// prompts or the defaults. Identical is [`Preset::asks_as`]: under the same id the density hint
/// is left out, so a file written before it existed still finds the default it was made from.
pub(crate) fn import_presets(
    presets: Vec<Preset>,
    owner: &str,
    prompts: &mut PromptLibrary,
) -> Result<Received, PromptError> {
    let mut ids = BTreeMap::new();
    let (mut theirs, mut new) = (Vec::new(), Vec::new());
    for preset in presets {
        if ids.contains_key(&preset.id) || theirs.contains(&preset.id) {
            continue;
        }
        if prompts
            .get(&preset.id)
            .is_ok_and(|local| local.asks_as(&preset))
        {
            ids.insert(preset.id.clone(), preset.id);
            continue;
        }
        let id = preset.id.clone();
        let mut copy = crate::as_new(preset)?;
        if copy.builtin {
            copy.name = format!("{} ({owner})", copy.name);
        }
        copy.builtin = false;
        copy.modified = false;
        match prompts.own_like(&copy) {
            Some(here) => {
                ids.insert(id, here);
            }
            None => {
                theirs.push(id);
                new.push(copy);
            }
        }
    }
    let added: Vec<String> = prompts.add_all(new)?.into_iter().map(|p| p.id).collect();
    ids.extend(theirs.into_iter().zip(added.iter().cloned()));
    Ok(Received { ids, added })
}

/// Points a pipeline's set-ups at the presets as imported.
pub(crate) fn remap_presets(pipeline: &mut Pipeline, ids: &BTreeMap<String, String>) {
    for setup in &mut pipeline.setups {
        if let Some(id) = setup.preset_id.as_mut()
            && let Some(new) = ids.get(id.as_str())
        {
            *id = new.clone();
        }
    }
}

/// The paragraph that tells a methods section how to cite Kalamu itself, under a record's
/// introduction: its DOI once it has one, and nothing at all before, so no record ever carries a
/// placeholder.
pub(crate) fn cite_kalamu(out: &mut String, doi: Option<&str>) {
    if let Some(doi) = doi {
        let _ = writeln!(
            out,
            "To cite Kalamu: <{}>, the DOI of every version; the version used is the one \
             named above.\n",
            doi_url(doi)
        );
    }
}

pub(crate) fn task_name(task: Task) -> &'static str {
    match task {
        Task::TextExtraction => "text extraction",
        Task::AudioTranscription => "audio transcription",
        Task::Analysis => "analysis",
        Task::Contents => "detailed table of contents",
        Task::TextCorrection => "correction of existing text",
        Task::Translation => "translation",
        Task::QuickDecision => "quick decision",
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use kalamu_core::{ExportFormat, JobSettings, ProviderId, SetupOptions};

    use super::*;
    use crate::RenderContext;
    use kalamu_core::SetupRequest;

    fn file(prompts: &PromptLibrary, preset: &str) -> PipelineFile {
        let preset = prompts.get(preset).unwrap();
        let snapshot = preset.snapshot(&RenderContext::default());
        let pipeline = Pipeline {
            id: "pipeline-1".into(),
            name: "Literature review".into(),
            task: Task::Analysis,
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("mistral"),
                model: "mistral-small-2603".into(),
                preset_id: Some(preset.id.clone()),
                label: None,
                options: SetupOptions::default(),
                merge: None,
            }],
            settings: JobSettings::default(),
            formats: vec![ExportFormat::Csv],
            destination: OutputDestination::Folder("C:\\Users\\someone\\results".into()),
            updated_at: Timestamp(0),
        };
        PipelineFile::new(
            pipeline,
            "1.2.3",
            Vec::new(),
            vec![SetupRecord {
                provider_name: "Mistral".into(),
                model_name: "Mistral Small 4".into(),
                request: vec![RequestSetting::new("reasoning_effort", "none")],
                prompt: Some(ProvenancePrompt {
                    preset_id: snapshot.preset_id,
                    preset_name: snapshot.preset_name,
                    text: snapshot.text,
                    user_prompt: snapshot.user_prompt,
                    sha256: "abc".into(),
                    schema: snapshot.schema,
                }),
                merge: None,
            }],
            vec![preset],
        )
    }

    #[test]
    fn the_record_states_the_model_settings_prompt_and_fields_but_no_local_folder() {
        let prompts = PromptLibrary::in_memory();
        let file = file(&prompts, "analysis.tone");
        assert_eq!(file.pipeline.destination, OutputDestination::default());
        let md = file.to_markdown();
        assert!(md.starts_with("# Literature review\n"));
        assert!(crate::beside::written_by_export(&md));
        assert!(md.contains("- Model: Mistral Small 4 (`mistral-small-2603`)"));
        assert!(md.contains("`reasoning_effort` = `none`"));
        assert!(md.contains("- Prompt: Tone of the document (built in)"));
        assert!(md.contains("### Instructions\n\n```text\n# Tone of the document"));
        assert!(md.contains("| Tone (`tone`) | one of: Positive, Neutral, Negative, Mixed |"));
        assert!(!md.contains("someone"));
    }

    /// A set-up's own words are part of the method (#581): the questions of a quick decision, a
    /// translation's glossary and the names a transcription was given to spell.
    #[test]
    fn the_record_names_the_questions_the_glossary_and_the_names_to_spell() {
        let prompts = PromptLibrary::in_memory();
        let with = |task, prompt: bool, options: SetupOptions, set: Option<&str>| {
            let mut file = file(&prompts, "analysis.tone");
            file.pipeline.task = task;
            file.pipeline.setups[0].options = options;
            file.pipeline.setups[0].question_set = set.map(str::to_string);
            if !prompt {
                file.setups[0].prompt = None;
            }
            file.to_markdown()
        };

        let questions = serde_json::from_str(
            r#"{"questions": [
                {"key": "handwritten", "instructions": "Is this page | handwritten?",
                 "kind": {"type": "yes_no", "yes": "most of it is"}},
                {"key": "kind", "instructions": "What is it?",
                 "kind": {"type": "choice", "options": [
                    {"id": "letter", "description": "a letter or a note"}, {"id": "map"}]}},
                {"key": "legible", "instructions": "How legible is it?",
                 "kind": {"type": "scale", "levels": ["Illegible", "Easy to read"]}}]}"#,
        )
        .unwrap();
        let decision = SetupOptions {
            questions: Some(questions),
            ..SetupOptions::default()
        };
        let md = with(Task::QuickDecision, false, decision, Some("Kind of page"));
        assert!(
            md.contains("- Questions: 3, the set Kind of page\n"),
            "{md}"
        );
        assert!(!md.contains("Prompt: none"), "{md}");
        assert!(md.contains(
            "### Questions\n\n| Question | Answers |\n| --- | --- |\n\
             | Is this page \\| handwritten? (`handwritten`) | yes (most of it is); no |\n\
             | What is it? (`kind`) | letter (a letter or a note); map |\n\
             | How legible is it? (`legible`) | 1: Illegible; 2: Easy to read |\n"
        ));

        let translation = SetupOptions {
            glossary: Some("Tijaniyya | Tidjaniya = Tijāniyya\nzakat = alms".into()),
            ..SetupOptions::default()
        };
        let md = with(Task::Translation, true, translation, None);
        assert!(
            md.contains("| Tijaniyya, Tidjaniya | Tijāniyya |\n| zakat | alms |\n"),
            "{md}"
        );

        let transcription = SetupOptions {
            vocabulary: Some("Sindou, Hampâté Bâ\nsindou".into()),
            ..SetupOptions::default()
        };
        let md = with(Task::AudioTranscription, false, transcription, None);
        assert!(
            md.contains("- Names and words to spell: Sindou, Hampâté Bâ\n"),
            "{md}"
        );
        assert!(md.contains("- Prompt: none, this model takes no instructions\n"));
    }

    #[test]
    fn the_doi_is_cited_once_there_is_one_and_never_as_a_placeholder() {
        let mut out = String::new();
        cite_kalamu(&mut out, None);
        assert_eq!(out, "");
        cite_kalamu(&mut out, Some("10.5281/zenodo.123"));
        assert_eq!(
            out,
            "To cite Kalamu: <https://doi.org/10.5281/zenodo.123>, the DOI of every version; \
             the version used is the one named above.\n\n"
        );

        // The record as exported today: Kalamu has no DOI yet, so the record names none, and
        // its introduction is still the one an export is recognised by.
        let prompts = PromptLibrary::in_memory();
        let md = file(&prompts, "analysis.tone").to_markdown();
        assert_eq!(md.contains("doi.org"), KALAMU_DOI.is_some());
        assert!(crate::beside::written_by_export(&md));
    }

    #[test]
    fn importing_reuses_identical_presets_and_copies_changed_ones() {
        let mut prompts = PromptLibrary::in_memory();
        let mut pipelines = PipelineLibrary::in_memory();
        let json = file(&prompts, "analysis.tone").to_json().unwrap();
        let first = pipelines.import(&json, &mut prompts).unwrap();
        assert_eq!(first.setups[0].preset_id.as_deref(), Some("analysis.tone"));
        assert_eq!(first.name, "Literature review");

        let mut edited = file(&prompts, "analysis.tone");
        edited.presets[0].instructions = "Judge the tone.".into();
        let second = pipelines
            .import(&edited.to_json().unwrap(), &mut prompts)
            .unwrap();
        assert_eq!(
            second.name, "Literature review (2)",
            "never replaces a pipeline"
        );
        let copy = prompts
            .get(second.setups[0].preset_id.as_deref().unwrap())
            .unwrap();
        assert_eq!(copy.instructions, "Judge the tone.");
        assert!(!copy.builtin);
        assert_eq!(
            prompts.get("analysis.tone").unwrap().instructions,
            PromptLibrary::in_memory()
                .get("analysis.tone")
                .unwrap()
                .instructions,
            "the default is untouched"
        );

        assert!(pipelines.import("{}", &mut prompts).is_err());
    }

    /// The same file read again uses the prompt it added the first time, whatever the prompt is
    /// called by then; and a file refused adds none of its prompts (#582, #583).
    #[test]
    fn a_file_read_again_adds_nothing_and_one_refused_adds_nothing() {
        let own = |prompts: &PromptLibrary| {
            prompts
                .list(None)
                .into_iter()
                .filter(|p| !p.builtin)
                .collect::<Vec<_>>()
        };
        let mut prompts = PromptLibrary::in_memory();
        let mut pipelines = PipelineLibrary::in_memory();
        let mut shared = file(&prompts, "text_extraction.newspaper");
        shared.presets[0].instructions = "Column by column.".into();
        // Written before the density hint.
        shared.presets[0].dense = None;
        let mut read = || {
            let (pipeline, added) = shared.clone().into_pipeline(&mut prompts).unwrap();
            (pipeline.setups[0].preset_id.clone().unwrap(), added.len())
        };
        let (first, added) = read();
        assert_eq!(added, 1);
        assert_eq!(read(), (first.clone(), 0));
        let mut renamed = prompts.get(&first).unwrap();
        renamed.name = "Columns".into();
        prompts.save(renamed).unwrap();
        let again = pipelines
            .import(&shared.to_json().unwrap(), &mut prompts)
            .unwrap();
        assert_eq!(again.setups[0].preset_id.as_deref(), Some(first.as_str()));
        assert_eq!(own(&prompts).len(), 1);

        // Its words changed here since: the file's prompt comes as another.
        let mut edited = prompts.get(&first).unwrap();
        edited.instructions = "Row by row.".into();
        prompts.save(edited).unwrap();
        let (other, added) = shared.clone().into_pipeline(&mut prompts).unwrap();
        assert_ne!(other.setups[0].preset_id.as_deref(), Some(first.as_str()));
        assert_eq!((added.len(), own(&prompts).len()), (1, 2));

        // One of its two prompts cannot be saved; then the pipeline itself.
        let mut refused = file(&prompts, "analysis.tone");
        refused.presets[0].instructions = "Judge the tone.".into();
        let mut empty = prompts.get("analysis.interview").unwrap();
        empty.instructions = String::new();
        refused.presets.push(empty);
        let json = refused.to_json().unwrap();
        assert!(pipelines.import(&json, &mut prompts).is_err());
        assert_eq!(own(&prompts).len(), 2);
        refused.presets.pop();
        refused.pipeline.setups.clear();
        let json = refused.to_json().unwrap();
        assert!(pipelines.import(&json, &mut prompts).is_err());
        assert_eq!(own(&prompts).len(), 2);
    }

    /// A pipeline file written before presets carried a density: the newspaper default, edited,
    /// is copied dense, as the default it came from; a preset that differs only in the hint is
    /// still the local one.
    #[test]
    fn a_pipeline_file_without_the_density_hint_keeps_the_default_s() {
        let mut prompts = PromptLibrary::in_memory();
        let mut pipelines = PipelineLibrary::in_memory();
        let mut old = file(&prompts, "text_extraction.newspaper");
        old.presets[0].dense = None;
        old.presets[0].instructions = "Column by column.".into();
        let json = old.to_json().unwrap();
        assert!(!json.contains("\"dense\""));
        let imported = pipelines.import(&json, &mut prompts).unwrap();
        let copy = prompts
            .get(imported.setups[0].preset_id.as_deref().unwrap())
            .unwrap();
        assert!(copy.id.starts_with("user-") && copy.is_dense());

        let mut same = file(&prompts, "text_extraction.newspaper");
        same.presets[0].dense = Some(false);
        let imported = pipelines
            .import(&same.to_json().unwrap(), &mut prompts)
            .unwrap();
        assert_eq!(
            imported.setups[0].preset_id.as_deref(),
            Some("text_extraction.newspaper")
        );
    }

    #[test]
    fn pipelines_exported_by_scriptorium_still_import() {
        let mut prompts = PromptLibrary::in_memory();
        let mut pipelines = PipelineLibrary::in_memory();
        let mut old = file(&prompts, "analysis.tone");
        old.format = LEGACY_FILE_FORMAT.into();
        let imported = pipelines
            .import(&old.to_json().unwrap(), &mut prompts)
            .unwrap();
        assert_eq!(imported.name, "Literature review");

        old.format = "another-app".into();
        assert!(
            pipelines
                .import(&old.to_json().unwrap(), &mut prompts)
                .is_err()
        );
    }
}
