use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ExportFormat, InputKind};

/// What a job does with its sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Task {
    /// OCR and HTR: printed and handwritten text from PDFs and images.
    TextExtraction,
    /// Speech to text from audio or video.
    AudioTranscription,
    /// The researcher's own questions to each text, Word file or PDF: a summary, the people
    /// and places it names, its tone. Stored jobs from before the rename read as this.
    #[serde(alias = "summary")]
    Analysis,
    /// A detailed table of contents of a long document (a newspaper or magazine issue, an
    /// archival file scanned in one piece, a report): each page read for the articles or items
    /// on it, then the pages' readings combined into one entry per article or item, with its
    /// pages and the researcher's fields.
    Contents,
    /// Text that already exists (a PDF's text layer, a text file from a digital library)
    /// corrected page by page, its spelling and wording kept.
    TextCorrection,
    /// Text that already exists (a PDF's text layer, a text file, an earlier result's text)
    /// written in another language page by page, nothing summarised or left out.
    Translation,
    /// A fixed set of closed questions asked of each file (yes or no, one choice among options,
    /// a level on a scale), answered by a decision model with probabilities rather than text
    /// ([`crate::decision`]).
    QuickDecision,
}

impl Task {
    /// Every task, in the order New job offers them: Quick decision last.
    pub const ALL: [Task; 7] = [
        Self::TextExtraction,
        Self::TextCorrection,
        Self::Translation,
        Self::Analysis,
        Self::Contents,
        Self::AudioTranscription,
        Self::QuickDecision,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::TextExtraction => "text_extraction",
            Self::AudioTranscription => "audio_transcription",
            Self::Analysis => "analysis",
            Self::Contents => "contents",
            Self::TextCorrection => "text_correction",
            Self::Translation => "translation",
            Self::QuickDecision => "quick_decision",
        }
    }

    /// The kind of call a provider makes for this task. Providers know four: reading a page,
    /// transcribing, answering in fields, and deciding. A table of contents, a correction and a
    /// translation are made of answers in fields (the entries on a page, the corrected or
    /// translated text), so they reach providers as analyses and need nothing new from them; a
    /// quick decision is a call of its own, to a decision model.
    pub fn request_task(self) -> Task {
        match self {
            Self::Contents | Self::TextCorrection | Self::Translation => Self::Analysis,
            other => other,
        }
    }

    /// Whether a model that does `self.request_task()` and reads `inputs` can do this task: a
    /// table of contents reads pages (PDF or images); a correction or a translation reads text.
    pub fn reads(self, inputs: &[String]) -> bool {
        let has = |mime: &str| inputs.iter().any(|i| i == mime);
        match self {
            Self::Contents => {
                has("application/pdf") || inputs.iter().any(|i| i.starts_with("image/"))
            }
            Self::TextCorrection | Self::Translation => has("text/plain"),
            _ => true,
        }
    }

    /// Whether a table of contents' second step, combining the pages, can run on a model that
    /// reads `inputs`: it reads the pages' readings as text.
    pub fn merges(inputs: &[String]) -> bool {
        inputs.iter().any(|i| i == "text/plain")
    }

    /// The kinds of source the task reads: pages for an extraction or a table of contents, text
    /// there is for a correction or a translation (a PDF's text layer, a text file, an earlier
    /// result's text), any document or a YouTube video for an analysis, and recordings, videos
    /// and YouTube links for a transcription. A YouTube video is read whole, sound and picture,
    /// by a model that reads its link: an analysis of one describes or summarises what it shows
    /// and says, and is reviewed and exported as any analysis is (#476).
    pub fn source_kinds(self) -> &'static [InputKind] {
        match self {
            Self::TextExtraction | Self::Contents => &[InputKind::Pdf, InputKind::Image],
            Self::TextCorrection | Self::Translation => &[InputKind::Text, InputKind::Pdf],
            Self::Analysis => &[
                InputKind::Text,
                InputKind::Pdf,
                InputKind::Image,
                InputKind::YouTube,
            ],
            Self::AudioTranscription => &[InputKind::Audio, InputKind::Video, InputKind::YouTube],
            // What a decision model reads: pictures, PDFs, text, recordings, videos and YouTube
            // links (#494). Which models are offered depends on the files added (`needs_of`).
            Self::QuickDecision => &[
                InputKind::Image,
                InputKind::Pdf,
                InputKind::Text,
                InputKind::Audio,
                InputKind::Video,
                InputKind::YouTube,
            ],
        }
    }

    /// Whether the task reads a source of this kind.
    pub fn reads_source(self, kind: InputKind) -> bool {
        self.source_kinds().contains(&kind)
    }

    /// The formats the task's results are written in, in the order New job offers them. A
    /// searchable PDF, ALTO and PAGE XML need a model that reports where text sits on the page.
    pub fn formats(self) -> &'static [ExportFormat] {
        use ExportFormat::*;
        match self {
            Self::TextExtraction => &[
                Txt,
                Markdown,
                Docx,
                Json,
                Xlsx,
                Csv,
                SearchablePdf,
                Alto,
                PageXml,
                Tei,
            ],
            // A translation writes subtitles of a transcript whose lines kept their times
            // (`aligned`); of any other text, it does not ([`Task::writes`]).
            Self::AudioTranscription | Self::Translation => {
                &[Txt, Markdown, Docx, Srt, Vtt, Json, Xlsx, Csv, Tei]
            }
            // BibTeX, RIS and CSL JSON only when it reads bibliographies
            // (`ExportFormat::needs_references`).
            Self::Analysis => &[Txt, Markdown, Docx, Json, Xlsx, Csv, Bibtex, Ris, CslJson],
            // A correction writes ALTO, PAGE XML and a searchable PDF when a source is an
            // extraction frozen with text positions (`DerivedFrom::placed`, #262).
            Self::TextCorrection => &[
                Txt,
                Markdown,
                Docx,
                Json,
                Xlsx,
                Csv,
                SearchablePdf,
                Alto,
                PageXml,
                Tei,
            ],
            Self::Contents => &[Markdown, Docx, Xlsx, Csv, Txt, Json],
            // A table of every probability, as CSV and as a workbook, and every piece's
            // probabilities as JSON.
            Self::QuickDecision => &[Csv, Xlsx, Json],
        }
    }

    /// Whether a job of this task over these sources writes `format`: one of the task's formats,
    /// and:
    /// - for a translation, subtitles only when a source is a transcript frozen with its
    ///   times (`DerivedFrom::timed`), whose lines the translation keeps;
    /// - for a correction, ALTO, PAGE XML and a searchable PDF only when a source is an
    ///   extraction frozen with text positions (`DerivedFrom::placed`, #262).
    pub fn writes(self, format: ExportFormat, sources: &[crate::SourceFile]) -> bool {
        self.formats().contains(&format)
            && (self != Self::Translation
                || !format.needs_times()
                || sources
                    .iter()
                    .any(|s| s.derived_from.as_ref().is_some_and(|d| d.timed)))
            && (self != Self::TextCorrection
                || !format.needs_layout()
                || sources
                    .iter()
                    .any(|s| s.derived_from.as_ref().is_some_and(|d| d.placed)))
    }

    /// Whether the job's language is the one the model answers in, one only, rather than the
    /// source's: an analysis's fields and a table of contents' entries are written by the
    /// model, and a translation in the language it translates into; an extraction, a
    /// transcription or a correction keep the source's words.
    pub fn answers_in_language(self) -> bool {
        matches!(self, Self::Analysis | Self::Contents | Self::Translation)
    }

    /// Whether the job's language must be chosen: a translation has no language to fall back
    /// on, as an analysis falls back on the document's own.
    pub fn needs_language(self) -> bool {
        self == Self::Translation
    }

    /// Whether the task's result is a text another task can read: an extraction, a
    /// transcription, a correction or a translation, not an analysis's fields or a table of
    /// contents' entries.
    pub fn yields_text(self) -> bool {
        matches!(
            self,
            Self::TextExtraction
                | Self::AudioTranscription
                | Self::TextCorrection
                | Self::Translation
        )
    }

    /// Whether it reads a text there is and writes it anew, piece by piece, as the one field of
    /// an answer: a correction, in the source's language, or a translation, in the job's. The
    /// text each piece had before is kept for the review.
    pub fn rewrites_text(self) -> bool {
        matches!(self, Self::TextCorrection | Self::Translation)
    }

    /// Whether its text keeps lines as on the page or joins them, as the researcher chooses. A
    /// translation follows the layout of the text it reads: a page's lines do not carry over
    /// into another language, and the text it reads has already made that choice.
    pub fn has_line_breaks(self) -> bool {
        matches!(self, Self::TextExtraction | Self::TextCorrection)
    }

    /// Whether it reads page by page, so that a sample of the first pages can be tried.
    pub fn takes_samples(self) -> bool {
        matches!(
            self,
            Self::TextExtraction | Self::TextCorrection | Self::Translation | Self::Contents
        )
    }

    /// Whether several pages of a PDF can be read in one call.
    pub fn groups_pages(self) -> bool {
        self == Self::TextExtraction
    }

    /// Whether double pages are worth splitting: not for an analysis, which reads a document
    /// whole, nor a correction or a translation, which read the text layer.
    pub fn splits_spreads(self) -> bool {
        matches!(self, Self::TextExtraction | Self::Contents)
    }

    /// Whether the task reads a document of image files page by page, as it reads a PDF's
    /// pages: an extraction and a table of contents. An analysis reads a document whole, in one
    /// request of one file, which several images are not.
    pub fn reads_page_documents(self) -> bool {
        matches!(self, Self::TextExtraction | Self::Contents)
    }

    /// Whether a PDF's text layer is what it reads, rather than a sign that reading is not
    /// needed.
    pub fn reads_text_layer(self) -> bool {
        self.rewrites_text()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_task_reads_some_sources_and_writes_some_formats() {
        for task in Task::ALL {
            assert!(!task.source_kinds().is_empty(), "{}", task.as_str());
            assert!(
                task.formats().contains(&ExportFormat::Txt)
                    || matches!(task, Task::Contents | Task::QuickDecision)
            );
            assert!(task.formats().contains(&ExportFormat::Json));
        }
        assert!(Task::AudioTranscription.reads_source(InputKind::YouTube));
        // A video's description or summary is an analysis of it (#476), and a quick decision
        // asks closed questions about recordings, videos and YouTube links too (#494).
        assert!(Task::Analysis.reads_source(InputKind::YouTube));
        assert!(Task::QuickDecision.reads_source(InputKind::Audio));
        assert!(Task::QuickDecision.reads_source(InputKind::Video));
        assert!(Task::QuickDecision.reads_source(InputKind::YouTube));
        for task in [
            Task::TextExtraction,
            Task::Contents,
            Task::TextCorrection,
            Task::Translation,
        ] {
            assert!(!task.reads_source(InputKind::YouTube), "{}", task.as_str());
        }
        assert!(!Task::TextExtraction.reads_source(InputKind::Text));
        assert!(!Task::TextCorrection.reads_source(InputKind::Image));
        assert!(
            Task::TextExtraction
                .formats()
                .contains(&ExportFormat::SearchablePdf)
        );
        assert!(!Task::Analysis.formats().contains(&ExportFormat::Srt));
    }

    #[test]
    fn a_translation_reads_what_a_correction_reads_and_answers_in_the_jobs_language() {
        let (t, c) = (Task::Translation, Task::TextCorrection);
        assert_eq!(t.as_str(), "translation");
        assert_eq!(t.request_task(), Task::Analysis);
        assert_eq!(t.source_kinds(), c.source_kinds());
        // A correction's text formats (plus layout formats for placed extractions), and subtitles
        // of a transcript that kept its times.
        assert!(
            c.formats()
                .iter()
                .all(|f| t.formats().contains(f) || f.needs_layout())
        );
        assert!(
            t.formats()
                .iter()
                .all(|f| c.formats().contains(f) || f.needs_times())
        );
        assert!(t.formats().contains(&ExportFormat::Vtt));
        assert!(t.yields_text() && t.rewrites_text() && t.takes_samples());
        assert!(t.reads_text_layer() && !t.splits_spreads() && !t.groups_pages());
        assert!(t.answers_in_language() && !c.answers_in_language());
        assert!(t.needs_language() && !c.needs_language());
        assert!(!t.has_line_breaks() && c.has_line_breaks());
        assert!(t.reads(&["text/plain".to_string()]));
        assert!(!t.reads(&["image/png".to_string()]));
        // Offered right after a correction.
        assert_eq!(Task::ALL[2], t);
    }

    #[test]
    fn a_translation_writes_subtitles_only_of_a_transcript_that_kept_its_times() {
        let mut text: crate::SourceFile = serde_json::from_value(serde_json::json!({
            "id": crate::SourceId::new(),
            "path": "entretien.txt",
            "file_name": "entretien.txt",
            "sha256": "0f",
            "size_bytes": 10,
            "modified_ms": null,
            "kind": "text",
            "page_count": null,
            "duration_ms": null,
            "split_spreads": false,
            "even_out_volume": false,
            "title": null,
        }))
        .unwrap_or_else(|e| panic!("{e}"));
        let srt = ExportFormat::Srt;
        assert!(Task::AudioTranscription.writes(srt, &[]));
        assert!(!Task::Analysis.writes(srt, std::slice::from_ref(&text)));
        assert!(!Task::Translation.writes(srt, std::slice::from_ref(&text)));
        assert!(Task::Translation.writes(ExportFormat::Txt, std::slice::from_ref(&text)));
        text.derived_from = Some(crate::DerivedFrom {
            snapshot_id: "s".into(),
            job_id: crate::JobId::new(),
            setup_id: crate::SetupId::new(),
            source_id: crate::SourceId::new(),
            original_path: "entretien.wav".into(),
            unit: None,
            timed: true,
            pseudonymised: false,
            made_with: None,
            upstream_sha256: None,
            made_from: None,
            placed: false,
            has_pages: false,
        });
        assert!(Task::Translation.writes(ExportFormat::Vtt, std::slice::from_ref(&text)));
        assert!(!Task::TextCorrection.writes(ExportFormat::Alto, std::slice::from_ref(&text)));
        if let Some(d) = text.derived_from.as_mut() {
            d.placed = true;
        }
        assert!(Task::TextCorrection.writes(ExportFormat::Alto, std::slice::from_ref(&text)));
        assert!(Task::TextCorrection.writes(ExportFormat::PageXml, std::slice::from_ref(&text)));
        assert!(Task::TextCorrection.writes(ExportFormat::SearchablePdf, &[text]));
    }
}
