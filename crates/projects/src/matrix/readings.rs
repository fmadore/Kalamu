//! The table read from the stores: the documents selected, the reading of each that stands for
//! each analysis ([`super::standing`]), and what it says in each column. The answers of every
//! reading shown are read together, however many documents the table compares; what there is to
//! compare is known without any ([`Projects::compared_analyses`]).

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use kalamu_core::{
    CacheKey, Document, DocumentId, Field, FieldAnswer, FieldValue, JobId, JobReading, MemoTarget,
    PieceStatus, ProjectError, ProjectId, SetupId, SourceFile, SourceId, TagDecision, Timestamp,
    same_tag,
};

use super::analyses::{Analysis, Column, analyses_of};
use super::standing::{Given, ResultKey, Standing};
use super::{
    AnswerMatrix, Behind, MatrixAnalysis, MatrixAsk, MatrixCell, MatrixColumn, MatrixCounts,
    MatrixDecision, MatrixDecisions, MatrixKind, MatrixReading, MatrixRow, MatrixSource,
    MatrixState, MatrixValue, MatrixVersion,
};
use crate::answered::read_again;
use crate::described::{Made, citation_key, made};
use crate::gathered::Gathered;
use crate::{DecisionWords, Projects};

/// What a reading answered.
struct Answered {
    source: SourceFile,
    left: Vec<FieldAnswer>,
    /// Empty when the researcher corrected nothing.
    model: Vec<FieldAnswer>,
    read_at: Option<Timestamp>,
    missing: Vec<u32>,
    parts_failed: Vec<u32>,
}

/// What is compared: the documents selected, and what each analysis made of them, no answer
/// read.
struct Compared<'a> {
    decided: HashMap<DocumentId, TagDecision>,
    decision: MatrixDecision,
    decisions: MatrixDecisions,
    documents: Vec<&'a Document>,
    /// The analyses given a document of the collection, each with what it made of each document
    /// selected, in their order.
    analyses: Vec<(Analysis<'a>, Vec<Standing<'a>>)>,
    /// Those the table shows.
    shown: Vec<bool>,
}

impl Gathered {
    fn compared<'a>(&'a self, ask: &MatrixAsk, words: &DecisionWords) -> Compared<'a> {
        let decided: HashMap<DocumentId, TagDecision> = (self.decisions(words).0)
            .into_iter()
            .map(|(document, (decision, _))| (document, decision))
            .collect();
        let (decision, decisions, documents) =
            select(self, ask, |d: &Document| decided.get(&d.id).copied());
        let mut analyses: Vec<(Analysis<'a>, Vec<Standing<'a>>)> =
            analyses_of(&self.newest_first())
                .into_iter()
                .filter(|analysis| {
                    let mut given = self.tied.all().iter();
                    given.any(|r| analysis.setups.contains_key(&(r.job_id, r.setup_id)))
                })
                .map(|analysis| {
                    let of_each = documents
                        .iter()
                        .map(|d| self.standing(d.id, &analysis, &ask.stands))
                        .collect();
                    (analysis, of_each)
                })
                .collect();
        // The one that read the most first, the newest among those that read as many.
        analyses.sort_by_key(|(_, standing)| {
            let read =
                |s: &&Standing<'_>| matches!(s.state, MatrixState::Read | MatrixState::ToChoose);
            Reverse(standing.iter().filter(read).count())
        });
        let mut shown: Vec<bool> = analyses
            .iter()
            .map(|(analysis, _)| ask.analyses.contains(&analysis.id))
            .collect();
        if !shown.contains(&true)
            && let Some(first) = shown.first_mut()
        {
            *first = true;
        }
        Compared {
            decided,
            decision,
            decisions,
            documents,
            analyses,
            shown,
        }
    }
}

