//! Page-by-page correction of a frozen OCR extraction (and optional *with the page* image
//! input on PDFs and frozen extractions, #262).
//!
//! Mirrors [`crate::aligned`] for timed-transcript translations:
//! - When a correction reads a frozen extraction whose parts are pages (`DerivedFrom::placed`
//!   or `DerivedFrom::has_pages`), the source is planned page by page from `Snapshot::parts` so
//!   each corrected page corresponds 1-to-1 to its frozen text positions and its original scan
//!   page.
//! - When the set-up uses the *OCR correction keeping the layout* preset
//!   (`text_correction.keep_layout`), each page is sent as numbered lines and checked via
//!   [`AnswerCheck`] so every line comes back once in order.
//! - When `SetupOptions::with_page` is enabled, the page's rendered image is sent as the
//!   request's input and the OCR text (plain or numbered) goes in `user_prompt`.

use std::sync::Arc;

use kalamu_core::snapshot::SnapshotPageRegions;
use kalamu_core::{
    AnalysisSchema, FieldAnswer, FieldValue, InputKind, Job, PageSample, PieceRef, PreparedInput,
    ProcessOutput, RequestSetting, Setup, SourceFile, Task, TextRegion,
};

use crate::Engine;
use crate::check::AnswerCheck;
use crate::failure::Failure;

pub(crate) mod lines;

/// Whether `setup` uses the line-for-line layout-preserving correction preset.
pub(crate) fn is_keep_layout(setup: &Setup) -> bool {
    setup.prompt.preset_id.as_deref() == Some(kalamu_core::KEEP_LAYOUT_PRESET)
}

/// Whether `source` has original page images available for *with the page* correction.
pub(crate) fn source_has_pages(source: &SourceFile) -> bool {
    source.kind == InputKind::Pdf
        || source
            .derived_from
            .as_ref()
            .is_some_and(|d| d.has_pages || d.placed)
}

/// One frozen page of an extraction, with its exact text and optional frozen text positions.
pub(crate) struct PlacedPage {
    pub(crate) piece: PieceRef,
    pub(crate) text: String,
    pub(crate) regions: Vec<TextRegion>,
}

/// Every page of a frozen extraction read by a `TextCorrection` job.
pub(crate) struct PlacedPages {
    pages: Vec<PlacedPage>,
    pub(crate) original_source: Option<SourceFile>,
    fix: String,
}

impl PlacedPages {
    /// The pieces to plan for this source, respecting `sample` (first or spread).
    pub(crate) fn pieces(&self, sample: PageSample) -> Vec<PieceRef> {
        let total = self.pages.len() as u32;
        if total == 0 {
            return Vec::new();
        }
        if sample.cuts(total) {
            sample
                .pages(total)
                .into_iter()
                .filter_map(|n| self.pages.get((n - 1) as usize))
                .map(|p| p.piece.clone())
                .collect()
        } else {
            self.pages.iter().map(|p| p.piece.clone()).collect()
        }
    }

    /// Added to every piece's cache key so answers from page-by-page snapshot reading never
    /// collide with passage-chunked corrections or another extraction.
    pub(crate) fn fix(&self) -> &str {
        &self.fix
    }

    pub(crate) fn page(&self, piece: &PieceRef) -> Option<&PlacedPage> {
        self.pages.iter().find(|p| &p.piece == piece)
    }

    /// The frozen page's text as Review shows it beside the corrected text.
    pub(crate) fn source_text(&self, piece: &PieceRef) -> Option<String> {
        self.page(piece).map(|p| p.text.clone())
    }
}

/// A line-by-line layout-preserving correction call (`text_correction.keep_layout`).
pub(crate) struct NumberedPage {
    lines: Vec<String>,
    block_counts: Vec<usize>,
    with_page_request: Option<String>,
}

impl NumberedPage {
    /// Builds a text-only numbered-line call (input is the numbered lines text).
    pub(crate) fn text_only(
        piece: &PieceRef,
        stem: &str,
        regions: &[TextRegion],
        page_text: &str,
    ) -> Option<(PreparedInput, Self)> {
        let (lines, block_counts) = lines::page_lines(regions, page_text);
        if lines.is_empty() {
            return None;
        }
        let numbered = lines::units(&lines);
        let input = PreparedInput {
            piece: piece.clone(),
            mime: "text/plain".into(),
            bytes: numbered.into_bytes().into(),
            file_name: format!("{stem}-{}.txt", piece.descriptor().replace(':', "-")),
        };
        Some((
            input,
            Self {
                lines,
                block_counts,
                with_page_request: None,
            },
        ))
    }

    /// Builds a vision-assisted numbered-line call (input is the page image; numbered OCR lines
    /// and instructions go in `user_prompt`).
    pub(crate) fn with_page(regions: &[TextRegion], page_text: &str) -> Option<Self> {
        let (lines, block_counts) = lines::page_lines(regions, page_text);
        if lines.is_empty() {
            return None;
        }
        let numbered = lines::units(&lines);
        let request = format!(
            "{}\n\n{}",
            lines::tagged_ocr_text(&numbered),
            lines::REQUEST
        );
        Some(Self {
            lines,
            block_counts,
            with_page_request: Some(request),
        })
    }
}

