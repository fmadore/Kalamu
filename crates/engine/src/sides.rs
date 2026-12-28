//! Pages that lie on their side (#607): which pages of the files given are looked at, what was
//! seen of each, kept by the page's content while Kalamu is open, and the warning the pages give
//! as they stand now, once the researcher has turned them. Nothing here is sent anywhere.

use std::collections::HashMap;

use kalamu_core::{
    InputKind, InputWarning, PageSample, SourceFile, SourceId, StopSignal, WarningKind,
};
use kalamu_media::{Lines, check_lines};

use crate::prepared::seen_on;
use crate::{Engine, EngineError};

/// The most pages looked at of the files given at once: every page of a dossier or of a thick
/// volume, and a few spread through each of a hundred volumes. A page takes a tenth to a quarter
/// of a second to draw and look at, so that even a slow computer is done in about a minute.
const MOST_PAGES: u32 = 600;

impl Engine {
    /// Looks for pages lying on their side among the PDFs and the images of `sources`, already
    /// inspected: all their pages, or some spread through each when they are many
    /// ([`MOST_PAGES`]). A page looked at before is not looked at again, and one the researcher
    /// turned is told as it stands now. Local only; stops when `stop` is raised.
    pub fn check_sides(
        &self,
        sources: &[SourceFile],
        stop: &StopSignal,
    ) -> Result<Vec<InputWarning>, EngineError> {
        let paged: Vec<(&SourceFile, Vec<Page>)> = sources
            .iter()
            .filter(|source| source.derived_from.is_none())
            .map(|source| (source, pages(source)))
            .filter(|(_, pages)| !pages.is_empty())
            .collect();
        let counts: Vec<u32> = paged.iter().map(|(_, pages)| pages.len() as u32).collect();
        let wanted: Vec<(SourceFile, Vec<&Page>)> = paged
            .iter()
            .zip(spread(&counts, MOST_PAGES))
            .map(|((source, pages), numbers)| {
                let new = numbers
                    .into_iter()
                    .filter_map(|number| pages.get(number as usize - 1))
                    .filter(|page| self.facts.lines(&page.file).is_none())
                    .collect::<Vec<_>>();
                (source, new)
            })
            .filter(|(_, new)| !new.is_empty())
            .map(|(source, new)| (self.as_photographed(source), new))
            .collect();
        let asked: Vec<(SourceFile, Vec<u32>)> = wanted
            .iter()
            .map(|(source, new)| (source.clone(), new.iter().map(|page| page.number).collect()))
            .collect();
        let seen = check_lines(&asked, stop)?;
        self.facts.keep_lines(
            wanted
                .iter()
                .zip(seen)
                .flat_map(|((_, new), seen)| new.iter().zip(seen))
                .map(|(page, lines)| (page.file.clone(), lines)),
        );
        self.on_their_side(paged.into_iter().map(|(source, _)| source))
    }

    /// The warnings of the photographs among `sources` that lie on their side, `seen` while they
    /// were checked against each other.
    pub(crate) fn photographs_on_their_side(
        &self,
        sources: &[SourceFile],
        seen: &[(SourceId, Lines)],
    ) -> Result<Vec<InputWarning>, EngineError> {
        let seen: HashMap<SourceId, Lines> = seen.iter().copied().collect();
        self.facts.keep_lines(
            sources
                .iter()
                .filter_map(|source| Some(((source.sha256.clone(), 1), *seen.get(&source.id)?))),
        );
        self.on_their_side(sources.iter())
    }

    fn on_their_side<'a>(
        &self,
        sources: impl Iterator<Item = &'a SourceFile>,
    ) -> Result<Vec<InputWarning>, EngineError> {
        let mut warnings = Vec::new();
        for source in sources {
            // What the researcher did to a page since it was looked at counts.
            let mut now = source.clone();
            self.attach_preparations(&mut now)?;
            warnings.extend(self.sideways(&now));
        }
        Ok(warnings)
    }

    /// The pages of `source`, its preparations attached, that lie on their side as they are read
    /// now, among those looked at; `None` when none does.
    pub(crate) fn sideways(&self, source: &SourceFile) -> Option<InputWarning> {
        let photographed = self.as_photographed(source);
        let all = pages(source);
        let seen: Vec<(u32, Lines)> = all
            .iter()
            .filter_map(|page| Some((page.number, self.facts.lines(&page.file)?)))
            .collect();
        let on_their_side: Vec<u32> = seen
            .iter()
            .filter(|(number, lines)| {
                let turns = seen_on(&photographed, source, *number).map_or(0, |p| p.turns);
                lines.turned(turns) == Lines::Down
            })
            .map(|(number, _)| *number)
            .collect();
        (!on_their_side.is_empty()).then(|| InputWarning {
            source_id: source.id,
            kind: WarningKind::Sideways {
                pages: on_their_side,
                looked_at: (seen.len() < all.len()).then_some(seen.len() as u32),
            },
        })
    }
}

/// A page of a source: its number, and which page of which file it is.
struct Page {
    number: u32,
    file: (String, u32),
}

/// The pages of a source that are drawn or are images; none for another.
fn pages(source: &SourceFile) -> Vec<Page> {
    match source.kind {
        InputKind::Pdf => (1..=source.page_count.unwrap_or(0))
            .map(|number| Page {
                number,
                file: (source.sha256.clone(), number),
            })
            .collect(),
        _ => source
            .page_identities()
            .into_iter()
            .map(|(number, sha256, frame)| Page {
                number,
                file: (sha256, frame),
            })
            .collect(),
    }
}

/// The pages looked at of files of so many pages each: every page while they are at most `most`
/// together, otherwise as many of each, spread through it, and of more files than that, one page
/// of `most` files spread through the list.
pub(crate) fn spread(counts: &[u32], most: u32) -> Vec<Vec<u32>> {
    let together =
        |each: u32| -> u64 { counts.iter().map(|&count| u64::from(count.min(each))).sum() };
    if let Some(each) = (1..=most)
        .rev()
        .find(|&each| together(each) <= u64::from(most))
    {
        return counts
            .iter()
            .map(|&count| PageSample::Spread(each).pages(count))
            .collect();
    }
    let (files, most) = (counts.len() as u64, u64::from(most));
    (0..)
        .zip(counts)
        .map(|(n, &count)| {
            let looked_at = (n + 1) * most / files > n * most / files;
            PageSample::Spread(u32::from(looked_at)).pages(count)
        })
        .collect()
}
