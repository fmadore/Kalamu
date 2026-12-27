//! What ALTO, PAGE XML and the searchable PDF write where the text sits, page by page: the
//! regions of the page's parts put back on the whole page, whose each box is where the researcher
//! had a hand in it, and the researcher's own regions (#84).
//!
//! All of it is decided before an exporter sees it (`kalamu_engine`'s export document, and
//! [`kalamu_core::export::ResearcherGeometry`]): the formats write the boxes they are given and
//! say whose they are, each in its own way.
//!
//! A region the researcher drew with text over words the model already read takes their place
//! ([`cover`]): a word whose centre lies within it is left out, so the page's text is read once,
//! in the researcher's words, and a PDF's text layer does not set two texts over each other. The
//! job keeps the model's words.

use std::collections::BTreeMap;

use kalamu_core::export::BoxKind;
use kalamu_core::{ExportDocument, PieceRef, TextLine, TextRegion, TextWord, Timestamp};

/// Whose a box is, where the researcher had a hand in it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Mark {
    /// The researcher's region, as `provenance.json` lists it.
    pub id: String,
    pub kind: BoxKind,
}

impl Mark {
    /// The mark in words, for a format that says it in a note: a box the researcher placed is
    /// theirs, the model's box widened for one of theirs is still the model's.
    pub(crate) fn note(&self) -> String {
        let id = &self.id;
        match self.kind {
            BoxKind::Researcher => format!("position set by the researcher (region {id})"),
            BoxKind::ResearcherWidened => format!(
                "position set by the researcher (region {id}), widened to hold one they set \
                 within it"
            ),
            BoxKind::ModelWidened => format!(
                "the model's position, widened to hold one set by the researcher (region {id})"
            ),
        }
    }
}

/// The marks of one block of the model's, and of its lines and words.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct BlockMarks {
    pub block: Option<Mark>,
    /// By line, from 0.
    pub lines: BTreeMap<usize, Mark>,
    /// By line and word, from 0.
    pub words: BTreeMap<(usize, usize), Mark>,
    /// A block placed whole whose estimated lines were written into it, so the researcher's box
    /// for one of them is kept: its lines are estimated all the same.
    pub estimated: bool,
}

/// A region the researcher placed that adjusts nothing of the model's, on the whole page.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Drawn {
    pub id: String,
    pub region: TextRegion,
}

/// One page's regions, on the whole page, in reading order.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PageGeometry {
    /// The model's regions, with the researcher's boxes.
    pub regions: Vec<TextRegion>,
    /// One for each of `regions`.
    pub marks: Vec<BlockMarks>,
    /// After the model's, in the order made; with or without text.
    pub drawn: Vec<Drawn>,
    /// When the researcher last saved a box on the page.
    pub changed: Option<Timestamp>,
}

impl PageGeometry {
    /// What a format that writes text sets on the page: the model's regions, then the
    /// researcher's own that hold text, as blocks placed whole.
    /// A line of the model's that lost words beneath one of the researcher's regions is set in
    /// parts, each over its own words, so that none is stretched over the region's text.
    pub(crate) fn texts(&self) -> Vec<TextRegion> {
        let drawn: Vec<&TextRegion> = self
            .drawn
            .iter()
            .filter(|d| !d.region.text.trim().is_empty())
            .map(|d| &d.region)
            .collect();
        let mut texts: Vec<TextRegion> = self
            .regions
            .iter()
            .map(|region| {
                let mut region = region.clone();
                region.lines = std::mem::take(&mut region.lines)
                    .into_iter()
                    .flat_map(|line| split_around(line, &drawn))
                    .collect();
                region
            })
            .collect();
        texts.extend(drawn.into_iter().cloned());
        texts
    }
}

/// Each page's geometry, by page number: a page split into halves put back together, its left
/// half's regions first. A page appears when a part of it has regions, or the researcher placed
/// a region of their own on it.
pub(crate) fn by_page(doc: &ExportDocument) -> BTreeMap<u32, PageGeometry> {
    let mut pages: BTreeMap<u32, PageGeometry> = BTreeMap::new();
    for part in &doc.parts {
        let PieceRef::Page { number, half } = part.piece else {
            continue;
        };
        let researcher = &part.researcher;
        if part.regions.is_empty() && researcher.drawn.is_empty() {
            continue;
        }
        // A page prepared before it was read (#53) is put back on the photograph through its
        // preparation, as the job kept it.
        let prepared = doc.layout_source().preparation(number);
        let page = pages.entry(number).or_default();
        let base = page.regions.len();
        page.regions.extend(
            part.regions
                .iter()
                .map(|r| r.onto_photograph(half, prepared)),
        );
        page.marks
            .resize_with(page.regions.len(), BlockMarks::default);
        for &b in &researcher.estimated {
            if let Some(marks) = page.marks.get_mut(base + b) {
                marks.estimated = true;
            }
        }
        for adjusted in &researcher.adjusted {
            let at = adjusted.at;
            let Some(marks) = page.marks.get_mut(base + at.block) else {
                continue;
            };
            let mark = Mark {
                id: adjusted.id.clone(),
                kind: adjusted.kind,
            };
            match (at.line, at.word) {
                (None, _) => marks.block = Some(mark),
                (Some(l), None) => {
                    marks.lines.insert(l, mark);
                }
                (Some(l), Some(w)) => {
                    marks.words.insert((l, w), mark);
                }
            }
            page.changed = page.changed.max(Some(adjusted.updated_at));
        }
        for drawn in &researcher.drawn {
            page.drawn.push(Drawn {
                id: drawn.id.clone(),
                region: drawn.region.onto_photograph(drawn.half, prepared),
            });
            page.changed = page.changed.max(Some(drawn.updated_at));
        }
    }
    for page in pages.values_mut() {
        cover(page);
    }
    pages
}

