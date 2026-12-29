//! What a job's sources give an estimate to price, as the job reads them: pages, those read as
//! pictures and those of small print, texts by their characters, recordings by their minutes.

use kalamu_core::{InputKind, PageSample, PagesRead, PreparedPage, SourceFile, Task, page_ranges};

use super::EstimateRequest;

/// Characters in a page of text to correct, for a text file without pages.
const TEXT_PAGE_CHARS: u64 = 2_500;
/// Of a document whose pages were not chosen, one page in so many is taken for its
/// bibliography's, and one at least.
const PAGES_TO_A_BIBLIOGRAPHY: u32 = 10;

/// What sources give an estimate to price, as the job reads them.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Read {
    /// Pages as New job counts them: a text's pages of [`TEXT_PAGE_CHARS`].
    pub(super) pages: u32,
    /// For an analysis or a quick decision, the pages read as pictures, and the characters of
    /// the texts read as text; for any other task, every page, a text's included.
    pub(super) picture_pages: u32,
    /// Of the pages read as pictures, those of small print as their text layer says
    /// ([`SourceFile::dense_pages`]).
    pub(super) dense_pages: u32,
    /// Of the pages read as pictures, those of image files, sent as pictures of their own.
    pub(super) image_pages: u32,
    /// Of the pages, those of a bibliography, should the set-up read one: those chosen, else a
    /// share of the document's.
    pub(super) bibliography_pages: u32,
    pub(super) text_chars: u64,
    pub(super) documents: u32,
    pub(super) audio_minutes: f64,
    pub(super) video_minutes: f64,
}

impl Read {
    /// `n` of a source's pages, read as pictures.
    fn pictures(&mut self, source: &SourceFile, n: u32) {
        self.picture_pages += n;
        self.dense_pages += source.dense_of(n);
        if source.kind == InputKind::Image {
            self.image_pages += n;
        }
    }
}

/// The pages the job reads of the request's first document when it does not read them all: a
/// sample, or those chosen.
pub(super) fn sampled(request: &EstimateRequest) -> Vec<u32> {
    let first = request.sources.first();
    let Some((source, count)) = first.and_then(|s| Some((s, s.page_count?))) else {
        return Vec::new();
    };
    let sample = match request.sample_pages {
        Some(n) if request.sample_spread => PageSample::Spread(n),
        Some(n) => PageSample::First(n),
        None => PageSample::All,
    };
    let read = PagesRead {
        chosen: source.chosen_pages.clone(),
        sample,
    };
    let pages = read.of(count);
    if pages.len() < count as usize {
        pages
    } else {
        Vec::new()
    }
}

/// The preparations of the pages a job reads of a source: of those chosen, when some were.
fn prepared(source: &SourceFile) -> Vec<&PreparedPage> {
    if source.chosen_pages.is_empty() {
        return source.prepared.iter().collect();
    }
    let chosen = |page: &u32| page_ranges::holds(&source.chosen_pages, *page);
    (1..=source.page_count.unwrap_or(1))
        .filter(chosen)
        .filter_map(|page| source.prepared_page(page))
        .collect()
}

/// How many pages a job reads of `source`, a text's counted by its length (`bytes`), a page
/// split in two twice.
fn pages_of(source: &SourceFile, bytes: impl Fn() -> u64) -> u32 {
    match source.kind {
        InputKind::Text => source.pages_to_read().unwrap_or_else(|| {
            let pages = (bytes() / TEXT_PAGE_CHARS).max(1);
            // Of a text without pages, passages are chosen, each of several.
            let of_a_passage = kalamu_media::PASSAGE_CHARS as u64 / TEXT_PAGE_CHARS + 1;
            let passages = source
                .chosen_pages
                .iter()
                .map(|r| u64::from(r.last - r.first) + 1);
            let chosen = passages.sum::<u64>().saturating_mul(of_a_passage);
            (if chosen > 0 { pages.min(chosen) } else { pages }) as u32
        }),
        // Spreads split: every page counted twice unless the researcher's preparation of it
        // keeps it whole (no fold). Otherwise each page whose preparation has a fold of its
        // own (#53) is two.
        _ if source.split_spreads => {
            let pages = source.pages_to_read().unwrap_or(1);
            let unsplit = prepared(source)
                .into_iter()
                .filter(|p| {
                    !p.by_file
                        && !p.preparation.is_as_photographed()
                        && p.preparation.fold.is_none()
                })
                .count() as u32;
            (pages * 2).saturating_sub(unsplit.min(pages))
        }
        _ => {
            let folded = prepared(source)
                .into_iter()
                .filter(|p| p.preparation.fold.is_some())
                .count() as u32;
            source.pages_to_read().unwrap_or(1) + folded
        }
    }
}

