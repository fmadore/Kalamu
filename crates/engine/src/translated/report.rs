//! Where a job's translations are worth reading against their originals, as a report: every page
//! translated, what was told of it with both passages, and what the researcher found right.
//! Nothing in it says that a page without a line is well translated.

use std::collections::HashMap;

use kalamu_core::export::{CsvCells, Table};
use kalamu_core::translated::CHECKS;
use kalamu_core::{
    JobId, JobReading, PieceRef, SetupId, SourceFile, SourceId, StopSignal, StoredResult, TextSpan,
    Timestamp, TranslationDoubt, TranslationDoubtAbout,
};
use serde::Serialize;
use ts_rs::TS;

use super::Page;
use crate::{Engine, EngineError};

/// A job's translations looked at beside their originals.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TranslationReport {
    /// What the file is, and the version of its layout.
    pub format: &'static str,
    pub version: u32,
    pub app_version: String,
    /// Raised when the same translations may be told to hold something else to look at.
    pub checks: u32,
    pub made_at: Timestamp,
    pub job_id: JobId,
    pub job: String,
    pub counts: TranslationCounts,
    /// Every page translated, in the order of the job's documents, then of their pages and
    /// set-ups.
    pub pages: Vec<LookedPage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, TS)]
#[ts(export)]
pub struct TranslationCounts {
    /// Pages translated, and those of them that could not be looked at.
    pub pages: u32,
    pub not_compared: u32,
    pub reviewed: u32,
    /// Pages with something still to look at, and how many things on them: none on a page the
    /// researcher marked reviewed.
    pub pages_to_look_at: u32,
    pub to_look_at: u32,
    /// Things the researcher found right, one by one.
    pub found_right: u32,
}

/// How a job's translations stand beside their originals, for its page.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct TranslationChecks {
    pub counts: TranslationCounts,
    /// The first page with something still to look at.
    pub next: Option<PageToLookAt>,
}

/// A page to open the review on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PageToLookAt {
    pub setup_id: SetupId,
    pub source_id: SourceId,
    pub index: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LookedPage {
    pub source_id: SourceId,
    pub file: String,
    pub setup_id: SetupId,
    pub setup: String,
    pub model: String,
    pub index: u32,
    pub piece: PieceRef,
    /// The researcher changed its text; marked it reviewed.
    pub corrected: bool,
    pub reviewed: bool,
    /// Whether it was looked at: not when its original cannot be read any more, or has changed
    /// since it was translated.
    pub compared: bool,
    pub doubts: Vec<LookedDoubt>,
}

/// One thing to look at, or that was.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LookedDoubt {
    pub about: TranslationDoubtAbout,
    /// What it is known by ([`TranslationDoubt::key`]).
    pub key: String,
    /// The passage of the original, and the one that stands for it, empty where none does.
    pub original: String,
    pub translation: String,
    /// When the researcher found it right.
    pub found_right_at: Option<Timestamp>,
}

impl Engine {
    /// The report on a translation job, or on one of its set-ups or documents alone; none for a
    /// job that translates nothing. No model is asked; the originals are read again where they
    /// were not already.
    pub fn translation_report(
        &self,
        job_id: JobId,
        setup: Option<SetupId>,
        source: Option<SourceId>,
    ) -> Result<Option<TranslationReport>, EngineError> {
        let job = self.store.job(job_id)?;
        let Some(looked) = self.looked(&job)? else {
            return Ok(None);
        };
        let reading = JobReading::read(self.store.as_ref(), job_id)?;
        let sources = job.sources.iter();
        let sources: Vec<&SourceFile> = sources
            .filter(|s| source.is_none_or(|id| s.id == id))
            .collect();
        let of_source = |source: &&SourceFile| {
            let mut results: HashMap<String, StoredResult> = HashMap::new();
            for of in job
                .setups
                .iter()
                .filter(|s| setup.is_none_or(|id| s.id == id))
            {
                for piece in reading.of(of.id, source.id) {
                    if let Some(result) = self.store.finished_result(piece)? {
                        results.insert(result.cache_key.clone(), result);
                    }
                }
            }
            let before = self.text_before(&job, Some(source));
            let mut pages = looked.document(source, &before, &reading, &results)?;
            pages.retain(|page| setup.is_none_or(|id| page.state.setup_id == id));
            pages.sort_by_key(|page| page.state.index);
            before.read_all(pages.iter().map(|page| &page.state.piece));
            let compared = before.as_added();
            let pages = pages.into_iter().map(|page| {
                let of = job.setups.iter().find(|s| s.id == page.state.setup_id);
                let original = before.of(&page.state.piece).filter(|_| compared);
                let correction = reading.correction(page.state);
                LookedPage {
                    source_id: source.id,
                    file: source.file_name.clone(),
                    setup_id: page.state.setup_id,
                    setup: of.map(|s| s.label.clone()).unwrap_or_default(),
                    model: of.map(|s| s.model.clone()).unwrap_or_default(),
                    index: page.state.index,
                    piece: page.state.piece.clone(),
                    corrected: correction.is_some_and(|c| c.changes()),
                    reviewed: correction.is_some_and(|c| c.reviewed),
                    compared: original.is_some(),
                    doubts: original.map_or_else(Vec::new, |original| {
                        looked.reported(source.id, &page, &original)
                    }),
                }
            });
            Ok::<_, EngineError>(pages.collect::<Vec<_>>())
        };
        let stop = StopSignal::default();
        let workers = kalamu_media::workers();
        let mut pages = Vec::new();
        for of_source in kalamu_media::parallel(&sources, workers, &stop, of_source)? {
            pages.extend(of_source?);
        }
        Ok(Some(TranslationReport {
            format: "kalamu-translation-report",
            version: 1,
            app_version: self.config.app_version.clone(),
            checks: CHECKS,
            made_at: Timestamp::now(),
            job_id,
            job: job.name.clone(),
            counts: TranslationCounts::of(&pages),
            pages,
        }))
    }
}

