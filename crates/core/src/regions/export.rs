//! The researcher's boxes laid on a page's regions for ALTO, PAGE XML and the searchable PDF
//! (#84): the exports read the corrected view, as the review shows it.
//!
//! A box adjusting a region of the model's belongs to one reading of the page (its cache key)
//! and one region id in it, the review's (`r2`, `r2_l3`, `r2_l3_w1`). Which of the researcher's
//! regions a set-up's export considers at all is the engine's rule, the one `provenance.json`
//! follows; here, each box whose reading is the piece's and whose region the reading holds takes
//! that region's place, and every other region of theirs is one of their own.
//!
//! # What lies within a box
//!
//! A box the researcher gives a block or a line takes what lies within it along: its lines and
//! words keep their places relative to it, moved by as much as the box moved and scaled as it was
//! resized, from the model's box together with all it held, so that each stays inside. A
//! format writes the block where the researcher put it, its words with it, and the job keeps
//! the model's own places. A box given within a box goes after it: a block's first, then a
//! line's, then a word's, each where the researcher put it.
//!
//! A format nests them, a line within its block, a word within its line. Where the researcher put
//! a line or a word outside the box that holds it, that box is widened just enough to hold it
//! ([`contain`]), and said to be ([`BoxKind`]): the researcher's box widened for another of
//! theirs, or the model's widened for one of theirs. A block the model placed whole has no lines
//! of its own: a format estimates them within whatever box the block has, so they follow the
//! researcher's.
//!
//! The lines the review estimates within such a block can be given a box too. Only then are they
//! written into the block, estimated with the page's proportions exactly as the review estimated
//! them, so its ids name the same lines; the block is listed as estimated
//! ([`ResearcherGeometry::estimated`]), its other lines as approximate as before. A line of
//! those given a box takes its estimated words along into it, as any line does.

use std::collections::BTreeSet;

use super::{DrawnRegion, block_id, line_id, word_id};
use crate::TextRegion;
use crate::export::{AdjustedBox, BoxKind, RegionPath, ResearcherGeometry, ResearcherRegion};

/// The model's regions of one piece with the researcher's boxes laid on them.
#[derive(Debug, Clone, PartialEq)]
pub struct LaidForExport {
    pub regions: Vec<TextRegion>,
    /// Each box given to a block, line or word of `regions`, by its place there, with the region
    /// of the researcher's it comes from; one per place, the last made.
    pub boxes: Vec<(RegionPath, DrawnRegion)>,
    /// Blocks placed whole whose estimated lines were written into them.
    pub estimated: Vec<usize>,
    /// The researcher's regions that adjust nothing in `regions`, in the order made.
    pub own: Vec<DrawnRegion>,
}

/// The place of a region's id in its result (`r2_l3` is block 1, line 2, from 0), the inverse of
/// [`block_id`], [`line_id`] and [`word_id`]; none for an id they do not make.
pub fn path_of(id: &str) -> Option<RegionPath> {
    let mut parts = id.strip_prefix('r')?.split('_');
    let number = |part: &str, prefix: char| -> Option<usize> {
        part.strip_prefix(prefix)?
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
    };
    let block = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
    let line = match parts.next() {
        Some(part) => Some(number(part, 'l')?),
        None => None,
    };
    let word = match parts.next() {
        Some(part) => Some(number(part, 'w')?),
        None => None,
    };
    if parts.next().is_some() {
        return None;
    }
    let path = RegionPath { block, line, word };
    // Only the ids the review makes: no leading zeros, nothing more.
    let again = match (path.line, path.word) {
        (None, None) => block_id(block + 1),
        (Some(l), None) => line_id(block + 1, l + 1),
        (Some(l), Some(w)) => word_id(block + 1, l + 1, w + 1),
        (None, Some(_)) => return None,
    };
    (again == id).then_some(path)
}

