//! Omnilingual ASR's tests: its files and catalogue entry, what it refuses, the slot, and a real
//! transcription when the model is at hand.

#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use kalamu_catalog::{Catalog, LanguageSupport};
use kalamu_core::{
    ApiKey, LanguageChoice, LanguageCode, PCM_16K_MONO, PieceRef, PreparedInput, ProcessRequest,
    Provider, ProviderError, SetupOptions, StopSignal, Task, Tuning,
};

use super::*;
use crate::models::VAD;

fn provider(dir: &Path) -> Omnilingual {
    Omnilingual::new(dir.to_owned(), None)
}

fn chosen(codes: &[&str]) -> LanguageChoice {
    LanguageChoice::Explicit(codes.iter().map(|c| LanguageCode::new(*c)).collect())
}

/// An empty file of the length pinned: enough for what looks at lengths alone.
fn put(dir: &Path, file: &ModelFile) {
    let written = std::fs::File::create(dir.join(file.file)).unwrap();
    written.set_len(file.bytes).unwrap();
}

#[test]
fn the_catalogue_offers_the_model_in_the_languages_it_transcribes() {
    let catalog = Catalog::bundled();
    let offered: Vec<_> = catalog
        .models
        .iter()
        .filter(|model| model.provider.as_str() == OMNILINGUAL_ID)
        .collect();
    assert_eq!(offered.len(), OMNILINGUAL.files.len());
    for model in offered {
        assert!(OMNILINGUAL.find(&model.id).is_some(), "{}", model.id);
        assert_eq!(model.inputs, [PCM_16K_MONO]);
        assert!(!model.translates && model.speakers && !model.vocabulary);
        let LanguageSupport::List(codes) = &model.languages else {
            panic!("{} must list its languages", model.id);
        };
        let listed: Vec<&str> = codes.iter().map(|code| code.as_str()).collect();
        assert_eq!(listed, OMNILINGUAL_LANGUAGES);
    }
    let provider = catalog.provider(&ProviderId::new(OMNILINGUAL_ID)).unwrap();
    assert!(provider.local);
}

/// Every language offered is one of the catalogue's, whose alphabets are known: the letters the
/// model may write follow from them.
#[test]
fn every_language_is_the_catalogue_s_and_its_alphabet_is_known() {
    let catalog = Catalog::bundled();
    for code in OMNILINGUAL_LANGUAGES {
        let code = LanguageCode::new(code);
        assert!(catalog.languages.iter().any(|l| l.code == code), "{code:?}");
        assert!(kalamu_core::alphabets::written_in(&code).is_some());
    }
}

#[test]
fn both_files_are_needed_and_what_it_cannot_do_is_refused_first() {
    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path());
    let model = &OMNILINGUAL.files[0];
    let auto = LanguageChoice::Auto;
    assert!(matches!(
        p.check_ready("another", &auto),
        Err(ProviderError::Unsupported(_))
    ));
    put(dir.path(), model);
    // The characters its scores are for are not there yet.
    assert_eq!(
        p.check_ready(model.id, &auto),
        Err(ProviderError::NotInstalled(model.id.into()))
    );
    put(dir.path(), model.pair.unwrap());
    assert!(p.check_ready(model.id, &auto).is_ok());
    assert!(p.check_ready(model.id, &chosen(&["mos", "fr"])).is_ok());
    assert!(matches!(
        p.check_ready(model.id, &chosen(&["st"])),
        Err(ProviderError::Unsupported(msg)) if msg.contains("does not read st")
    ));

    let options = |translate, diarize| SetupOptions {
        translate,
        diarize,
        ..SetupOptions::default()
    };
    let ready = |options: SetupOptions| p.check_ready_with_options(model.id, &auto, &options);
    assert!(ready(options(false, false)).is_ok());
    assert!(matches!(
        ready(options(true, false)),
        Err(ProviderError::Unsupported(msg)) if msg.contains("translate")
    ));
    assert!(ready(options(false, true)).is_err());
}

