//! A transcript imported from a subtitle file (#674): the file looked at, then made a job that is
//! finished as it is made, and paired with the recording it was made of, then or later. No
//! provider is asked anything and nothing leaves this computer. What the researcher asks of the
//! transcript afterwards (a translation, an analysis) is a job of its own on its text, asked for,
//! priced and agreed to as any other; the recording is no part of it.

use std::path::Path;

use kalamu_core::captions::{CaptionsPreview, lines};
use kalamu_core::{
    CacheKey, CaptionsRefused, FailureReason, ImportedTranscript, InputKind, Job, JobId,
    JobSettings, JobStatus, LanguageChoice, OutputSettings, PieceState, PieceStatus, ProcessOutput,
    RecordingDoubt, Setup, SourceFile, SourceId, StoreError, StoredResult, Task, Timestamp,
};
use kalamu_media::{MediaError, captions};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::setup::build_job;
use crate::{Engine, EngineError};

/// A subtitle file as it is shown to the researcher before it is imported.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct CaptionsLook {
    pub path: String,
    pub file_name: String,
    pub found: CaptionsFound,
    /// The recording that lies beside it under its name, which may be the one it is of.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub recording: Option<RecordingLook>,
}

/// What a file given as subtitles turned out to be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum CaptionsFound {
    /// Subtitles that can be imported.
    Subtitles { preview: Box<CaptionsPreview> },
    /// A file with subtitles that cannot be read, or none: what to put right, and where.
    Refused(CaptionsRefused),
    /// A file that could not be opened.
    Unreadable { reason: FailureReason },
}

/// A recording that may be the one a transcript was made of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RecordingLook {
    pub path: String,
    pub file_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, type = "number")]
    pub duration_ms: Option<u64>,
    /// Why it may be another one's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub doubt: Option<RecordingDoubt>,
}

impl RecordingLook {
    /// The recording an imported transcript is paired with, as [`Engine::look_at_recording`]
    /// shows one.
    pub fn paired_with(transcript: &SourceFile) -> Option<Self> {
        let imported = transcript.imported.as_ref()?;
        let recording = imported.recording.as_ref()?;
        Some(Self::of(recording, imported.captions.end_ms))
    }

    fn of(recording: &SourceFile, subtitles_ms: u64) -> Self {
        Self {
            path: recording.path.clone(),
            file_name: recording.file_name.clone(),
            duration_ms: recording.duration_ms,
            doubt: RecordingDoubt::of(recording.duration_ms, subtitles_ms),
        }
    }
}

/// An imported transcript of a job with the recording it is paired with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PairedRecording {
    pub source_id: SourceId,
    pub recording: RecordingLook,
}

/// Subtitle files to import, as one job.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct CaptionsImport {
    /// What the job is called; a blank name takes the first file's.
    pub name: String,
    pub files: Vec<CaptionsFile>,
    /// The languages spoken, when the researcher says them; otherwise those the files say.
    #[serde(default)]
    #[ts(optional)]
    pub languages: Option<LanguageChoice>,
}

/// One subtitle file to import, and what the researcher said of it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct CaptionsFile {
    pub path: String,
    /// The names it writes among the words that are speakers' ([`CaptionsPreview::names`]).
    #[serde(default)]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub speakers: Vec<String>,
    /// The recording it was made of.
    #[serde(default)]
    #[ts(optional)]
    pub recording: Option<String>,
}

/// Refuses what only a job a model read can do: be started, tried again, compared, or taken as
/// it was asked for.
pub(crate) fn read_by_a_model(job: &Job) -> Result<(), EngineError> {
    if job.is_imported() {
        return Err(EngineError::Imported(job.name.clone()));
    }
    Ok(())
}

impl Engine {
    /// What these subtitle files hold, each looked at alone and nothing kept: what the
    /// researcher checks before importing them. The recording beside each is measured, never
    /// read.
    pub fn look_at_captions(&self, paths: &[impl AsRef<Path>]) -> Vec<CaptionsLook> {
        paths
            .iter()
            .map(|path| self.look_at(path.as_ref()))
            .collect()
    }

    fn look_at(&self, path: &Path) -> CaptionsLook {
        let mut recording = None;
        let found = match captions::open(path) {
            Ok((_, read)) => {
                let preview = read.preview();
                recording = captions::recording_beside(path)
                    .and_then(|beside| self.look_at_recording(&beside, preview.end_ms).ok());
                CaptionsFound::Subtitles {
                    preview: Box::new(preview),
                }
            }
            Err(MediaError::Captions(refused)) => CaptionsFound::Refused(refused),
            Err(e) => CaptionsFound::Unreadable { reason: e.reason() },
        };
        CaptionsLook {
            path: path.display().to_string(),
            file_name: file_name(path),
            found,
            recording,
        }
    }

    /// A recording the researcher chose for subtitles whose last ends at `subtitles_ms`: how
    /// long it is, and whether it may be another one's.
    pub fn look_at_recording(
        &self,
        path: &Path,
        subtitles_ms: u64,
    ) -> Result<RecordingLook, EngineError> {
        if !is_recording(InputKind::from_path(path)) {
            return Err(EngineError::NotARecording(file_name(path)));
        }
        let duration_ms = kalamu_media::recording_length(path, self.config.ffmpeg.as_ref())?;
        Ok(RecordingLook {
            path: path.display().to_string(),
            file_name: file_name(path),
            duration_ms,
            doubt: RecordingDoubt::of(duration_ms, subtitles_ms),
        })
    }