/// The model's regions `model` of a piece read as `result`, with the boxes among `drawn` (the
/// researcher's regions on the piece, in the order made) that adjust one of them laid on them;
/// the rest are their own. `page_aspect`, the piece's height over its width as the review shows
/// it, estimates the lines of a block placed whole when one of them was given a box; without it
/// such a box adjusts nothing here, as the review could not have shown that line.
pub fn lay_for_export(
    model: &[TextRegion],
    result: Option<&str>,
    drawn: &[DrawnRegion],
    page_aspect: Option<f32>,
) -> LaidForExport {
    let target = |r: &DrawnRegion| -> Option<RegionPath> {
        let adjusts = r.adjusts.as_ref()?;
        (Some(adjusts.result.as_str()) == result)
            .then(|| path_of(&adjusts.region))
            .flatten()
    };
    let mut regions = model.to_vec();
    // The estimated lines of a block placed whole, written in where one is given a box.
    let mut estimated = Vec::new();
    if let Some(aspect) = page_aspect {
        for path in drawn.iter().filter_map(target) {
            let Some(region) = model.get(path.block) else {
                continue;
            };
            if !region.lines.is_empty() || estimated.contains(&path.block) {
                continue;
            }
            let lines = region.estimated_lines(aspect);
            if holds(&lines, path) {
                regions[path.block].lines = lines;
                estimated.push(path.block);
            }
        }
    }
    estimated.sort_unstable();

    // Blocks first, then lines, then words: a box carries what lies within it along, and a box
    // given to something within it is then laid where the researcher put it.
    let depth = |r: &&DrawnRegion| match target(r) {
        Some(RegionPath { line: None, .. }) => 0,
        Some(RegionPath { word: None, .. }) => 1,
        _ => 2,
    };
    let mut order: Vec<&DrawnRegion> = drawn.iter().collect();
    order.sort_by_key(depth);
    let mut boxes: Vec<(RegionPath, DrawnRegion)> = Vec::new();
    let mut own: Vec<&DrawnRegion> = Vec::new();
    for r in order {
        match target(r).filter(|path| set_box(&mut regions, *path, r)) {
            Some(path) => {
                boxes.retain(|(p, _)| *p != path);
                boxes.push((path, r.clone()));
            }
            None => own.push(r),
        }
    }
    // In the order made.
    let made = |r: &&DrawnRegion| drawn.iter().position(|d| std::ptr::eq(d, *r));
    own.sort_by_key(made);
    let own = own.into_iter().cloned().collect();
    LaidForExport {
        regions,
        boxes,
        estimated,
        own,
    }
}

/// Whether `lines` hold the line or word `path` names.
fn holds(lines: &[crate::TextLine], path: RegionPath) -> bool {
    match (path.line, path.word) {
        (Some(l), None) => l < lines.len(),
        (Some(l), Some(w)) => lines.get(l).is_some_and(|line| w < line.words.len()),
        _ => false,
    }
}

/// Gives the block, line or word at `path` the box of `by`; false where there is none. A block
/// or line takes what lies within it along (see the module's notes).
fn set_box(regions: &mut [TextRegion], path: RegionPath, by: &DrawnRegion) -> bool {
    let Some(region) = regions.get_mut(path.block) else {
        return false;
    };
    let place = (by.x, by.y, by.width, by.height);
    let to = edges(by.x, by.y, by.width, by.height);
    match (path.line, path.word) {
        (None, None) => {
            let from = region
                .lines
                .iter()
                .flat_map(|l| {
                    std::iter::once(edges(l.x, l.y, l.width, l.height))
                        .chain(l.words.iter().map(|w| edges(w.x, w.y, w.width, w.height)))
                })
                .fold(
                    edges(region.x, region.y, region.width, region.height),
                    union,
                );
            for line in &mut region.lines {
                (line.x, line.y, line.width, line.height) =
                    carried(from, to, (line.x, line.y, line.width, line.height));
                for word in &mut line.words {
                    (word.x, word.y, word.width, word.height) =
                        carried(from, to, (word.x, word.y, word.width, word.height));
                }
            }
            (region.x, region.y, region.width, region.height) = place;
            true
        }
        (Some(l), None) => region.lines.get_mut(l).is_some_and(|line| {
            let from = line
                .words
                .iter()
                .map(|w| edges(w.x, w.y, w.width, w.height))
                .fold(edges(line.x, line.y, line.width, line.height), union);
            for word in &mut line.words {
                (word.x, word.y, word.width, word.height) =
                    carried(from, to, (word.x, word.y, word.width, word.height));
            }
            (line.x, line.y, line.width, line.height) = place;
            true
        }),
        (Some(l), Some(w)) => region
            .lines
            .get_mut(l)
            .and_then(|line| line.words.get_mut(w))
            .is_some_and(|word| {
                (word.x, word.y, word.width, word.height) = place;
                true
            }),
        (None, Some(_)) => false,
    }
}

/// The box `inner` (left, top, width, height) of something within `from`, carried along when
/// `from` became `to`: moved by as much, and scaled as it was resized. Along a side `from` has no
/// length, it is only moved.
fn carried(from: Edges, to: Edges, inner: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    let axis = |start: f32, length: f32, from: (f32, f32), to: (f32, f32)| {
        let (span, onto) = (from.1 - from.0, to.1 - to.0);
        if span > 0.0 {
            let scale = onto / span;
            (to.0 + (start - from.0) * scale, length * scale)
        } else {
            (to.0 + (start - from.0), length)
        }
    };
    let (x, width) = axis(inner.0, inner.2, (from.0, from.2), (to.0, to.2));
    let (y, height) = axis(inner.1, inner.3, (from.1, from.3), (to.1, to.3));
    (x, y, width, height)
}