/// What a job sends: the recording's sound, and nothing of the languages but the letters allowed.
async fn transcribe(
    p: &Omnilingual,
    mime: &str,
    bytes: Vec<u8>,
    languages: &LanguageChoice,
) -> Result<ProcessOutput, ProviderError> {
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: mime.into(),
        bytes: bytes.into(),
        file_name: "recording.wav".into(),
    };
    let request = ProcessRequest {
        questions: None,
        task: Task::AudioTranscription,
        model: OMNILINGUAL.files[0].id,
        prompt: "",
        user_prompt: "",
        input: &input,
        languages,
        tuning: &Tuning::default(),
        options: &SetupOptions::default(),
        analysis: None,
        stop: &StopSignal::default(),
    };
    p.process(&ApiKey::new(""), request).await
}

#[tokio::test]
async fn another_format_a_language_it_does_not_read_and_a_damaged_file_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path());
    let auto = LanguageChoice::Auto;
    let mp3 = transcribe(&p, "audio/mpeg", vec![0; 32], &auto).await;
    assert!(matches!(mp3, Err(ProviderError::Unsupported(msg)) if msg.contains("audio/mpeg")));
    let sotho = transcribe(&p, PCM_16K_MONO, vec![0; 32], &chosen(&["st"])).await;
    assert!(matches!(sotho, Err(ProviderError::Unsupported(_))));
    let absent = transcribe(&p, PCM_16K_MONO, vec![0; 32], &auto).await;
    assert!(matches!(absent, Err(ProviderError::NotInstalled(_))));

    // Of the right length, not the file pinned: never opened.
    let characters = OMNILINGUAL.files[0].pair.unwrap();
    put(dir.path(), characters);
    assert!(p.models().lease(characters).unwrap().verify().is_err());
}

#[test]
fn release_waits_for_the_turn_and_no_longer() {
    let dir = tempfile::tempdir().unwrap();
    let p = provider(dir.path());
    assert_eq!((p.engine(), p.available()), (EngineName::Omnilingual, true));
    assert!(p.release(Duration::ZERO));
    let _turn = p.inner.slot.turn();
    assert!(!p.release(Duration::from_millis(20)));
}

/// A recording of one's own (16 kHz, mono, 16-bit WAV) through the real model, whose two files and
/// Silero's are in one folder. Run with:
/// `OMNILINGUAL_SMOKE_MODELS=<folder> OMNILINGUAL_SMOKE_WAV=<path> OMNILINGUAL_SMOKE_LANGUAGE=ha cargo test -p kalamu-offline omnilingual::tests::smoke -- --ignored --nocapture --exact`
#[tokio::test]
#[ignore = "needs OMNILINGUAL_SMOKE_MODELS, OMNILINGUAL_SMOKE_WAV and OMNILINGUAL_SMOKE_LANGUAGE"]
async fn smoke() {
    let variable = |name: &str| std::env::var_os(name).map(PathBuf::from).unwrap();
    let folder = variable("OMNILINGUAL_SMOKE_MODELS");
    let model = &OMNILINGUAL.files[0];
    let dir = tempfile::tempdir().unwrap();
    for file in [Some(model), model.pair, Some(&VAD)].into_iter().flatten() {
        let (from, to) = (folder.join(file.file), dir.path().join(file.file));
        std::fs::hard_link(&from, &to)
            .or_else(|_| std::fs::copy(&from, &to).map(|_| ()))
            .unwrap();
    }
    let wav = std::fs::read(variable("OMNILINGUAL_SMOKE_WAV")).unwrap();
    let data = wav.windows(4).position(|w| w == b"data");
    let pcm = wav[data.map_or(0, |at| at + 8)..].to_vec();
    let length_ms = (pcm.len() / 2 * 1000 / SAMPLE_RATE) as u64;
    let language = std::env::var("OMNILINGUAL_SMOKE_LANGUAGE").unwrap();

    let p = provider(dir.path());
    let started = Instant::now();
    let out = transcribe(&p, PCM_16K_MONO, pcm, &chosen(&[&language]))
        .await
        .unwrap();
    println!("{:.2?}:\n{}", started.elapsed(), out.text);
    for line in &out.segments {
        println!("{:>7} {:>7} {}", line.start_ms, line.end_ms, line.text);
        assert!(line.start_ms <= line.end_ms && line.end_ms <= length_ms + 1_000);
        assert!(!line.text.trim().is_empty());
    }
    for pair in out.segments.windows(2) {
        assert!(pair[0].start_ms <= pair[1].start_ms, "{pair:?}");
    }
    assert!(!out.segments.is_empty());
}
