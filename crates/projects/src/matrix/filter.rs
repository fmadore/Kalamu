//! What the table shows of the documents selected: each analysis counted over all of them, then
//! those the researcher is looking for, in the order asked, and one page of them for a screen.

use kalamu_core::analysis::cited::CitedEntry;
use kalamu_core::list_items::folded;
use kalamu_core::{Field, FieldAnswer, FieldKind, FieldValue, TagDecision};

use super::{
    AnswerMatrix, MatrixAnalysis, MatrixCell, MatrixColumn, MatrixCounts, MatrixFilter,
    MatrixOrder, MatrixPage, MatrixReading, MatrixRow, MatrixState,
};

impl AnswerMatrix {
    /// Counts each analysis over the documents selected, and all of them together, then keeps
    /// the documents `filter` asks for, in `order`.
    pub fn shown(mut self, filter: &MatrixFilter, order: MatrixOrder) -> Self {
        self.states = MatrixCounts {
            documents: self.rows.len() as u32,
            ..MatrixCounts::default()
        };
        for state in MatrixState::ALL {
            let said = |row: &&MatrixRow| row.readings.iter().any(|r| r.is(state));
            *self.states.of(state) = self.rows.iter().filter(said).count() as u32;
        }
        let shown = self.analyses.iter_mut().filter(|a| a.shown);
        for (at, analysis) in shown.enumerate() {
            let readings = self.rows.iter();
            analysis.count(readings.map(|row| (row, &row.readings[at])));
        }
        let analyses: Vec<&MatrixAnalysis> = self.analyses.iter().filter(|a| a.shown).collect();
        let looked_for = Filter::new(filter, &analyses);
        self.rows.retain(|row| looked_for.keeps(row, &analyses));
        self.rows.sort_by_cached_key(|row| place(row, order));
        self
    }

    /// The rows from `from`, at most `most` of them, with the columns shown alone.
    pub fn page(self, from: u32, most: u32) -> MatrixPage {
        let columns: Vec<Vec<bool>> = self
            .analyses_shown()
            .map(|a| a.columns.iter().map(|c| c.shown).collect())
            .collect();
        let mut rows: Vec<MatrixRow> = Vec::new();
        let kept = self.rows.len() as u32;
        let page = self.rows.into_iter().skip(from as usize);
        for mut row in page.take(most as usize) {
            for (reading, shown) in row.readings.iter_mut().zip(&columns) {
                let mut shown = shown.iter();
                reading
                    .cells
                    .retain(|_| shown.next().copied() == Some(true));
            }
            rows.push(row);
        }
        MatrixPage {
            decision: self.decision,
            decisions: self.decisions,
            analyses: self.analyses,
            selected: self.selected,
            states: self.states,
            kept,
            rows,
        }
    }
}

impl MatrixAnalysis {
    /// Counts what its readings of the documents selected say, and lists those it lacks: never
    /// one set aside, which is not to be read.
    pub(super) fn count<'a>(
        &mut self,
        readings: impl Iterator<Item = (&'a MatrixRow, &'a MatrixReading)>,
    ) {
        self.counts = MatrixCounts::default();
        self.lacking.clear();
        self.outdated.clear();
        for version in &mut self.versions {
            version.documents = 0;
        }
        for kind in &mut self.kinds {
            kind.documents = 0;
        }
        for column in &mut self.columns {
            column.answered = 0;
            for value in &mut column.values {
                value.documents = 0;
            }
        }
        for (row, reading) in readings {
            self.counts.documents += 1;
            let to_read = row.decision != Some(TagDecision::SetAside);
            let lacking = [
                MatrixState::NotRead,
                MatrixState::Failed,
                MatrixState::Changed,
            ];
            if lacking.iter().any(|state| reading.is(*state)) {
                self.lacking.extend(to_read.then_some(row.document_id));
            } else if reading.is(MatrixState::EarlierVersion) {
                self.outdated.extend(to_read.then_some(row.document_id));
            }
            for state in &reading.states {
                *self.counts.of(*state) += 1;
            }
            let stands = reading
                .of
                .as_ref()
                .filter(|_| reading.is(MatrixState::Read));
            if let Some(of) = stands {
                let version = self.versions.iter_mut();
                for version in version.filter(|v| v.fingerprint == of.version) {
                    version.documents += 1;
                }
            }
            for kind in &mut self.kinds {
                let read = stands.into_iter().chain(&reading.others).any(|r| {
                    r.version == kind.version
                        && r.provider == kind.provider
                        && r.model == kind.model
                });
                kind.documents += u32::from(read);
            }
            for (column, cell) in self.columns.iter_mut().zip(&reading.cells) {
                let MatrixCell::Answer { answer, .. } = cell else {
                    continue;
                };
                column.answered += 1;
                let id = column.id.clone();
                for value in &mut column.values {
                    let own = value.of.strip_prefix(&id).and_then(|k| k.get(1..));
                    let looked_for = [(own, Some(value.value.as_str()))];
                    value.documents += u32::from(says(&column.field, answer, &looked_for));
                }
            }
        }
    }
}