impl TranslationReport {
    /// The same, for the job's page.
    pub fn checks(&self) -> TranslationChecks {
        let next = self.pages.iter().find(|page| page.to_look_at() > 0);
        TranslationChecks {
            counts: self.counts,
            next: next.map(|page| PageToLookAt {
                setup_id: page.setup_id,
                source_id: page.source_id,
                index: page.index,
            }),
        }
    }
}

impl LookedPage {
    /// How many things are still to look at on it.
    pub fn to_look_at(&self) -> usize {
        let left = self.doubts.iter().filter(|d| d.found_right_at.is_none());
        if self.reviewed { 0 } else { left.count() }
    }
}

impl super::Looked<'_> {
    /// What is told of a page, with its passages' words and when each was found right.
    fn reported(&self, source: SourceId, page: &Page<'_>, original: &str) -> Vec<LookedDoubt> {
        let (setup, index) = (page.state.setup_id, page.state.index);
        let [original, translation] = [original, &page.text].map(utf16);
        let reported = page.doubts.iter().map(|doubt: &TranslationDoubt| {
            let known = (setup, source, index, doubt.key.clone());
            LookedDoubt {
                about: doubt.about.clone(),
                key: doubt.key.clone(),
                original: words(&original, doubt.original),
                translation: words(&translation, doubt.translation),
                found_right_at: self.accepted.get(&known).copied(),
            }
        });
        reported.collect()
    }
}

fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}

fn words(text: &[u16], at: TextSpan) -> String {
    let words = text.get(at.start as usize..at.end as usize);
    String::from_utf16_lossy(words.unwrap_or_default())
}

impl TranslationCounts {
    fn of(pages: &[LookedPage]) -> Self {
        let mut counts = Self::default();
        for page in pages {
            let right = page.doubts.iter().filter(|d| d.found_right_at.is_some());
            let left = page.to_look_at() as u32;
            counts.pages += 1;
            counts.not_compared += u32::from(!page.compared);
            counts.reviewed += u32::from(page.reviewed);
            counts.pages_to_look_at += u32::from(left > 0);
            counts.to_look_at += left;
            counts.found_right += right.count() as u32;
        }
        counts
    }
}

const HEADINGS: [&str; 15] = [
    "file",
    "page",
    "set-up",
    "model",
    "to look at",
    "in the original",
    "in the translation",
    "passage of the original",
    "passage of the translation",
    "found right on",
    "page corrected",
    "page reviewed",
    "key",
    "Kalamu",
    "checks",
];

impl TranslationReport {
    /// The whole report, every page in it.
    pub fn json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// A line for each thing to look at or found right, and one for each page that could not be
    /// looked at; none for the others.
    pub fn table(&self) -> Table {
        let yes = |is: bool| if is { "yes" } else { "" }.to_string();
        let line = |page: &LookedPage, said: [String; 7]| {
            let [what, original, translation, from, to, found_right, key] = said;
            vec![
                page.file.clone(),
                page.piece.label(),
                page.setup.clone(),
                page.model.clone(),
                what,
                original,
                translation,
                from,
                to,
                found_right,
                yes(page.corrected),
                yes(page.reviewed),
                key,
                self.app_version.clone(),
                self.checks.to_string(),
            ]
        };
        let rows = self.pages.iter().flat_map(|page| {
            let not_compared = (!page.compared).then(|| {
                let mut said: [String; 7] = Default::default();
                said[0] = "not compared: its original cannot be read or has changed".into();
                line(page, said)
            });
            let doubts = page.doubts.iter().map(move |doubt| {
                let [what, original, translation] = doubt.about.said();
                let right = doubt.found_right_at.map(|at| at.utc_date());
                let said = [
                    what,
                    original,
                    translation,
                    doubt.original.clone(),
                    doubt.translation.clone(),
                    right.unwrap_or_default(),
                    doubt.key.clone(),
                ];
                line(page, said)
            });
            not_compared.into_iter().chain(doubts)
        });
        Table {
            headings: HEADINGS.map(String::from).to_vec(),
            rows: rows.collect(),
            cells: CsvCells::Guarded,
        }
    }
}
