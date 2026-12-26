//! Listening to a recording in the review: the file itself when the player plays it, a
//! converted piece otherwise.

use super::*;

impl Fixture {
    /// A job over one recording named `name`, with one piece from `start_ms` to `end_ms`.
    fn recording_piece(&self, name: &str, start_ms: u64, end_ms: u64) -> (Job, SourceFile) {
        let path = self.dir.path().join(name);
        std::fs::write(&path, tone_wav()).unwrap_or_else(|_| panic!("write recording"));
        let source = kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"));
        self.piece_of(source, start_ms, end_ms)
    }

    /// The same over the recording `source` records.
    fn piece_of(&self, source: SourceFile, start_ms: u64, end_ms: u64) -> (Job, SourceFile) {
        let job = self.new_job_for(
            Task::AudioTranscription,
            vec![source.clone()],
            &["fake-model"],
        );
        self.second_piece(&job, 0, start_ms, end_ms);
        (job, source)
    }

    /// The second piece of the job's recording under one set-up, from `start_ms` to `end_ms`.
    fn second_piece(&self, job: &Job, setup: usize, start_ms: u64, end_ms: u64) {
        self.store
            .upsert_piece(&kalamu_core::PieceState {
                job_id: job.id,
                setup_id: job.setups[setup].id,
                source_id: job.sources[0].id,
                index: 1,
                piece: kalamu_core::PieceRef::Segment {
                    index: 1,
                    start_ms,
                    end_ms,
                },
                status: PieceStatus::Done,
                cache_key: None,
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp(0),
                alone: false,
            })
            .unwrap_or_else(|_| panic!("piece"));
    }
}

#[test]
fn a_recording_the_player_plays_is_heard_from_the_file_itself() {
    let f = fixture();
    let (job, source) = f.recording_piece("interview.mp3", 1_200_000, 2_400_000);
    let audio = f
        .engine
        .piece_audio(job.id, job.setups[0].id, source.id, 1, false)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        audio,
        PieceAudio {
            path: source.path,
            start_ms: 1_200_000,
            end_ms: 2_400_000,
            original: true,
        }
    );
    assert!(
        !f.dir.path().join("listening").exists(),
        "nothing converted"
    );
}

#[test]
fn a_recording_the_player_cannot_play_is_never_offered_as_it_is() {
    // Without FFmpeg it cannot be converted either, so it says so.
    let f = fixture();
    let (job, source) = f.recording_piece("interview.wma", 0, 1_000);
    let err = f
        .engine
        .piece_audio(job.id, job.setups[0].id, source.id, 1, false);
    assert!(matches!(err, Err(EngineError::Media(_))), "{err:?}");
}

#[test]
fn a_converted_piece_is_kept_and_found_again() {
    let Some(ffmpeg) = kalamu_media::Ffmpeg::locate(&[]) else {
        eprintln!("skipped: no FFmpeg on PATH");
        return;
    };
    let f = fixture_with(Some(ffmpeg));
    // As if the player had failed on a WAV it should have played.
    let (job, source) = f.recording_piece("interview.wav", 250, 750);
    let first = f
        .engine
        .piece_audio(job.id, job.setups[0].id, source.id, 1, true)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!first.original);
    assert_eq!(
        (first.start_ms, first.end_ms),
        (0, 0),
        "the copy is the piece"
    );
    assert!(
        first
            .path
            .starts_with(&*f.dir.path().join("listening").to_string_lossy())
    );
    let bytes = std::fs::read(&first.path).unwrap_or_default();
    assert!(bytes.starts_with(b"OggS") || bytes.starts_with(b"RIFF"));
    std::fs::write(&first.path, b"kept").unwrap_or_else(|_| panic!("mark"));
    let again = f
        .engine
        .piece_audio(job.id, job.setups[0].id, source.id, 1, true)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again, first);
    assert_eq!(
        std::fs::read(&again.path).unwrap_or_default(),
        b"kept",
        "not converted twice"
    );
}

/// The copies are named by the recording's fingerprint. A record that gives something else in its
/// place names a copy here too, never a file somewhere else.
#[test]
fn a_piece_is_never_heard_from_outside_the_cache() {
    let f = fixture();
    let (_, mut source) = f.recording_piece("interview.wma", 0, 1_000);
    let listening = f.dir.path().join("listening");
    std::fs::create_dir_all(&listening).unwrap_or_else(|e| panic!("{e}"));
    std::fs::write(f.dir.path().join("other-0-1000.ogg"), b"OggS")
        .unwrap_or_else(|e| panic!("{e}"));
    source.id = SourceId::new();
    source.sha256 = "../other".into();
    let (job, source) = f.piece_of(source, 0, 1_000);
    // Without FFmpeg nothing can be converted, and nothing lying elsewhere is played instead.
    let heard = f
        .engine
        .piece_audio(job.id, job.setups[0].id, source.id, 1, false);
    assert!(matches!(heard, Err(EngineError::Media(_))), "{heard:?}");
}

/// Two set-ups that cut a recording otherwise (#642): each is heard where it cut it, whichever
/// of the pieces of that number is stored first.
#[test]
fn a_piece_is_heard_as_the_set_up_shown_cut_it() {
    let f = fixture();
    let path = f.dir.path().join("interview.mp3");
    std::fs::write(&path, tone_wav()).unwrap_or_else(|e| panic!("{e}"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    let job = f.new_job_for(
        Task::AudioTranscription,
        vec![source.clone()],
        &["flash", "pro"],
    );
    f.second_piece(&job, 0, 1_200_000, 2_400_000);
    f.second_piece(&job, 1, 720_000, 1_440_000);
    let heard = |setup: usize| {
        f.engine
            .piece_audio(job.id, job.setups[setup].id, source.id, 1, false)
            .map(|audio| (audio.start_ms, audio.end_ms))
            .unwrap_or_else(|e| panic!("{e}"))
    };
    assert_eq!(heard(0), (1_200_000, 2_400_000));
    assert_eq!(heard(1), (720_000, 1_440_000));
}
