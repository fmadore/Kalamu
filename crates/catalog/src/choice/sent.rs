//! What a set-up as chosen sends, and the formats it can be written in.

use kalamu_core::{
    ExportFormat, MergeModel, SCREENING_PRESET, SetupOptions, SetupRequest, SourceFile, Task,
};

use super::{SetupChoice, vocabulary_of};
use crate::Catalog;

impl Catalog {
    /// What a set-up as chosen sends: only what its model takes. No prompt for a model that
    /// takes none; speakers and their times, names to spell and English for a transcription
    /// model that gives them; the page before for an analysis (the engine keeps it for records
    /// alone); the page's image for a correction by a model that reads images; the question for
    /// a set-up that follows *Does it speak of my question?*; a table of contents' combining
    /// model.
    pub fn request(&self, task: Task, choice: &SetupChoice) -> SetupRequest {
        let model = self.model(&choice.provider, &choice.model);
        let transcribes = task == Task::AudioTranscription;
        let accepts_prompt = model.is_none_or(|m| m.accepts_prompt);
        let vocabulary = if transcribes && model.is_some_and(|m| m.vocabulary) {
            vocabulary_of(&choice.vocabulary)
        } else {
            String::new()
        };
        let reads_images = model.is_some_and(|m| m.reads_images_for(task));
        let asks_question = task == Task::Analysis
            && choice.preset_id.as_deref() == Some(SCREENING_PRESET)
            && accepts_prompt;
        let question = choice
            .question
            .as_deref()
            .map(str::trim)
            .filter(|q| asks_question && !q.is_empty());
        let label = choice.label.trim();
        SetupRequest {
            // The saved set's name, for provenance alone: no cache key holds it.
            question_set: choice
                .question_set
                .as_deref()
                .map(str::trim)
                .filter(|n| task == Task::QuickDecision && !n.is_empty())
                .map(str::to_string),
            provider: choice.provider.clone(),
            model: choice.model.clone(),
            preset_id: choice.preset_id.clone().filter(|_| accepts_prompt),
            label: (!label.is_empty()).then(|| label.to_string()),
            options: SetupOptions {
                temperature: None,
                diarize: transcribes && choice.diarize && model.is_none_or(|m| m.speakers),
                timestamps: transcribes && choice.timestamps && model.is_none_or(|m| m.timestamps),
                speakers: None,
                reasoning: choice.reasoning.clone(),
                vocabulary: (!vocabulary.is_empty()).then_some(vocabulary),
                translate: transcribes && model.is_some_and(|m| m.translates) && choice.translate,
                question: question.map(str::to_string),
                themes: None,
                page_before: task == Task::Analysis && choice.page_before,
                counter_reading: false,
                with_page: task == Task::TextCorrection && choice.with_page && reads_images,
                glossary: choice
                    .glossary
                    .as_deref()
                    .filter(|_| task == Task::Translation)
                    .and_then(kalamu_core::glossary::settled),
                // A quick decision's questions and the resolution its pages are read at; the
                // engine checks the questions and settles the resolution when the job is made.
                questions: choice
                    .questions
                    .clone()
                    .filter(|_| task == Task::QuickDecision),
                resolution: choice
                    .resolution
                    .clone()
                    .filter(|_| task == Task::QuickDecision),
                // Settled by the engine from the model's entry, never chosen.
                page_blocks: false,
            },
            merge: (task == Task::Contents && !choice.merge_model.is_empty()).then(|| MergeModel {
                provider: choice.merge_provider.clone(),
                model: choice.merge_model.clone(),
            }),
        }
    }

    /// The formats to offer for set-ups of a task: a searchable PDF, ALTO and PAGE XML only when
    /// a chosen model reports where text sits on the page or a text correction reads a placed
    /// extraction (#262), subtitles of a translation only when it reads a transcript that kept
    /// its times. Without `sources` (a pipeline, whose texts come later) those formats stay, and
    /// the engine leaves them out of a job whose sources lack them. BibTeX, RIS and CSL JSON are
    /// never among them: only the prompt says that a set-up reads bibliographies, so the engine,
    /// which has the prompts, adds them.
    pub fn offered_formats(
        &self,
        task: Task,
        choices: &[SetupChoice],
        sources: Option<&[SourceFile]>,
    ) -> Vec<ExportFormat> {
        let placed = |s: &SourceFile| s.derived_from.as_ref().is_some_and(|d| d.placed);
        let timed = |s: &SourceFile| s.derived_from.as_ref().is_some_and(|d| d.timed);
        let layout = choices
            .iter()
            .any(|c| self.model(&c.provider, &c.model).is_some_and(|m| m.layout))
            || (task == Task::TextCorrection && sources.is_none_or(|s| s.iter().any(placed)));
        let times = sources.is_none_or(|s| task != Task::Translation || s.iter().any(timed));
        task.formats()
            .iter()
            .copied()
            .filter(|f| {
                (!f.needs_layout() || layout)
                    && (!f.needs_times() || times)
                    && !f.needs_references()
            })
            .collect()
    }

    /// The set-ups, by their place, that a searchable PDF, ALTO and PAGE XML are not written for
    /// while they are for others: their model does not report where its text sits. None when no
    /// model does, as those formats are then not offered, nor for a correction, whose text's
    /// place comes with each file.
    pub(super) fn unplaced(&self, task: Task, choices: &[SetupChoice]) -> Vec<usize> {
        let placed = |c: &SetupChoice| self.model(&c.provider, &c.model).is_some_and(|m| m.layout);
        if task == Task::TextCorrection
            || !task.formats().iter().any(|f| f.needs_layout())
            || !choices.iter().any(placed)
        {
            return Vec::new();
        }
        let without =
            |(i, c): (usize, &SetupChoice)| (!c.model.is_empty() && !placed(c)).then_some(i);
        choices.iter().enumerate().filter_map(without).collect()
    }
}
