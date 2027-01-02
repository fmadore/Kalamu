use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    CollectionId, DescribedBy, DescriptionField, DocumentId, JobId, LanguageChoice, LanguageCode,
    ProjectError, ProjectId, ProviderId, RequestSetting, ServerRecord, SetupOptions, SourceId,
    StoreError, Task, Timestamp, Usage,
};

/// Written as `<source>.provenance.json` next to every output: enough to tell how a result was
/// produced and to reproduce it.
///
/// Modelled on zmo-ai-pipelines' `provenance.json` (schema 2): source hash, full prompt text and
/// its hash, per-run usage. Kalamu starts its own numbering at 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Provenance {
    /// Bumped when fields change meaning; follows zmo-ai-pipelines' `schema_version`.
    pub schema_version: u32,
    pub generator: GeneratorInfo,
    pub created_at: Timestamp,
    pub task: Task,
    pub source: ProvenanceSource,
    /// The project documents the source is, with what the researcher says of each, as they
    /// stood when the files were written. Absent for a job tied to no project.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub documents: Vec<ProvenanceDocument>,
    /// Where the pages were read: `cloud` (a company's service), `offline` (an engine inside
    /// Kalamu) or `own` (a server of the researcher's own, named in `server`); or `imported`,
    /// for a transcript no model read, which has no provider, model nor prompt but says in
    /// `imported` how it came.
    pub engine: String,
    /// The transcript was imported from a subtitle file (#674): how the file was read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub imported: Option<ProvenanceImported>,
    /// The placed extraction was imported from PAGE XML or ALTO XML (#699): how it was read,
    /// its creator/tool metadata and any paired scan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub imported_ocr: Option<ProvenanceImportedOcr>,
    #[serde(default = "nobody", skip_serializing_if = "is_nobody")]
    #[ts(optional, as = "Option<ProviderId>")]
    pub provider: ProviderId,
    /// For a server of the researcher's own, its name and address as they stand when these
    /// files are written; [`Provenance::read_on`] gives them as they stood when each piece
    /// was read. Absent for a company's service, an engine inside Kalamu, and in
    /// files written before servers of one's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[ts(optional, as = "Option<String>")]
    pub model: String,
    /// The versions the provider reported, when they differ from `model`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub model_versions: Vec<String>,
    /// Where each piece was read and by what exact model, as kept with its result when it was
    /// read (#372): the server's name and address then, and what its provider said of the model
    /// at the start of that run (a digest, quantisation, size, the program's version, the
    /// temperature the server applies when a request names none). Pieces read alike are
    /// grouped; pieces whose results keep nothing (a company's service, an engine inside
    /// Kalamu, results read before this was kept) are not listed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::ProvenanceReadOn>>")]
    pub read_on: Vec<crate::ProvenanceReadOn>,
    /// What the requests carried besides the prompt (reasoning effort, output limit, media
    /// resolution), as recorded with each piece's result. A name listed twice means pieces were
    /// read with different values; results stored before these were kept add nothing.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub request: Vec<RequestSetting>,
    /// Where the pages' time went, as each answer said and its result kept (#375): loading the
    /// model, reading, writing, summed over the pieces that say, and how many loaded the model
    /// first. Absent where no answer said (every company's service, every engine inside Kalamu,
    /// answers kept before it was).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub timing: Option<crate::ProvenanceTiming>,
    #[serde(default, skip_serializing_if = "ProvenancePrompt::is_none")]
    #[ts(optional, as = "Option<ProvenancePrompt>")]
    pub prompt: ProvenancePrompt,
    /// For a table of contents, the model and prompt that combined the pages' readings; the
    /// fields above are those that read each page.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub merge: Option<ProvenanceMerge>,
    pub languages: LanguageChoice,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub detected_languages: Vec<LanguageCode>,
    pub options: SetupOptions,
    pub pieces: u32,
    /// Pages or segments the user corrected (numbered as in the export).
    #[serde(default)]
    pub corrected: Vec<u32>,
    /// Pages or segments the user marked as reviewed.
    #[serde(default)]
    pub reviewed: Vec<u32>,
    /// Pages or segments whose answer stopped before its end, at the model's output limit or
    /// for another reason the provider gave, so their end may be missing; for a table of
    /// contents, the pages read and the combined entries alike.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub truncated: Vec<u32>,
    /// Those of `truncated` that a provider's filter stopped, rather than the output limit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cut_by_filter: Vec<u32>,
    /// Pages or segments that could not be read after their retries, marked in the files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub failed: Vec<u32>,
    /// Passages of a translated transcript whose correction no longer has one paragraph per
    /// line of the transcript, parts of an imported one whose correction no longer has one per
    /// subtitle, and parts of a model's written anew: their times could not be kept, so no
    /// subtitles are written.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines_changed: Vec<u32>,
    /// Fixes applied to working copies before processing (`split_spread`, `rotate`…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub preprocessing: Vec<String>,
    /// The pages read after the researcher's preparation (#53): turned, cropped or split at a
    /// fold of their own, each with the file it was read from. The files themselves are never
    /// changed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenancePrepared>>")]
    pub prepared: Vec<ProvenancePrepared>,
    /// The model's speaker labels (`Speaker 2`) the researcher gave names, which replace them
    /// in every file. The names themselves are in the files, not here, so that this record can
    /// be shared as a methods note without the names of the people recorded.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renamed_speakers: Vec<String>,
    /// The items of an analysis's list answers that the researcher wrote by hand, added or
    /// renamed, which the model's own answer did not hold: part by part and field by field.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceListed>>")]
    pub listed_by_hand: Vec<ProvenanceListed>,
    /// The quotations of each field of entries that cite the text, part by part: how many the
    /// model gave, each looked for in the text read (`source.derived_from` names the snapshot),
    /// and how many could not be found there and were left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceCited>>")]
    pub cited: Vec<ProvenanceCited>,
    /// For an analysis that reads bibliographies (#664), how many references it holds and the
    /// page each was read on, by the key it has in every file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub references: Option<crate::bibliography::ProvenanceReferences>,
    /// Passages the researcher asked a model to correct from the review and accepted: each
    /// written into their corrections, the model's output left as it was. Not in `usage` or
    /// `cost_usd`, which count the results of the job's own pieces.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub passages: Vec<ProvenancePassage>,
    /// Regions the researcher drew over the scan, or whose box they adjusted, kept beside the
    /// stored results, which they never change. Exports' positions remain the engine's own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceRegion>>")]
    pub regions: Vec<ProvenanceRegion>,
    /// Regions of the page the researcher asked a model to read again and accepted: each
    /// written as the text of a region they drew, or into their corrections, the model's output
    /// for the page left as it was. Not in `usage` or `cost_usd`, which count the results of the
    /// job's own pieces.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceRegionReading>>")]
    pub region_readings: Vec<ProvenanceRegionReading>,
    /// What the results kept cost; for a table of contents, both steps (`merge` gives the
    /// second's share).
    pub usage: Usage,
    pub cost_usd: Option<f64>,
    /// Answers the provider billed but that nothing was kept from: refused for breaking the
    /// fields and asked for again, or several pages read together whose page marks could not be
    /// used, each page then read again alone. Not in `usage` or `cost_usd`, which count the
    /// results kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub refused: Option<ProvenanceRefused>,
    /// The workflow step this result was read by, when a workflow ran it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub workflow: Option<ProvenanceWorkflow>,
    /// For a comparison made from finished work (#361), what its scores are measured against:
    /// the earlier job's corrected and reviewed pages of this document, frozen when the
    /// comparison was made, one entry for each of its set-ups the pages came from. Absent for
    /// any other job.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceReference>>")]
    pub reference: Vec<ProvenanceReference>,
    /// The files written with this record, as they were written: what tells a job's file from
    /// one of the researcher's under a name the job gives, and from one they changed since.
    /// Absent from the record a `.json` result holds, itself one of those files, and from the
    /// records written before 2.3.0.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenanceFile>>")]
    pub files: Vec<ProvenanceFile>,
}

