//! Keep and Set aside, for both shells (#51, #494): the tags' words in every interface language,
//! a document's decision given by hand, and a quick decision applied at a threshold. The rules
//! are the library crates': where a file falls is `core::decision`'s, measured by the engine
//! (`Engine::decision_sort`); the tags and the record are `kalamu_projects`'. This finds the
//! documents a job's files are, in every project, and hands each project its own.
//!
//! Applying sends nothing anywhere: the answers are already stored. A project kept on this
//! computer may do it.

use std::fmt;
use std::path::Path;

use kalamu_core::decision::{
    CalibrationAsked, QuestionKind, SampleAgreement, SampleEntry, SampleSheetError, SortAsked,
    compare_sample_sheet, format_sample_sheet,
};
use kalamu_core::{DocumentId, JobId, ProjectError, ProjectId, SetupId, SourceId};
use kalamu_engine::{Calibration, DecisionSort, Engine, EngineError};
use kalamu_projects::{
    DecisionWords, FilePlaced, Projects, RecordedQuestion, SortApplied, SortRecord, TagDecision,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Keep and Set aside in each interface language, as its catalog writes them
/// (`screening.keptTag`, `screening.setAsideTag` in `src/lib/i18n/<language>/analysis.ts`; a
/// test holds them together): the language, then the two words.
pub const DECISION_TAGS: [(&str, &str, &str); 3] = [
    ("en", "Kept", "Set aside"),
    ("fr", "Gardé", "Écarté"),
    ("de", "Behalten", "Zurückgestellt"),
];

/// The words decisions are given in, in `language` (English for one Kalamu does not have), and
/// read in, in every language.
pub fn words(language: &str) -> DecisionWords {
    let every: Vec<(&str, &str)> = DECISION_TAGS.iter().map(|(_, k, a)| (*k, *a)).collect();
    let given = DECISION_TAGS
        .iter()
        .find(|(l, _, _)| *l == language)
        .map_or(every[0], |(_, k, a)| (*k, *a));
    DecisionWords::new(given, &every)
}

/// The words a shell without a window gives decisions in: the interface language its
/// `settings.language` gives on this computer, as the app would show it.
pub fn words_for_setting(setting: &str) -> DecisionWords {
    words(super::settings::interface_language_in(
        setting,
        &super::settings::system_languages(),
    ))
}

/// A project, as the sort names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectNamed {
    pub id: ProjectId,
    pub name: String,
}

/// A document a job's file is, in a project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DocumentAt {
    pub project_id: ProjectId,
    pub document_id: DocumentId,
}

/// A file's documents and the decision they carry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FileDecision {
    /// None when the file is no project's document.
    pub documents: Vec<DocumentAt>,
    /// The decision its first document carries.
    pub decision: Option<TagDecision>,
    /// That decision was given by hand, not by an earlier application: applying leaves it
    /// unless asked to overwrite it.
    pub by_hand: bool,
}

/// A quick decision's files sorted at a threshold, with the documents they are and the
/// decisions those carry: what *Sort and decide* shows and `kalamu-cli decide` prints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecisionView {
    pub sort: DecisionSort,
    /// One per file of `sort.files`, in its order.
    pub decisions: Vec<FileDecision>,
    /// The projects the job's files are documents of; none, and there is nothing to tag.
    pub projects: Vec<ProjectNamed>,
}

/// Why files could not be sorted or decided.
#[derive(Debug)]
pub enum NotDecided {
    Engine(EngineError),
    Project(ProjectError),
    /// None of the job's files is a project's document: keeping and setting aside need one.
    NoProject,
}

impl From<EngineError> for NotDecided {
    fn from(e: EngineError) -> Self {
        Self::Engine(e)
    }
}

impl From<ProjectError> for NotDecided {
    fn from(e: ProjectError) -> Self {
        Self::Project(e)
    }
}

impl From<kalamu_core::StoreError> for NotDecided {
    fn from(e: kalamu_core::StoreError) -> Self {
        Self::Engine(e.into())
    }
}

/// A project and the documents a job's files are in it, by source.
type JobDocuments = (
    ProjectNamed,
    std::collections::HashMap<SourceId, Vec<DocumentId>>,
);

/// The documents `job`'s files are, project by project: every project, archived ones too.
fn documents_of(projects: &Projects, job: JobId) -> Result<Vec<JobDocuments>, NotDecided> {
    let mut found = Vec::new();
    for summary in projects.list()? {
        let documents = projects.documents_of_job(summary.project.id, job)?;
        if !documents.is_empty() {
            let mut by_source = std::collections::HashMap::new();
            for (source, document) in documents {
                by_source
                    .entry(source)
                    .or_insert_with(Vec::new)
                    .push(document);
            }
            found.push((
                ProjectNamed {
                    id: summary.project.id,
                    name: summary.project.name,
                },
                by_source,
            ));
        }
    }
    Ok(found)
}

