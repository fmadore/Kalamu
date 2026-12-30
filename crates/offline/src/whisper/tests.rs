//! Whisper's tests: its slot as Settings and the app's exit see it, provenance, the device a
//! piece goes to, and real transcriptions when a model is at hand.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, PCM_16K_MONO, ProcessRequest, Provider, ProviderError,
    ProviderId, RequestSetting, StopSignal, Task, Tuning,
};
use whisper_rs::{WhisperContext, WhisperContextParameters};

use super::engine::BEAM_SIZE;
use super::graphics::Placement;
use super::transcribe::{Job, Runner, Transcript, transcribe};
use super::*;
use crate::cpu::DEVICE;
use crate::models;
use crate::speech_protocol::Devices;
use crate::transcription::SAMPLE_RATE;
use crate::transcription::audio::to_float;
use crate::transcription::vad::Vad;

/// Released as the app exits, but never from under a transcription: past the limit the
/// model is left to it.
#[test]
fn release_waits_for_the_turn_and_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let whisper = Whisper::new(ModelManager::new(dir.path().to_owned(), &models::WHISPER));
    assert!(whisper.release(Duration::ZERO));

    let turn = whisper.inner.slot.turn();
    let started = Instant::now();
    assert!(!whisper.release(Duration::from_millis(200)));
    assert!(started.elapsed() >= Duration::from_millis(200));
    drop(turn);
    assert!(whisper.release(Duration::ZERO));
}

/// A model kept in memory after a job is not in use (#388): Settings shows it installed and
/// may delete it, which drops what was loaded from it. Only a piece being transcribed
/// leases the file.
#[test]
fn a_model_kept_loaded_after_a_job_is_not_in_use_and_can_be_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let base = models::find("whisper-base").unwrap();
    std::fs::File::create(dir.path().join(base.file))
        .unwrap()
        .set_len(base.bytes)
        .unwrap();
    let manager = ModelManager::new(dir.path().to_owned(), &models::WHISPER);
    let whisper = Whisper::new(manager.clone());
    let in_use = || manager.list().iter().any(|m| m.id == base.id && m.in_use);

    // A piece being transcribed holds its lease; the model then stays loaded without it.
    let lease = manager.lease(base).unwrap();
    *whisper.inner.slot.loaded() = Some(Loaded {
        engine: Held {
            runtime: Runtime::Stand,
            placement: Placement::BuiltIn,
        },
        model: base,
        last_used: Instant::now(),
    });
    assert!(in_use());
    assert!(matches!(
        manager.remove(base.id),
        Err(crate::OfflineError::InUse)
    ));
    drop(lease);

    assert!(!in_use());
    manager.remove(base.id).unwrap();
    assert!(whisper.inner.slot.loaded().is_none());
    assert!(!manager.is_installed(base));
}

#[test]
fn only_a_single_known_language_is_forced() {
    let one = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    assert_eq!(language(&one).as_deref(), Some("fr"));
    let unknown = LanguageChoice::Explicit(vec![LanguageCode::new("mos")]);
    assert_eq!(language(&unknown), None);
    let mixed = LanguageChoice::Explicit(vec![LanguageCode::new("fr"), LanguageCode::new("en")]);
    assert_eq!(language(&mixed), None);
    assert_eq!(language(&LanguageChoice::Auto), None);
}

/// The catalogue offers the languages Whisper knows, and every model the code can fetch.
#[test]
fn the_catalogue_matches_what_whisper_can_do() {
    let catalog = kalamu_catalog::Catalog::bundled();
    let offered: Vec<_> = catalog
        .models
        .iter()
        .filter(|m| m.provider.as_str() == PROVIDER_ID)
        .collect();
    assert_eq!(offered.len(), models::MODELS.len());
    for model in offered {
        assert!(
            models::find(&model.id).is_some(),
            "{} cannot be downloaded",
            model.id
        );
        assert_eq!(model.inputs, [PCM_16K_MONO]);
        assert!(model.vocabulary, "{} takes names to spell", model.id);
        // Turbo was trained without translation; the others translate into English.
        assert_eq!(model.translates, models::translates(&model.id));
        let kalamu_catalog::LanguageSupport::List(codes) = &model.languages else {
            panic!("{} must list its languages", model.id);
        };
        for code in codes {
            assert!(
                whisper_rs::get_lang_id(code.as_str()).is_some(),
                "Whisper does not know {}",
                code.as_str()
            );
        }
    }
    assert!(
        catalog
            .provider(&ProviderId::new(PROVIDER_ID))
            .is_some_and(|p| p.local)
    );
}