impl AnswerCheck for NumberedPage {
    fn schema(&self) -> Option<AnalysisSchema> {
        Some(lines::schema())
    }

    fn request(&self) -> Option<&str> {
        match &self.with_page_request {
            Some(req) => Some(req.as_str()),
            None => Some(lines::REQUEST),
        }
    }

    fn settings(&self) -> Vec<RequestSetting> {
        let mut settings = vec![RequestSetting::new("keep_layout", true)];
        if self.with_page_request.is_some() {
            settings.push(RequestSetting::new("with_page", true));
        }
        settings
    }

    fn check(&self, mut output: ProcessOutput) -> Result<ProcessOutput, String> {
        match lines::read(&output.fields, self.lines.len()) {
            Ok(corrected) => {
                let text = lines::join_lines(&corrected, &self.block_counts);
                output.fields = vec![FieldAnswer {
                    key: kalamu_core::correction::TEXT.into(),
                    value: FieldValue::Text(text.clone()),
                    reason: None,
                    inferred: None,
                    context: None,
                }];
                output.text = text;
                Ok(output)
            }
            Err(reason) => Err(format!(
                "the correction did not give back its lines: {reason}"
            )),
        }
    }
}

/// A vision-assisted correction call (`with_page = true`, standard correction preset):
/// the page image is `input`, and the OCR text goes in `user_prompt`.
pub(crate) struct WithPageCheck {
    request_text: String,
}

impl WithPageCheck {
    pub(crate) fn new(page_text: &str) -> Self {
        Self {
            request_text: lines::tagged_ocr_text(page_text),
        }
    }
}

impl AnswerCheck for WithPageCheck {
    fn request(&self) -> Option<&str> {
        Some(&self.request_text)
    }

    fn settings(&self) -> Vec<RequestSetting> {
        vec![RequestSetting::new("with_page", true)]
    }

    fn check(&self, output: ProcessOutput) -> Result<ProcessOutput, String> {
        Ok(output)
    }
}

/// Looks up the frozen page regions of `piece` inside a snapshot's list.
pub(crate) fn frozen_page_regions<'a>(
    pages: &'a [SnapshotPageRegions],
    piece: &PieceRef,
) -> Option<&'a SnapshotPageRegions> {
    pages.iter().find(|p| &p.piece == piece)
}

impl Engine {
    /// The frozen pages of an extraction when `job` is a `TextCorrection` over a snapshot with
    /// page regions or original pages; `None` for any other job or plain text source.
    pub(crate) fn placed_pages(
        &self,
        job: &Job,
        source: &SourceFile,
    ) -> Result<Option<Arc<PlacedPages>>, Failure> {
        if job.task != Task::TextCorrection {
            return Ok(None);
        }
        let Some(from) = source.derived_from.as_ref() else {
            return Ok(None);
        };
        if !from.placed && !from.has_pages {
            return Ok(None);
        }
        let snapshot = match self.store.snapshot(&from.snapshot_id) {
            Ok(s) => s,
            Err(_) => return Ok(None),
        };
        if !snapshot
            .parts
            .iter()
            .any(|p| matches!(p.piece, PieceRef::Page { .. }))
        {
            return Ok(None);
        }
        let text = match std::fs::read_to_string(&source.path) {
            Ok(t) => t,
            Err(e) => {
                return Err(Failure::media(
                    &kalamu_media::MediaError::Read {
                        path: source.path.clone(),
                        message: e.to_string(),
                    },
                    source,
                ));
            }
        };
        let mut pages = Vec::new();
        for part in &snapshot.parts {
            if !matches!(part.piece, PieceRef::Page { .. }) {
                continue;
            }
            let own = kalamu_core::snapshot::slice(&text, part.start, part.end)
                .unwrap_or_default()
                .to_string();
            let regions = frozen_page_regions(&snapshot.page_regions, &part.piece)
                .map(|r| r.regions.clone())
                .unwrap_or_default();
            pages.push(PlacedPage {
                piece: part.piece.clone(),
                text: own,
                regions,
            });
        }
        if pages.is_empty() {
            return Ok(None);
        }
        let fix = if snapshot.page_regions.is_empty() {
            format!("placed_pages:{}", snapshot.sha256)
        } else {
            format!(
                "placed_pages:{}:{}",
                snapshot.sha256,
                lines::fingerprint(&snapshot.page_regions)
            )
        };
        let original_source = snapshot
            .original_source
            .filter(|s| matches!(s.kind, InputKind::Pdf | InputKind::Image));
        Ok(Some(Arc::new(PlacedPages {
            pages,
            original_source,
            fix,
        })))
    }
}