/// `job`'s files sorted by `asked`, with their documents' decisions.
pub fn view(
    engine: &Engine,
    projects: &Projects,
    job: JobId,
    setup: Option<SetupId>,
    asked: &SortAsked,
    words: &DecisionWords,
) -> Result<DecisionView, NotDecided> {
    let sort = engine.decision_sort(job, setup, asked)?;
    let found = documents_of(projects, job)?;
    let mut by_hand = std::collections::HashSet::new();
    let mut decided = std::collections::HashMap::new();
    for (project, _) in &found {
        by_hand.extend(projects.decided_by_hand(project.id, words)?);
        decided.extend(projects.document_decisions(project.id, words)?);
    }
    let decisions = sort
        .files
        .iter()
        .map(|file| {
            let documents: Vec<DocumentAt> = found
                .iter()
                .flat_map(|(project, docs)| {
                    docs.get(&file.source_id)
                        .into_iter()
                        .flatten()
                        .map(|d| DocumentAt {
                            project_id: project.id,
                            document_id: *d,
                        })
                })
                .collect();
            let first = documents.first().map(|d| d.document_id);
            FileDecision {
                decision: first.and_then(|d| decided.get(&d).copied()),
                by_hand: first.is_some_and(|d| by_hand.contains(&d)),
                documents,
            }
        })
        .collect();
    Ok(DecisionView {
        sort,
        decisions,
        projects: found.into_iter().map(|(p, _)| p).collect(),
    })
}

/// `view`'s thresholds checked on a sample of its files: those a project's document is, the
/// decisions given by hand against where the thresholds put each file. A decision an earlier
/// application gave is the model's own, and says nothing.
pub fn calibration(view: &DecisionView, asked: &CalibrationAsked) -> Calibration {
    let by_source: std::collections::HashMap<SourceId, Option<bool>> = view
        .sort
        .files
        .iter()
        .zip(&view.decisions)
        .filter(|(_, d)| !d.documents.is_empty())
        .map(|(file, d)| {
            let keep = match d.decision {
                Some(TagDecision::Keep) if d.by_hand => Some(true),
                Some(TagDecision::SetAside) if d.by_hand => Some(false),
                _ => None,
            };
            (file.source_id, keep)
        })
        .collect();
    view.sort
        .calibrate(asked, |source| by_source.get(&source).copied())
}

/// The calibration sample's files in their blind order, each with its file name, path and your
/// hand decision (`None` when not yet decided by hand).
pub fn sample_entries(view: &DecisionView, sample: u32) -> Vec<SampleEntry> {
    let found = calibration(
        view,
        &CalibrationAsked {
            size: sample,
            ..CalibrationAsked::default()
        },
    );
    let by_source: std::collections::HashMap<
        SourceId,
        (&kalamu_engine::SortedFile, &FileDecision),
    > = view
        .sort
        .files
        .iter()
        .zip(&view.decisions)
        .map(|(file, dec)| (file.source_id, (file, dec)))
        .collect();
    found
        .files
        .into_iter()
        .filter_map(|source_id| {
            let (file, dec) = by_source.get(&source_id)?;
            let by_hand = match dec.decision {
                Some(TagDecision::Keep) if dec.by_hand => Some(true),
                Some(TagDecision::SetAside) if dec.by_hand => Some(false),
                _ => None,
            };
            Some(SampleEntry {
                source_id,
                file_name: file.file_name.clone(),
                path: file.path.clone(),
                by_hand,
            })
        })
        .collect()
}

/// Writes the calibration sample as a blind CSV (`file,decision,source_id`, never carrying model
/// probabilities) to `path`: empty `decision` cells when `include_decisions` is false (for a
/// colleague to decide blindly), or your hand decisions when true. Returns the number of rows.
pub fn export_sample_sheet(
    view: &DecisionView,
    sample: u32,
    include_decisions: bool,
    path: &Path,
) -> Result<u32, std::io::Error> {
    let entries = sample_entries(view, sample);
    let csv = format_sample_sheet(&entries, include_decisions);
    super::exports::write_whole(path, csv.as_bytes())?;
    Ok(entries.len() as u32)
}

/// Why a colleague's sample decisions file could not be compared.
#[derive(Debug)]
pub enum SampleCompareError {
    Sheet(SampleSheetError),
    Io(std::io::Error),
}

impl fmt::Display for SampleCompareError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sheet(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "The file could not be read: {e}"),
        }
    }
}

impl std::error::Error for SampleCompareError {}

impl From<SampleSheetError> for SampleCompareError {
    fn from(e: SampleSheetError) -> Self {
        Self::Sheet(e)
    }
}

