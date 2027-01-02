//! A quick decision applied to a project's documents at thresholds (#494): the files kept and
//! set aside given the decision's tag by the rule of [`crate::decided`], those to check left as
//! they were (or cleared, when asked), and what was decided written as a memo on the job, so a
//! methods section can say how the sort was made. The memo also names each document decided, by
//! which a later application tells a decision given by hand (on a screening's table, a file to
//! check) from one an application gave: a decision given by hand is never overwritten unless
//! the researcher asks.
//!
//! Where each file falls is `core::decision`'s rule, measured by the engine; this only tags and
//! records.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use kalamu_core::decision::{Group, GroupCounts, Judged, Measured, NO, SampleAgreement, Together};
use kalamu_core::{
    Document, DocumentId, JobId, Memo, MemoId, MemoTarget, ProjectError, ProjectId, SourceId,
    Timestamp, tag_name,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::decided::{key, spelled_in};
use crate::{Decide, DecisionWords, Projects, TagDecision, decision_of, decision_tags};

/// The line that opens a record's list of documents.
const FILES_HEADING: &str = "Documents decided:";
const KEPT_LINE: &str = "- kept: ";
const SET_ASIDE_LINE: &str = "- set aside: ";
const CLEARED_LINE: &str = "- cleared: ";
/// A decision the application gave, which the researcher then gave by hand too.
const CONFIRMED_LINE: &str = "- confirmed by hand: ";
const LEFT_LINE: &str = "- left as decided by hand: ";

/// What a quick decision's sort was, for its record.
#[derive(Debug, Clone, PartialEq)]
pub struct SortRecord {
    pub job_id: JobId,
    pub job_name: String,
    pub question_set: String,
    /// What the files were sorted by: one question or several.
    pub by: Vec<RecordedQuestion>,
    /// What several said together.
    pub together: Together,
    /// Every file of the job, in each group.
    pub counts: GroupCounts,
    /// The exact models the answers came from.
    pub models: Vec<String>,
    pub overwrite_by_hand: bool,
    pub clear_check: bool,
    /// What a sample decided by hand said of the thresholds, when they were checked on one.
    pub measured: Option<Measured>,
    /// What two people deciding the same sample agreed on, when compared against a colleague's
    /// decisions.
    pub agreement: Option<SampleAgreement>,
}

/// A question a quick decision was sorted by, for its record.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordedQuestion {
    pub key: String,
    pub text: String,
    /// The answer measured: a choice's option, or `no` for a yes or no sorted by its no.
    pub option: Option<String>,
    /// For a scale, its number of levels: the thresholds are then levels, not probabilities.
    pub levels: Option<usize>,
    pub keep_at: f64,
    pub set_aside_below: f64,
    /// Every file of the job, in the group this question alone puts it in.
    pub counts: GroupCounts,
}

/// One of the job's files that is a document of the project, and where it falls.
#[derive(Debug, Clone, PartialEq)]
pub struct FilePlaced {
    pub document: DocumentId,
    pub file_name: String,
    pub group: Group,
}

/// What applying did in one project.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SortApplied {
    pub project_id: ProjectId,
    pub project_name: String,
    /// Documents given Keep, and Set aside (whether they carried it already or not).
    pub kept: u32,
    pub set_aside: u32,
    /// Documents to check whose decision was taken off, when asked.
    pub cleared: u32,
    /// Documents whose decision, given by hand, was left as it was.
    pub left_by_hand: u32,
    /// Documents whose decision, given by hand, was overwritten, when asked.
    pub overwritten: u32,
    /// The memo that records it.
    pub memo: Option<kalamu_core::MemoId>,
}

/// The document a record's line names.
fn document_named(line: &str) -> Option<DocumentId> {
    line.trim_end()
        .strip_suffix(')')?
        .rsplit_once("(document ")?
        .1
        .parse()
        .ok()
}

/// The decision an earlier record gave each document it names, by the latest record.
fn recorded(body: &str) -> Vec<(DocumentId, Option<TagDecision>)> {
    let Some((_, files)) = body.split_once(FILES_HEADING) else {
        return Vec::new();
    };
    files
        .lines()
        .filter_map(|line| {
            let decision = if line.starts_with(KEPT_LINE) {
                Some(TagDecision::Keep)
            } else if line.starts_with(SET_ASIDE_LINE) {
                Some(TagDecision::SetAside)
            } else if line.starts_with(CLEARED_LINE) || line.starts_with(CONFIRMED_LINE) {
                None
            } else {
                return None;
            };
            Some((document_named(line)?, decision))
        })
        .collect()
}