impl Provenance {
    /// What read it, as a file written for a person or a library names it before the model: the
    /// provider, or, for a server of the researcher's own, the name they gave it, since its id
    /// says nothing outside this Kalamu. A server removed since keeps the name it had when it
    /// read the pages.
    pub fn read_by(&self) -> &str {
        self.server
            .as_ref()
            .or_else(|| self.read_on.iter().find_map(|on| on.server.as_ref()))
            .map_or(self.provider.as_str(), |server| server.name.as_str())
    }
}

/// No provider: a transcript was imported ([`Provenance::imported`]).
fn nobody() -> ProviderId {
    ProviderId::new("")
}

fn is_nobody(provider: &ProviderId) -> bool {
    provider.as_str().is_empty()
}

/// Where an imported transcript came from: its subtitle file is the record's `source`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceImported {
    pub captions: crate::ImportedCaptions,
    /// The recording the researcher paired with it, by its name and content: they said it is the
    /// one transcribed, which Kalamu has not checked but for its length.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recording: Option<ProvenanceRecording>,
}

impl ProvenanceImported {
    pub fn of(imported: &crate::ImportedTranscript) -> Self {
        let recording = imported.recording.as_deref();
        Self {
            captions: imported.captions.clone(),
            recording: recording.map(|r| ProvenanceRecording {
                file_name: r.file_name.clone(),
                sha256: r.sha256.clone(),
                duration_ms: r.duration_ms,
            }),
        }
    }
}