impl Projects {
    /// The analyses there are to compare, in the table's order and those it would show said so,
    /// with the ways they read the documents and their columns: what a table is asked for by
    /// name is looked up among them. No answer is read and nothing is counted.
    pub fn compared_analyses(
        &self,
        ask: &MatrixAsk,
        words: &DecisionWords,
    ) -> Result<Vec<MatrixAnalysis>, ProjectError> {
        let of = self.gathered(ask.project, ask.collection, false)?;
        let Compared {
            analyses, shown, ..
        } = of.compared(ask, words);
        let told = |((analysis, _), shown): (&(Analysis<'_>, _), bool)| MatrixAnalysis {
            shown,
            ..told(analysis, analysis.columns(), ask)
        };
        Ok(analyses.iter().zip(shown).map(told).collect())
    }

    /// The comparison table asked for, with every document selected; `words` are what a
    /// decision is tagged with. What the engine alone can tell is said of its readings next,
    /// then [`AnswerMatrix::shown`] counts, filters and orders it.
    pub fn answer_matrix(
        &self,
        ask: &MatrixAsk,
        words: &DecisionWords,
    ) -> Result<AnswerMatrix, ProjectError> {
        let of = self.gathered(ask.project, ask.collection, false)?;
        let Compared {
            decided,
            decision,
            decisions,
            documents,
            analyses,
            shown,
        } = of.compared(ask, words);
        let standing = analyses
            .iter()
            .zip(&shown)
            .filter(|(_, shown)| **shown)
            .flat_map(|((_, standing), _)| standing)
            .filter(|s| s.state == MatrixState::Read)
            .filter_map(|s| s.of.as_ref());
        let answered = self.answered_by(&of, standing.map(Given::key).collect())?;
        let notes = self.notes(ask.project)?;
        let mut rows: Vec<MatrixRow> = documents
            .iter()
            .map(|document| {
                let Made { names, whole, year } = made(document, &of.project.source_defaults);
                MatrixRow {
                    document_id: document.id,
                    title: document.title.clone(),
                    file_name: document.source.file_name.clone(),
                    authors: names,
                    year,
                    citation_key: citation_key(document).map(String::from),
                    tags: document.tags.clone(),
                    decision: decided.get(&document.id).copied(),
                    notes: notes.get(&document.id).copied().unwrap_or_default(),
                    readings: Vec::new(),
                    authors_whole: whole,
                }
            })
            .collect();
        let mut out = Vec::with_capacity(analyses.len());
        for ((analysis, standing), shown) in analyses.iter().zip(shown) {
            let columns = analysis.columns();
            let readings: Vec<MatrixReading> = documents
                .iter()
                .zip(standing)
                .map(|(document, standing)| {
                    let read = shown.then_some((columns.as_slice(), &answered));
                    of.reading(document, analysis, standing, read)
                })
                .collect();
            let mut told = told(analysis, columns, ask);
            told.shown = shown;
            told.count(rows.iter().zip(&readings));
            out.push(told);
            if shown {
                for (row, reading) in rows.iter_mut().zip(readings) {
                    row.readings.push(reading);
                }
            }
        }
        Ok(AnswerMatrix {
            selected: rows.len() as u32,
            states: MatrixCounts::default(),
            decision,
            decisions,
            analyses: out,
            rows,
            project: of.project,
            collection: of.collection,
        })
    }

    /// How many notes the researcher keeps on each document.
    fn notes(&self, project: ProjectId) -> Result<HashMap<DocumentId, u32>, ProjectError> {
        let mut out = HashMap::new();
        for memo in self.store.memos(project)? {
            if let MemoTarget::Document { document_id } = memo.target {
                *out.entry(document_id).or_default() += 1;
            }
        }
        Ok(out)
    }

    /// What each of `wanted` answered, read together. One whose answer is no longer stored is
    /// left out.
    fn answered_by(
        &self,
        of: &Gathered,
        wanted: HashSet<ResultKey>,
    ) -> Result<HashMap<ResultKey, Answered>, ProjectError> {
        let mut by_job: HashMap<JobId, Vec<(SetupId, SourceId)>> = HashMap::new();
        for (job, setup, source) in wanted {
            by_job.entry(job).or_default().push((setup, source));
        }
        let mut found: Vec<Found> = Vec::new();
        for (job, results) in by_job {
            let Some(read) = of.jobs.get(&job) else {
                continue;
            };
            let sources: HashMap<SourceId, &SourceFile> =
                read.job.sources.iter().map(|s| (s.id, s)).collect();
            let reading = JobReading::read(self.jobs.as_ref(), job)?;
            let mut parts_failed: HashMap<(SetupId, SourceId), Vec<u32>> = HashMap::new();
            for piece in reading.pieces() {
                if piece.piece.is_window() && piece.status == PieceStatus::Failed {
                    let parts = parts_failed.entry((piece.setup_id, piece.source_id));
                    parts.or_default().push(piece.index + 1);
                }
            }
            for (setup, source) in results {
                // An analysis reads a document whole, in one piece.
                let piece = reading.finished(setup, source).next();
                let (Some(piece), Some(file)) = (piece, sources.get(&source)) else {
                    continue;
                };
                let mut parts = parts_failed.remove(&(setup, source)).unwrap_or_default();
                parts.sort_unstable();
                found.push(Found {
                    result: (job, setup, source),
                    answered: Answered {
                        source: (*file).clone(),
                        left: Vec::new(),
                        model: Vec::new(),
                        read_at: None,
                        missing: Vec::new(),
                        parts_failed: parts,
                    },
                    corrected: reading.correction(piece).and_then(|c| c.fields.clone()),
                    key: piece.cache_key.clone(),
                });
            }
        }
        let keys: Vec<CacheKey> = found
            .iter()
            .filter_map(|f| f.key.clone().map(CacheKey))
            .collect();
        let stored = self.jobs.stored_fields(&keys)?;
        let given = self.jobs.answered_at(&keys)?;
        let texts: Vec<&str> = found
            .iter()
            .filter_map(|f| f.answered.source.derived_from.as_ref())
            .map(|from| from.snapshot_id.as_str())
            .collect();
        let missing = self.jobs.snapshots_missing(&texts)?;
        let mut out = HashMap::with_capacity(found.len());
        for Found {
            result,
            mut answered,
            corrected,
            key,
        } in found
        {
            // Two documents may share one stored answer.
            let model = key.as_ref().and_then(|key| stored.get(key)).cloned();
            match (corrected, model) {
                (Some(corrected), model) => {
                    answered.left = corrected;
                    answered.model = model.unwrap_or_default();
                }
                (None, Some(model)) => answered.left = model,
                (None, None) => continue,
            }
            answered.read_at = key.as_ref().and_then(|key| given.get(key)).copied();
            if let Some(from) = &answered.source.derived_from {
                answered.missing = missing.get(&from.snapshot_id).cloned().unwrap_or_default();
            }
            out.insert(result, answered);
        }
        Ok(out)
    }
}

/// A result to be read: the researcher's version of its answers, and the key the model's are
/// stored under.
struct Found {
    result: ResultKey,
    answered: Answered,
    corrected: Option<Vec<FieldAnswer>>,
    key: Option<String>,
}

/// The documents compared, those decided as asked among those that carry the tag, with how all
/// of these are decided.
fn select<'a>(
    of: &'a Gathered,
    ask: &MatrixAsk,
    decided: impl Fn(&Document) -> Option<TagDecision>,
) -> (MatrixDecision, MatrixDecisions, Vec<&'a Document>) {
    let kind = |d: &Document| match decided(d) {
        Some(TagDecision::Keep) => MatrixDecision::Kept,
        Some(TagDecision::SetAside) => MatrixDecision::SetAside,
        Some(TagDecision::Both) | None => MatrixDecision::Undecided,
    };
    let tag = ask.tag.as_deref();
    let tagged: Vec<(&Document, MatrixDecision)> = of
        .documents
        .iter()
        .filter(|d| tag.is_none_or(|tag| d.tags.iter().any(|t| same_tag(t, tag))))
        .map(|d| (d, kind(d)))
        .collect();
    let count = |of: MatrixDecision| tagged.iter().filter(|(_, d)| *d == of).count() as u32;
    let decisions = MatrixDecisions {
        all: tagged.len() as u32,
        kept: count(MatrixDecision::Kept),
        set_aside: count(MatrixDecision::SetAside),
        undecided: count(MatrixDecision::Undecided),
    };
    let decision = ask.decision.unwrap_or(match decisions.kept {
        0 => MatrixDecision::All,
        _ => MatrixDecision::Kept,
    });
    let documents = tagged
        .into_iter()
        .filter(|(_, d)| decision == MatrixDecision::All || *d == decision)
        .map(|(document, _)| document)
        .collect();
    (decision, decisions, documents)
}

