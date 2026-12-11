//! How long a recording's pieces are: twenty minutes, or four fifths of a model's limit when
//! it is shorter; and, without speakers, four fifths of the longer reach a model has then
//! (Gemini Transcribe 1: an hour), only when the pieces are written in Opus.

use super::*;

const MIN: u64 = 60_000;

/// A fixture with the system's FFmpeg when it writes Opus, Gemini Transcribe 1 under the
/// fake provider as `transcribe-model`, and the same model without its longer reach as
/// `speakers-model`.
fn with_transcribe(ffmpeg: Option<kalamu_media::Ffmpeg>) -> Fixture {
    let f = fixture_with(ffmpeg);
    let mut catalog = f.engine.catalog();
    let mut transcribe = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-transcribe-1")
        .cloned()
        .unwrap_or_else(|| panic!("Gemini Transcribe 1 in the catalogue"));
    transcribe.provider = ProviderId::new("fake");
    let mut speakers = transcribe.clone();
    transcribe.id = "transcribe-model".into();
    speakers.id = "speakers-model".into();
    speakers.limits.max_audio_minutes_without_speakers = None;
    catalog.models.extend([transcribe, speakers]);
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

#[test]
fn without_speakers_gemini_transcribe_1_is_sent_an_hour_at_a_time() {
    let Some(ffmpeg) = opus_ffmpeg() else {
        eprintln!("skipped: no FFmpeg writing Opus on PATH");
        return;
    };
    let f = with_transcribe(Some(ffmpeg));
    // 75 minutes in the catalogue, four fifths of it: the last piece may run to 75.
    assert_eq!(
        f.engine
            .piece_length(&job(&f, &["transcribe-model"], false)),
        60 * MIN
    );
    // With speakers, Google's 15 minutes hold.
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