/// What the latest of `records`, the oldest first, gave each document it names, and which of
/// them it is; no decision for one whose decision was taken off or given by hand since.
pub(crate) fn given_by(records: &[Memo]) -> HashMap<DocumentId, (MemoId, Option<TagDecision>)> {
    records
        .iter()
        .flat_map(|memo| {
            recorded(&memo.body)
                .into_iter()
                .map(|(document, decision)| (document, (memo.id, decision)))
        })
        .collect()
}

/// A record without its list of documents: the question, the thresholds, the models and the
/// counts.
pub(crate) fn said_of(body: &str) -> &str {
    body.split_once(FILES_HEADING)
        .map_or(body, |(said, _)| said)
        .trim()
}

/// A threshold as the record writes it: keep the usual precision unless it changes the value.
fn threshold(value: f64, levels: Option<usize>) -> String {
    let places = if levels.is_some() { 1 } else { 2 };
    let rounded = format!("{value:.places$}");
    let exact = if rounded.parse::<f64>() == Ok(value) {
        rounded
    } else {
        value.to_string()
    };
    match levels {
        Some(n) => format!("level {exact} of {n}"),
        None => exact,
    }
}

/// What the sample showed, for a methods section.
fn checked(m: &Measured) -> String {
    let side = |j: &Judged| {
        let of = j.right + j.wrong;
        match j.wrong_at_most {
            Some(most) => format!(
                "{} of {of} wrong (at most {:.0} % among all files, at 95 % confidence)",
                j.wrong,
                (most * 100.0).ceil()
            ),
            None => "no file of the sample".into(),
        }
    };
    format!(
        "Thresholds checked on {} files decided by hand, of a sample of {} drawn evenly along \
         the sort: kept, {}; set aside, {}; {} left to check.",
        m.decided,
        m.sampled,
        side(&m.kept),
        side(&m.set_aside),
        m.check
    )
}

/// What two people deciding the same sample agreed on, for a methods section.
fn agreed(a: &SampleAgreement) -> String {
    let same = a.both_kept + a.both_set_aside;
    let disagreed = a.first_kept_only + a.second_kept_only;
    let pct = a.agreement.map_or(0.0, |v| (v * 100.0).round());
    let kappa = match a.kappa {
        Some(k) => format!(", Cohen's kappa {k:.2}"),
        None => String::new(),
    };
    format!(
        "Two people decided {} files of the sample: {:.0} % agreement ({same} of {}{kappa}; \
         {} both kept, {} both set aside, {disagreed} disagreed).",
        a.both, pct, a.both, a.both_kept, a.both_set_aside
    )
}

impl RecordedQuestion {
    /// The question, what of its answers was measured, and its thresholds, each on a line opened
    /// by `under`.
    fn lines(&self, out: &mut String, under: &str) {
        let _ = writeln!(out, "{} ({})", self.text, self.key);
        let no = self.option.as_deref() == Some(NO);
        if let Some(option) = &self.option {
            let _ = writeln!(out, "{under}Option measured: {option}");
        }
        let measure = match (self.levels, &self.option) {
            (Some(_), _) => "the mean level",
            (None, Some(_)) if no => {
                "the probability of no (for a file of several pages, that no page says yes)"
            }
            (None, Some(_)) => "the probability of the option",
            (None, None) => {
                "the probability of yes (for a file of several pages, its page most likely to \
                 say yes)"
            }
        };
        let _ = writeln!(out, "{under}Measured by: {measure}");
        let at = |value| threshold(value, self.levels);
        let _ = writeln!(out, "{under}Kept at or above: {}", at(self.keep_at));
        let _ = writeln!(out, "{under}Set aside below: {}", at(self.set_aside_below));
    }
}