/// A filter made ready to be asked of each row.
struct Filter<'a> {
    words: Vec<String>,
    states: &'a [MatrixState],
    /// What each column is asked to hold: the analysis among those shown, the column among its
    /// own, and each answer looked for in it, of its entries' field when it names one.
    columns: Vec<(usize, usize, Vec<LookedFor<'a>>)>,
    /// A column asked of that the table does not have: no document answers it.
    nowhere: bool,
}

/// A field of the entries, for a column that cites its text, and the value looked for; none
/// when it is to be empty.
type LookedFor<'a> = (Option<&'a str>, Option<&'a str>);

impl<'a> Filter<'a> {
    fn new(filter: &'a MatrixFilter, analyses: &[&MatrixAnalysis]) -> Self {
        let mut out = Self {
            words: folded(&filter.words)
                .split_whitespace()
                .map(String::from)
                .collect(),
            states: &filter.states,
            columns: Vec::new(),
            nowhere: false,
        };
        for answer in &filter.answers {
            let (column, own) = answer.place();
            let place = analyses.iter().enumerate().find_map(|(at, analysis)| {
                let column = analysis.columns.iter().position(|c| c.id == column)?;
                Some((at, column))
            });
            let Some((analysis, column)) = place else {
                out.nowhere = true;
                continue;
            };
            let looked_for = (own, answer.value.as_deref());
            let known = out
                .columns
                .iter_mut()
                .find(|(a, c, _)| (*a, *c) == (analysis, column));
            match known {
                Some((.., asked)) => asked.push(looked_for),
                None => out.columns.push((analysis, column, vec![looked_for])),
            }
        }
        out
    }

    fn keeps(&self, row: &MatrixRow, analyses: &[&MatrixAnalysis]) -> bool {
        let said = |s: &MatrixState| row.readings.iter().any(|r| r.is(*s));
        if self.nowhere || (!self.states.is_empty() && !self.states.iter().any(said)) {
            return false;
        }
        let holds = |(analysis, column, asked): &(usize, usize, Vec<LookedFor<'_>>)| {
            let cell = row.readings[*analysis].cells.get(*column);
            let empty = |looked_for: &LookedFor<'_>| *looked_for == (None, None);
            match cell {
                Some(MatrixCell::NoAnswer) => asked.iter().all(empty),
                Some(MatrixCell::Answer { answer, .. }) => {
                    says(&analyses[*analysis].columns[*column].field, answer, asked)
                }
                Some(MatrixCell::NotAsked) | None => false,
            }
        };
        if !self.columns.iter().all(holds) {
            return false;
        }
        if self.words.is_empty() {
            return true;
        }
        let text = folded(&words_of(row, analyses));
        self.words.iter().all(|word| text.contains(word))
    }
}