    /// Imports subtitle files as one finished job: each a source with its transcript, cut into
    /// parts as a long recording's is, its times as the file has them. Nothing is written beside
    /// the files. All of them or none: one that cannot be read refuses the import, saying where.
    pub fn import_captions(&self, new: CaptionsImport) -> Result<Job, EngineError> {
        if new.files.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        let now = Timestamp::now();
        let mut sources = Vec::with_capacity(new.files.len());
        let mut transcripts = Vec::with_capacity(new.files.len());
        for file in &new.files {
            let path = Path::new(&file.path);
            let (mut source, read) = captions::open(path).map_err(|e| match e {
                MediaError::Captions(refused) => EngineError::Captions {
                    file: file_name(path),
                    refused,
                },
                e => e.into(),
            })?;
            let read = read.with_speakers(&file.speakers);
            let recording = file.recording.as_deref();
            source.imported = Some(Box::new(ImportedTranscript {
                captions: read.imported(now, &file.speakers),
                recording: recording
                    .map(|path| self.recording(Path::new(path)).map(Box::new))
                    .transpose()?,
            }));
            transcripts.push(lines::parts(&read.cues));
            sources.push(source);
        }
        let languages = new.languages.unwrap_or_else(|| said(&sources));
        let name = Some(new.name.trim()).filter(|name| !name.is_empty());
        let name = name.map_or_else(|| stem(&sources[0].file_name), str::to_string);
        let mut job = build_job(
            name,
            Task::AudioTranscription,
            sources,
            vec![Setup::imported()],
            JobSettings {
                languages,
                ..JobSettings::default()
            },
            OutputSettings::default(),
        );
        job.status = JobStatus::Completed;
        self.settle_labels(&mut job, None)?;
        let (mut pieces, mut results) = (Vec::new(), Vec::new());
        for (source, parts) in job.sources.iter().zip(transcripts) {
            for (index, part) in (0..).zip(parts) {
                let key = CacheKey::imported(job.id, source.id, &part.piece);
                pieces.push(PieceState {
                    job_id: job.id,
                    setup_id: job.setups[0].id,
                    source_id: source.id,
                    index,
                    piece: part.piece,
                    status: PieceStatus::Done,
                    cache_key: Some(key.0.clone()),
                    error: None,
                    reason: None,
                    attempts: 0,
                    updated_at: now,
                    alone: false,
                });
                results.push(StoredResult {
                    cache_key: key.0,
                    provider: job.setups[0].provider.clone(),
                    model: String::new(),
                    output: ProcessOutput {
                        text: part.text,
                        segments: part.lines,
                        ..ProcessOutput::default()
                    },
                    request: Vec::new(),
                    cost_usd: None,
                    duration_ms: 0,
                    created_at: now,
                    read_on: None,
                });
            }
        }
        self.store.create_finished_job(&job, &pieces, &results)?;
        Ok(job)
    }

    /// Pairs `recording` with the transcript imported as `source` in the job, in place of any
    /// other; `None` takes it away. The transcript and its times stay as they are. Returns the
    /// recording as it was found, with why it may be another one's. A project kept on this
    /// computer that has either has both from then on: a job sending the other is paused.
    pub fn pair_recording(
        &self,
        job: JobId,
        source: SourceId,
        recording: Option<&Path>,
    ) -> Result<Option<RecordingLook>, EngineError> {
        let found = self.store.job(job)?;
        let transcript = found
            .source(source)
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        let Some(imported) = &transcript.imported else {
            return Err(EngineError::NotImported(transcript.file_name.clone()));
        };
        let recording = recording.map(|path| self.recording(path)).transpose()?;
        self.store.set_recording(job, source, recording.as_ref())?;
        if recording.is_some() {
            self.pause_kept_jobs();
        }
        let ends = imported.captions.end_ms;
        Ok(recording.map(|recording| RecordingLook::of(&recording, ends)))
    }

    /// The job's imported transcripts that are paired with a recording, each with its own;
    /// none for a job that a model read.
    pub fn paired_recordings(&self, job: JobId) -> Result<Vec<PairedRecording>, EngineError> {
        let job = self.store.job(job)?;
        let paired = job.sources.iter().filter_map(|source| {
            Some(PairedRecording {
                source_id: source.id,
                recording: RecordingLook::paired_with(source)?,
            })
        });
        Ok(paired.collect())
    }

    /// The recording at `path`, with its fingerprint, for an imported transcript.
    fn recording(&self, path: &Path) -> Result<SourceFile, EngineError> {
        if !is_recording(InputKind::from_path(path)) {
            return Err(EngineError::NotARecording(file_name(path)));
        }
        Ok(kalamu_media::inspect(path, self.config.ffmpeg.as_ref())?)
    }
}

fn is_recording(kind: Option<InputKind>) -> bool {
    matches!(kind, Some(InputKind::Audio | InputKind::Video))
}

/// The languages the files say they are in, each once; left to be found when none says.
fn said(sources: &[SourceFile]) -> LanguageChoice {
    let mut codes = Vec::new();
    for source in sources {
        let language = source
            .imported
            .as_ref()
            .and_then(|i| i.captions.language.clone());
        codes.extend(language.filter(|code| !codes.contains(code)));
    }
    match codes.is_empty() {
        true => LanguageChoice::Auto,
        false => LanguageChoice::Explicit(codes),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn stem(file_name: &str) -> String {
    crate::source_stem(file_name, "transcript")
}
