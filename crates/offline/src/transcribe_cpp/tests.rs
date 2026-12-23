//! The transcribe.cpp models' tests: their table and catalogue entries, what they refuse, the slot,
//! and a real transcription when the helper and a model are at hand.

#![allow(clippy::unwrap_used)]

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, PCM_16K_MONO, PieceRef, PreparedInput, ProcessRequest,
    Provider, ProviderError, ProviderId, SetupOptions, StopSignal, Task, Tuning,
};

use super::models::{COHERE_LANGUAGES, GIGAAM_LANGUAGES};
use super::*;
use crate::diarize::Diarizer;
use crate::models::{ModelManager, VAD};
use crate::transcription::SAMPLE_RATE;

fn provider(dir: &std::path::Path, helper: Option<PathBuf>) -> TranscribeCpp {
    TranscribeCpp::new(&COHERE_FAMILY, dir.to_owned(), helper, None)
}

const FAMILIES: [&Family; 2] = [&COHERE_FAMILY, &GIGAAM_FAMILY];

#[test]
fn model_sets_pin_valid_hashes_and_silero_vad() {
    assert_eq!((COHERE.files.len(), GIGAAM.files.len()), (2, 1));
    for family in FAMILIES {
        assert_eq!(family.set.companion.map(|m| m.id), Some("silero-vad"));
        for model in family.set.files {
            assert_eq!(model.sha256.len(), 64, "{}", model.id);
            assert!(
                model.sha256.chars().all(|c| c.is_ascii_hexdigit()),
                "{}",
                model.id
            );
            assert!(model.bytes > 100_000_000, "{}", model.id);
        }
    }
}

#[test]
fn the_catalogue_matches_what_each_family_can_do() {
    let catalog = kalamu_catalog::Catalog::bundled();
    for family in FAMILIES {
        let offered: Vec<_> = catalog
            .models
            .iter()
            .filter(|m| m.provider.as_str() == family.id)
            .collect();
        assert_eq!(offered.len(), family.set.files.len(), "{}", family.id);
        for model in offered {
            assert!(
                family.set.find(&model.id).is_some(),
                "{} cannot be downloaded",
                model.id
            );
            assert_eq!(model.inputs, [PCM_16K_MONO]);
            assert!(!model.vocabulary, "{} takes no vocabulary", model.id);
            assert!(!model.translates, "{} does not translate", model.id);
            assert!(model.speakers, "{} labels speakers offline", model.id);
            let kalamu_catalog::LanguageSupport::List(codes) = &model.languages else {
                panic!("{} must list its languages", model.id);
            };
            let listed: Vec<&str> = codes.iter().map(|c| c.as_str()).collect();
            assert_eq!(listed, family.languages, "{}", model.id);
        }
        assert!(
            catalog
                .provider(&ProviderId::new(family.id))
                .is_some_and(|p| p.local)
        );
    }
}

#[test]
fn language_accepts_the_family_s_codes_only() {
    let language = |choice: &LanguageChoice| COHERE_FAMILY.language(choice);
    for code in GIGAAM_LANGUAGES {
        let choice = LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
        assert_eq!(GIGAAM_FAMILY.language(&choice).as_deref(), Some(code));
    }
    for code in COHERE_LANGUAGES {
        let choice = LanguageChoice::Explicit(vec![LanguageCode::new(code)]);
        assert_eq!(language(&choice).as_deref(), Some(code));
    }
    assert_eq!(language(&LanguageChoice::Auto), None);
    assert_eq!(
        language(&LanguageChoice::Explicit(vec![LanguageCode::new("wo")])),
        None
    );
    assert_eq!(
        language(&LanguageChoice::Explicit(vec![
            LanguageCode::new("fr"),
            LanguageCode::new("en")
        ])),
        None
    );
}