/// Whether an answer holds everything looked for in its field: all of it in one entry, for a
/// field that cites the text.
fn says(field: &Field, answer: &FieldAnswer, asked: &[LookedFor<'_>]) -> bool {
    match (&field.kind, &answer.value) {
        (FieldKind::Cited { fields, .. }, FieldValue::Cited(cited)) => {
            let entry = |entry: &CitedEntry| {
                asked.iter().all(|(own, value)| {
                    let field = |key: &str| fields.iter().find(|f| f.key == key);
                    let said = |key: &str| entry.answers.iter().find(|a| a.key == key);
                    match (own, value) {
                        (Some(own), Some(value)) => field(own)
                            .zip(said(own))
                            .is_some_and(|(f, a)| holds(&f.kind, &a.value, value)),
                        (Some(own), None) => said(own).is_none_or(|a| a.value.is_empty()),
                        // Any of what the entry says.
                        (None, Some(value)) => entry.answers.iter().any(|a| {
                            field(&a.key).is_some_and(|f| holds(&f.kind, &a.value, value))
                        }),
                        (None, None) => false,
                    }
                })
            };
            cited.entries.iter().any(entry)
        }
        (kind, value) => asked
            .iter()
            .all(|(own, looked_for)| match (own, looked_for) {
                (None, Some(looked_for)) => holds(kind, value, looked_for),
                _ => false,
            }),
    }
}

/// Whether a value is, or lists, the one looked for; free text holds it anywhere.
fn holds(kind: &FieldKind, value: &FieldValue, looked_for: &str) -> bool {
    let looked_for = folded(looked_for);
    match value {
        FieldValue::Text(text) if matches!(kind, FieldKind::Text) => {
            folded(text).contains(&looked_for)
        }
        FieldValue::Text(text) => folded(text) == looked_for,
        FieldValue::List(items) => items.iter().any(|item| folded(item) == looked_for),
        FieldValue::Entries(_) | FieldValue::Cited(_) => false,
    }
}

/// Everything the table shows of a document, as one text to look words up in.
fn words_of(row: &MatrixRow, analyses: &[&MatrixAnalysis]) -> String {
    let mut out = vec![
        row.title.clone(),
        row.file_name.clone(),
        row.authors_whole.clone(),
        row.year.clone().unwrap_or_default(),
        row.citation_key.clone().unwrap_or_default(),
    ];
    out.extend(row.tags.iter().cloned());
    for (analysis, reading) in analyses.iter().zip(&row.readings) {
        let columns = analysis.columns.iter().zip(&reading.cells);
        for (_, cell) in columns.filter(|(column, _): &(&MatrixColumn, _)| column.shown) {
            if let MatrixCell::Answer { answer, .. } = cell {
                say(answer, &mut out);
            }
        }
    }
    // A word is looked for in one of them, never across two.
    out.join("\n\n")
}

/// What an answer says, with its reason and the passages that show it.
fn say(answer: &FieldAnswer, out: &mut Vec<String>) {
    match &answer.value {
        FieldValue::Cited(cited) => {
            for entry in &cited.entries {
                out.extend(entry.answers.iter().map(|a| a.value.joined()));
                out.extend(entry.evidence.iter().map(|e| e.quote.clone()));
            }
        }
        value => out.push(value.joined()),
    }
    out.extend(answer.reason.clone());
}

/// Where a document stands in an order: those the order cannot place after the others, then by
/// title.
fn place(row: &MatrixRow, order: MatrixOrder) -> (bool, String, String, String) {
    let author = || row.authors.first().map(|a| folded(a)).unwrap_or_default();
    let year = || row.year.clone().unwrap_or_default();
    let (first, second) = match order {
        MatrixOrder::Title => (String::new(), String::new()),
        MatrixOrder::Author => (author(), year()),
        MatrixOrder::Year => (year(), author()),
    };
    let unplaced = order != MatrixOrder::Title && first.is_empty();
    (unplaced, first, second, folded(&row.title))
}
