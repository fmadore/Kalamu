//! The pages of a document a job reads when the researcher chose some (#664): those of its
//! bibliography, `24-31, 60`. A choice is its ranges in order, each apart from the next, and none
//! of them for every page; a job's sample ([`crate::PageSample`]) is then taken among them.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{JobSettings, PageSample, PagesError, PieceRef, SourceFile};

/// Pages one after another, numbered from 1, the last one included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PageRange {
    pub first: u32,
    pub last: u32,
}

/// `"3-5"`, `"3–5"`, `"p. 3"`, `"pp. 3-5"` → `(3, 5)`; a reversed range is unreadable.
pub fn range(text: &str) -> Option<PageRange> {
    let text = text
        .trim()
        .trim_start_matches(|c: char| c.is_alphabetic() || c == '.' || c.is_whitespace());
    let mut ends = text.split(['-', '–', '—']).map(str::trim);
    let first: u32 = ends.next()?.parse().ok()?;
    let last: u32 = match ends.next() {
        Some(end) => end.parse().ok()?,
        None => first,
    };
    (ends.next().is_none() && first >= 1 && first <= last).then_some(PageRange { first, last })
}

/// The pages typed as a list, `24-31, 60`, of a document of `count` pages when their number is
/// known: every page when nothing is typed, or when the list holds them all.
pub fn read(text: &str, count: Option<u32>) -> Result<Vec<PageRange>, PagesError> {
    let mut ranges = Vec::new();
    for item in text.split([',', ';']).map(str::trim) {
        if !item.is_empty() {
            ranges.push(range(item).ok_or_else(|| PagesError::Unreadable(item.to_string()))?);
        }
    }
    let ranges = tidied(ranges);
    check(&ranges, count)?;
    let all = count.is_some_and(|count| {
        ranges
            == [PageRange {
                first: 1,
                last: count,
            }]
    });
    Ok(if all { Vec::new() } else { ranges })
}

/// Refuses pages a document of `count` pages does not have.
pub fn check(ranges: &[PageRange], count: Option<u32>) -> Result<(), PagesError> {
    let beyond = |r: &&PageRange| count.is_some_and(|count| r.last > count);
    match ranges.iter().find(beyond) {
        Some(r) => {
            let first = r.first.max(count.unwrap_or(0).saturating_add(1));
            Err(PagesError::NoSuchPage(one(PageRange { first, ..*r })))
        }
        None => Ok(()),
    }
}

/// The ranges in order, those that touch or overlap made one.
fn tidied(mut ranges: Vec<PageRange>) -> Vec<PageRange> {
    ranges.sort_by_key(|r| (r.first, r.last));
    let mut out: Vec<PageRange> = Vec::with_capacity(ranges.len());
    for range in ranges {
        match out.last_mut() {
            Some(before) if range.first <= before.last.saturating_add(1) => {
                before.last = before.last.max(range.last);
            }
            _ => out.push(range),
        }
    }
    out
}

/// The ranges that hold these pages and no other.
pub fn of(pages: impl IntoIterator<Item = u32>) -> Vec<PageRange> {
    let one = |page| PageRange {
        first: page,
        last: page,
    };
    tidied(pages.into_iter().map(one).collect())
}

fn one(range: PageRange) -> String {
    if range.first == range.last {
        range.first.to_string()
    } else {
        format!("{}-{}", range.first, range.last)
    }
}

/// The pages as the researcher types them: `24-31, 60`; nothing for every page.
pub fn written(ranges: &[PageRange]) -> String {
    let ranges: Vec<String> = ranges.iter().map(|r| one(*r)).collect();
    ranges.join(", ")
}

/// Whether a page is among those chosen; every page is when none were.
pub fn holds(ranges: &[PageRange], page: u32) -> bool {
    ranges.is_empty() || ranges.iter().any(|r| (r.first..=r.last).contains(&page))
}

/// The pages of a document a job reads: its sample, among those the researcher chose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PagesRead {
    /// Every page when empty.
    pub chosen: Vec<PageRange>,
    pub sample: PageSample,
}

impl From<PageSample> for PagesRead {
    fn from(sample: PageSample) -> Self {
        Self {
            chosen: Vec::new(),
            sample,
        }
    }
}

impl PagesRead {
    /// Those of a document of `count` pages, in order.
    pub fn of(&self, count: u32) -> Vec<u32> {
        if self.chosen.is_empty() {
            return self.sample.pages(count);
        }
        let kept = (1..=count).filter(|page| holds(&self.chosen, *page));
        self.sampled(kept.collect())
    }

    /// Those of a document already cut into its pages, or a text into its passages, which are
    /// chosen by their numbers too.
    pub fn among(&self, pieces: Vec<PieceRef>) -> Vec<PieceRef> {
        let chosen = |piece: &PieceRef| match piece {
            PieceRef::Page { number, .. }
            | PieceRef::Passage { number }
            | PieceRef::Chapter { number, .. } => holds(&self.chosen, *number),
            _ => true,
        };
        self.sampled(pieces.into_iter().filter(chosen).collect())
    }