/// A box as its left, top, right and bottom edges.
type Edges = (f32, f32, f32, f32);

fn edges(x: f32, y: f32, width: f32, height: f32) -> Edges {
    (x, y, x + width, y + height)
}

fn union(a: Edges, b: Edges) -> Edges {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}

/// Whether `outer` is `inner` widened: an edge moved by more than the arithmetic's hair.
fn grew(outer: Edges, inner: Edges) -> bool {
    const HAIR: f32 = 1e-6;
    inner.0 - outer.0 > HAIR
        || inner.1 - outer.1 > HAIR
        || outer.2 - inner.2 > HAIR
        || outer.3 - inner.3 > HAIR
}

/// Each block and line of `regions` that holds one of `boxes`, or is one, widened just enough to
/// hold its lines or words (see the module's notes); and the geometry the formats read, every
/// box said to be the researcher's or widened for one of theirs. `estimated` and `own` are
/// [`LaidForExport`]'s, `boxes` its boxes at their places in `regions` now.
pub fn contain(
    regions: &mut [TextRegion],
    boxes: &[(RegionPath, DrawnRegion)],
    estimated: Vec<usize>,
    own: &[DrawnRegion],
) -> ResearcherGeometry {
    let mut adjusted: Vec<AdjustedBox> = boxes
        .iter()
        .map(|(at, r)| AdjustedBox {
            at: *at,
            id: r.id.clone(),
            kind: BoxKind::Researcher,
            updated_at: r.updated_at,
        })
        .collect();
    let blocks: BTreeSet<usize> = boxes.iter().map(|(p, _)| p.block).collect();
    for b in blocks {
        let Some(region) = regions.get_mut(b) else {
            continue;
        };
        let within: Vec<&(RegionPath, DrawnRegion)> =
            boxes.iter().filter(|(p, _)| p.block == b).collect();
        let lines: BTreeSet<usize> = within.iter().filter_map(|(p, _)| p.line).collect();
        for l in lines {
            let Some(line) = region.lines.get_mut(l) else {
                continue;
            };
            let before = edges(line.x, line.y, line.width, line.height);
            let after = line
                .words
                .iter()
                .map(|w| edges(w.x, w.y, w.width, w.height))
                .fold(before, union);
            if grew(after, before) {
                (line.x, line.y) = (after.0, after.1);
                (line.width, line.height) = (after.2 - after.0, after.3 - after.1);
                let at = RegionPath {
                    block: b,
                    line: Some(l),
                    word: None,
                };
                widen(&mut adjusted, at, &within, before);
            }
        }
        let before = edges(region.x, region.y, region.width, region.height);
        let after = region
            .lines
            .iter()
            .map(|l| edges(l.x, l.y, l.width, l.height))
            .fold(before, union);
        if grew(after, before) {
            (region.x, region.y) = (after.0, after.1);
            (region.width, region.height) = (after.2 - after.0, after.3 - after.1);
            let at = RegionPath {
                block: b,
                line: None,
                word: None,
            };
            widen(&mut adjusted, at, &within, before);
        }
    }
    adjusted.sort_by_key(|a| a.at);
    ResearcherGeometry {
        adjusted,
        estimated,
        drawn: own
            .iter()
            .map(|r| ResearcherRegion {
                id: r.id.clone(),
                half: r.half,
                region: TextRegion::block(r.x, r.y, r.width, r.height, r.text.clone()),
                updated_at: r.updated_at,
            })
            .collect(),
    }
}

/// Says the box at `at`, `before` it was widened, was: the researcher's own, now widened; or
/// the model's, widened for the first box of theirs within it (of `within`) that it did not hold,
/// else the first within it.
fn widen(
    adjusted: &mut Vec<AdjustedBox>,
    at: RegionPath,
    within: &[&(RegionPath, DrawnRegion)],
    before: Edges,
) {
    if let Some(own) = adjusted.iter_mut().find(|a| a.at == at) {
        own.kind = BoxKind::ResearcherWidened;
        return;
    }
    let inside: Vec<&DrawnRegion> = within
        .iter()
        .filter(|(p, _)| match at.line {
            None => p.line.is_some(),
            Some(l) => p.line == Some(l) && p.word.is_some(),
        })
        .map(|(_, r)| r)
        .collect();
    let outside = inside
        .iter()
        .find(|r| grew(union(before, edges(r.x, r.y, r.width, r.height)), before));
    if let Some(r) = outside.or(inside.first()) {
        adjusted.push(AdjustedBox {
            at,
            id: r.id.clone(),
            kind: BoxKind::ModelWidened,
            updated_at: r.updated_at,
        });
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;
