//! The engine's errors, each with the stable id the interface translates.

use kalamu_core::{PagesError, ProviderError, ProviderId, StoreError};
use kalamu_media::MediaError;
use kalamu_prompts::PromptError;
use thiserror::Error;

use crate::SharedDocument;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Media(#[from] MediaError),
    #[error(transparent)]
    Prompt(#[from] PromptError),
    #[error("Unknown provider: {0}")]
    UnknownProvider(String),
    #[error("No API key saved for {0}")]
    MissingKey(String),
    /// An offline model not downloaded, or a processor that cannot run it.
    #[error("{0}")]
    NotReady(ProviderError),
    #[error("{0} cannot do this task")]
    UnsupportedModel(String),
    /// A model its provider no longer serves, named by an older pipeline or comparison.
    #[error("{0} is no longer served by its provider; choose the model that replaces it")]
    RetiredModel(String),
    /// A model given a source it cannot read: images to a model that reads text only, a whole
    /// PDF to one that reads no PDF. The reason is media's, as each piece would have failed.
    #[error("{model} cannot read {file}: {reason}")]
    CannotRead {
        model: String,
        file: String,
        reason: String,
    },
    /// A source of a kind the task does not read.
    #[error("{0} cannot be read for this task")]
    UnsupportedSource(String),
    #[error("The job is already running")]
    AlreadyRunning,
    #[error("The job needs at least one file and one set-up")]
    EmptyJob,
    /// A translation started without the language to translate into.
    #[error("Choose the language to translate into")]
    NoLanguage,
    /// The link as pasted; the interface says what is wrong with it.
    #[error("{0}")]
    NotYouTube(String),
    /// A YouTube video has no folder of its own to write beside.
    #[error("Choose a folder for the results of a YouTube video")]
    LinkNeedsFolder,
    #[error("Could not write the results: {0}")]
    Output(String),
    /// A table of contents or an analysis has no text for a later task to read.
    #[error("This task's results are not a text to analyse")]
    NotText,
    /// A subtitle file that is not imported: which of its subtitles cannot be read.
    #[error("{file}: {refused}")]
    Captions {
        file: String,
        refused: kalamu_core::CaptionsRefused,
    },
    /// A PAGE or ALTO XML file that is not imported: names the file, element and line.
    #[error("{file}: {refused}")]
    OcrXml {
        file: String,
        refused: kalamu_core::OcrXmlRefused,
    },
    /// Something only a model's reading has, asked of an imported transcript or XML extraction.
    #[error("“{0}” was imported from a file: no model read it, so there is nothing to run again")]
    Imported(String),
    /// A recording paired with a file that is not an imported transcript.
    #[error("{0} is not an imported transcript: no recording can be paired with it")]
    NotImported(String),
    /// A scan paired with a file that is not an imported PAGE/ALTO XML extraction.
    #[error("{0} is not an imported PAGE/ALTO XML extraction: no scan can be paired with it")]
    NotImportedOcr(String),
    /// An imported transcript asked to be heard with no recording paired with it.
    #[error("No recording is paired with {0}")]
    NoRecording(String),
    /// A file paired with a transcript that is neither a sound nor a video file.
    #[error("{0} is neither a sound file nor a video")]
    NotARecording(String),
    /// A file paired with an imported OCR extraction that is neither a PDF nor an image.
    #[error("{0} is neither a PDF nor an image")]
    NotAScan(String),
    /// Nothing has been read yet under this set-up.
    #[error("Nothing has been read yet")]
    NothingRead,
    #[error("Could not keep the piece converted to listen to: {0}")]
    ListeningCopy(String),
    #[error(transparent)]
    Workflow(kalamu_core::WorkflowError),
    /// A workflow step that cannot run with these files or models.
    #[error("Step {step}: {source}")]
    Step { step: u32, source: Box<EngineError> },
    /// A workflow step approved before its job has finished.
    #[error("This step has not finished")]
    StepNotFinished,
    #[error(transparent)]
    Unit(#[from] kalamu_core::UnitError),
    /// A comparison of analyses some of which read page by page, one row per entry, and others
    /// whole documents: their results would not line up.
    #[error("An analysis read page by page cannot be compared with one read whole")]
    MixedReading,
    /// A change to a page's rows that cannot be made.
    #[error(transparent)]
    Rows(#[from] kalamu_core::RowError),
    /// A register check set or decision that fails validation.
    #[error(transparent)]
    CheckSet(#[from] kalamu_core::CheckSetError),
    /// A change to a document's references that cannot be made, or an analysis asked for those
    /// it does not read.
    #[error(transparent)]
    Reference(kalamu_core::ReferenceEditError),
    /// Pages chosen in a file that are not pages it has.
    #[error("{file}: {}", chosen(pages))]
    ChosenPages { file: String, pages: PagesError },
    /// Pages chosen in a file this task reads whole.
    #[error("{0} is read whole for this task: its pages cannot be chosen")]
    ReadWhole(String),
    /// A passage to correct from the review that cannot be sent, or whose answer or acceptance
    /// is refused.
    #[error(transparent)]
    Passage(kalamu_core::PassageError),
    /// A region drawn over a scan that cannot be saved, or is not there.
    #[error(transparent)]
    Region(kalamu_core::RegionError),
    /// A photograph's preparation that a page cannot have (#53).
    #[error(transparent)]
    Preparation(#[from] kalamu_core::PreparationError),
    /// A region to read again whose reading cannot be asked for, accepted or undone.
    #[error(transparent)]
    RegionReading(kalamu_core::RegionReadingError),
    /// An analysis with a field that cites the text given a source that is not a text: a
    /// scan or a recording has no words to find a quotation in.
    #[error(
        "{0} is not a text: quotations can only be found in a transcript or a text. Transcribe \
         or read it first, then analyse that text"
    )]
    CitedNeedsText(String),
    /// A cited analysis's text surely too long for the model to read in one request, by the
    /// catalogue's measure: the file, the model's name, and the words of each, rounded.
    #[error(
        "{file} is too long for {model}: about {} words, where it reads about {} at once",
        grouped(*words),
        grouped(*most)
    )]
    TextTooLong {
        file: String,
        model: String,
        words: u32,
        most: u32,
    },
    /// A change to a cited field's entries that cannot be made, or a correction holding a
    /// quotation the model's answer does not.
    #[error(transparent)]
    Cited(kalamu_core::analysis::cited::CitedError),
    /// Work that would send the files of a project kept on this computer (#282), or text read
    /// from one of them for another project that has it too, to a provider off it: the kept
    /// project's name and the provider's.
    #[error(
        "{}",
        crate::kept::refusal(project, provider, document.as_ref(), "send its files elsewhere")
    )]
    KeptHere {
        project: String,
        provider: String,
        /// The document the two projects have, for a text of the other one.
        document: Option<SharedDocument>,
    },
    /// Work that would send files to a provider off this computer without the researcher's
    /// consent: the provider, and its name in the catalogue.
    #[error(
        "{name} would be sent your files, which you have not agreed to: agree in Kalamu, or \
         run kalamu-cli again with --allow-send to agree for one run"
    )]
    Consent { provider: ProviderId, name: String },
    /// A comparison whose new set-up asks the same model the same thing as one it copies: it
    /// would compare a model with itself. The new set-up's label.
    #[error(
        "{0} is already in the job with this prompt and these settings: choose another model, \
         or change its prompt or settings"
    )]
    SameSetup(String),
    /// A file Kalamu writes that the disk had no room for: the folder it was written into.
    #[error("The disk is full: {0} could not be written. Free some space, then try again")]
    DiskFull(String),
    /// This month's spending reached the ceiling set in Settings › Spending.
    #[error("This month's spending has reached the ceiling set in Settings › Spending")]
    MonthCeiling,
    /// A quick decision's questions that cannot be asked, or not of the model chosen.
    #[error(transparent)]
    Questions(#[from] kalamu_core::DecisionError),
    /// A quick decision's files that cannot be sorted as asked: a question or an option it does
    /// not have, thresholds out of their range or crossed.
    #[error(transparent)]
    Sort(#[from] kalamu_core::decision::SortError),
}

impl EngineError {
    /// Whether the work failed for want of space on a disk: the job that met it is paused, not
    /// failed ([`kalamu_core::JobHold::DiskFull`]).
    pub fn is_disk_full(&self) -> bool {
        match self {
            Self::DiskFull(_) => true,
            Self::Store(e) => e.is_disk_full(),
            Self::Step { source, .. } => source.is_disk_full(),
            _ => false,
        }
    }

    /// The folder whose disk is full, when the failure names one.
    pub fn full_folder(&self) -> Option<String> {
        match self {
            Self::DiskFull(folder) => Some(folder.clone()),
            Self::Step { source, .. } => source.full_folder(),
            _ => None,
        }
    }

    /// A file at `path` that could not be written: a full disk told by the error's kind, any
    /// other failure as the result files' own.
    pub(crate) fn written(path: &std::path::Path, e: std::io::Error) -> Self {
        if kalamu_core::disk::is_full(&e) {
            let folder = path.parent().unwrap_or(path);
            return Self::DiskFull(folder.display().to_string());
        }
        Self::Output(format!("{}: {e}", path.display()))
    }

    /// A stable id the interface translates.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Store(StoreError::NotFound) => "job.not_found",
            Self::Store(StoreError::Full) | Self::DiskFull(_) => kalamu_core::disk::FULL_CODE,
            Self::Store(_) => "job.database",
            Self::Media(MediaError::Encrypted) => "media.encrypted",
            Self::Media(MediaError::UnsupportedKind) => "media.unsupported",
            // A region that cannot be cut says why, in its own words.
            Self::Media(MediaError::Region(r)) => r.code(),
            Self::Media(e @ MediaError::Captions(_)) | Self::Media(e @ MediaError::OcrXml(_)) => {
                e.code()
            }
            Self::Media(_) => "media.read",
            Self::Prompt(e) => e.code(),
            Self::UnknownProvider(_) => "provider.unknown",
            Self::MissingKey(_) => "provider.missing_key",
            Self::NotReady(e) => e.code(),
            Self::UnsupportedModel(_) => "provider.unsupported",
            Self::RetiredModel(_) => "provider.retired",
            Self::CannotRead { .. } => "provider.cannot_read",
            Self::UnsupportedSource(_) => "source.unsupported",
            Self::AlreadyRunning => "job.running",
            Self::EmptyJob => "job.empty",
            Self::NoLanguage => "job.no_language",
            Self::NotYouTube(_) => "source.not_youtube",
            Self::LinkNeedsFolder => "job.link_needs_folder",
            Self::Output(_) => "output.write",
            Self::NotText => "job.not_text",
            Self::Captions { refused, .. } => match refused.at() {
                Some(_) => "media.captions",
                None => "media.no_captions",
            },
            Self::OcrXml { .. } => "media.ocr_xml",
            Self::Imported(_) => "job.imported",
            Self::NotImported(_) => "job.not_imported",
            Self::NotImportedOcr(_) => "job.not_imported_ocr",
            Self::NoRecording(_) => "job.no_recording",
            Self::NotARecording(_) => "source.not_a_recording",
            Self::NotAScan(_) => "source.not_a_scan",
            Self::NothingRead => "job.nothing_read",
            Self::ListeningCopy(_) => "media.read",
            Self::Workflow(e) => e.code(),
            Self::Step { source, .. } => source.code(),
            Self::StepNotFinished => "workflow.not_finished",
            Self::Unit(e) => e.code(),
            Self::MixedReading => "job.mixed_reading",
            Self::Rows(e) => e.code(),
            Self::CheckSet(e) => e.code(),
            Self::Reference(e) => e.code(),
            Self::ChosenPages {
                pages: PagesError::NoSuchPage(_),
                ..
            } => "source.no_such_page",
            Self::ChosenPages { .. } => "source.pages_unreadable",
            Self::ReadWhole(_) => "source.read_whole",
            Self::Passage(e) => e.code(),
            Self::Region(e) => e.code(),
            Self::Preparation(e) => e.code(),
            Self::RegionReading(e) => e.code(),
            Self::CitedNeedsText(_) => "job.cited_needs_text",
            Self::TextTooLong { .. } => "job.text_too_long",
            Self::Cited(e) => e.code(),
            Self::KeptHere { .. } => "project.kept_here",
            Self::Consent { .. } => "provider.consent",
            Self::SameSetup(_) => "job.same_setup",
            Self::MonthCeiling => "spending.month_ceiling",
            Self::Questions(_) => "questions.invalid",
            Self::Sort(_) => "decisions.sort",
        }
    }
}

/// What is wrong with the pages chosen in a file.
fn chosen(pages: &PagesError) -> String {
    match pages {
        PagesError::NoSuchPage(pages) => format!("it has no page {pages}"),
        PagesError::Unreadable(typed) => {
            format!("“{typed}” is not a list of pages, such as 24-31, 60")
        }
        PagesError::Empty => "no page chosen".to_string(),
    }
}

/// A count written in English with its thousands grouped: `12,000`.
fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn counts_are_grouped_by_thousands() {
        assert_eq!(super::grouped(0), "0");
        assert_eq!(super::grouped(999), "999");
        assert_eq!(super::grouped(11_000), "11,000");
        assert_eq!(super::grouped(1_200_000), "1,200,000");
    }
}