/// Provenance says whether the silences were skipped, which depends on the voice-activity
/// model being downloaded, and whole.
#[test]
fn the_settings_sent_say_whether_voice_detection_was_on() {
    let dir = tempfile::tempdir().unwrap();
    let whisper = Whisper::new(ModelManager::new(
        dir.path().to_path_buf(),
        &models::WHISPER,
    ));
    let input = kalamu_core::PreparedInput {
        piece: kalamu_core::PieceRef::Whole,
        mime: PCM_16K_MONO.into(),
        bytes: Vec::new().into(),
        file_name: "interview.wav".into(),
    };
    let (languages, options, stop) = (
        LanguageChoice::Auto,
        kalamu_core::SetupOptions::default(),
        StopSignal::default(),
    );
    let sent = |whisper: &Whisper| {
        whisper.sent_settings(
            &ProcessRequest {
                questions: None,
                task: Task::AudioTranscription,
                model: "whisper-large-v3-turbo",
                prompt: "",
                user_prompt: "",
                input: &input,
                languages: &languages,
                options: &options,
                tuning: &Tuning::default(),
                analysis: None,
                stop: &stop,
            },
            false,
        )
    };
    let off = sent(&whisper);
    assert!(off.contains(&RequestSetting::new("beam_size", BEAM_SIZE)));
    assert!(off.contains(&RequestSetting::new("device", DEVICE)));
    assert!(
        !off.iter()
            .any(|s| s.name == "translate" || s.name == "initial_prompt")
    );
    assert!(off.contains(&RequestSetting::new("vad", false)));
    assert!(!off.iter().any(|s| s.name == "vad_model"));

    let vad = dir.path().join(models::VAD.file);
    std::fs::write(&vad, vec![0u8; models::VAD.bytes as usize]).unwrap();
    let damaged = sent(&whisper);
    assert!(damaged.contains(&RequestSetting::new("vad", false)));
    // As a download leaves it, its hash checked as it came.
    std::fs::write(&vad, vec![0u8; models::VAD.bytes as usize]).unwrap();
    whisper.inner.models.installed(&models::VAD);
    let on = sent(&whisper);
    assert!(on.contains(&RequestSetting::new("vad", true)));
    assert!(on.contains(&RequestSetting::new("vad_model", "ggml-silero-v5.1.2")));
    assert!(on.contains(&RequestSetting::new("vad_raises_quiet", true)));
    // A pipeline's record, the same on every PC, leaves it out.
    let fixed = whisper.request_settings(
        Task::AudioTranscription,
        "whisper-large-v3-turbo",
        &Tuning::default(),
    );
    assert!(!fixed.iter().any(|s| s.name.starts_with("vad")));
}

/// The device follows the helper's answer, Settings and a failure, in what provenance says.
#[test]
fn the_device_recorded_is_where_the_piece_goes() {
    let dir = tempfile::tempdir().unwrap();
    let models = || ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
    // No helper, or one that cannot start: in the app.
    assert_eq!(
        Whisper::new(models()).inner.graphics.placement(),
        Placement::BuiltIn
    );
    let missing = Whisper::with_helper(models(), Some(dir.path().join("nowhere")), true);
    assert_eq!(missing.inner.graphics.placement(), Placement::BuiltIn);
    assert_eq!(missing.graphics_processor(), None);
    // A helper that found a graphics card.
    let whisper = Whisper::with_helper(models(), Some(dir.path().join("helper")), true);
    let card = "NVIDIA GeForce RTX 4060".to_owned();
    whisper
        .inner
        .graphics
        .found
        .set(Some(Devices {
            devices: vec![card.clone()],
            chosen: Some(card.clone()),
            usable: vec![card.clone()],
        }))
        .unwrap();
    assert_eq!(
        whisper.inner.graphics.placement(),
        Placement::Vulkan(card.clone())
    );
    assert_eq!(whisper.device(), "vulkan");
    assert_eq!(whisper.graphics_processor().as_deref(), Some(card.as_str()));
    whisper.use_graphics_processor(false);
    assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
    whisper.use_graphics_processor(true);
    whisper.inner.graphics.give_up("out of memory");
    assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
    assert_eq!(whisper.device(), DEVICE);
}

