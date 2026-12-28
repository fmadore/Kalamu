//! What a selection is worked out from: what a question said of the documents and whether they
//! changed since, and what each document kept gives a pipeline, as its reading's corrected text
//! or its own file, or why it gives neither.

use std::collections::{HashMap, HashSet};

use kalamu_core::{
    CannotReadWhy, DocumentId, HandoffInput, HandoffReads, InputFrom, InputKind, JobId, Outcome,
    SetupId, SourceFile, SourceId, Task,
};
use kalamu_engine::{Engine, EngineError, Freshness, NewJob, ResultText, prepared_as};
use kalamu_projects::{Answered, DecisionsSaid, QuestionAsked, ReadIn, Reviewed};
use kalamu_prompts::Pipeline;

/// What the kept documents give the pipeline, by document.
#[derive(Default)]
pub(super) struct Given {
    pub outcomes: HashMap<DocumentId, Outcome>,
    pub sources: Vec<(DocumentId, SourceFile)>,
    pub texts: Vec<ResultText>,
}

/// What the quick decisions that asked `asked` said of their files, read from what is stored;
/// nothing for an analysis's question, whose answers the project holds.
pub(super) fn said_of(
    engine: &Engine,
    asked: &QuestionAsked,
) -> Result<DecisionsSaid, EngineError> {
    let mut out = DecisionsSaid::new();
    if asked.question.task != Task::QuickDecision {
        return Ok(out);
    }
    let mut read = HashSet::new();
    for &(job, _) in &asked.by {
        if !read.insert(job) {
            continue;
        }
        for setup in engine.decision_table(job)?.setups {
            for source in setup.sources {
                out.insert((job, setup.setup_id, source.source_id), source.read.answers);
            }
        }
    }
    Ok(out)
}

/// The documents that are no longer what the question was asked of: read into another text
/// since, their text corrected since, or their file changed.
pub(super) fn changed_since(
    engine: &Engine,
    answers: &HashMap<DocumentId, Answered>,
) -> Result<HashSet<DocumentId>, EngineError> {
    let mut changed = HashSet::new();
    let mut texts: HashMap<JobId, HashMap<SourceId, Vec<DocumentId>>> = HashMap::new();
    for (document, answer) in answers.iter().filter(|(_, a)| a.of.answered()) {
        if answer.read_again {
            changed.insert(*document);
        } else if answer.source.derived_from.is_some() {
            texts
                .entry(answer.of.job_id())
                .or_default()
                .entry(answer.source.id)
                .or_default()
                .push(*document);
        } else if engine.file_changed(&answer.source) {
            changed.insert(*document);
        }
    }
    for (job, sources) in texts {
        let asked: HashSet<SourceId> = sources.keys().copied().collect();
        for state in engine.derived_states_of(job, &asked)? {
            if state.freshness == Freshness::Changed {
                changed.extend(sources.get(&state.source_id).into_iter().flatten());
            }
        }
    }
    Ok(changed)
}

/// What each document kept gives a pipeline of `task` told to read `reads`: a reading's
/// corrected text, its own file, or why neither.
pub(super) fn given_of(
    engine: &Engine,
    reviewed: &Reviewed,
    task: Task,
    reads: HandoffReads,
    kept: &[DocumentId],
) -> Result<Given, EngineError> {
    let kept: HashSet<DocumentId> = kept.iter().copied().collect();
    let mut out = Given::default();
    let mut wanted = Vec::new();
    let mut own = Vec::new();
    for document in reviewed.documents.iter().filter(|d| kept.contains(&d.id)) {
        let read_in = match reads {
            HandoffReads::Texts => reviewed.text_of(document.id, task),
            HandoffReads::Files => ReadIn::Nothing,
        };
        match read_in {
            ReadIn::Text(from) => wanted.push((document, from)),
            ReadIn::Several(readings) => {
                out.outcomes
                    .insert(document.id, Outcome::NoReadingChosen { readings });
            }
            // A text file is its own text.
            ReadIn::Nothing
                if reads == HandoffReads::Files || document.source.kind == InputKind::Text =>
            {
                own.push(document);
            }
            ReadIn::Nothing => {
                let why = CannotReadWhy::NoText;
                out.outcomes
                    .insert(document.id, Outcome::CannotRead { why });
            }
        }
    }
    let places: Vec<(JobId, SetupId, SourceId)> = wanted
        .iter()
        .filter_map(|(_, from)| match from {
            InputFrom::Reading {
                job_id,
                setup_id,
                source_id,
                ..
            } => Some((*job_id, *setup_id, *source_id)),
            InputFrom::File => None,
        })
        .collect();
    let mut sources: HashMap<DocumentId, SourceFile> = HashMap::new();
    for ((document, from), text) in wanted.into_iter().zip(engine.result_texts(&places)?) {
        let Some(text) = text else {
            let why = CannotReadWhy::NoText;
            out.outcomes
                .insert(document.id, Outcome::CannotRead { why });
            continue;
        };
        out.outcomes.insert(
            document.id,
            reads_it(&text.source, from, text.missing().to_vec()),
        );
        sources.insert(document.id, text.source.clone());
        out.texts.push(text);
    }
    for document in own {
        match engine.own_file(&document.source)? {
            Ok(source) => {
                let outcome = reads_it(&source, InputFrom::File, Vec::new());
                out.outcomes.insert(document.id, outcome);
                sources.insert(document.id, source);
            }
            Err(why) => {
                out.outcomes
                    .insert(document.id, Outcome::CannotRead { why });
            }
        }
    }
    // The job reads them in the project's order.
    out.sources = reviewed
        .documents
        .iter()
        .filter_map(|d| Some((d.id, sources.remove(&d.id)?)))
        .collect();
    Ok(out)
}

fn reads_it(source: &SourceFile, from: InputFrom, missing: Vec<u32>) -> Outcome {
    Outcome::Reads {
        source_id: source.id,
        input: HandoffInput {
            from,
            file_name: source.file_name.clone(),
            sha256: source.sha256.clone(),
            missing,
            prepared: prepared_as(source),
        },
    }
}

/// Takes out of `given` what the pipeline's models would refuse: files of a kind they do not
/// read, and texts longer than they read.
pub(super) fn leave_unread(
    engine: &Engine,
    pipeline: &Pipeline,
    reads: HandoffReads,
    new: &mut NewJob,
    given: &mut Given,
) -> Result<(), EngineError> {
    let sources: Vec<SourceFile> = given.sources.iter().map(|(_, s)| s.clone()).collect();
    let taken = engine.taken(pipeline, &sources)?;
    // A text its prompt can quote is what a file it does not take still lacks.
    let lacks_text = reads == HandoffReads::Files
        && taken.contains(&false)
        && engine.quotes(pipeline).unwrap_or(false);
    let mut refused: HashMap<SourceId, CannotReadWhy> = sources
        .iter()
        .zip(&taken)
        .filter(|(_, taken)| !**taken)
        .map(|(source, _)| {
            let why = if lacks_text && source.kind != InputKind::Text {
                CannotReadWhy::NoText
            } else {
                CannotReadWhy::OtherKind
            };
            (source.id, why)
        })
        .collect();
    new.sources = sources
        .into_iter()
        .filter(|s| !refused.contains_key(&s.id))
        .collect();
    for source in engine.too_long(new)? {
        refused.insert(source, CannotReadWhy::TooLong);
    }
    given.sources.retain(|(document, source)| {
        let Some(why) = refused.get(&source.id) else {
            return true;
        };
        given
            .outcomes
            .insert(*document, Outcome::CannotRead { why: *why });
        false
    });
    Ok(())
}