/// The recording paired with an imported transcript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceRecording {
    pub file_name: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub duration_ms: Option<u64>,
}

/// Where an imported PAGE or ALTO XML extraction came from (#699).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceImportedOcr {
    pub format: crate::OcrXmlFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub schema_version: Option<String>,
    pub imported_at: Timestamp,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created: Option<String>,
    pub pages: u32,
    pub regions: u32,
    pub lines: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<crate::OcrXmlCount>>")]
    pub notes: Vec<crate::OcrXmlCount>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scan: Option<ProvenanceScan>,
}

impl ProvenanceImportedOcr {
    pub fn of(imported: &crate::ImportedOcr) -> Self {
        Self {
            format: imported.format,
            schema_version: imported.schema_version.clone(),
            imported_at: imported.imported_at,
            creator: imported.creator.clone(),
            created: imported.created.clone(),
            pages: imported.pages.len() as u32,
            regions: imported.total_regions(),
            lines: imported.total_lines(),
            notes: imported.notes.clone(),
            scan: imported.scan.as_deref().map(ProvenanceScan::of),
        }
    }
}

/// The scan, PDF or ordered image document paired with an imported PAGE/ALTO XML extraction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceScan {
    pub file_name: String,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_count: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenancePage>>")]
    pub pages: Vec<ProvenancePage>,
}

impl ProvenanceScan {
    pub fn of(scan: &crate::SourceFile) -> Self {
        Self {
            file_name: scan.file_name.clone(),
            sha256: scan.sha256.clone(),
            page_count: scan.page_count,
            pages: ProvenancePage::of(&scan.pages),
        }
    }
}

/// A file a job wrote, as it was written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceFile {
    pub file_name: String,
    pub sha256: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
}

impl ProvenanceFile {
    pub fn of(file_name: &str, bytes: &[u8]) -> Self {
        Self {
            file_name: file_name.into(),
            sha256: crate::fingerprint::sha256_hex(bytes),
            size_bytes: bytes.len() as u64,
        }
    }
}

/// The reference a comparison's scores are measured against (#361), as it was frozen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceReference {
    pub snapshot_id: String,
    /// The earlier job, set-up and document the pages were taken from. The job may have been
    /// deleted since: the reference stays.
    pub job_id: JobId,
    pub setup_id: crate::SetupId,
    pub source_id: SourceId,
    pub frozen_at: Timestamp,
    /// SHA-256 of the reference's text.
    pub sha256: String,
    /// Pieces in the reference, and how many of them the researcher had corrected; the others
    /// were marked as reviewed as they stood.
    pub pieces: u32,
    pub corrected: u32,
    /// The document's pieces that are no reference, neither corrected nor reviewed (numbered
    /// from 1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<u32>,
}

impl ProvenanceReference {
    pub fn of(snapshot: &crate::Snapshot) -> Self {
        Self {
            snapshot_id: snapshot.id.clone(),
            job_id: snapshot.job_id,
            setup_id: snapshot.setup_id,
            source_id: snapshot.source_id,
            frozen_at: snapshot.created_at,
            sha256: snapshot.sha256.clone(),
            pieces: snapshot.parts.len() as u32,
            corrected: snapshot.parts.iter().filter(|p| p.corrected).count() as u32,
            missing: snapshot.missing.clone(),
        }
    }
}

/// A page read after the researcher's preparation (#53), or turned upright as its file says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenancePrepared {
    /// The page's number in the source, as the export numbers it.
    pub page: u32,
    /// The name and SHA-256 of the file it was read from, and which of its pages it is.
    pub file_name: String,
    pub sha256: String,
    pub frame: u32,
    /// Quarter turns clockwise, then the part kept and the fold, in ten-thousandths: see
    /// `kalamu_core::prepared` for the order and the coordinates.
    pub preparation: crate::Preparation,
    /// The file's own turn, not the researcher's doing ([`crate::PreparedPage::by_file`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub by_file: bool,
}

