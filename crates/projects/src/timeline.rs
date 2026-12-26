//! A project's documents over time (#482): how many fall in each year or decade, by the date
//! their descriptions give. A date is read as [`kalamu_core::dated`] reads it, never guessed: a
//! range longer than a bar is kept apart, and documents with no date, or one that could not be
//! read, are listed.

use std::collections::{BTreeMap, HashSet};

use kalamu_core::dated::{Dated, ReadDate, TimeStep, read_date};
use kalamu_core::{
    CollectionId, CsvCells, DescriptionField, Document, DocumentId, Memberships, ProjectError,
    ProjectId, Table,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::Projects;

/// The most groups drawn together: more lines than this cannot be told apart.
pub const MAX_GROUPS: usize = 5;

/// Some of a project's documents, drawn as one line of the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum TimelineGroup {
    Whole,
    Collection {
        id: CollectionId,
    },
    Tag {
        name: String,
    },
    /// Documents found by a search or a concordance, under the name it is given.
    Documents {
        name: String,
        ids: Vec<DocumentId>,
    },
}

/// A document on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TimelineDocument {
    pub document_id: DocumentId,
    pub title: String,
    /// Its date as the description writes it.
    pub written: String,
    pub date: Option<Dated>,
}

/// The documents of one year or decade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TimelineBar {
    /// Its first year.
    pub start: i32,
    /// Documents whose date the source gives for certain.
    pub certain: u32,
    /// Documents whose date is marked uncertain (circa, a question mark, square brackets).
    pub uncertain: u32,
    /// How much of the group's dated documents, from 0 to 1.
    pub share: f64,
    pub documents: Vec<TimelineDocument>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TimelineSeries {
    pub group: TimelineGroup,
    /// The group's name; none for the whole project.
    pub name: Option<String>,
    pub documents: u32,
    /// The bars that hold a document, in order.
    pub bars: Vec<TimelineBar>,
    /// Documents dated over more than one bar, by their first day.
    pub ranges: Vec<TimelineDocument>,
    /// Documents with no date.
    pub undated: Vec<TimelineDocument>,
    /// Documents whose date could not be read.
    pub unread: Vec<TimelineDocument>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Timeline {
    pub step: TimeStep,
    /// The first and the last bar over every group, ranges included; none when nothing is dated.
    pub span: Option<(i32, i32)>,
    pub series: Vec<TimelineSeries>,
}

impl Projects {
    /// The documents of each group over time; the whole project when none is given.
    pub fn timeline(
        &self,
        project: ProjectId,
        groups: &[TimelineGroup],
        step: TimeStep,
    ) -> Result<Timeline, ProjectError> {
        let defaults = self.store.project(project)?.source_defaults;
        let documents = self.store.documents(project)?;
        let members = Memberships::new(&self.store.members(project)?);
        let collections = self.store.collections(project)?;
        let whole = [TimelineGroup::Whole];
        let groups = if groups.is_empty() { &whole } else { groups };
        let mut series = Vec::new();
        for group in groups.iter().take(MAX_GROUPS) {
            let mut name = None;
            let chosen: Vec<&Document> = match group {
                TimelineGroup::Whole => documents.iter().collect(),
                TimelineGroup::Collection { id } => {
                    let collection = collections
                        .iter()
                        .find(|c| c.id == *id)
                        .ok_or(ProjectError::NotFound)?;
                    name = Some(collection.name.clone());
                    documents
                        .iter()
                        .filter(|d| members.holds(*id, d.id))
                        .collect()
                }
                TimelineGroup::Tag { name: tag } => {
                    name = Some(tag.clone());
                    documents.iter().filter(|d| d.has_tag(tag)).collect()
                }
                TimelineGroup::Documents { name: given, ids } => {
                    name = Some(given.clone());
                    let ids: HashSet<&DocumentId> = ids.iter().collect();
                    documents.iter().filter(|d| ids.contains(&d.id)).collect()
                }
            };
            let dated = chosen.into_iter().map(|d| {
                let written = d
                    .source_description
                    .get(&DescriptionField::Date)
                    .or_else(|| defaults.get(&DescriptionField::Date))
                    .cloned()
                    .unwrap_or_default();
                (d, written)
            });
            series.push(placed(group.clone(), name, dated, step));
        }
        let ends = series.iter().flat_map(|s| {
            let bars = s.bars.iter().map(|b| (b.start, b.start));
            let ranges = s.ranges.iter().filter_map(|d| {
                let date = d.date?;
                Some((step.start(date.from.year), step.start(date.to.year)))
            });
            bars.chain(ranges).collect::<Vec<_>>()
        });
        Ok(Timeline {
            step,
            span: ends.reduce(|(a, b), (c, d)| (a.min(c), b.max(d))),
            series,
        })
    }
}

fn placed<'a>(
    group: TimelineGroup,
    name: Option<String>,
    documents: impl Iterator<Item = (&'a Document, String)>,
    step: TimeStep,
) -> TimelineSeries {
    let mut out = TimelineSeries {
        group,
        name,
        documents: 0,
        bars: Vec::new(),
        ranges: Vec::new(),
        undated: Vec::new(),
        unread: Vec::new(),
    };
    let mut bars: BTreeMap<i32, Vec<TimelineDocument>> = BTreeMap::new();
    for (document, written) in documents {
        out.documents += 1;
        let read = read_date(&written);
        let mut shown = TimelineDocument {
            document_id: document.id,
            title: document.title.clone(),
            written,
            date: None,
        };
        match read {
            ReadDate::Undated => out.undated.push(shown),
            ReadDate::Unread => out.unread.push(shown),
            ReadDate::Read(date) => {
                shown.date = Some(date);
                match date.bar(step) {
                    Some(start) => bars.entry(start).or_default().push(shown),
                    None => out.ranges.push(shown),
                }
            }
        }
    }
    let by_day = |d: &TimelineDocument| (d.date.map(|d| (d.from, d.to)), d.title.to_lowercase());
    out.ranges.sort_by_cached_key(by_day);
    out.undated.sort_by_cached_key(by_day);
    out.unread.sort_by_cached_key(by_day);
    let dated = bars.values().map(Vec::len).sum::<usize>() + out.ranges.len();
    out.bars = bars
        .into_iter()
        .map(|(start, mut documents)| {
            documents.sort_by_cached_key(by_day);
            let uncertain = documents
                .iter()
                .filter(|d| d.date.is_some_and(|d| d.uncertain))
                .count() as u32;
            TimelineBar {
                start,
                certain: documents.len() as u32 - uncertain,
                uncertain,
                share: documents.len() as f64 / dated.max(1) as f64,
                documents,
            }
        })
        .collect();
    out
}

impl Timeline {
    /// A row for each group's year or decade, then what is not in a bar, counted.
    pub fn table(&self) -> Table {
        let mut rows = Vec::new();
        for s in &self.series {
            let name = s.name.clone().unwrap_or_else(|| "whole project".into());
            let row = |period: String, certain: String, uncertain: String, documents: usize| {
                vec![
                    name.clone(),
                    period,
                    certain,
                    uncertain,
                    documents.to_string(),
                ]
            };
            for b in &s.bars {
                let period = match self.step {
                    TimeStep::Year => b.start.to_string(),
                    TimeStep::Decade => format!("{}-{}", b.start, b.start + 9),
                };
                rows.push(row(
                    period,
                    b.certain.to_string(),
                    b.uncertain.to_string(),
                    b.documents.len(),
                ));
            }
            for (period, documents) in [
                ("longer range", &s.ranges),
                ("undated", &s.undated),
                ("date not read", &s.unread),
            ] {
                if !documents.is_empty() {
                    let none = String::new;
                    rows.push(row(period.into(), none(), none(), documents.len()));
                }
            }
        }
        Table {
            headings: ["group", "period", "certain", "uncertain", "documents"]
                .map(String::from)
                .to_vec(),
            rows,
            cells: CsvCells::Guarded,
        }
    }
}
