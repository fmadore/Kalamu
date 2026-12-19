//! How long a recording's pieces are, and so how many it is cut into: twenty minutes, or four
//! fifths of a model's limit when it is shorter, so the last piece may run a quarter over; and,
//! without speakers, four fifths of the longer reach a model has then (Gemini Transcribe 1),
//! only when the pieces are written in Opus. The job's plan cuts at that length; New job counts
//! the pieces at it, before the pauses are known.

use kalamu_core::{InputKind, Job, ProviderId, Setup, SetupOptions, SourceFile, SourceId, Task};
use serde::Serialize;
use ts_rs::TS;

use crate::{Engine, EstimateRequest, piece};

/// How many pieces a recording of a job about to be made is sent in, with the set-ups chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct RecordingPieces {
    pub source_id: SourceId,
    pub pieces: u32,
    /// The length each is cut at, in minutes (the last may run a quarter over).
    pub piece_minutes: u32,
}

/// A recording's pieces when it is cut every `length` milliseconds; none for anything else, or
/// a recording whose length is not known. A video in a quick decision is sent whole, never cut.
fn count(task: Task, source: &SourceFile, length: u64) -> Option<u32> {
    match source.kind {
        InputKind::Audio => source
            .duration_ms
            .map(|ms| kalamu_media::plan(ms, &[], length).len() as u32),
        InputKind::Video if task != Task::QuickDecision => source
            .duration_ms
            .map(|ms| kalamu_media::plan(ms, &[], length).len() as u32),
        _ => None,
    }
}

impl Engine {
    /// How many pieces a recording is cut into at the usual length, when it is added and no
    /// model is chosen yet. The cuts move to pauses when the job runs, so this is the count
    /// before they are known.
    pub fn recording_pieces(source: &SourceFile) -> Option<u32> {
        count(
            Task::AudioTranscription,
            source,
            kalamu_media::DEFAULT_PIECE_MS,
        )
    }

    /// Each recording's pieces with the set-ups of a job about to be made, for New job's note
    /// and diagram, at the length the job will cut ([`Engine::piece_length`]).
    pub(crate) fn recording_pieces_for(&self, request: &EstimateRequest) -> Vec<RecordingPieces> {
        let length = self.length_for(
            request.task,
            request
                .setups
                .iter()
                .map(|s| (&s.provider, s.model.as_str(), &s.options)),
        );
        request
            .sources
            .iter()
            .filter_map(|source| {
                count(request.task, source, length).map(|pieces| RecordingPieces {
                    source_id: source.id,
                    pieces,
                    piece_minutes: (length / 60_000) as u32,
                })
            })
            .collect()
    }

    /// How long a recording's pieces may be for every set-up of a job.
    pub(crate) fn piece_length(&self, job: &Job) -> u64 {
        self.length_for(
            job.task,
            job.setups
                .iter()
                .map(|s| (&s.provider, s.model.as_str(), &s.options)),
        )
    }

    /// How long a recording's pieces may be for one set-up of a job.
    pub(crate) fn setup_piece_length(&self, task: Task, setup: &Setup) -> u64 {
        let catalog = self.current_catalog();
        self.setup_length(
            &catalog,
            task,
            &setup.provider,
            &setup.model,
            &setup.options,
        )
    }

    /// The length that suits every set-up: the shortest of theirs, twenty minutes when none
    /// is given.
    fn length_for<'a>(
        &self,
        task: Task,
        setups: impl Iterator<Item = (&'a ProviderId, &'a str, &'a SetupOptions)>,
    ) -> u64 {
        let catalog = self.current_catalog();
        let usual = kalamu_media::DEFAULT_PIECE_MS;
        setups
            .map(|(provider, model, options)| {
                self.setup_length(&catalog, task, provider, model, options)
            })
            .min()
            .unwrap_or(usual)
    }

    fn setup_length(
        &self,
        catalog: &kalamu_catalog::Catalog,
        task: Task,
        provider: &ProviderId,
        model: &str,
        options: &SetupOptions,
    ) -> u64 {
        let usual = kalamu_media::DEFAULT_PIECE_MS;
        // A model the catalogue does not know is sent the usual length.
        let Some(info) = catalog.model(provider, model) else {
            return usual;
        };
        let limits = &info.limits;
        // Without speakers, a model that reaches further then (Gemini Transcribe 1) is
        // sent longer pieces than the usual twenty minutes, when they are written in
        // Opus: an hour is about 15 MB of it, and FLAC would weigh ten times that.
        let without = limits
            .max_audio_minutes_without_speakers
            .filter(|_| !options.diarize && self.writes_opus(task, provider, info));
        match (without, limits.max_audio_minutes) {
            (Some(minutes), _) => u64::from(minutes) * 60_000 * 4 / 5,
            (None, Some(minutes)) => (u64::from(minutes) * 60_000 * 4 / 5).min(usual),
            (None, None) => usual,
        }
    }

    /// Whether a set-up's pieces are written in Opus: the bundled FFmpeg has its encoder and
    /// the model takes one of its formats.
    fn writes_opus(
        &self,
        task: Task,
        provider: &ProviderId,
        model: &kalamu_catalog::ModelInfo,
    ) -> bool {
        let (Some(ffmpeg), Ok(provider)) = (self.ffmpeg(), self.provider(provider)) else {
            return false;
        };
        let accepted = piece::accepted_inputs(provider.as_ref(), Some(model), task);
        ffmpeg.choose(&accepted).is_some_and(|f| f.is_opus())
    }
}