/// Items one list answer holds that the researcher wrote, not the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceListed {
    /// The page or segment, numbered as in the export.
    pub part: u32,
    /// The field's key.
    pub field: String,
    pub items: Vec<String>,
}

/// The quotations of one cited field in one part, as the model's answer was checked against
/// the text: the researcher's removals are in the files, not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceCited {
    /// The page or segment, numbered as in the export.
    pub part: u32,
    /// The field's key.
    pub field: String,
    /// The quotations the model gave, each looked for in the text.
    pub checked: u32,
    /// Those not found, left out.
    pub left_out: u32,
    /// The model's entries left out because none of their quotations was found.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[ts(optional, as = "Option<u32>")]
    pub entries_left_out: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A project document a source is, as provenance records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceDocument {
    pub project_id: ProjectId,
    /// Absent, like the title, the citation key and the description, for a result read from a
    /// pseudonymised copy ([`ProvenanceDocument::unnamed`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub project_name: Option<String>,
    pub document_id: DocumentId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// Since when its project is kept on this computer (#282), when it is: its documents are
    /// read only by engines on this computer from then on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub kept_here: Option<crate::Timestamp>,
    /// The citation key of its reference in the researcher's library, when it has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub citation_key: Option<String>,
    /// Each part of its source's description as it stands: the document's own, or else the
    /// project's. Supplied by the researcher, never by a model.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub description: BTreeMap<DescriptionField, ProvenanceDescribed>,
}

impl ProvenanceDocument {
    /// The document without anything that could name the person it is about, for a result read
    /// from a pseudonymised copy: its ids alone, which only this computer's Kalamu can follow.
    pub fn unnamed(self) -> Self {
        Self {
            project_name: None,
            title: None,
            citation_key: None,
            description: BTreeMap::new(),
            ..self
        }
    }
}

/// A part of a source's description, and where it came from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceDescribed {
    pub value: String,
    pub from: DescribedBy,
}

/// The project documents a job's source is, for the files written from its results. The engine
/// records them and never organises a project: all it has written there is the tie of a job it
/// makes itself, for a step of a run started from the project.
pub trait SourceDocuments: Send + Sync {
    fn documents(
        &self,
        job: JobId,
        source: SourceId,
    ) -> Result<Vec<ProvenanceDocument>, StoreError>;

    /// The projects kept on this computer as they stand, with what tells their material:
    /// what the engine asks before it creates or starts work that would leave the computer.
    /// None by default.
    fn kept_here(&self) -> Result<crate::KeptHere, StoreError> {
        Ok(crate::KeptHere::default())
    }

    /// The documents of `project` and the job sources each is tied to, as they stand: what the
    /// engine asks before a text read from them leaves the computer, since a document of this
    /// project may be a document of one kept on it too. None by default.
    fn material(
        &self,
        _project: ProjectId,
    ) -> Result<(Vec<crate::Document>, Vec<crate::DocumentLink>), StoreError> {
        Ok((Vec::new(), Vec::new()))
    }

    /// Ties the job of a run's step to the documents of the project the run was started from, as
    /// a job started from the project is tied. Asked once, as the job is made and before it
    /// starts, so one the researcher takes out of the project later stays out. Nothing by default.
    fn tie(
        &self,
        _project: ProjectId,
        _job: JobId,
        _collection: Option<CollectionId>,
    ) -> Result<(), ProjectError> {
        Ok(())
    }
}

/// Where a result stands in the workflow run that produced it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceWorkflow {
    pub run_id: crate::RunId,
    pub workflow_id: String,
    pub name: String,
    /// The definition's version when the run started.
    pub version: u32,
    /// This step, and how many the run has, numbered from 1.
    pub step: u32,
    pub steps: u32,
    pub step_name: String,
    /// The step whose corrected text this one read (numbered from 1); none when it read the
    /// run's files. `source.derived_from` names the snapshot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reads: Option<u32>,
    /// The researcher's go-ahead on the step read, when one was given: after a review, or to
    /// go on although some of its pieces were not read (`partial`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub approval: Option<crate::Approval>,
}

/// Answers billed but not kept, as provenance records them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceRefused {
    pub answers: u32,
    pub usage: Usage,
    pub cost_usd: Option<f64>,
}