/// What `sources` give `task` to read, each capped at `sample_pages` when the job tries a few
/// pages first, and a text as long as `text_bytes` says ([`crate::facts::Facts::text_bytes`]).
pub(super) fn read_of<'s>(
    task: Task,
    sources: impl IntoIterator<Item = &'s SourceFile>,
    sample_pages: Option<u32>,
    text_bytes: impl Fn(&SourceFile) -> u64,
) -> Read {
    let mut read = Read::default();
    let minutes = |s: &SourceFile| s.duration_ms.unwrap_or(0) as f64 / 60_000.0;
    for s in sources {
        let n = pages_of(s, || text_bytes(s));
        let n = sample_pages.map_or(n, |cap| n.min(cap));
        read.pages += n;
        read.bibliography_pages += if s.chosen_pages.is_empty() {
            n.div_ceil(PAGES_TO_A_BIBLIOGRAPHY)
        } else {
            n
        };
        match (task, s.kind) {
            // A quick decision asks each text, video or YouTube link whole, each recording in
            // pieces (counted as audio minutes), and each PDF/image page in a call of its own.
            (Task::QuickDecision, InputKind::Pdf | InputKind::Image) => read.pictures(s, n),
            (Task::QuickDecision, kind) => {
                read.documents += 1;
                match kind {
                    InputKind::Text => read.text_chars += text_bytes(s),
                    InputKind::Audio => read.audio_minutes += minutes(s),
                    InputKind::Video => read.video_minutes += minutes(s),
                    _ => {}
                }
            }
            (Task::Analysis, InputKind::Text) => {
                let cap = sample_pages.map_or(u64::MAX, |cap| u64::from(cap) * TEXT_PAGE_CHARS);
                read.documents += 1;
                read.text_chars += text_bytes(s).min(cap);
            }
            _ => {
                read.documents += 1;
                read.pictures(s, n);
            }
        }
    }
    read
}

#[cfg(test)]
mod tests {
    use kalamu_core::{Preparation, PreparedPage, Task};

    use super::read_of;

    /// A page split at a fold of its own (#53) is priced as two pages.
    #[test]
    fn a_page_split_by_its_preparation_is_two_pages() {
        let mut photos = kalamu_core::SourceFile::image_document("Box", Vec::new());
        photos.page_count = Some(3);
        let pages = |s: &kalamu_core::SourceFile| {
            let one = std::slice::from_ref(s);
            read_of(Task::TextExtraction, one, None, |s| s.size_bytes).pages
        };
        assert_eq!(pages(&photos), 3);
        photos.prepared = vec![PreparedPage {
            sha256: "aa".into(),
            frame: 1,
            preparation: Preparation {
                fold: Some(4_500),
                ..Preparation::default()
            },
            by_file: false,
        }];
        assert_eq!(pages(&photos), 4);
        photos.split_spreads = true;
        assert_eq!(pages(&photos), 6);
        // A prepared page kept whole (no fold) counts as one page even when spreads are split.
        photos.prepared.push(PreparedPage {
            sha256: "bb".into(),
            frame: 1,
            preparation: Preparation {
                keep_whole: true,
                ..Preparation::default()
            },
            by_file: false,
        });
        assert_eq!(pages(&photos), 5);
    }
}
