//! How long a recording's pieces are: twenty minutes, or four fifths of a model's limit when
//! it is shorter; and, without speakers, four fifths of the longer reach a model has then, only
//! when the pieces are written in Opus.

use super::*;

const MIN: u64 = 60_000;

/// A fixture with the system's FFmpeg when it writes Opus, and Gemini Transcribe 1 under the
/// fake provider three times: as it is listed (`listed-model`), with a reach of 75 minutes when
/// no speakers are asked (`transcribe-model`), and with its one limit (`speakers-model`).
fn with_transcribe(ffmpeg: Option<kalamu_media::Ffmpeg>) -> Fixture {
    let f = fixture_with(ffmpeg);
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut transcribe = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-transcribe-1")
        .cloned()
        .unwrap_or_else(|| panic!("Gemini Transcribe 1 in the catalogue"));
    transcribe.provider = ProviderId::new("fake");
    let (mut listed, mut speakers) = (transcribe.clone(), transcribe.clone());
    listed.id = "listed-model".into();
    transcribe.id = "transcribe-model".into();
    transcribe.limits.max_audio_minutes_without_speakers = Some(75);
    speakers.id = "speakers-model".into();
    speakers.limits.max_audio_minutes_without_speakers = None;
    catalog.models.extend([listed, transcribe, speakers]);
    f.engine.set_catalog(catalog);
    f.fake.takes_audio.store(true, Ordering::SeqCst);
    f
}

fn opus_ffmpeg() -> Option<kalamu_media::Ffmpeg> {
    kalamu_media::Ffmpeg::locate(&[]).filter(|ffmpeg| {
        ffmpeg
            .choose(&["audio/ogg"])
            .is_some_and(kalamu_media::AudioFormat::is_opus)
    })
}

fn job(f: &Fixture, models: &[&str], diarize: bool) -> Job {
    // The length depends on the task and the set-ups alone: any job, made a transcription
    // by the models given.
    let mut job = f.new_job(vec![f.pdf("a.pdf", 1)], &vec!["fake-model"; models.len()]);
    job.task = Task::AudioTranscription;
    for (setup, model) in job.setups.iter_mut().zip(models) {
        setup.model = (*model).into();
        setup.options.diarize = diarize;
    }
    job
}

/// Sent an hour at a time, it left minutes of speech out and gave one time for the whole (#687).
#[test]
fn gemini_transcribe_1_is_sent_twelve_minutes_at_a_time_with_speakers_or_without() {
    let f = with_transcribe(opus_ffmpeg());
    for diarize in [true, false] {
        assert_eq!(
            f.engine.piece_length(&job(&f, &["listed-model"], diarize)),
            12 * MIN
        );
    }
}

#[test]
fn a_model_that_reaches_further_without_speakers_is_sent_longer_pieces() {
    let Some(ffmpeg) = opus_ffmpeg() else {
        eprintln!("skipped: no FFmpeg writing Opus on PATH");
        return;
    };
    let f = with_transcribe(Some(ffmpeg));
    // Four fifths of its 75 minutes: the last piece may run to 75.
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model"], false)),
        60 * MIN
    );
    // With speakers, its 15 minutes hold.
    assert_eq!(
        f.engine.piece_length(&job(&f, &["transcribe-model"], true)),
        12 * MIN
    );
    // A model without the longer reach keeps its limit either way, and a job's pieces suit
    // every set-up.
    assert_eq!(
        f.engine.piece_length(&job(&f, &["speakers-model"], false)),
        12 * MIN
    );
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model", "speakers-model"], false)),
        12 * MIN
    );
    // A model with no limit of its own is sent the usual twenty minutes.
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model", "fake-model"], false)),
        20 * MIN
    );
}

#[test]
fn without_opus_the_pieces_stay_short() {
    // No FFmpeg: whatever is cut, nothing would be written in Opus.
    let f = with_transcribe(None);
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model"], false)),
        12 * MIN
    );
    // A model that takes no Opus format: its pieces would be FLAC, ten times heavier.
    let Some(ffmpeg) = opus_ffmpeg() else {
        return;
    };
    let f = with_transcribe(Some(ffmpeg));
    f.fake.takes_audio.store(false, Ordering::SeqCst);
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model"], false)),
        12 * MIN
    );
}

/// New job counts a recording's pieces with the set-ups chosen, as the job will cut it: the
/// note given when the file was added assumed twenty minutes.
#[test]
fn new_job_counts_a_recording_s_pieces_with_the_models_chosen() {
    let Some(ffmpeg) = opus_ffmpeg() else {
        eprintln!("skipped: no FFmpeg writing Opus on PATH");
        return;
    };
    let f = with_transcribe(Some(ffmpeg));
    let mut recording = f.pdf("interview.pdf", 1);
    recording.kind = InputKind::Audio;
    recording.page_count = None;
    recording.duration_ms = Some(120 * MIN);
    let document = f.pdf("letter.pdf", 1);
    let pieces = |models: &[&str], diarize: bool| {
        let setups = models
            .iter()
            .map(|m| SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: (*m).into(),
                preset_id: None,
                label: None,
                options: kalamu_core::SetupOptions {
                    diarize,
                    ..Default::default()
                },
                merge: None,
            })
            .collect();
        f.engine
            .estimate(&EstimateRequest {
                task: Task::AudioTranscription,
                sources: vec![recording.clone(), document.clone()],
                setups,
                sample_pages: None,
                sample_spread: false,
            })
            .recording_pieces
    };
    let counted = |pieces, piece_minutes| {
        vec![crate::RecordingPieces {
            source_id: recording.id,
            pieces,
            piece_minutes,
        }]
    };
    // Two hours: two pieces of an hour without speakers, ten of 12 minutes with them, six of
    // twenty before any model is chosen; the document has none.
    assert_eq!(pieces(&["transcribe-model"], false), counted(2, 60));
    assert_eq!(pieces(&["transcribe-model"], true), counted(10, 12));
    assert_eq!(pieces(&[], false), counted(6, 20));
    assert_eq!(
        Engine::recording_pieces(&recording),
        Some(6),
        "the count given when the file is added"
    );
}
