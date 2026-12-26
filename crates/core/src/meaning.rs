//! What the search by meaning and the map of a project's documents keep: each passage's text cut
//! into chunks, each chunk's vector from one embedding model, in a local index that is only ever
//! derived from the store; and, in the job database, which model each project uses, whether the
//! researcher agreed to send its text, and what each preparation cost.
//!
//! The vector index is a cache like the word search's [`SearchIndex`](crate::SearchIndex): every
//! chunk carries the stamp of the passage it was cut from and a hash of its text, and a chunk
//! whose passage changed is never searched nor mapped. Losing the file loses only what embedding
//! the text again costs. Vectors of two models, or of two lengths of one model, are never
//! compared: each lives in its own [`EmbeddingSpace`].

use std::ops::ControlFlow;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    DocumentId, EmbeddingModel, JobId, PassageKey, ProjectId, ProviderId, StoreError, Timestamp,
};

/// One model at one length of vector: the vectors that can be compared with each other.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmbeddingSpace {
    pub provider: ProviderId,
    /// The model's id; for a model whose provider gives a version (a server of the
    /// researcher's own, whose names a model pulled again keeps), the id, `@` and the version's
    /// [`VERSION_LENGTH`] hexadecimal digits ([`EmbeddingSpace::versioned`]), so that the
    /// vectors of a model and of the one that replaced it under its name are never compared.
    /// Kept as one string, so the job database and the vector index store it as before.
    pub model: String,
    pub dimensions: u32,
}

/// The hexadecimal digits of a version kept in a space's model: as many as Ollama shows of a
/// model's digest (`ollama list`'s `ID`).
pub const VERSION_LENGTH: usize = 12;

impl EmbeddingSpace {
    /// The model's space at the first length it lists; none for a model listing no length.
    pub fn of(model: &EmbeddingModel) -> Option<Self> {
        Some(Self {
            provider: model.provider.clone(),
            model: model.id.clone(),
            dimensions: *model.dimensions.first()?,
        })
    }

    /// The model's space as its provider gives the model now: [`EmbeddingSpace::of`], its
    /// model followed by `@` and the version's first [`VERSION_LENGTH`] digits, in lower case.
    /// A version that is not at least that many hexadecimal digits (`sha256:` before them is
    /// read past) is not kept: the space is the model's alone.
    pub fn versioned(model: &EmbeddingModel, version: Option<&str>) -> Option<Self> {
        let mut space = Self::of(model)?;
        if let Some(short) = version.and_then(short_version) {
            space.model = format!("{}@{short}", model.id);
        }
        Some(space)
    }

    /// The model's id, without the version a space may carry.
    pub fn model_id(&self) -> &str {
        match self.model.rsplit_once('@') {
            Some((id, version))
                if !id.is_empty()
                    && version.len() == VERSION_LENGTH
                    && version
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) =>
            {
                id
            }
            _ => &self.model,
        }
    }

    /// Whether `model` is this space's model, whatever version of it the space holds.
    pub fn is_model(&self, model: &EmbeddingModel) -> bool {
        self.provider == model.provider && self.model_id() == model.id
    }
}

/// A digest's first [`VERSION_LENGTH`] hexadecimal digits, in lower case.
fn short_version(version: &str) -> Option<String> {
    let digits = version.trim();
    let digits = digits.strip_prefix("sha256:").unwrap_or(digits);
    let short: String = digits.chars().take(VERSION_LENGTH).collect();
    (short.len() == VERSION_LENGTH && short.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| short.to_ascii_lowercase())
}

/// One chunk of a passage's text with its vector.
#[derive(Debug, Clone, PartialEq)]
pub struct ChunkVector {
    pub key: PassageKey,
    /// Its place among the passage's chunks, from 0.
    pub chunk: u32,
    /// How many chunks the passage has; 0 for a passage with nothing worth embedding, kept as
    /// one row without a vector so that it is not taken for one never seen.
    pub of: u32,
    /// The passage's stamp when it was cut, as the word search stamps it.
    pub stamp: String,
    /// A hash of the passage's text and of how it was cut: a passage whose stamp changed but
    /// whose text did not (a page marked reviewed) keeps its vectors.
    pub content: String,
    /// Where the chunk stands in the passage's text, in characters: `[start, end)`.
    pub start: u32,
    pub end: u32,
    /// Of length 1; empty for a passage with nothing worth embedding.
    pub vector: Vec<f32>,
}

