//! Domain types and the traits that connect Kalamu's crates.
//!
//! This crate performs no I/O: it knows nothing about Tauri, SQLite, HTTP or FFmpeg. Types that
//! cross into the front end derive [`ts_rs::TS`]; `cargo test` writes their TypeScript bindings.

pub mod accents;
pub mod address;
pub mod agreement;
pub mod ahead;
pub mod aligned;
pub mod alphabets;
pub mod analysis;
pub mod attention;
pub mod batch;
pub mod bibliography;
pub mod brought;
pub mod captions;
pub mod consent;
pub mod contents;
pub mod correction;
pub mod cut_off;
pub mod dated;
pub mod decision;
pub mod dictionary;
pub mod direction;
pub mod disk;
pub mod draft;
pub mod embedding;
pub mod entities;
pub mod event;
pub mod export;
pub mod figures;
pub mod file_names;
pub mod fingerprint;
pub mod found;
pub mod glossary;
pub mod handoff;
pub mod identity;
pub mod ids;
pub mod job;
pub mod job_reading;
pub mod kept;
pub mod language;
pub mod letters;
pub mod library;
pub mod list_items;
pub mod meaning;
pub mod members;
pub mod memo;
pub mod model_load;
pub mod new_files;
pub mod numbered;
pub mod ocr_xml;
pub mod ordered;
pub mod originals;
pub mod page_blocks;
pub mod page_ranges;
pub mod page_sample;
pub mod pages;
pub mod passage_correction;
pub mod prepared;
pub mod profile;
pub mod progress;
pub mod project;
pub mod project_answer;
pub mod project_file;
pub mod proposal;
pub mod provenance;
pub mod provider;
pub mod pseudonym;
pub mod pull;
pub mod qda;
pub mod records;
pub mod reference;
pub mod region_reading;
pub mod regions;
pub mod report;
pub mod result;
pub mod reuse;
pub mod sample;
pub mod search;
pub mod setup;
pub mod snapshot;
pub mod source;
pub mod speakers;
pub mod spending;
pub mod stop;
pub mod store;
pub mod structured;
pub mod table_tags;
pub mod tables_apart;
pub mod task;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod text_reading;
pub mod tied;
pub mod timed;
pub mod translated;
pub mod units;
pub mod version;
pub mod warning;
pub mod words;
pub mod workflow;
pub mod youtube;