/// Without the helper (a Mac, where Whisper runs in the app through Metal): a choice saved
/// elsewhere changes nothing and nothing is offered.
#[test]
fn without_the_helper_a_saved_choice_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let whisper = Whisper::with_helper(
        ModelManager::new(dir.path().to_path_buf(), &models::WHISPER),
        None,
        true,
    );
    whisper.prefer_graphics_processor(Some("NVIDIA GeForce RTX 4070".into()));
    whisper.find_graphics_processor();
    assert_eq!(whisper.inner.graphics.placement(), Placement::BuiltIn);
    assert!(whisper.graphics_processors().is_empty());
    assert_eq!(whisper.graphics_processor(), None);
    assert_eq!(whisper.device(), DEVICE);
}

/// The device chosen in Settings, when the helper may use it; a failure on another device
/// no longer holds once it is chosen.
#[test]
fn the_device_chosen_in_settings_is_where_the_piece_goes() {
    let dir = tempfile::tempdir().unwrap();
    let models = ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
    let whisper = Whisper::with_helper(models, Some(dir.path().join("helper")), true);
    assert!(whisper.graphics_processors().is_empty());
    let radeon = "AMD Radeon RX 6600".to_owned();
    let nvidia = "NVIDIA GeForce RTX 4070".to_owned();
    whisper.prefer_graphics_processor(Some(radeon.clone()));
    whisper
        .inner
        .graphics
        .found
        .set(Some(Devices {
            devices: vec![radeon.clone(), nvidia.clone(), "llvmpipe".into()],
            chosen: Some(nvidia.clone()),
            usable: vec![nvidia.clone(), radeon.clone()],
        }))
        .unwrap();
    let placement = || whisper.inner.graphics.placement();
    assert_eq!(placement(), Placement::Vulkan(radeon.clone()));
    assert_eq!(
        whisper.graphics_processor().as_deref(),
        Some(radeon.as_str())
    );
    assert_eq!(
        whisper.graphics_processors(),
        [nvidia.clone(), radeon.clone()]
    );
    // One the helper cannot use: its own choice.
    whisper.prefer_graphics_processor(Some("llvmpipe".into()));
    assert_eq!(placement(), Placement::Vulkan(nvidia.clone()));
    whisper.prefer_graphics_processor(Some("amd radeon rx 6600".into()));
    assert_eq!(placement(), Placement::Vulkan(radeon.clone()));
    // A failure there, then the same device again: still on the processor.
    whisper.inner.graphics.give_up("out of device memory");
    assert_eq!(placement(), Placement::BuiltIn);
    whisper.prefer_graphics_processor(Some(radeon.clone()));
    assert_eq!(placement(), Placement::BuiltIn);
    // Another device: the failure was the Radeon's.
    whisper.prefer_graphics_processor(None);
    assert_eq!(placement(), Placement::Vulkan(nvidia.clone()));
    // A helper that does not list the usable ones offers its own choice.
    let older = Whisper::with_helper(
        ModelManager::new(dir.path().to_path_buf(), &models::WHISPER),
        Some(dir.path().join("helper")),
        true,
    );
    older
        .inner
        .graphics
        .found
        .set(Some(Devices {
            devices: vec![radeon.clone(), nvidia.clone()],
            chosen: Some(nvidia.clone()),
            usable: Vec::new(),
        }))
        .unwrap();
    older.prefer_graphics_processor(Some(radeon.clone()));
    assert_eq!(older.graphics_processors(), std::slice::from_ref(&nvidia));
    assert_eq!(older.inner.graphics.placement(), Placement::Vulkan(nvidia));
}

