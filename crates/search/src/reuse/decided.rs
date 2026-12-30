//! What the researcher said of the passages found (#672). A decision holds for a passage while
//! both texts read as they did when it was made; once one of them was read or corrected
//! otherwise there, it is shown as made on another text, to be confirmed. The words said to be
//! boilerplate once are known again wherever the document shares them.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};

use kalamu_core::{
    Document, DocumentId, ProjectId, ReuseDecision, ReuseDecisionId, ReuseVerdict, ReusedText,
    Task, Timestamp,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::chain::Sought;
use super::reading::{compared, exact};
use super::{ReusePlace, ReusedPassage};
use crate::texts::written_date;
use crate::{Search, SearchError};

/// The fewest words in a row by which a wording is known again in a text that changed.
const RUN: usize = 6;

/// What was said of a passage found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseMark {
    pub id: ReuseDecisionId,
    pub verdict: ReuseVerdict,
    pub note: String,
    pub decided_at: Timestamp,
    /// One of the two texts was read or corrected otherwise since: it was said of other words.
    pub changed: bool,
}

/// What the researcher says of a passage, as it was shown.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseSaid {
    pub passage: ReusedPassage,
    /// The text it was found in: a task's, or the documents' own words.
    pub task: Option<Task>,
    /// None to take back what was said.
    pub verdict: Option<ReuseVerdict>,
    pub note: String,
}

/// A decision of the project, its documents as they are named now.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DecidedReuse {
    pub decision: ReuseDecision,
    pub own: ReuseSource,
    pub other: ReuseSource,
    /// The words of one of the two no longer stand in its text as they did.
    pub changed: bool,
}

/// How a document is named and dated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReuseSource {
    pub title: String,
    pub date: Option<String>,
    pub citation_key: Option<String>,
}

type Words = Vec<Vec<char>>;

/// The decisions made on one document's passages, its own side first.
pub(super) struct Decisions {
    said: Vec<Said>,
}

struct Said {
    decision: ReuseDecision,
    with: DocumentId,
    texts: [Words; 2],
}

/// How a decision stands to a passage found.
struct Held {
    changed: bool,
    /// How many words its wordings and the passage's differ by, in all.
    apart: usize,
    /// Said of the passage itself, not of a longer one it is a part of.
    whole: bool,
}

impl Decisions {
    /// Those of `document` in the text of `task`.
    pub fn of(all: &[ReuseDecision], document: DocumentId, task: Option<Task>) -> Self {
        let said = all.iter().filter(|d| d.task == task).filter_map(|d| {
            let (own, other) = if d.own.document_id == document {
                (&d.own, &d.other)
            } else if d.other.document_id == document {
                (&d.other, &d.own)
            } else {
                return None;
            };
            Some(Said {
                decision: d.clone(),
                with: other.document_id,
                texts: [exact(&own.text), exact(&other.text)],
            })
        });
        Self {
            said: said.collect(),
        }
    }

    /// What was said of a passage: the decision made on its words, or else the one made on what
    /// stood there before. Of several, the one made on the words closest to its own, the last.
    fn held(&self, passage: &ReusedPassage) -> Option<(&ReuseDecision, Held)> {
        let with = passage.other.document_id;
        let mut of = self.said.iter().filter(|s| s.with == with).peekable();
        of.peek()?;
        let texts = [exact(&passage.text(true)), exact(&passage.text(false))];
        of.filter_map(|s| Some((&s.decision, stands(&s.texts, &texts)?)))
            .min_by_key(|(d, held)| (held.changed, held.apart, Reverse(d.decided_at)))
    }

    pub fn mark(&self, passage: &ReusedPassage) -> Option<ReuseMark> {
        let (decision, held) = self.held(passage)?;
        Some(mark(decision, held.changed))
    }
}

fn mark(decision: &ReuseDecision, changed: bool) -> ReuseMark {
    ReuseMark {
        id: decision.id,
        verdict: decision.verdict,
        note: decision.note.clone(),
        decided_at: decision.decided_at,
        changed,
    }
}

/// How a decision made on two wordings stands to a passage's two, or none when it was made on
/// others.
fn stands(said: &[Words; 2], found: &[Words; 2]) -> Option<Held> {
    let sides = || said.iter().zip(found);
    let most = |words: usize, of: usize| 5 * words >= 4 * of;
    let laid = sides().map(|(s, f)| laid_over(s, f)).collect::<Vec<_>>();
    let holds = laid.iter().zip(found).all(|(n, f)| most(*n, f.len()));
    let there = || sides().all(|(s, f)| 2 * in_common(s, f) >= f.len());
    if !holds && !there() {
        return None;
    }
    let far = if holds { 5 } else { 8 };
    Some(Held {
        changed: !holds,
        apart: sides().map(|(s, f)| s.len().abs_diff(f.len())).sum(),
        whole: sides().all(|(s, f)| 4 * s.len() <= far * f.len()),
    })
}