/// Where a chunk's vector stands, without its numbers: what a search keeps beside the block of
/// vectors it holds in memory ([`VectorIndex::each_vector`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorPlace {
    pub key: PassageKey,
    /// The passage's stamp when it was cut.
    pub stamp: String,
    /// Where the chunk stands in the passage's text, in characters: `[start, end)`.
    pub start: u32,
    pub end: u32,
}

/// What the index holds of one chunk, without its vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkStamp {
    pub key: PassageKey,
    pub chunk: u32,
    pub of: u32,
    pub stamp: String,
    pub content: String,
}

/// Kind of non-text media stored in the vector index for multimodal search by meaning (#475).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum MediaKind {
    Image,
    Audio,
    Video,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "image" => Some(Self::Image),
            "audio" => Some(Self::Audio),
            "video" => Some(Self::Video),
            _ => None,
        }
    }
}

/// One embedded image, PDF page, audio window or video segment in the vector index (#475).
#[derive(Debug, Clone, PartialEq)]
pub struct MediaVector {
    pub document_id: DocumentId,
    /// SHA-256 hex digest of the original file when embedded; vectors of another digest are stale.
    pub sha256: String,
    pub kind: MediaKind,
    /// 0-based part index: page index for images/PDFs, window index for audio/video.
    pub part: u32,
    /// Total parts for this document source.
    pub of: u32,
    /// 1-based page number for images and PDFs; `None` for audio/video.
    pub page: Option<u32>,
    /// Start of the window in milliseconds for audio/video; `None` for images/PDFs.
    pub start_ms: Option<u64>,
    /// End of the window in milliseconds for audio/video; `None` for images/PDFs.
    pub end_ms: Option<u64>,
    /// Unit-length vector in the same [`EmbeddingSpace`] as text chunks.
    pub vector: Vec<f32>,
}

/// Which part of which file a media vector is of, without its numbers: what the index lends
/// beside them, one part at a time ([`VectorIndex::each_media`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaPlace<'a> {
    pub document_id: DocumentId,
    /// The file's digest when embedded, as in [`MediaVector`].
    pub sha256: &'a str,
    pub kind: MediaKind,
    pub part: u32,
    pub page: Option<u32>,
    pub start_ms: Option<u64>,
    pub end_ms: Option<u64>,
}

/// What the index holds of one media part, without its vector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaStamp {
    pub document_id: DocumentId,
    pub sha256: String,
    pub kind: MediaKind,
    pub part: u32,
    pub of: u32,
}

/// How much of a space the index holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpaceSize {
    pub space: EmbeddingSpace,
    /// Chunks with a vector.
    pub chunks: u32,
    /// What their vectors take on disk, about.
    #[ts(type = "number")]
    pub bytes: u64,
}

