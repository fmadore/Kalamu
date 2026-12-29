//! A document's references, from its pages' rows as the researcher left them.

use super::doubts::{self, Around, Doubt};
use super::{
    CitedReference, ReferenceCell, ReferencePart, ReferenceRow, RepeatedNames, column, keys,
    merged, names,
};
use crate::records::context::{RowNote, follows};
use crate::records::{columns, group, rows};
use crate::{AnalysisSchema, FieldAnswer, FieldValue, PieceRef, Timestamp};

/// One page of a document, a passage of a text without pages, or a text read whole.
#[derive(Debug, Clone, Copy)]
pub struct PageRows<'a> {
    /// Its place among the document's pieces, as corrections name it.
    pub index: u32,
    pub piece: &'a PieceRef,
    /// Its answers as the researcher left them, the model's when they changed nothing; none for
    /// a page that could not be read.
    pub answers: Option<&'a [FieldAnswer]>,
    /// When the model's answer was stored.
    pub read_at: Option<Timestamp>,
    /// The researcher marked the page as reviewed.
    pub reviewed: bool,
    /// The model's answer stopped before its end.
    pub cut_off: bool,
}

impl<'a> PageRows<'a> {
    pub(super) fn rows(&self, schema: &AnalysisSchema) -> &'a [Vec<FieldAnswer>] {
        self.answers.map_or(&[], |answers| rows(schema, answers))
    }

    /// What is kept of each row: as the page's answers hold it once the researcher changed one,
    /// and made from the model's rows before.
    pub(super) fn notes(&self, schema: &AnalysisSchema) -> Vec<RowNote> {
        let rows = self.rows(schema);
        let kept = self.context(schema).map(|c| &c.rows);
        if let Some(kept) = kept.filter(|kept| kept.len() == rows.len()) {
            return kept.clone();
        }
        keys::bases(schema, rows)
            .into_iter()
            .zip(1..)
            .map(|(key, number)| RowNote {
                number,
                key,
                ..RowNote::default()
            })
            .collect()
    }

    fn context(&self, schema: &AnalysisSchema) -> Option<&'a crate::analysis::PageContext> {
        let group = group(schema)?;
        self.answers?
            .iter()
            .find(|a| a.key == group.key)?
            .context
            .as_deref()
    }

    /// Whether its first row is the rest of the page before's last.
    fn continues(&self, schema: &AnalysisSchema) -> bool {
        self.context(schema).is_some_and(|c| c.continues)
    }
}

/// A row among the document's: its page's place in the list, and its own on the page.
pub(super) type Place = (usize, usize);

/// The rows each reference is made of, in reading order. A page's first row continues the last
/// of the page just before it only, when that page was read and holds one.
pub(super) fn places(schema: &AnalysisSchema, pages: &[PageRows]) -> Vec<Vec<Place>> {
    let mut out: Vec<Vec<Place>> = Vec::new();
    for (at, page) in pages.iter().enumerate() {
        let notes = page.notes(schema);
        for (row, note) in notes.iter().enumerate() {
            let continues = if row == 0 {
                page.continues(schema)
                    && at
                        .checked_sub(1)
                        .is_some_and(|before| !pages[before].rows(schema).is_empty())
            } else {
                note.continues
            };
            match out.last_mut() {
                Some(entry) if continues => entry.push((at, row)),
                _ => out.push(vec![(at, row)]),
            }
        }
    }
    out
}