/// How many words two wordings have where one is laid over the other and every word there is the
/// same: all of one when it is a part of the other, none when a word of what both cover was
/// changed, dropped or added.
fn laid_over(a: &Words, b: &Words) -> usize {
    let on = |a: &Words, b: &Words| {
        (0..a.len())
            .map(|at| (at, (a.len() - at).min(b.len())))
            .find(|(at, n)| a[*at..at + n] == b[..*n])
            .map_or(0, |(_, n)| n)
    };
    on(a, b).max(on(b, a))
}

/// How many words of a wording stand in a text in the same order, however each is spelled.
fn in_common(said: &Words, found: &Words) -> usize {
    let plain = |words: &Words| compared(&words.iter().map(|w| spelled(w)).collect::<String>());
    let said = plain(said);
    let sought = Sought::new(&said, 0..said.len());
    let ids: Vec<u32> = plain(found).iter().map(|w| sought.id(w)).collect();
    let shared = sought.shared(&ids, RUN).into_iter();
    shared.map(|s| s.pairs.len()).sum()
}

fn spelled(word: &[char]) -> String {
    let mut out: String = word.iter().collect();
    out.push(' ');
    out
}

/// Which of a document's words the researcher said are boilerplate, in whatever passage.
pub(super) fn boilerplate(all: &[ReuseDecision], words: usize, sought: &Sought) -> Vec<bool> {
    let mut known = vec![false; words];
    let said = all
        .iter()
        .filter(|d| d.verdict == ReuseVerdict::Boilerplate)
        .flat_map(|d| [&d.own.text, &d.other.text]);
    for text in said {
        let ids: Vec<u32> = compared(text).iter().map(|w| sought.id(w)).collect();
        for shared in sought.shared(&ids, RUN) {
            known[shared.here()].fill(true);
        }
    }
    known
}

impl ReusedPassage {
    /// Its words in the document asked about, or in the other.
    pub fn text(&self, own: bool) -> String {
        let sides = self.stretches.iter();
        let text: String = sides
            .map(|s| if own { s.own.as_str() } else { &s.other })
            .collect();
        text.trim_end().to_string()
    }
}

impl ReusePlace {
    fn said(&self, text: String) -> ReusedText {
        ReusedText {
            document_id: self.document_id,
            job_id: self.job_id,
            setup_id: self.setup_id,
            source_id: self.source_id,
            index: self.index,
            piece: self.piece.clone(),
            last_index: self.last_index,
            last_piece: self.last_piece.clone(),
            start: self.start,
            end: self.end,
            text,
        }
    }
}

impl Search {
    /// Keeps what the researcher says of a passage, with both wordings as they were shown, in
    /// the place of what was said of it before, or takes that back. How it is marked then.
    pub fn say_reused(
        &self,
        project: ProjectId,
        said: &ReuseSaid,
    ) -> Result<Option<ReuseMark>, SearchError> {
        let passage = &said.passage;
        for place in [&passage.own, &passage.other] {
            if self.projects.document(place.document_id)?.project_id != project {
                return Err(SearchError::NotFound);
            }
        }
        let read = || -> Result<Decisions, SearchError> {
            let all = self.projects.reuse_decisions(project)?;
            Ok(Decisions::of(&all, passage.own.document_id, said.task))
        };
        let before = read()?;
        let held = before.held(passage);
        let Some(verdict) = said.verdict else {
            if let Some((decision, _)) = held {
                self.projects.delete_reuse_decision(decision.id)?;
            }
            return Ok(read()?.mark(passage));
        };
        let id = held
            .filter(|(_, held)| held.whole)
            .map_or_else(ReuseDecisionId::new, |(decision, _)| decision.id);
        let decision = ReuseDecision {
            id,
            project_id: project,
            verdict,
            note: said.note.trim().to_string(),
            task: said.task,
            own: passage.own.said(passage.text(true)),
            other: passage.other.said(passage.text(false)),
            shared: passage.shared,
            near: passage.near,
            decided_at: Timestamp::now(),
        };
        self.projects.put_reuse_decision(&decision)?;
        Ok(Some(mark(&decision, false)))
    }