impl SortRecord {
    /// The memo's title, which ends with the question, the first of several: what *Reviewed
    /// selection* finds the question by.
    fn title(&self) -> String {
        let text = self.by.first().map_or("", |q| q.text.as_str());
        let title = match self.by.len() {
            0 | 1 => format!("Quick decision: {text}"),
            n => format!("Quick decision ({n} questions): {text}"),
        };
        title.trim().to_string()
    }

    /// The memo's text: what was decided and how, then each document decided.
    fn body(&self, applied: &SortApplied, lines: &str, now: Timestamp) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "Sorted by Kalamu's quick decision on {} (UTC).\n",
            now.utc_date_time()
        );
        let _ = writeln!(out, "Job: {} ({})", self.job_name, self.job_id);
        if !self.question_set.trim().is_empty() {
            let _ = writeln!(out, "Question set: {}", self.question_set);
        }
        if let [question] = self.by.as_slice() {
            let _ = write!(out, "Question: ");
            question.lines(&mut out, "");
        } else {
            let _ = writeln!(
                out,
                "Sorted by {} questions together: {}",
                self.by.len(),
                match self.together {
                    Together::Every =>
                        "kept when every one keeps a file, set aside as soon as one sets it aside",
                    Together::Any =>
                        "kept as soon as one keeps a file, set aside when every one sets it aside",
                }
            );
            for (n, question) in (1..).zip(&self.by) {
                let _ = write!(out, "{n}. ");
                question.lines(&mut out, "   ");
                let _ = writeln!(out, "   Alone: {}", question.counts.words());
            }
        }
        let _ = writeln!(out, "Every file of the job: {}", self.counts.words());
        let _ = writeln!(
            out,
            "Answers from: {}",
            if self.models.is_empty() {
                "no answer yet".to_string()
            } else {
                self.models.join(", ")
            }
        );
        if self.models.len() > 1 {
            let _ = writeln!(
                out,
                "The answers came from more than one exact model: a threshold set on one does \
                 not carry to the other."
            );
        }
        if let Some(m) = &self.measured {
            let _ = writeln!(out, "{}", checked(m));
        }
        if let Some(a) = &self.agreement
            && a.both > 0
        {
            let _ = writeln!(out, "{}", agreed(a));
        }
        let _ = writeln!(
            out,
            "In this project: {} kept, {} set aside, {} cleared; {} decisions given by hand {}.",
            applied.kept,
            applied.set_aside,
            applied.cleared,
            if self.overwrite_by_hand {
                applied.overwritten
            } else {
                applied.left_by_hand
            },
            if self.overwrite_by_hand {
                "overwritten"
            } else {
                "left as they were"
            }
        );
        let _ = writeln!(
            out,
            "Each probability is the model's estimate, not a certainty. Nothing was sent: the \
             answers were already stored."
        );
        let _ = write!(out, "\n{FILES_HEADING}\n{lines}");
        out
    }
}

impl Projects {
    /// The documents of `job` in this project, by the job's file each one is.
    pub fn documents_of_job(
        &self,
        project: ProjectId,
        job: JobId,
    ) -> Result<Vec<(SourceId, DocumentId)>, ProjectError> {
        Ok(self
            .store
            .links(project)?
            .into_iter()
            .filter(|l| l.job_id == job)
            .map(|l| (l.source_id, l.document_id))
            .collect())
    }

    /// The project's documents whose decision was given by hand: carried now, and not what the
    /// latest application that named the document gave it. A conflict (both) is always the
    /// researcher's to settle.
    pub fn decided_by_hand(
        &self,
        project: ProjectId,
        words: &DecisionWords,
    ) -> Result<HashSet<DocumentId>, ProjectError> {
        let documents = self.store.documents(project)?;
        Ok(by_hand(
            &documents,
            &self.applied_decisions(project)?,
            words,
        ))
    }

    /// The time now, once it is later than every record already written for `project`. The
    /// records are read in the order of their times, to the millisecond, and the latest one
    /// naming a document says what was applied to it: two written in the same millisecond would
    /// have no order, and the decisions the earlier one gave would be taken for decisions given
    /// by hand. A person never applies two sorts that fast; a script or a test can. Waits a
    /// millisecond at a time, and no longer than [`RECORD_WAITS`] of them, should the clock have
    /// been set back.
    fn after_earlier_records(&self, project: ProjectId) -> Result<Timestamp, ProjectError> {
        let latest = self
            .store
            .memos(project)?
            .into_iter()
            .filter(|m| matches!(m.target, MemoTarget::Job { .. }))
            .map(|m| m.created_at)
            .max();
        let mut now = Timestamp::now();
        for _ in 0..RECORD_WAITS {
            if latest.is_none_or(|latest| now > latest) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
            now = Timestamp::now();
        }
        Ok(now)
    }