/// `line` cut into runs of its words wherever one of `covers` lies between two of them, across
/// the line's height; each run's box spans its own words. A line no cover falls within is
/// itself. In a line that reads from the right, the next word is on the left of the one before.
fn split_around(line: TextLine, covers: &[&TextRegion]) -> Vec<TextLine> {
    let between = |one: &TextWord, next: &TextWord| {
        let (first, second) = if one.x <= next.x {
            (one, next)
        } else {
            (next, one)
        };
        let (left, right) = (first.x + first.width, second.x);
        covers.iter().any(|c| {
            let across = c.y < line.y + line.height && c.y + c.height > line.y;
            let centre = c.x + c.width / 2.0;
            across && centre > left && centre < right
        })
    };
    let mut runs: Vec<Vec<TextWord>> = Vec::new();
    for word in &line.words {
        let cut = runs
            .last()
            .and_then(|run| run.last())
            .is_some_and(|prev| between(prev, word));
        match runs.last_mut() {
            Some(run) if !cut => run.push(word.clone()),
            _ => runs.push(vec![word.clone()]),
        }
    }
    if runs.len() < 2 {
        return vec![line];
    }
    runs.into_iter()
        .map(|words| {
            let left = words.iter().map(|w| w.x).fold(f32::MAX, f32::min);
            let right = words.iter().map(|w| w.x + w.width).fold(f32::MIN, f32::max);
            TextLine {
                x: left,
                y: line.y,
                width: right - left,
                height: line.height,
                words,
            }
        })
        .collect()
}

/// Leaves out of `page` the model's words whose centre lies within a region of the researcher's
/// own that holds text: a line left without words goes, and a block left without lines; a block
/// the model placed whole, which has no words of its own, goes when its centre lies within one.
/// What is kept keeps its marks, and a block that lost words reads as the words it kept.
fn cover(page: &mut PageGeometry) {
    let covers: Vec<&TextRegion> = page
        .drawn
        .iter()
        .filter(|d| !d.region.text.trim().is_empty())
        .map(|d| &d.region)
        .collect();
    if covers.is_empty() {
        return;
    }
    let covered = |x: f32, y: f32, width: f32, height: f32| {
        let (cx, cy) = (x + width / 2.0, y + height / 2.0);
        covers
            .iter()
            .any(|c| cx >= c.x && cx <= c.x + c.width && cy >= c.y && cy <= c.y + c.height)
    };
    let regions = std::mem::take(&mut page.regions);
    let marks = std::mem::take(&mut page.marks);
    for (mut region, mut mark) in regions.into_iter().zip(marks) {
        if region.lines.is_empty() {
            if !covered(region.x, region.y, region.width, region.height) {
                page.regions.push(region);
                page.marks.push(mark);
            }
            continue;
        }
        let (mut lines_kept, mut line_marks, mut word_marks) =
            (Vec::new(), BTreeMap::new(), BTreeMap::new());
        let mut lost = false;
        for (l, mut line) in std::mem::take(&mut region.lines).into_iter().enumerate() {
            let mut words = Vec::new();
            let mut line_lost = false;
            for (w, word) in std::mem::take(&mut line.words).into_iter().enumerate() {
                if covered(word.x, word.y, word.width, word.height) {
                    line_lost = true;
                    continue;
                }
                if let Some(m) = mark.words.remove(&(l, w)) {
                    word_marks.insert((lines_kept.len(), words.len()), m);
                }
                words.push(word);
            }
            lost |= line_lost;
            if line_lost && words.is_empty() {
                continue;
            }
            if let Some(m) = mark.lines.remove(&l) {
                line_marks.insert(lines_kept.len(), m);
            }
            line.words = words;
            lines_kept.push(line);
        }
        if lines_kept.is_empty() {
            continue;
        }
        if lost {
            region.text = lines_kept
                .iter()
                .map(TextLine::text)
                .collect::<Vec<_>>()
                .join(
                    "
",
                );
        }
        region.lines = lines_kept;
        mark.lines = line_marks;
        mark.words = word_marks;
        page.regions.push(region);
        page.marks.push(mark);
    }
}

/// The id a format gives a region of the researcher's own: theirs, which may start with a
/// digit, after `researcher_`, so it is a valid XML id; anything an XML name may not hold
/// becomes `_`.
pub(crate) fn researcher_id(id: &str) -> String {
    let safe: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("researcher_{safe}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_researcher_s_id_is_a_valid_xml_id() {
        assert_eq!(
            researcher_id("6f1c2a3b-0000-4000-8000-000000000001"),
            "researcher_6f1c2a3b-0000-4000-8000-000000000001"
        );
        assert_eq!(researcher_id("a b:c"), "researcher_a_b_c");
    }
}