/// A passage corrected by a model at the researcher's request, as provenance records it: who
/// proposed it, with what prompt, and that the researcher accepted it (edited or as it was).
/// The texts themselves are in the files, as corrections are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenancePassage {
    /// The page or segment, numbered as in the export.
    pub piece: u32,
    pub provider: ProviderId,
    /// For a server of the researcher's own, its name and address, as for the document's
    /// [`Provenance::server`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    pub model: String,
    /// The exact model where its name does not tell it: the version its provider named in the
    /// answer, or the digest its server gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model_version: Option<String>,
    pub prompt: ProvenancePrompt,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub request: Vec<RequestSetting>,
    /// Characters of the passage, and of the context sent on each side of it.
    pub passage_chars: u32,
    pub context_chars: u32,
    /// The researcher changed the model's proposal before accepting it.
    pub edited: bool,
    pub cost_usd: Option<f64>,
    pub asked_at: Timestamp,
    pub accepted_at: Timestamp,
}

/// A region the researcher drew or adjusted, as provenance records it: where it is, who placed
/// it and what it adjusts. Whether it has text, not the text itself, as for passages: a methods
/// note can be shared without what the researcher wrote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceRegion {
    pub id: String,
    /// The page's number in the source, from 1.
    pub page: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub half: Option<crate::PageHalf>,
    /// Fractions of the page, or of its half, from its top-left corner.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub origin: crate::RegionOrigin,
    /// The engine's region whose box it replaces: the stored result's cache key and the
    /// region's id there. None for a region drawn on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub adjusts: Option<crate::AdjustedRegion>,
    pub has_text: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ProvenanceRegion {
    pub fn of(region: &crate::DrawnRegion) -> Self {
        Self {
            id: region.id.clone(),
            page: region.page,
            half: region.half,
            x: region.x,
            y: region.y,
            width: region.width,
            height: region.height,
            origin: crate::RegionOrigin::Manual,
            adjusts: region.adjusts.clone(),
            has_text: !region.text.trim().is_empty(),
            created_at: region.created_at,
            updated_at: region.updated_at,
        }
    }
}

/// Where an accepted reading of a region went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum ReadingPlace {
    /// The text of a region the researcher drew.
    Region,
    /// The page's text, in place of the words the region holds there.
    Text,
}

/// A region read again by a model at the researcher's request and accepted, as provenance
/// records it: which region, who read it, with what prompt, where the reading went and whether
/// the researcher changed it. Not the text, which is in the files or in the region.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceRegionReading {
    /// The page's number in the source, from 1.
    pub page: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub half: Option<crate::PageHalf>,
    /// The region read: a drawn region's id, or an engine's.
    pub region: String,
    /// The part of the page sent, in fractions of the page or of its half.
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub provider: ProviderId,
    /// For a server of the researcher's own, its name and address, as for the document's
    /// [`Provenance::server`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    pub model: String,
    /// The exact model where its name does not tell it: the version its provider named in the
    /// answer, or the digest its server gave.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub model_version: Option<String>,
    pub prompt: ProvenancePrompt,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub request: Vec<RequestSetting>,
    pub went_to: ReadingPlace,
    /// The model's reading stopped before its end, so what the region holds last may be missing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub truncated: bool,
    /// The researcher changed the model's reading before accepting it.
    pub edited: bool,
    pub cost_usd: Option<f64>,
    pub asked_at: Timestamp,
    pub accepted_at: Timestamp,
}

/// A table of contents' second step, as provenance records it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceMerge {
    pub provider: ProviderId,
    /// For a server of the researcher's own, its name and address, as for the document's
    /// [`Provenance::server`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub server: Option<ServerRecord>,
    pub model: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub model_versions: Vec<String>,
    /// Where the pieces' readings were combined and by what exact model, as for the
    /// document's [`Provenance::read_on`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_on: Option<crate::ReadOn>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub request: Vec<RequestSetting>,
    pub prompt: ProvenancePrompt,
    /// This step's share of the document's `usage` and `cost_usd`; the rest is the reading of
    /// the pages.
    #[serde(default)]
    pub usage: Usage,
    #[serde(default)]
    pub cost_usd: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct GeneratorInfo {
    pub name: String,
    pub version: String,
    /// The interface that wrote the file when it was not the app's window: `command line` for
    /// `kalamu-cli` (#345). Absent for the app, and in files written before it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub interface: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceSource {
    pub file_name: String,
    pub sha256: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    /// A YouTube video's address: what was read, since there is no file to keep; or the IIIF
    /// manifest a document of pages was fetched from, each page's canvas under `pages`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub url: Option<String>,
    /// The video's title, as YouTube gave it when the link was added.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub title: Option<String>,
    /// When the provider first read the video at that address; it may change or be removed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub read_at: Option<Timestamp>,
    /// The text read is a pseudonymised copy, or was read from one: names replaced by the
    /// project's dictionary. The original is then named nowhere in this file.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub pseudonymised: bool,
    /// For text frozen from an earlier result: which result, and how much of it the researcher
    /// had checked when it was frozen. `sha256` above is the frozen text's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub derived_from: Option<ProvenanceDerived>,
    /// For a document of image files, its pages in the order read: each file where it lies,
    /// its hash and identity, and the number of the first page it holds. `sha256` above is the
    /// hash of these files' contents in this order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ProvenancePage>>")]
    pub pages: Vec<ProvenancePage>,
}