    /// The records of a project's applications, the oldest first.
    pub(crate) fn sort_records(&self, project: ProjectId) -> Result<Vec<Memo>, ProjectError> {
        let mut records: Vec<Memo> = self
            .store
            .memos(project)?
            .into_iter()
            .filter(|m| matches!(m.target, MemoTarget::Job { .. }))
            .collect();
        records.sort_by_key(|m| m.created_at);
        Ok(records)
    }

    /// What the latest application naming each document gave it.
    fn applied_decisions(
        &self,
        project: ProjectId,
    ) -> Result<HashMap<DocumentId, Option<TagDecision>>, ProjectError> {
        Ok(given_by(&self.sort_records(project)?)
            .into_iter()
            .map(|(document, (_, decision))| (document, decision))
            .collect())
    }

    /// The records of earlier applications that change once the researcher gives `decision` to
    /// `documents` by hand: where the latest record naming one says the application gave it the
    /// same, a sample decided by hand would otherwise count only the decisions that differ.
    pub(crate) fn confirmed_by_hand(
        &self,
        project: ProjectId,
        documents: &[DocumentId],
        decision: TagDecision,
    ) -> Result<Vec<Memo>, ProjectError> {
        let mut left: HashSet<DocumentId> = documents.iter().copied().collect();
        let mut changed = Vec::new();
        for mut memo in self.sort_records(project)?.into_iter().rev() {
            if left.is_empty() {
                break;
            }
            let given = recorded(&memo.body);
            let confirmed: HashSet<DocumentId> = given
                .iter()
                .filter(|(document, by)| left.contains(document) && *by == Some(decision))
                .map(|(document, _)| *document)
                .collect();
            for (document, _) in &given {
                left.remove(document);
            }
            if confirmed.is_empty() {
                continue;
            }
            let lines: Vec<String> = memo
                .body
                .lines()
                .map(|line| {
                    let given = [KEPT_LINE, SET_ASIDE_LINE]
                        .iter()
                        .find_map(|opens| line.strip_prefix(opens));
                    match given {
                        Some(named)
                            if document_named(line).is_some_and(|d| confirmed.contains(&d)) =>
                        {
                            format!("{CONFIRMED_LINE}{named}")
                        }
                        _ => line.to_string(),
                    }
                })
                .collect();
            memo.body = lines.join("\n");
            memo.updated_at = Timestamp::now();
            changed.push(memo);
        }
        Ok(changed)
    }