/// The vector index, a file of its own beside the job database and the word search's index:
/// losing it loses only what embedding again costs.
pub trait VectorIndex: Send + Sync {
    /// What the index holds of a job's passages in `space`.
    fn stamps(&self, space: &EmbeddingSpace, job: JobId) -> Result<Vec<ChunkStamp>, StoreError>;
    /// Writes chunks, all at once. A passage's chunks of another content are removed first, and
    /// those kept take the stamp written.
    fn put(&self, space: &EmbeddingSpace, chunks: &[ChunkVector]) -> Result<(), StoreError>;
    /// Gives a passage's chunks of `content` a new stamp: its text did not change.
    fn restamp(
        &self,
        space: &EmbeddingSpace,
        key: &PassageKey,
        content: &str,
        stamp: &str,
    ) -> Result<(), StoreError>;
    /// Removes passages' chunks in every space.
    fn remove_passages(&self, keys: &[PassageKey]) -> Result<(), StoreError>;
    /// Every chunk of `jobs` in `space` that has a vector.
    fn vectors(
        &self,
        space: &EmbeddingSpace,
        jobs: &[JobId],
    ) -> Result<Vec<ChunkVector>, StoreError>;
    /// Every chunk of `jobs` in `space` that has a vector, handed to `visit` one at a time, in
    /// the order [`VectorIndex::vectors`] lists them: where it stands, and its numbers, lent
    /// for the call. What fills a block of vectors without every chunk held at once beside it.
    fn each_vector(
        &self,
        space: &EmbeddingSpace,
        jobs: &[JobId],
        visit: &mut dyn FnMut(VectorPlace, &[f32]),
    ) -> Result<(), StoreError> {
        for c in self.vectors(space, jobs)? {
            let place = VectorPlace {
                key: c.key,
                stamp: c.stamp,
                start: c.start,
                end: c.end,
            };
            visit(place, &c.vector);
        }
        Ok(())
    }
    /// At most how many chunks [`VectorIndex::each_vector`] hands over for `jobs` in `space`,
    /// for room to be made for them once; 0 from an index that does not count them.
    fn vectors_at_most(
        &self,
        _space: &EmbeddingSpace,
        _jobs: &[JobId],
    ) -> Result<usize, StoreError> {
        Ok(0)
    }
    /// The jobs that have chunks, so that those of deleted jobs can be forgotten.
    fn indexed_jobs(&self) -> Result<Vec<JobId>, StoreError>;
    fn forget_job(&self, job: JobId) -> Result<(), StoreError>;
    /// Each space holding chunks of `jobs`, with their size.
    fn spaces(&self, jobs: &[JobId]) -> Result<Vec<SpaceSize>, StoreError>;
    /// Removes the chunks of `jobs` in `space`.
    fn remove_space(&self, space: &EmbeddingSpace, jobs: &[JobId]) -> Result<(), StoreError>;
    /// A number that changes whenever the index is written, for what keeps its vectors in
    /// memory between two searches.
    fn generation(&self) -> u64;
    /// What the index holds of `documents`' media parts in `space` (#475).
    fn media_stamps(
        &self,
        _space: &EmbeddingSpace,
        _documents: &[DocumentId],
    ) -> Result<Vec<MediaStamp>, StoreError> {
        Ok(Vec::new())
    }
    /// Writes embedded media parts, removing any stale vectors of another `sha256` for the same
    /// document and kind first (#475).
    fn put_media(&self, _space: &EmbeddingSpace, _items: &[MediaVector]) -> Result<(), StoreError> {
        Ok(())
    }
    /// Every media vector of `documents` in `space` (#475), stale ones included, handed to
    /// `visit` one at a time and in no order to count on: what it is of, and its numbers, both
    /// lent for the call. A collection's pages are so compared without ever being held together
    /// (#639). `visit` ends the reading with [`ControlFlow::Break`]; the index is busy while it
    /// runs, so it must not ask the index anything.
    fn each_media(
        &self,
        _space: &EmbeddingSpace,
        _documents: &[DocumentId],
        _visit: &mut dyn FnMut(MediaPlace<'_>, &[f32]) -> ControlFlow<()>,
    ) -> Result<(), StoreError> {
        Ok(())
    }
    /// The documents that have media vectors, so that those of deleted ones can be removed.
    fn media_documents(&self) -> Result<Vec<DocumentId>, StoreError> {
        Ok(Vec::new())
    }
    /// Removes all media vectors of a deleted document across every space (#475).
    fn remove_media_document(&self, _document: DocumentId) -> Result<(), StoreError> {
        Ok(())
    }
    /// Removes media vectors of `documents` in `space` (#475).
    fn remove_media_space(
        &self,
        _space: &EmbeddingSpace,
        _documents: &[DocumentId],
    ) -> Result<(), StoreError> {
        Ok(())
    }
    /// Count and approximate vector bytes of media items for `documents` in `space` (#475).
    fn media_space_count(
        &self,
        _space: &EmbeddingSpace,
        _documents: &[DocumentId],
    ) -> Result<(u32, u64), StoreError> {
        Ok((0, 0))
    }
}

/// The model a project's search by meaning and map use, as the researcher chose it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SpaceChoice {
    pub project_id: ProjectId,
    pub space: EmbeddingSpace,
    pub chosen_at: Timestamp,
    /// When the researcher agreed to send the project's text, and then its questions, to the
    /// model's provider; none until they did, and always for a model run on this computer.
    pub consented_at: Option<Timestamp>,
    /// Questions embedded with it so far, and what they were billed.
    pub queries: u32,
    #[ts(type = "number")]
    pub query_tokens: u64,
    pub query_cost_usd: Option<f64>,
}

/// Where a preparation stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum EmbeddingRunState {
    Running,
    /// Paused by the researcher: what was embedded is kept, the rest waits.
    Paused,
    /// Cancelled by the researcher: what was embedded is kept.
    Cancelled,
    /// The app closed or stopped while it ran: what was embedded is kept.
    Interrupted,
    Failed,
    Done,
}