#[test]
fn check_ready_requires_helper_known_model_and_installed_file() {
    let dir = tempfile::tempdir().unwrap();
    let no_helper = provider(dir.path(), None);
    assert!(!no_helper.available());
    assert!(matches!(
        no_helper.check_ready("cohere-transcribe-2-nano", &LanguageChoice::Auto),
        Err(ProviderError::Unsupported(_))
    ));

    let with_helper = provider(dir.path(), Some(PathBuf::from("transcribe-helper")));
    assert!(with_helper.available());
    assert!(matches!(
        with_helper.check_ready("not-a-model", &LanguageChoice::Auto),
        Err(ProviderError::Unsupported(_))
    ));
    assert!(matches!(
        with_helper.check_ready("cohere-transcribe-2-nano", &LanguageChoice::Auto),
        Err(ProviderError::NotInstalled(_))
    ));

    // Diarisation readiness is checked only when `options.diarize` is set.
    let diarizer_dir = tempfile::tempdir().unwrap();
    let diarizer = Arc::new(Diarizer::new(ModelManager::new(
        diarizer_dir.path().to_owned(),
        &crate::DIARISATION,
    )));
    let with_diarizer = TranscribeCpp::new(
        &COHERE_FAMILY,
        dir.path().to_owned(),
        Some(PathBuf::from("transcribe-helper")),
        Some(diarizer),
    );
    // Install a dummy Nano weight of the pinned size so model readiness passes and only
    // speaker diarisation is missing.
    let nano = &COHERE.files[0];
    let nano_file = std::fs::File::create(dir.path().join(nano.file)).unwrap();
    nano_file.set_len(nano.bytes).unwrap();
    assert!(
        with_diarizer
            .check_ready_with_options(nano.id, &LanguageChoice::Auto, &SetupOptions::default(),)
            .is_ok()
    );
    let diarize_opts = SetupOptions {
        diarize: true,
        ..SetupOptions::default()
    };
    assert_eq!(
        with_diarizer.check_ready_with_options(nano.id, &LanguageChoice::Auto, &diarize_opts,),
        Err(ProviderError::NotInstalled(crate::DIARISER_ID.to_owned()))
    );
}

#[tokio::test]
async fn process_refuses_translation_and_wrong_mime() {
    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path(), Some(PathBuf::from("transcribe-helper")));
    let key = ApiKey::new("");
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    let options = SetupOptions {
        translate: true,
        ..SetupOptions::default()
    };
    let pcm_input = PreparedInput {
        piece: PieceRef::Whole,
        mime: PCM_16K_MONO.into(),
        bytes: vec![0; 32].into(),
        file_name: "a.pcm".into(),
    };
    let req = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: "cohere-transcribe-2-nano",
        input: &pcm_input,
        prompt: "",
        user_prompt: "",
        languages: &LanguageChoice::Auto,
        tuning: &tuning,
        options: &options,
        analysis: None,
        stop: &stop,
    };
    assert!(matches!(
        p.process(&key, req).await,
        Err(ProviderError::Unsupported(msg)) if msg.contains("translate")
    ));

    let bad_input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "audio/mpeg".into(),
        bytes: vec![0; 32].into(),
        file_name: "a.mp3".into(),
    };
    let default_options = SetupOptions::default();
    let req_bad_mime = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: "cohere-transcribe-2-nano",
        input: &bad_input,
        prompt: "",
        user_prompt: "",
        languages: &LanguageChoice::Auto,
        tuning: &tuning,
        options: &default_options,
        analysis: None,
        stop: &stop,
    };
    assert!(matches!(
        p.process(&key, req_bad_mime).await,
        Err(ProviderError::Unsupported(_))
    ));
}

#[test]
fn release_waits_for_the_turn_and_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path(), None);
    assert!(p.release(Duration::ZERO));
    let _turn = p.inner.slot.turn();
    assert!(!p.release(Duration::from_millis(20)));
}

/// Real transcription of the English sample interview through the compiled `transcribe-helper`
/// binary, Silero VAD, and the pinned Cohere Transcribe 2 Nano model. Run with:
/// `COHERE_SMOKE_MODEL=<path> COHERE_SMOKE_VAD=<path> COHERE_SMOKE_HELPER=<path> cargo test -p kalamu-offline transcribe_cpp::tests::smoke -- --ignored --nocapture --exact`
#[tokio::test]
#[ignore = "needs COHERE_SMOKE_MODEL, COHERE_SMOKE_VAD, and COHERE_SMOKE_HELPER"]
async fn smoke() {
    let interview =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples/interview.wav");
    transcribe_for_real(&COHERE_FAMILY, "COHERE_SMOKE_MODEL", &interview, "en").await;
}

/// The same through GigaAM, on a recording of one's own (16 kHz, mono, 16-bit WAV): the two
/// other variables above, with `GIGAAM_SMOKE_MODEL`, `GIGAAM_SMOKE_WAV` and
/// `GIGAAM_SMOKE_LANGUAGE`, and `transcribe_cpp::tests::gigaam_smoke`.
#[tokio::test]
#[ignore = "needs GIGAAM_SMOKE_MODEL, GIGAAM_SMOKE_WAV, GIGAAM_SMOKE_LANGUAGE, COHERE_SMOKE_VAD and COHERE_SMOKE_HELPER"]
async fn gigaam_smoke() {
    let wav = PathBuf::from(std::env::var_os("GIGAAM_SMOKE_WAV").unwrap());
    let language = std::env::var("GIGAAM_SMOKE_LANGUAGE").unwrap();
    transcribe_for_real(&GIGAAM_FAMILY, "GIGAAM_SMOKE_MODEL", &wav, &language).await;
}

