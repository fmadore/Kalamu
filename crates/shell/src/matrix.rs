//! The comparison table (#675) for both shells: what a project's stores hold
//! ([`kalamu_projects::AnswerMatrix`]), with what only the engine can tell of it (whether what
//! each reading was made from is still the document's, and which passages the text no longer
//! holds), and the saved pipeline that asks each analysis's prompt, for the documents it lacks to
//! be read. No model is called, and nothing is made or kept.

use std::collections::HashSet;

use kalamu_core::{CollectionId, DocumentId, JobId, ProjectId, SourceFile, Task};
use kalamu_engine::{Engine, EngineError};
use kalamu_projects::{AnswerMatrix, DecisionWords, MatrixAnalysis, MatrixAsk, Projects};
use kalamu_prompts::Pipeline;

use crate::changed::changed;
use crate::projects::NotRead;

/// The table asked for, counted, filtered and in order. `pipelines` are those saved, and
/// `words` what a decision is tagged with.
pub fn read(
    engine: &Engine,
    projects: &Projects,
    pipelines: &[Pipeline],
    words: &DecisionWords,
    ask: &MatrixAsk,
) -> Result<AnswerMatrix, NotRead> {
    let mut matrix = projects.answer_matrix(ask, words)?;
    say_changed(engine, &mut matrix)?;
    let default = default_prompt(engine);
    for analysis in &mut matrix.analyses {
        analysis.pipeline_id = asked_by(pipelines, analysis, &default).map(|p| p.id.clone());
    }
    Ok(matrix.shown(&ask.filter, ask.order))
}

/// Says which readings were made from a text or a file that has changed since, with the
/// passages of theirs the text no longer holds.
fn say_changed(engine: &Engine, matrix: &mut AnswerMatrix) -> Result<(), EngineError> {
    let read: Vec<(usize, JobId, SourceFile)> = matrix
        .readings_mut()
        .enumerate()
        .filter_map(|(at, reading)| {
            let job = reading.of.as_ref()?.job_id;
            Some((at, job, reading.source()?.clone()))
        })
        .collect();
    let changed = changed(engine, read)?;
    for (at, reading) in matrix.readings_mut().enumerate() {
        if !changed.contains(&at) {
            continue;
        }
        let passages = match reading.source() {
            Some(source) => engine.changed_passages(source, [reading.answers()])?,
            None => Vec::new(),
        };
        reading.changed(passages);
    }
    Ok(())
}

/// The documents of a project, or of a collection, that `pipeline`'s analysis lacks, as the
/// table counts them of the documents it opens on (those kept, where any is): not read, not to
/// be read, or read in a text or a file that has changed since; with `outdated`, those read
/// under an earlier version of its prompt too. Every one of them when it read none.
pub fn lacking(
    engine: &Engine,
    projects: &Projects,
    words: &DecisionWords,
    (project, collection): (ProjectId, Option<CollectionId>),
    pipeline: &Pipeline,
    outdated: bool,
) -> Result<Vec<DocumentId>, NotRead> {
    let mut ask = MatrixAsk {
        collection,
        ..MatrixAsk::of(project)
    };
    let default = default_prompt(engine);
    let analyses = projects.compared_analyses(&ask, words)?;
    let asked: Vec<&MatrixAnalysis> = analyses
        .iter()
        .filter(|a| asks(pipeline, a, &default).is_some())
        .collect();
    ask.analyses = asked.iter().map(|a| a.id.clone()).collect();
    let matrix = read(engine, projects, &[], words, &ask)?;
    if asked.is_empty() {
        return Ok(matrix.rows.iter().map(|row| row.document_id).collect());
    }
    let lacks: HashSet<DocumentId> = matrix
        .analyses_shown()
        .flat_map(|a| {
            let outdated = a.outdated.iter().filter(|_| outdated);
            a.lacking.iter().chain(outdated).copied()
        })
        .collect();
    let rows = matrix.rows.iter().map(|row| row.document_id);
    Ok(rows.filter(|d| lacks.contains(d)).collect())
}

/// The prompt a set-up of an analysis that names none asks.
fn default_prompt(engine: &Engine) -> String {
    engine.with_prompts(|p| p.default_for(Task::Analysis)).id
}

/// How many of the documents an analysis read were read by a model that `pipeline` asks its
/// prompt with, whatever the prompt has become since; none for a pipeline that does not ask it.
fn asks(pipeline: &Pipeline, analysis: &MatrixAnalysis, default: &str) -> Option<u32> {
    let preset = analysis.preset_id.as_deref()?;
    if pipeline.task != Task::Analysis {
        return None;
    }
    let asking = pipeline.setups.iter().filter(|setup| {
        let question = setup.options.question.as_deref().map(str::trim);
        setup.preset_id.as_deref().unwrap_or(default) == preset
            && question.filter(|q| !q.is_empty()) == analysis.question.as_deref()
    });
    let read = asking.map(|setup| {
        let kinds = analysis.kinds.iter();
        kinds
            .filter(|kind| kind.provider == setup.provider && kind.model == setup.model)
            .map(|kind| kind.documents)
            .sum::<u32>()
    });
    read.max()
}

/// The saved pipeline that asks what `analysis` asked: with the model that read the most of its
/// documents where there are several, asking nothing else, and the one saved last.
fn asked_by<'a>(
    pipelines: &'a [Pipeline],
    analysis: &MatrixAnalysis,
    default: &str,
) -> Option<&'a Pipeline> {
    pipelines
        .iter()
        .filter_map(|p| Some((asks(p, analysis, default)?, p)))
        .max_by_key(|(read, p)| (*read, p.setups.len() == 1, p.updated_at))
        .map(|(_, pipeline)| pipeline)
}