/// The document's references in the order printed. `document` is its number in a job of
/// several, which its keys end with.
pub fn gathered(
    schema: &AnalysisSchema,
    pages: &[PageRows],
    document: Option<u32>,
) -> Vec<CitedReference> {
    let notes: Vec<Vec<RowNote>> = pages.iter().map(|p| p.notes(schema)).collect();
    // Every row has its key, whether a reference begins with it or not.
    let mut read = Vec::new();
    for (page, notes) in pages.iter().zip(&notes) {
        for note in notes {
            let at = note.added.or(page.read_at).unwrap_or(Timestamp(0));
            read.push((note.key.clone(), (at, page.index, note.number)));
        }
    }
    let mut assigned = keys::assigned(&read, document).into_iter();
    let keys: Vec<Vec<String>> = notes
        .iter()
        .map(|notes| assigned.by_ref().take(notes.len()).collect())
        .collect();

    let printed = column(schema, ReferencePart::Printed);
    let mut out: Vec<CitedReference> = Vec::new();
    let mut numbered: Option<u32> = None;
    let mut last_page: Option<usize> = None;
    let places = places(schema, pages);
    let numbers = numbered_list(schema, pages, &places);
    for (n, entry) in places.iter().enumerate() {
        let first = entry[0];
        let note = &notes[first.0][first.1];
        let of = |place: Place| &pages[place.0].rows(schema)[place.1];
        let rows: Vec<ReferenceRow> = entry
            .iter()
            .map(|&place| {
                let note = &notes[place.0][place.1];
                ReferenceRow {
                    index: pages[place.0].index,
                    row: place.1 as u32,
                    number: note.number,
                    piece: pages[place.0].piece.clone(),
                    printed: printed
                        .map(|c| crate::analysis::answer_text(of(place), &c.key))
                        .unwrap_or_default(),
                    typed: printed.is_some_and(|c| note.typed.contains(&c.key)),
                    added: note.added.is_some(),
                }
            })
            .collect();
        let mut in_two = Vec::new();
        let cells = columns(schema)
            .iter()
            .filter(|c| c.part != Some(ReferencePart::Printed))
            .map(|column| {
                let typed = note.typed.contains(&column.key);
                let empty = FieldValue::Text(String::new());
                let values: Vec<&FieldValue> = entry
                    .iter()
                    // What the researcher typed is the reference's whole value.
                    .take(if typed { 1 } else { entry.len() })
                    .map(|&place| {
                        of(place)
                            .iter()
                            .find(|a| a.key == column.key)
                            .map_or(&empty, |a| &a.value)
                    })
                    .collect();
                let (value, two) = merged::value(column.part, &column.kind, &values);
                if two && let Some(part) = column.part {
                    in_two.push(part);
                }
                ReferenceCell {
                    key: column.key.clone(),
                    part: column.part,
                    value,
                    typed,
                }
            })
            .collect();
        let mut reference = CitedReference {
            key: keys[first.0][first.1].clone(),
            rows,
            cells,
            repeated: Vec::new(),
            doubts: Vec::new(),
            checked: note.checked,
            left_out: note.left_out,
            to_check: false,
        };
        // What came before it is known when no page between them is missing.
        let gap = last_page.is_some_and(|last| {
            pages[last..=first.0]
                .windows(2)
                .any(|pair| pair[1].answers.is_none() || !follows(pair[0].piece, pair[1].piece))
        });
        if !gap {
            reference.repeated = repeated(&reference, &out);
        }
        let last = entry.last().map_or(first, |l| *l);
        let ends_page = last.1 + 1 == pages[last.0].rows(schema).len();
        let missing = |at: Option<usize>| {
            at.and_then(|at| pages.get(at))
                .is_some_and(|page| page.answers.is_none())
        };
        let skipped = numbers.get(n).copied().flatten().and_then(|number| {
            let before = numbered.replace(number);
            let expected = before? + 1;
            (number > expected && !gap).then(|| (expected, number - 1))
        });
        reference.doubts = doubts::of(
            &reference,
            Around {
                start_missing: first.1 == 0 && missing(first.0.checked_sub(1)),
                end_missing: ends_page && (missing(Some(last.0 + 1)) || pages[last.0].cut_off),
                skipped,
            },
        );
        reference
            .doubts
            .extend(in_two.into_iter().map(|part| Doubt::InTwo { part }));
        let reviewed = entry.iter().all(|(page, _)| pages[*page].reviewed);
        reference.to_check =
            !reference.doubts.is_empty() && !reference.checked && !reference.left_out && !reviewed;
        last_page = Some(last.0);
        out.push(reference);
    }
    out
}

/// The names a reference's dashes stand for: those of the nearest reference before it that is
/// kept. A dash among the editors may stand for an author, and the other way round.
fn repeated(reference: &CitedReference, before: &[CitedReference]) -> Vec<RepeatedNames> {
    let Some(source) = before.iter().rev().find(|r| !r.left_out) else {
        return Vec::new();
    };
    [ReferencePart::Authors, ReferencePart::Editors]
        .into_iter()
        .filter_map(|part| {
            let written = reference.written(part);
            if !written.iter().any(|n| names::is_dash(n)) {
                return None;
            }
            let other = match part {
                ReferencePart::Authors => ReferencePart::Editors,
                _ => ReferencePart::Authors,
            };
            let given = [part, other]
                .into_iter()
                .map(|p| source.names(p))
                .find(|names| !names.is_empty())?;
            Some(RepeatedNames {
                part,
                names: names::resolved(&written, &given)?,
                from: source.key.clone(),
            })
        })
        .collect()
}

/// The number each reference is printed with, in a list that numbers them: its references have
/// one, nearly all, and they go up. None for any other list, where a figure that begins a
/// reference numbers nothing.
fn numbered_list(
    schema: &AnalysisSchema,
    pages: &[PageRows],
    places: &[Vec<Place>],
) -> Vec<Option<u32>> {
    let Some(printed) = column(schema, ReferencePart::Printed) else {
        return Vec::new();
    };
    let numbers: Vec<Option<u32>> = places
        .iter()
        .map(|entry| {
            let (page, row) = entry[0];
            let row = &pages[page].rows(schema)[row];
            doubts::number(&crate::analysis::answer_text(row, &printed.key))
        })
        .collect();
    let read: Vec<u32> = numbers.iter().flatten().copied().collect();
    let goes_up = read.windows(2).all(|w| w[0] < w[1]);
    if goes_up && read.len() >= 3 && read.len() * 4 >= numbers.len() * 3 {
        numbers
    } else {
        Vec::new()
    }
}