/// One preparation of a project's text for the search by meaning, and what it cost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EmbeddingRun {
    /// Given by the store; 0 before it is recorded.
    #[ts(type = "number")]
    pub id: i64,
    pub project_id: ProjectId,
    pub space: EmbeddingSpace,
    pub state: EmbeddingRunState,
    /// Chunks embedded so far.
    pub chunks: u32,
    /// Tokens billed so far, as the provider said.
    #[ts(type = "number")]
    pub tokens: u64,
    /// US dollars, from the model's price; none for a model run on this computer or a price
    /// the catalogue does not know.
    pub cost_usd: Option<f64>,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    /// Why it failed, as an id the interface translates.
    pub error: Option<String>,
    /// What the provider said of it, shown beside the sentence: the reason a refusal gives.
    #[serde(default)]
    pub detail: Option<String>,
}

/// What the job database keeps of the search by meaning: each project's model, consent and
/// preparations. Kept apart from [`JobStore`](crate::JobStore) so that the engine's jobs and this
/// work stay separate, and in the same database so the cost outlives the vector index.
pub trait EmbeddingLog: Send + Sync {
    /// The project's current model, the last one chosen.
    fn current_space(&self, project: ProjectId) -> Result<Option<SpaceChoice>, StoreError>;
    /// Makes `space` the project's model; its consent, if given before, still holds.
    fn choose_space(
        &self,
        project: ProjectId,
        space: &EmbeddingSpace,
        at: Timestamp,
    ) -> Result<SpaceChoice, StoreError>;
    /// Records the researcher's consent to send the project's text to `space`'s provider.
    fn consent(
        &self,
        project: ProjectId,
        space: &EmbeddingSpace,
        at: Timestamp,
    ) -> Result<(), StoreError>;
    /// Withdraws every project's consent to send its text to `provider`: a server of the
    /// researcher's own whose address changed, or that was removed, is asked consent for again.
    /// Returns how many choices lost it.
    fn withdraw_consent(&self, provider: &ProviderId) -> Result<u32, StoreError>;
    /// Adds a question embedded with `space` to what it cost.
    fn add_query(
        &self,
        project: ProjectId,
        space: &EmbeddingSpace,
        tokens: u64,
        cost_usd: Option<f64>,
    ) -> Result<(), StoreError>;
    /// Records a new run and returns its id.
    fn start_run(&self, run: &EmbeddingRun) -> Result<i64, StoreError>;
    /// Writes a run's counts, state and end.
    fn update_run(&self, run: &EmbeddingRun) -> Result<(), StoreError>;
    /// A project's runs, newest first.
    fn embedding_runs(&self, project: ProjectId) -> Result<Vec<EmbeddingRun>, StoreError>;
    /// Marks the runs left running by a crash or a close as interrupted; returns how many.
    fn mark_running_runs_interrupted(&self) -> Result<u32, StoreError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str) -> EmbeddingModel {
        EmbeddingModel {
            id: id.into(),
            provider: ProviderId::new("own-0000abcd"),
            name: id.into(),
            dimensions: vec![768],
            max_chars: 1000,
            input_price: None,
            local: true,
            multilingual: false,
        }
    }

    #[test]
    fn a_version_tells_a_model_pulled_again_from_the_one_before() {
        let gemma = model("embeddinggemma:latest");
        let digest = "85462619ee721b466c5927d109d4cb765861907d5417b9109caebc4e614679f1";
        let space = EmbeddingSpace::versioned(&gemma, Some(digest)).unwrap_or_else(|| panic!());
        assert_eq!(space.model, "embeddinggemma:latest@85462619ee72");
        assert_eq!(space.model_id(), "embeddinggemma:latest");
        assert!(space.is_model(&gemma));
        let pulled = EmbeddingSpace::versioned(&gemma, Some("sha256:0123456789ABCDEF"))
            .unwrap_or_else(|| panic!());
        assert_eq!(pulled.model, "embeddinggemma:latest@0123456789ab");
        assert_ne!(space, pulled);
        assert!(pulled.is_model(&gemma));
        // No version, or one too short to tell: the model's own space.
        assert_eq!(
            EmbeddingSpace::versioned(&gemma, None),
            EmbeddingSpace::of(&gemma)
        );
        assert_eq!(
            EmbeddingSpace::versioned(&gemma, Some("abc")),
            EmbeddingSpace::of(&gemma)
        );
        // A name of its own with an `@` is not cut where no version follows it.
        let odd = EmbeddingSpace::of(&model("me@lab")).unwrap_or_else(|| panic!());
        assert_eq!(odd.model_id(), "me@lab");
        assert!(!space.is_model(&model("embeddinggemma")));
    }
}