pub use agreement::{
    AgreementMeasure, AgreementTally, FieldAgreement, JobAgreement, PairAgreement,
};
pub use alphabets::{Alphabet, OtherLetters};
pub use analysis::{AnalysisSchema, Field, FieldAnswer, FieldKind, FieldValue, SchemaError};
pub use attention::{
    KeptAside, KeptNote, QueueCounts, QueueItem, ReasonCounts, ReviewQueue, ReviewScope,
    ReviewTarget, Signal,
};
pub use batch::{
    BATCH_WINDOW_MS, BatchCleanup, BatchContext, BatchItem, BatchLimits, BatchPhase, BatchProgress,
    BatchRecord, UploadList, UploadLog,
};
pub use bibliography::{
    CitedReference, PageRows, ReferenceAt, ReferenceCounts, ReferenceEdit, ReferenceEditError,
    ReferencePart,
};
pub use captions::{
    CaptionCount, CaptionFault, CaptionFormat, CaptionMatter, CaptionNote, Captions,
    CaptionsPreview, CaptionsRefused, Cue, CueAt, ImportedCaptions, ImportedTranscript, NameFound,
    RecordingDoubt,
};
pub use consent::Consents;
pub use decision::{
    Decision, DecisionError, DecisionLimits, Probabilities, Question, QuestionKind, QuestionSet,
};
pub use dictionary::{
    DictionaryError, DictionaryStore, Entry, KeptApart, Labels, ProposalGroup, ProposalRequest,
};
pub use embedding::{
    EmbedLimits, EmbedRequest, EmbedRole, Embedded, Embedder, EmbeddingModel, MediaEmbedItem,
    MediaEmbedRequest,
};
pub use event::ProgressEvent;
pub use export::{
    CsvCells, ExportCited, ExportDocument, ExportError, ExportFile, ExportFormat, ExportOptions,
    ExportPart, Exporter, Table,
};
pub use fingerprint::CacheKey;
pub use handoff::{
    AskedOf, CannotReadWhy, DecidedBy, Handoff, HandoffCollection, HandoffCounts, HandoffDocument,
    HandoffInput, HandoffPipeline, HandoffQuestion, HandoffReads, HandoffSetup, HandoffSort,
    HandoffSummary, InputFrom, Outcome, SinceEarlier, TagDecision,
};
pub use identity::{ModelIdentity, ProvenanceReadOn, ReadOn, WrittenBy};
pub use ids::{
    CollectionId, DocumentId, EntryId, HandoffId, JobId, MemoId, ProjectId, ProviderId,
    ReuseDecisionId, RunId, SearchId, SetupId, SourceId, Timestamp, UnitId,
};
pub use job::{
    Job, JobContent, JobHead, JobHold, JobSettings, JobSources, JobStatus, JobSummary, LineBreaks,
    OutputDestination, OutputSettings, Pace, UnreadableJob,
};
pub use job_reading::{JobReading, Priced, ResultCounts};
pub use kept::{KeptHere, KeptProject};
pub use language::{LanguageChoice, LanguageCode};
pub use library::PageOrigin;
pub use meaning::{
    ChunkStamp, ChunkVector, EmbeddingLog, EmbeddingRun, EmbeddingRunState, EmbeddingSpace,
    MediaKind, MediaPlace, MediaStamp, MediaVector, SpaceChoice, SpaceSize, VectorIndex,
    VectorPlace,
};
pub use members::Memberships;
pub use memo::{Memo, MemoTarget};
pub use model_load::{AnswerTiming, LoadPlace, ModelLoad, PagePace, ProvenanceTiming};
pub use new_files::{NewCount, NewFile, NewFiles, NewInFolder, NotLookedIn, ReadLike};
pub use ocr_xml::{
    ImportedOcr, ImportedOcrPage, OcrXmlCount, OcrXmlDocument, OcrXmlFormat, OcrXmlMatter,
    OcrXmlNote, OcrXmlPage, OcrXmlPageInfo, OcrXmlPreview, OcrXmlRefused, ScanDoubt,
};
pub use ordered::{OwnFile, PageFile, PageNote, natural_cmp, natural_sort, page_notes};
pub use originals::{DifferentFile, FoundOriginal, MissingOriginal, OriginalsSearch};
pub use page_ranges::{PageRange, PagesRead};
pub use page_sample::PageSample;
pub use pages::PagesPerCall;
pub use passage_correction::{PassageAsk, PassageError, PassageProposal, ProposalNote};
pub use prepared::{Preparation, PreparationError, PreparedPage};
pub use profile::{ExportProfile, ProfileColumn, ProfileError, ProfileStarter, ProfileValue};
pub use progress::{
    ERRORS_LISTED, FileError, FileProgress, JobProgress, LookProgress, UnwrittenFiles,
};
pub use project::{
    Collection, DescribedBy, DescriptionField, Document, DocumentLink, PreferredResult, Project,
    ProjectCounts, ProjectError, ProjectStore, SourceDescription, cleaned, same_tag, tag_name,
};
pub use project_file::{
    ArchivePlaces, FilesRemoved, MissingText, ProjectArchive, ProjectFileCheck, ProjectFileError,
    ProjectFileOpened, ProjectFilePlan, ProjectFileProgress, ProjectFileSaved, ProjectFileVerdict,
    RenamedOriginal,
};
pub use proposal::{Lifecycle, Proposal, ProposalStatus};
pub use provenance::{Provenance, SourceDocuments};
pub use provider::{
    ApiKey, Batching, Dialect, PCM_16K_MONO, PreparedInput, ProcessRequest, Provider,
    ProviderError, Reach, RequestSetting, ServerRecord, StopSignal, Tuning,
};
pub use records::checks::{
    AttachedCheckSet, CheckCounts, CheckFinding, CheckPageInput, CheckPreview, CheckRowRef,
    CheckRule, CheckSetError, CheckSourceInput, CheckView, ColumnMapping, FindingCategory,
    FindingDecision, FindingDecisionKind, FindingKind, FindingStatus, RegisterCheckReport,
    RegisterCheckSet, RoundingMode,
};
pub use records::{RowEdit, RowError};
pub use reference::DocumentReference;
pub use region_reading::{
    ReadingEffect, ReadingTarget, RegionAsk, RegionReading, RegionReadingError,
};
pub use regions::{
    AdjustedRegion, DrawnRegion, Granularity, PageRegions, RegionDraft, RegionError, RegionOrigin,
    ShownRegion, TextMapping, TextSpan,
};
pub use result::{
    Attempt, Charge, CueMark, CutReason, FailureReason, PageHalf, PieceRef, PieceState,
    PieceStatus, ProcessOutput, ResultWarning, Segment, StoredResult, TextLine, TextRegion,
    TextWord, Usage, clock, plain_words,
};
pub use reuse::{ReuseDecision, ReuseVerdict, ReusedText};
pub use sample::{MAX_SAMPLE, MAX_SEED, SampleCounts, SampleSpec};
pub use search::{IndexSize, Passage, PassageKey, PassagePart, PassageWords, SearchIndex};
pub use setup::{
    INTERVIEW_PRESET, INTERVIEW_PRESETS, KEEP_LAYOUT_PRESET, MergeModel, MergeStep, PromptSnapshot,
    QUASI_IDENTIFIERS_PRESET, SCREENING_PRESET, Setup, SetupOptions, SetupRequest, Step,
    TRANSLATED_SPEECH_PRESETS, VISUAL_NOTES_PRESET,
};
pub use snapshot::{
    Anchor, AnchorError, DerivedFrom, FrozenReference, Snapshot, SnapshotPart, Turn,
};
pub use source::{DENSE_PAGE_WORDS, InputKind, SourceFile};
pub use speakers::{SpeakerIndex, SpeakerNames, SpeakerRole};
pub use spending::{
    JobLimits, SpendingEntry, SpendingKind, SpendingLine, SpendingReport, SpendingRow,
    spending_table,
};
pub use store::{
    Correction, CorrectionIndex, JobStore, OutdatedFiles, PrunedResults, StoreError, UnusedResults,
};
pub use task::Task;
pub use text_reading::TextReading;
pub use tied::{Pick, TEXT_TASKS, TextOf, TiedResult, TiedResults};
pub use translated::{AcceptedDoubt, TranslationDoubt, TranslationDoubtAbout};
pub use units::{DocumentUnit, FrozenUnit, PagesError, SeedProblem, SharedPage, UnitError};
pub use version::Version;
pub use warning::{InputWarning, WarningKind};
pub use words::{each_once, one_line};
pub use workflow::{
    Approval, RunStatus, RunStep, StepInput, StepProgress, StepState, WorkflowError, WorkflowRun,
};
pub use youtube::YOUTUBE_LINK;