/// The recording `WHISPER_SMOKE_AUDIO` names (16 kHz mono 16-bit, raw or WAV), or the
/// English sample interview.
fn smoke_audio() -> Vec<f32> {
    let path = std::env::var_os("WHISPER_SMOKE_AUDIO")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/interview.wav")
        });
    let bytes = std::fs::read(path).unwrap();
    let pcm = bytes
        .windows(4)
        .position(|w| w == b"data")
        .map_or(&bytes[..], |at| &bytes[at + 8..]);
    to_float(pcm)
}

fn smoke_job() -> Job {
    Job {
        language: std::env::var("WHISPER_SMOKE_LANGUAGE").ok(),
        terms: std::env::var("WHISPER_SMOKE_NAMES")
            .map(|names| names.split(',').map(str::to_owned).collect())
            .unwrap_or_default(),
        translate: std::env::var("WHISPER_SMOKE_TRANSLATE").is_ok(),
    }
}

fn check(transcript: &Transcript, samples: &[f32]) {
    println!("{:?} {:#?}", transcript.detected, transcript.segments);
    assert!(!transcript.segments.is_empty());
    let length_ms = (samples.len() * 1000 / SAMPLE_RATE) as u64;
    for pair in transcript.segments.windows(2) {
        assert!(pair[0].start_ms <= pair[1].start_ms, "{pair:?}");
    }
    for line in &transcript.segments {
        assert!(
            line.start_ms <= line.end_ms && line.end_ms <= length_ms + 1_000,
            "{line:?}"
        );
    }
}

/// A real transcription with a downloaded model, with speech detection when
/// `WHISPER_SMOKE_VAD` names the voice-activity model; then the same recording stopped a
/// moment in, which must end inside its one window (whisper.cpp's abort callback). Run with
/// `WHISPER_SMOKE_MODEL=<path to ggml-*.bin> cargo test -p kalamu-offline smoke -- --ignored
/// --nocapture`; CI does, with the pinned Base model.
#[test]
#[ignore = "needs a model file"]
fn smoke() {
    let bytes = std::fs::read(std::env::var("WHISPER_SMOKE_MODEL").unwrap()).unwrap();
    let mut params = WhisperContextParameters::default();
    params
        .use_gpu(DEVICE == "metal")
        .flash_attn(DEVICE == "metal");
    let context = WhisperContext::new_from_buffer_with_params(&bytes, params).unwrap();
    let mut vad = std::env::var("WHISPER_SMOKE_VAD")
        .ok()
        .and_then(|path| Vad::load(&path));
    let samples = smoke_audio();
    let started = Instant::now();
    let mut runner = Runner::InProcess {
        context: &context,
        state: context.create_state().unwrap(),
    };
    let transcript = transcribe(
        &mut runner,
        &samples,
        &smoke_job(),
        vad.as_mut(),
        &StopSignal::default(),
        None,
    )
    .map_err(|f| format!("{f:?}"))
    .unwrap();
    println!(
        "{DEVICE}, speech detection {}: {:.2?}",
        vad.is_some(),
        started.elapsed()
    );
    check(&transcript, &samples);

    // Stopped within the window: the abort callback ends whisper.cpp's pass.
    let stop = StopSignal::default();
    let stopper = stop.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(300));
        stopper.stop();
    });
    let started = Instant::now();
    let mut runner = Runner::InProcess {
        context: &context,
        state: context.create_state().unwrap(),
    };
    let stopped = transcribe(&mut runner, &samples, &smoke_job(), None, &stop, None);
    assert!(
        matches!(stopped, Err(helper::Failure::Stopped)),
        "not stopped"
    );
    println!("stopped after {:.2?}", started.elapsed());
}