    /// Every decision of a project, in the order made, and whether both texts still read as
    /// they did. `stop` and `progress` as for [`Search::search`].
    pub fn reuse_decisions(
        &self,
        project: ProjectId,
        stop: &dyn Fn() -> bool,
        progress: &dyn Fn(u32, u32),
    ) -> Result<Vec<DecidedReuse>, SearchError> {
        self.check_project(project)?;
        let decisions = self.projects.reuse_decisions(project)?;
        let defaults = self.projects.project(project)?.source_defaults;
        let documents: HashMap<DocumentId, Document> = self
            .projects
            .documents(project)?
            .into_iter()
            .map(|d| (d.id, d))
            .collect();
        let mut texts: HashMap<(DocumentId, Option<Task>), Words> = HashMap::new();
        let tasks: HashSet<Option<Task>> = decisions.iter().map(|d| d.task).collect();
        for task in tasks {
            let sides = decisions.iter().filter(|d| d.task == task);
            let asked: HashSet<DocumentId> = sides
                .flat_map(|d| [d.own.document_id, d.other.document_id])
                .collect();
            let asked = asked.iter().filter_map(|id| documents.get(id).cloned());
            let (_, read) = self.readings(project, asked.collect(), task, stop, progress)?;
            texts.extend(
                read.into_iter()
                    .map(|(id, reading)| ((id, task), exact(&reading.whole()))),
            );
        }
        let named = |side: &ReusedText| {
            let document = documents.get(&side.document_id);
            ReuseSource {
                title: document.map(|d| d.title.clone()).unwrap_or_default(),
                date: document
                    .and_then(|d| written_date(d, &defaults))
                    .map(str::to_string),
                citation_key: document
                    .and_then(|d| d.reference.as_ref())
                    .and_then(|r| r.key.clone()),
            }
        };
        Ok(decisions
            .into_iter()
            .map(|decision| {
                let stands = |side: &ReusedText| {
                    let said = exact(&side.text);
                    let text = texts.get(&(side.document_id, decision.task));
                    let n = said.len();
                    n > 0 && text.is_some_and(|text| text.windows(n).any(|w| w == said))
                };
                DecidedReuse {
                    changed: !(stands(&decision.own) && stands(&decision.other)),
                    own: named(&decision.own),
                    other: named(&decision.other),
                    decision,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Words {
        exact(text)
    }

    #[test]
    fn a_wording_laid_over_another_says_how_much_of_it_reads_the_same() {
        let said = words("Le ministre des Cultes a reçu hier les imams de la ville");
        let laid = |found: &str| laid_over(&said, &words(found));
        assert_eq!(
            laid("Le ministre des Cultes a reçu hier les imams de la ville"),
            12
        );
        // Punctuation and line breaks are not words.
        assert_eq!(laid("Le ministre,\ndes Cultes : a reçu"), 6);
        assert_eq!(laid("Hier soir. Le ministre des Cultes a reçu hier"), 7);
        assert_eq!(laid("hier les imams de la ville de Bobo"), 6);
        // One letter, one accent or one capital changed.
        assert_eq!(
            laid("Le ministre des Cultes a recu hier les imams de la ville"),
            0
        );
        assert_eq!(
            laid("Le ministre des cultes a reçu hier les imams de la ville"),
            0
        );
    }

    #[test]
    fn a_decision_holds_changes_or_is_another_passage_s() {
        let said = [
            words("Le ministre des Cultes a reçu hier les imams de la ville"),
            words("le ministre des cultes a reçu mardi les imams de la ville"),
        ];
        let stands = |own: &str, other: &str| {
            stands(&said, &[words(own), words(other)]).map(|h| (h.changed, h.whole))
        };
        assert_eq!(
            stands(
                "Le ministre des Cultes a reçu hier les imams de la ville",
                "le ministre des cultes a reçu mardi les imams de la ville"
            ),
            Some((false, true))
        );
        // A part of what was decided on.
        assert_eq!(
            stands("des Cultes a reçu hier", "des cultes a reçu mardi"),
            Some((false, false))
        );
        // One text corrected.
        assert_eq!(
            stands(
                "Le ministre des Cultes a reçu lundi les imams de la ville",
                "le ministre des cultes a reçu mardi les imams de la ville"
            ),
            Some((true, true))
        );
        // Another passage, and a much longer one.
        assert_eq!(
            stands(
                "les pèlerins sont invités à se présenter au centre de santé",
                "les pèlerins sont invités à se présenter au centre"
            ),
            None
        );
        let more = "puis il a visité l'école coranique et le marché avant de regagner la capitale \
            en compagnie du préfet et des chefs de canton de toute la région du fleuve";
        assert_eq!(
            stands(
                &format!("Le ministre des Cultes a reçu hier les imams de la ville {more}"),
                &format!("le ministre des cultes a reçu mardi les imams de la ville {more}")
            ),
            None
        );
    }
}