/// Transcribes a WAV file with a family's first model, and checks that its lines are in order and
/// within the recording.
async fn transcribe_for_real(
    family: &'static Family,
    model_var: &str,
    wav: &std::path::Path,
    language: &str,
) {
    let model_src = PathBuf::from(std::env::var_os(model_var).unwrap());
    let vad_src = PathBuf::from(std::env::var_os("COHERE_SMOKE_VAD").unwrap());
    let helper_raw = PathBuf::from(std::env::var_os("COHERE_SMOKE_HELPER").unwrap());
    let helper = if helper_raw.is_file() {
        helper_raw
    } else {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(&helper_raw)
    };
    assert!(helper.is_file(), "helper missing at {}", helper.display());

    let model = &family.set.files[0];
    let dir = tempfile::tempdir().unwrap();
    std::fs::hard_link(&model_src, dir.path().join(model.file))
        .or_else(|_| std::fs::copy(&model_src, dir.path().join(model.file)).map(|_| ()))
        .unwrap();
    std::fs::hard_link(&vad_src, dir.path().join(VAD.file))
        .or_else(|_| std::fs::copy(&vad_src, dir.path().join(VAD.file)).map(|_| ()))
        .unwrap();

    let wav = std::fs::read(wav).unwrap();
    let pcm = wav
        .windows(4)
        .position(|w| w == b"data")
        .map_or(&wav[..], |at| &wav[at + 8..]);
    let length_ms = (pcm.len() / 2 * 1000 / SAMPLE_RATE) as u64;

    let p = TranscribeCpp::new(family, dir.path().to_owned(), Some(helper), None);
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: PCM_16K_MONO.into(),
        bytes: pcm.to_vec().into(),
        file_name: "recording.wav".into(),
    };
    let languages = LanguageChoice::Explicit(vec![LanguageCode::new(language)]);
    let options = SetupOptions::default();
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    let started = Instant::now();
    let out = p
        .process(
            &ApiKey::new(""),
            ProcessRequest {
                questions: None,
                task: Task::AudioTranscription,
                model: model.id,
                prompt: "",
                user_prompt: "",
                input: &input,
                languages: &languages,
                tuning: &tuning,
                options: &options,
                analysis: None,
                stop: &stop,
            },
        )
        .await
        .unwrap();
    println!(
        "{} + VAD in {:.2?}: {} ({} segments)",
        model.id,
        started.elapsed(),
        out.text,
        out.segments.len()
    );
    assert!(!out.text.trim().is_empty());
    assert!(!out.segments.is_empty());
    for pair in out.segments.windows(2) {
        assert!(pair[0].start_ms <= pair[1].start_ms, "{pair:?}");
    }
    for line in &out.segments {
        assert!(
            line.start_ms <= line.end_ms && line.end_ms <= length_ms + 1_000,
            "{line:?}"
        );
    }
}

/// What Cohere Transcribe 2 cannot do is refused before a job starts, not at its first piece.
#[test]
fn readiness_refuses_translation_and_languages_it_does_not_read() {
    use kalamu_core::LanguageCode;

    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path(), Some(PathBuf::from("transcribe-helper")));
    let nano = &COHERE.files[0];
    std::fs::File::create(dir.path().join(nano.file))
        .unwrap()
        .set_len(nano.bytes)
        .unwrap();
    let chosen = |codes: &[&str]| {
        LanguageChoice::Explicit(codes.iter().map(|code| LanguageCode::new(*code)).collect())
    };

    // One of its fourteen, none chosen, or several with one it reads among them.
    assert!(p.check_ready(nano.id, &chosen(&["fr"])).is_ok());
    assert!(p.check_ready(nano.id, &LanguageChoice::Auto).is_ok());
    assert!(p.check_ready(nano.id, &chosen(&["ha", "fr"])).is_ok());
    // None it reads: refused, naming them.
    assert!(matches!(
        p.check_ready(nano.id, &chosen(&["ha"])),
        Err(ProviderError::Unsupported(msg)) if msg.contains("does not read ha")
    ));
    assert!(matches!(
        p.check_ready(nano.id, &chosen(&["ha", "yo"])),
        Err(ProviderError::Unsupported(msg)) if msg.contains("ha, yo")
    ));

    let translate = SetupOptions {
        translate: true,
        ..SetupOptions::default()
    };
    assert!(matches!(
        p.check_ready_with_options(nano.id, &LanguageChoice::Auto, &translate),
        Err(ProviderError::Unsupported(msg)) if msg.contains("translate")
    ));
}