    fn sampled<T: Clone>(&self, kept: Vec<T>) -> Vec<T> {
        if !self.sample.cuts(kept.len() as u32) {
            return kept;
        }
        self.sample
            .pages(kept.len() as u32)
            .into_iter()
            .filter_map(|n| kept.get((n as usize).checked_sub(1)?).cloned())
            .collect()
    }
}

impl JobSettings {
    /// The pages the job reads of a source.
    pub fn pages_read(&self, source: &SourceFile) -> PagesRead {
        PagesRead {
            chosen: source.chosen_pages.clone(),
            sample: self.page_sample(),
        }
    }
}

impl SourceFile {
    /// How many of its pages the job reads, when their number is known: those chosen, or all.
    pub fn pages_to_read(&self) -> Option<u32> {
        let count = self.page_count?;
        if self.chosen_pages.is_empty() {
            return Some(count);
        }
        let within = |r: &PageRange| (r.last.min(count) + 1).saturating_sub(r.first);
        Some(self.chosen_pages.iter().map(within).sum())
    }

    /// Its choice of pages, in order, or why it cannot be read: pages it does not have.
    pub fn settle_chosen_pages(&mut self) -> Result<(), PagesError> {
        self.chosen_pages = read(&written(&self.chosen_pages), self.page_count)?;
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn pages(text: &str) -> Vec<PageRange> {
        read(text, Some(60)).unwrap()
    }

    #[test]
    fn a_list_of_pages_is_read_in_order_and_written_the_same() {
        assert_eq!(written(&pages("60, 24-31")), "24-31, 60");
        assert_eq!(written(&pages("pp. 24–31; p. 60")), "24-31, 60");
        // What touches or overlaps is one range.
        assert_eq!(written(&pages("24-28, 26-31, 32, 24")), "24-32");
        // Nothing typed, or every page typed, is every page.
        assert!(pages("  ").is_empty() && pages("1-60").is_empty());
        assert_eq!(written(&[]), "");
        assert_eq!(written(&of([7, 3, 4, 5, 9])), "3-5, 7, 9");
    }

    #[test]
    fn what_is_no_page_of_the_document_is_refused() {
        let refused = |text| read(text, Some(60)).unwrap_err();
        assert_eq!(refused("the end"), PagesError::Unreadable("the end".into()));
        assert_eq!(refused("31-24"), PagesError::Unreadable("31-24".into()));
        assert_eq!(refused("0-3"), PagesError::Unreadable("0-3".into()));
        assert_eq!(refused("58-64"), PagesError::NoSuchPage("61-64".into()));
        assert_eq!(refused("2, 61"), PagesError::NoSuchPage("61".into()));
        assert_eq!(
            refused("1-4294967295"),
            PagesError::NoSuchPage("61-4294967295".into())
        );
        // A document whose pages are not counted yet is taken at the researcher's word.
        assert_eq!(written(&read("58-64", None).unwrap()), "58-64");
    }

    #[test]
    fn a_sample_is_taken_among_the_pages_chosen() {
        let among = |sample| PagesRead {
            chosen: pages("24-31, 60"),
            sample,
        };
        let all = [24, 25, 26, 27, 28, 29, 30, 31, 60];
        assert_eq!(among(PageSample::All).of(60), all);
        assert_eq!(among(PageSample::First(3)).of(60), [24, 25, 26]);
        assert_eq!(among(PageSample::Spread(2)).of(60), [27, 31]);
        assert_eq!(PagesRead::from(PageSample::First(3)).of(60), [1, 2, 3]);
        // Pages the document lost since are not read.
        assert_eq!(among(PageSample::All).of(25), [24, 25]);
        // A text's pages by the numbers they are marked with, whatever its first; its passages
        // by theirs.
        let marked = (20..=26).map(PieceRef::page).collect();
        let read = among(PageSample::First(2)).among(marked);
        assert_eq!(read, [PieceRef::page(24), PieceRef::page(25)]);
        let passages = (1..=30).map(|number| PieceRef::Passage { number });
        assert_eq!(among(PageSample::All).among(passages.collect()).len(), 7);
    }

    #[test]
    fn a_source_says_how_many_of_its_pages_are_read() {
        let mut source = SourceFile::image_document("book", Vec::new());
        assert_eq!(source.pages_to_read(), source.page_count);
        source.page_count = Some(60);
        source.chosen_pages = pages("24-31, 60");
        assert_eq!(source.pages_to_read(), Some(9));
        source.chosen_pages = vec![
            PageRange {
                first: 60,
                last: 60,
            },
            PageRange {
                first: 24,
                last: 31,
            },
        ];
        source.settle_chosen_pages().unwrap();
        assert_eq!(written(&source.chosen_pages), "24-31, 60");
        source.page_count = Some(30);
        assert_eq!(source.pages_to_read(), Some(7));
        assert!(source.settle_chosen_pages().is_err());
    }
}