impl From<std::io::Error> for SampleCompareError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// Reads a colleague's CSV or TSV decisions file at `path` (handling UTF-8, UTF-16 and
/// Windows-1252) and compares it against your hand decisions on the calibration sample.
pub fn compare_sample_file(
    view: &DecisionView,
    sample: u32,
    path: &Path,
) -> Result<SampleAgreement, SampleCompareError> {
    let text = super::exports::read_whole(path)?;
    let entries = sample_entries(view, sample);
    Ok(compare_sample_sheet(&entries, &text)?)
}

/// What applying asks besides the sort.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ApplyChoices {
    /// Also overwrite decisions given by hand.
    pub overwrite_by_hand: bool,
    /// Take the decision off the files to check.
    pub clear_check: bool,
    /// The size of the sample the thresholds were checked on, for the record to say what it
    /// showed; none when they were not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub sample: Option<u32>,
    /// Inter-rater agreement when two people decided the same sample, for the methods memo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub agreement: Option<SampleAgreement>,
}

/// Gives `job`'s files kept and set aside their decision in every project they are documents
/// of, and records how in each; refused when none is. What each project did.
pub fn apply(
    engine: &Engine,
    projects: &Projects,
    job: JobId,
    setup: Option<SetupId>,
    asked: &SortAsked,
    choices: ApplyChoices,
    words: &DecisionWords,
) -> Result<Vec<SortApplied>, NotDecided> {
    let view = view(engine, projects, job, setup, asked, words)?;
    let found = documents_of(projects, job)?;
    if found.is_empty() {
        return Err(NotDecided::NoProject);
    }
    // Before any tag is given: the decisions by hand as they stand.
    let measured = choices
        .sample
        .map(|size| {
            let asked = CalibrationAsked {
                size,
                ..CalibrationAsked::default()
            };
            calibration(&view, &asked).measured
        })
        .filter(|m| m.decided > 0);
    let sort = view.sort;
    let name = engine.job(job)?.name;
    let record = SortRecord {
        job_id: job,
        job_name: name,
        question_set: sort.question_set.clone(),
        by: sort
            .criteria
            .iter()
            .map(|by| RecordedQuestion {
                key: by.question.key.clone(),
                text: by.question.instructions.clone(),
                option: by.option.clone(),
                levels: match &by.question.kind {
                    QuestionKind::Scale { levels } => Some(levels.len()),
                    _ => None,
                },
                keep_at: by.keep_at,
                set_aside_below: by.set_aside_below,
                counts: by.counts,
            })
            .collect(),
        together: sort.together,
        counts: sort.counts,
        models: sort.models.clone(),
        overwrite_by_hand: choices.overwrite_by_hand,
        clear_check: choices.clear_check,
        measured,
        agreement: choices.agreement.filter(|a| a.both > 0),
    };
    let mut applied = Vec::new();
    for (project, documents) in found {
        let files: Vec<FilePlaced> = sort
            .files
            .iter()
            .flat_map(|file| {
                documents
                    .get(&file.source_id)
                    .into_iter()
                    .flatten()
                    .map(|d| FilePlaced {
                        document: *d,
                        file_name: file.file_name.clone(),
                        group: file.group,
                    })
            })
            .collect();
        applied.push(projects.apply_sort(project.id, &record, &files, words)?);
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kalamu_projects::decision_of;

    /// Each language's words are its catalog's, which gave decisions before Rust did.
    #[test]
    fn the_decision_tags_are_the_catalogs() {
        assert_eq!(
            DECISION_TAGS.map(|(l, _, _)| l),
            super::super::settings::INTERFACE_LANGUAGES
        );
        for ((code, kept, aside), catalog) in DECISION_TAGS.iter().zip([
            include_str!("../../../src/lib/i18n/en/analysis.ts"),
            include_str!("../../../src/lib/i18n/fr/analysis.ts"),
            include_str!("../../../src/lib/i18n/de/analysis.ts"),
        ]) {
            for line in [
                format!("keptTag: '{kept}',"),
                format!("setAsideTag: '{aside}',"),
            ] {
                assert!(catalog.contains(&line), "{line} not in {code}/analysis.ts");
            }
        }
    }

    /// Keep in one language is never Set aside in another.
    #[test]
    fn no_word_means_both() {
        let w = words("fr");
        assert_eq!((w.keep.as_str(), w.set_aside.as_str()), ("Gardé", "Écarté"));
        for (_, kept, _) in DECISION_TAGS {
            assert_eq!(
                decision_of(&[kept.to_string()], &w),
                Some(TagDecision::Keep)
            );
        }
        for (_, _, aside) in DECISION_TAGS {
            assert_eq!(
                decision_of(&[aside.to_string()], &w),
                Some(TagDecision::SetAside)
            );
        }
        let de = words("de");
        assert_eq!(
            (de.keep.as_str(), de.set_aside.as_str()),
            ("Behalten", "Zurückgestellt")
        );
        assert_eq!(words("es").keep, "Kept");
    }
}