    /// Gives the files kept and set aside their decision, leaves those to check as they were
    /// (or takes their decision off with `record.clear_check`), never overwrites a decision
    /// given by hand unless `record.overwrite_by_hand`, and writes the record as a memo on the
    /// job. One read of the documents and one write of all of it, tags and record together: a
    /// sort stopped half-way decides nothing.
    pub fn apply_sort(
        &self,
        project: ProjectId,
        record: &SortRecord,
        files: &[FilePlaced],
        words: &DecisionWords,
    ) -> Result<SortApplied, ProjectError> {
        let name = self.store.project(project).map_err(crate::missing)?.name;
        let documents = self.store.documents(project)?;
        let hand = by_hand(&documents, &self.applied_decisions(project)?, words);
        let mut by_id: HashMap<DocumentId, Document> =
            documents.iter().map(|d| (d.id, d.clone())).collect();
        let spell = |word: &str| -> Result<String, ProjectError> {
            let word = tag_name(word).ok_or(ProjectError::NoTag)?;
            Ok(spelled_in(documents.iter().flat_map(|d| &d.tags), &word).unwrap_or(word))
        };
        let (keep, aside) = (spell(&words.keep)?, spell(&words.set_aside)?);
        let mut applied = SortApplied {
            project_id: project,
            project_name: name,
            ..SortApplied::default()
        };
        let mut lines = String::new();
        // Each document once, in the order it first changed.
        let mut changed: Vec<DocumentId> = Vec::new();
        let mut among: HashSet<DocumentId> = HashSet::new();
        for file in files {
            let Some(document) = by_id.get_mut(&file.document) else {
                return Err(ProjectError::Elsewhere("The document".into()));
            };
            let decision = decision_of(&document.tags, words);
            let decide = match file.group {
                Group::Kept => Decide::Keep,
                Group::SetAside => Decide::SetAside,
                Group::Check if record.clear_check && decision.is_some() => Decide::Clear,
                Group::Check => continue,
            };
            let name = file.file_name.replace(['\r', '\n'], " ");
            if hand.contains(&file.document) {
                if !record.overwrite_by_hand {
                    applied.left_by_hand += 1;
                    let _ = writeln!(lines, "{LEFT_LINE}{name} (by hand {})", document.id);
                    continue;
                }
                applied.overwritten += 1;
            }
            let change = decision_tags(decide, &document.tags, words);
            let mut touched = false;
            for tag in &change.remove {
                touched |= document.untag(tag);
            }
            let (line, given) = match decide {
                Decide::Keep => {
                    applied.kept += 1;
                    (KEPT_LINE, Some(&keep))
                }
                Decide::SetAside => {
                    applied.set_aside += 1;
                    (SET_ASIDE_LINE, Some(&aside))
                }
                Decide::Clear => {
                    applied.cleared += 1;
                    (CLEARED_LINE, None)
                }
            };
            if let Some(tag) = given
                && !document.tags.iter().any(|t| key(t) == key(tag))
            {
                touched |= document.tag(tag);
            }
            if touched && among.insert(document.id) {
                changed.push(document.id);
            }
            let _ = writeln!(lines, "{line}{name} (document {})", document.id);
        }
        let now = self.after_earlier_records(project)?;
        let memo = Memo {
            id: MemoId::new(),
            project_id: project,
            target: MemoTarget::Job {
                job_id: record.job_id,
            },
            title: record.title(),
            body: record.body(&applied, &lines, now).trim().to_string(),
            created_at: now,
            updated_at: now,
        };
        let changed: Vec<Document> = changed.iter().filter_map(|id| by_id.remove(id)).collect();
        self.store
            .put_decided(&changed, std::slice::from_ref(&memo))?;
        self.touch(project)?;
        applied.memo = Some(memo.id);
        Ok(applied)
    }
}

/// The most milliseconds an application waits for the clock to pass the record before it.
const RECORD_WAITS: u32 = 50;

/// [`Projects::decided_by_hand`] over documents and applications already read.
fn by_hand(
    documents: &[Document],
    applied: &HashMap<DocumentId, Option<TagDecision>>,
    words: &DecisionWords,
) -> HashSet<DocumentId> {
    documents
        .iter()
        .filter(|d| match decision_of(&d.tags, words) {
            None => false,
            Some(TagDecision::Both) => true,
            Some(now) => applied.get(&d.id) != Some(&Some(now)),
        })
        .map(|d| d.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_names_the_documents_it_decided_and_is_read_back() {
        let (a, b, c, d) = (
            DocumentId::new(),
            DocumentId::new(),
            DocumentId::new(),
            DocumentId::new(),
        );
        let body = format!(
            "Sorted.\n\n{FILES_HEADING}\n{KEPT_LINE}one (1).png (document {a})\n\
             {SET_ASIDE_LINE}two.png (document {b})\n{CLEARED_LINE}three.png (document {c})\n\
             {LEFT_LINE}four.png (by hand {d})\n"
        );
        assert_eq!(
            recorded(&body),
            [
                (a, Some(TagDecision::Keep)),
                (b, Some(TagDecision::SetAside)),
                (c, None)
            ]
        );
        assert!(recorded("A memo of the researcher's own.").is_empty());
    }

    #[test]
    fn a_threshold_is_written_as_a_probability_or_a_level() {
        assert_eq!(threshold(0.704, None), "0.704");
        assert_eq!(threshold(2.57, Some(3)), "level 2.57 of 3");
        assert_eq!(threshold(0.8, None), "0.80");
        assert_eq!(threshold(2.5, Some(3)), "level 2.5 of 3");
    }
}