/// The same through the Vulkan helper `WHISPER_VULKAN_HELPER` names (`cargo build -p
/// whisper-vulkan`), with `WHISPER_SMOKE_MODEL` the pinned Base model. A software renderer
/// is accepted only with `WHISPER_VULKAN_ALLOW_SOFTWARE=1`, so a machine without a graphics
/// processor can run it on Mesa's lavapipe.
#[test]
#[ignore = "needs the Vulkan helper and a model file"]
fn vulkan_smoke() {
    let helper = PathBuf::from(std::env::var_os("WHISPER_VULKAN_HELPER").unwrap());
    assert!(
        helper::find_device(&helper).is_some(),
        "the helper found no device"
    );
    let dir = tempfile::tempdir().unwrap();
    let model = models::find("whisper-base").unwrap();
    std::fs::copy(
        std::env::var("WHISPER_SMOKE_MODEL").unwrap(),
        dir.path().join(model.file),
    )
    .unwrap();
    let manager = ModelManager::new(dir.path().to_path_buf(), &models::WHISPER);
    let lease = manager.lease(model).unwrap();
    let mut worker = helper::Worker::start(&helper, &lease, None, None)
        .map_err(|f| format!("{f:?}"))
        .unwrap();
    println!("device: {}", worker.device);
    let samples = smoke_audio();
    let transcript = transcribe(
        &mut Runner::Helper(&mut worker),
        &samples,
        &smoke_job(),
        None,
        &StopSignal::default(),
        None,
    )
    .map_err(|f| format!("{f:?}"))
    .unwrap();
    check(&transcript, &samples);
}

#[tokio::test]
async fn turbo_refuses_translation_in_the_provider() {
    let dir = tempfile::tempdir().unwrap();
    let whisper = Whisper::new(ModelManager::new(
        dir.path().to_path_buf(),
        &models::WHISPER,
    ));
    let input = kalamu_core::PreparedInput {
        piece: kalamu_core::PieceRef::Whole,
        mime: PCM_16K_MONO.into(),
        bytes: Vec::new().into(),
        file_name: "clip.wav".into(),
    };
    let options = kalamu_core::SetupOptions {
        translate: true,
        ..Default::default()
    };
    let stop = StopSignal::default();
    let request = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: "whisper-large-v3-turbo",
        prompt: "",
        user_prompt: "",
        input: &input,
        languages: &LanguageChoice::Auto,
        options: &options,
        analysis: None,
        tuning: &Tuning::default(),
        stop: &stop,
    };
    let refused = whisper.process(&ApiKey::new(""), request).await;
    assert!(
        matches!(refused, Err(ProviderError::Unsupported(ref msg)) if msg.contains("whisper-large-v3-turbo")),
        "expected Unsupported for turbo translation, got {refused:?}"
    );
}

/// A translation asked of the turbo model, which cannot write one, is refused before the job
/// starts, not at its first piece.
#[test]
fn readiness_refuses_a_translation_the_model_cannot_write() {
    let dir = tempfile::tempdir().unwrap();
    for id in ["whisper-base", "whisper-large-v3-turbo"] {
        let model = models::find(id).unwrap();
        std::fs::File::create(dir.path().join(model.file))
            .unwrap()
            .set_len(model.bytes)
            .unwrap();
    }
    let whisper = Whisper::new(ModelManager::new(dir.path().to_owned(), &models::WHISPER));
    let translate = kalamu_core::SetupOptions {
        translate: true,
        ..kalamu_core::SetupOptions::default()
    };
    let auto = kalamu_core::LanguageChoice::Auto;
    assert!(
        whisper
            .check_ready_with_options("whisper-base", &auto, &translate)
            .is_ok()
    );
    assert!(matches!(
        whisper.check_ready_with_options("whisper-large-v3-turbo", &auto, &translate),
        Err(kalamu_core::ProviderError::Unsupported(msg)) if msg.contains("translate")
    ));
    assert!(
        whisper
            .check_ready_with_options(
                "whisper-large-v3-turbo",
                &auto,
                &kalamu_core::SetupOptions::default()
            )
            .is_ok()
    );
}