impl Gathered {
    /// Where a reading is, and whose.
    fn source_of(&self, analysis: &Analysis<'_>, given: &Given<'_>) -> Option<MatrixSource> {
        let kind = &analysis.kinds[given.kind];
        let read = self.jobs.get(&given.result.job_id)?;
        let counts = read
            .counts
            .get(&(given.result.setup_id, given.result.source_id));
        Some(MatrixSource {
            job_id: given.result.job_id,
            setup_id: given.result.setup_id,
            source_id: given.result.source_id,
            job_name: read.job.name.clone(),
            made_at: read.job.created_at,
            provider: kind.provider.clone(),
            model: kind.model.to_string(),
            version: analysis.versions[kind.version].fingerprint(),
            reviewed: counts.is_some_and(|c| c.reviewed > 0),
            preferred: given.result.preferred,
        })
    }

    /// A document's place in the table for an analysis; its answers too, one for each column,
    /// when the analysis is shown.
    fn reading(
        &self,
        document: &Document,
        analysis: &Analysis<'_>,
        standing: &Standing<'_>,
        read: Option<(&[Column<'_>], &HashMap<ResultKey, Answered>)>,
    ) -> MatrixReading {
        let mut out = MatrixReading {
            states: vec![standing.state],
            of: standing
                .of
                .as_ref()
                .and_then(|given| self.source_of(analysis, given)),
            read_at: None,
            others: standing
                .others
                .iter()
                .filter_map(|given| self.source_of(analysis, given))
                .collect(),
            missing: Vec::new(),
            parts_failed: Vec::new(),
            changed_passages: Vec::new(),
            cells: Vec::new(),
            behind: None,
        };
        let (MatrixState::Read, Some(given)) = (standing.state, &standing.of) else {
            return out;
        };
        let version = analysis.kinds[given.kind].version;
        if version > 0 {
            out.say(MatrixState::EarlierVersion);
        }
        out.say(match out.of.as_ref().is_some_and(|of| of.reviewed) {
            true => MatrixState::Reviewed,
            false => MatrixState::ToReview,
        });
        let Some((columns, answered)) = read else {
            return out;
        };
        let Some(answered) = answered.get(&given.key()) else {
            // Read once, and its answer no longer kept: nothing of it can be shown.
            out.states = vec![MatrixState::Failed];
            return out;
        };
        out.read_at = answered.read_at;
        out.missing = answered.missing.clone();
        out.parts_failed = answered.parts_failed.clone();
        if !out.missing.is_empty() || !out.parts_failed.is_empty() {
            out.say(MatrixState::Incomplete);
        }
        if read_again(&self.text_now(document), Some(&answered.source), &self.jobs) {
            out.say(MatrixState::Changed);
        }
        let version = &analysis.versions[version];
        out.cells = columns
            .iter()
            .map(|column| match version.field(&column.field.key) {
                Some(field) => cell(field, answered),
                None => MatrixCell::NotAsked,
            })
            .collect();
        out.behind = Some(Behind {
            source: answered.source.clone(),
            left: answered.left.clone(),
            model: answered.model.clone(),
        });
        out
    }
}

/// What a reading says in a field its prompt asks.
fn cell(field: &Field, answered: &Answered) -> MatrixCell {
    let of = |answers: &[FieldAnswer]| answers.iter().find(|a| a.key == field.key).cloned();
    let Some(answer) = of(&answered.left).filter(|a| holds_something(&a.value)) else {
        return MatrixCell::NoAnswer;
    };
    let model = of(&answered.model);
    MatrixCell::Answer {
        corrected: !answered.model.is_empty() && model.as_ref() != Some(&answer),
        answer,
    }
}

/// Whether an answer says anything: for one that cites the text, an entry kept or one set apart
/// for want of a passage, which the review shows.
fn holds_something(value: &FieldValue) -> bool {
    match value {
        FieldValue::Text(text) => !text.trim().is_empty(),
        FieldValue::List(items) => items.iter().any(|item| !item.trim().is_empty()),
        FieldValue::Entries(entries) => !entries.is_empty(),
        FieldValue::Cited(cited) => {
            !cited.entries.is_empty() || !cited.unsupported.is_empty() || cited.dropped > 0
        }
    }
}

/// An analysis as the table names it, nothing counted yet.
fn told(analysis: &Analysis<'_>, columns: Vec<Column<'_>>, ask: &MatrixAsk) -> MatrixAnalysis {
    MatrixAnalysis {
        id: analysis.id.clone(),
        preset_id: analysis.preset_id.map(String::from),
        name: analysis.name.to_string(),
        job_id: analysis.job,
        question: analysis.question.clone(),
        versions: analysis
            .versions
            .iter()
            .map(|v| MatrixVersion {
                fingerprint: v.fingerprint(),
                first_asked: v.first_asked,
                documents: 0,
            })
            .collect(),
        kinds: analysis
            .kinds
            .iter()
            .map(|k| MatrixKind {
                id: k.id.clone(),
                version: analysis.versions[k.version].fingerprint(),
                provider: k.provider.clone(),
                model: k.model.to_string(),
                documents: 0,
                stands: ask.stands.contains(&k.id),
            })
            .collect(),
        columns: columns
            .into_iter()
            .map(|c| MatrixColumn {
                shown: ask.columns.shows(&c.id),
                field: c.field.clone(),
                differs: c.differs,
                answered: 0,
                values: c
                    .values
                    .into_iter()
                    .map(|(of, value)| MatrixValue {
                        of,
                        value: value.to_string(),
                        documents: 0,
                    })
                    .collect(),
                id: c.id,
            })
            .collect(),
        counts: Default::default(),
        lacking: Vec::new(),
        outdated: Vec::new(),
        pipeline_id: None,
        shown: false,
    }
}