/// One file of a document of image files, as `provenance.json` records it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenancePage {
    /// The document's page this file begins, numbered from 1 as in the files written.
    pub page: u32,
    #[serde(flatten)]
    pub file: crate::PageFile,
}

impl ProvenancePage {
    /// A document's pages, each with the number of its first page.
    pub fn of(pages: &[crate::PageFile]) -> Vec<Self> {
        let mut first = 1;
        pages
            .iter()
            .map(|file| {
                let page = Self {
                    page: first,
                    file: file.clone(),
                };
                first += file.frames.max(1);
                page
            })
            .collect()
    }
}

/// The earlier result a source's text was frozen from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenanceDerived {
    pub snapshot_id: String,
    pub job_id: crate::JobId,
    pub setup_id: crate::SetupId,
    pub source_id: crate::SourceId,
    pub task: Task,
    /// The original the earlier result was read from; absent for a pseudonymised copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub original_path: Option<String>,
    pub frozen_at: Timestamp,
    /// Pieces in the frozen text, and how many the researcher had reviewed or corrected.
    pub pieces: u32,
    pub reviewed: u32,
    pub corrected: u32,
    /// Pieces left out, failed or not yet read (numbered from 1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<u32>,
    /// For a document unit's pages: the unit as it was read, its pages numbered as in the
    /// original. `pieces` and `reviewed` then count those pages in the table of contents.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub unit: Option<crate::FrozenUnit>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProvenancePrompt {
    pub preset_id: Option<String>,
    pub preset_name: String,
    /// The full text sent to the model, so results stay reproducible after a preset changes.
    pub text: String,
    pub user_prompt: String,
    /// SHA-256 of `text` followed by `user_prompt`.
    pub sha256: String,
    /// For an analysis, the fields asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<crate::AnalysisSchema>,
}

impl ProvenancePrompt {
    /// Whether nothing was asked of any model: every prompt recorded has its SHA-256, an empty
    /// one too.
    pub fn is_none(&self) -> bool {
        self.sha256.is_empty()
    }

    pub fn from_snapshot(prompt: &crate::PromptSnapshot) -> Self {
        Self {
            preset_id: prompt.preset_id.clone(),
            preset_name: prompt.preset_name.clone(),
            text: prompt.text.clone(),
            user_prompt: prompt.user_prompt.clone(),
            sha256: crate::fingerprint::sha256_hex(
                format!("{}\n{}", prompt.text, prompt.user_prompt).as_bytes(),
            ),
            schema: prompt.schema.clone(),
        }
    }
}

/// The request setting that records the resolution a PDF page was drawn at for an engine that
/// reads images only (Tesseract), as `300 dpi`: kept with each result, so ALTO measures the page
/// as it was read. Results stored before it was recorded have none, and were drawn at 300 dpi.
pub const PAGE_RESOLUTION: &str = "page_resolution";

/// The resolution a result's page was drawn at, from its request settings ([`PAGE_RESOLUTION`]).
pub fn page_resolution(request: &[RequestSetting]) -> Option<f32> {
    request
        .iter()
        .find(|setting| setting.name == PAGE_RESOLUTION)
        .and_then(|setting| setting.value.trim_end_matches(" dpi").parse().ok())
        .filter(|dpi: &f32| dpi.is_finite() && *dpi > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resolution_a_page_was_drawn_at_is_read_back() {
        let drawn = |value: &str| vec![RequestSetting::new(PAGE_RESOLUTION, value)];
        assert_eq!(page_resolution(&drawn("300 dpi")), Some(300.0));
        assert_eq!(page_resolution(&drawn("241.32 dpi")), Some(241.32));
        assert_eq!(page_resolution(&drawn("none")), None);
        assert_eq!(page_resolution(&[RequestSetting::new("engine", "x")]), None);
    }
}