/// Bumped when a change to preparation or parsing makes cached results stale.
pub const PIPELINE_VERSION: u32 = 1;

#[cfg(test)]
mod interface_lists {
    /// The lists the interface would otherwise copy from Rust's enums and rules: the parts of a
    /// source description in order, every task in New job's order and those whose results are
    /// a text, the queue's reasons, the extensions of each kind of file, those a draft may have
    /// and the kinds each task reads (the file pickers), the formats written only from a model
    /// that reports layout, those written only from text whose lines have times (subtitles), those
    /// written only for a PDF source (a searchable PDF) and those written only of a bibliography
    /// (BibTeX, RIS, CSL JSON), the limits of a passage corrected from
    /// the review, and the characters a system refuses in a file's name.
    /// `cargo test` keeps `src/lib/coreLists.json` current, as it does `searchRules.json`; the
    /// interface imports it, so the two sides cannot drift.
    #[test]
    fn export_lists_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
        use crate::{ExportFormat, InputKind, Task};
        let extensions: serde_json::Map<String, serde_json::Value> = InputKind::EXTENSIONS
            .iter()
            .map(|(kind, exts)| Ok((name(kind)?, serde_json::json!(exts))))
            .collect::<Result<_, serde_json::Error>>()?;
        let task_sources: serde_json::Map<String, serde_json::Value> = Task::ALL
            .iter()
            .map(|t| (t.as_str().to_string(), serde_json::json!(t.source_kinds())))
            .collect();
        let formats = |needs: fn(ExportFormat) -> bool| {
            let mut found: Vec<ExportFormat> = Vec::new();
            for format in Task::ALL.iter().flat_map(|t| t.formats()) {
                if needs(*format) && !found.contains(format) {
                    found.push(*format);
                }
            }
            found
        };
        let lists = serde_json::json!({
            "description_fields": crate::DescriptionField::ALL,
            "description_fields_archival": crate::DescriptionField::ARCHIVAL,
            "description_fields_fieldwork": crate::DescriptionField::FIELDWORK,
            "tasks": Task::ALL,
            "text_tasks": Task::ALL
                .iter()
                .filter(|t| t.yields_text())
                .collect::<Vec<_>>(),
            "queue_reasons": crate::Signal::KINDS,
            "sample_limits": { "size": crate::MAX_SAMPLE, "seed": crate::MAX_SEED },
            "passage_limits": {
                "min": crate::passage_correction::MIN_CHARS,
                "max": crate::passage_correction::MAX_CHARS,
                "context": crate::passage_correction::CONTEXT_CHARS,
            },
            "extensions": extensions,
            "draft_extensions": crate::draft::EXTENSIONS,
            "task_sources": task_sources,
            "layout_formats": formats(ExportFormat::needs_layout),
            "timed_formats": formats(ExportFormat::needs_times),
            "pdf_formats": formats(ExportFormat::needs_pdf_source),
            "reference_formats": formats(ExportFormat::needs_references),
            "bibliography_formats": crate::bibliography::STARTING_FORMATS,
            "refused_in_file_names": crate::file_names::REFUSED,
        });
        crate::test_support::write_interface_json("src/lib/coreLists.json", &lists)
    }

    /// A value's name as it is sent to the interface (`"pdf"`, `"youtube"`).
    fn name(value: &impl serde::Serialize) -> Result<String, serde_json::Error> {
        match serde_json::to_value(value)? {
            serde_json::Value::String(s) => Ok(s),
            other => Ok(other.to_string()),
        }
    }
}
