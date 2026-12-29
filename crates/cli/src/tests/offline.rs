//! `offline`: the engines' files in a data folder of the test's own, never the network. A model
//! already downloaded is not asked for again, a download followed is said a line at a time and
//! stopped cleanly by Ctrl+C with what came down kept, and a removal is asked first.

use std::time::Duration;

use kalamu_offline::OfflineError;

use super::*;
use crate::offline::{self, OfflineAction};

const BASE: &str = "whisper-base";

/// The engines as the command line makes them on the test's data folder.
fn engines(f: &Folder) -> kalamu_shell::providers::Offline {
    kalamu_shell::providers::offline(&f.data(), &[], false, None)
}

/// Whisper Base, written whole at its length, as a download leaves it (unchecked: only its
/// length tells a model installed).
fn installed(f: &Folder) -> PathBuf {
    let file = f.data().join("whisper-models").join("ggml-base-q5_1.bin");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::File::create(&file)
        .unwrap()
        .set_len(59_707_625)
        .unwrap();
    file
}

#[tokio::test(flavor = "multi_thread")]
async fn the_models_are_listed_and_one_downloaded_is_not_asked_for_again() {
    let f = Folder::new();
    let shell = f.shell();
    assert_eq!(
        offline::dispatch(&shell, None, OUT).await.unwrap(),
        Code::Done
    );
    installed(&f);
    let never = std::future::pending::<()>();
    let code = offline::download(&engines(&f), BASE, false, never, OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    // A name no engine has is not found, before anything is asked.
    let refused = offline::dispatch(
        &shell,
        Some(OfflineAction::Download {
            model: "whisper-gigantic".into(),
            yes: false,
        }),
        OUT,
    )
    .await;
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_download_is_followed_and_ctrl_c_stops_it_with_what_came_down_kept() {
    let f = Folder::new();
    let offline = engines(&f);
    let models = offline.models.clone();
    let part = f
        .data()
        .join("whisper-models")
        .join("ggml-base-q5_1.bin.part");
    std::fs::create_dir_all(part.parent().unwrap()).unwrap();
    // A download standing in for the network's: the part grows, then it is installed.
    let growing = part.clone();
    let done = async move {
        for n in 1..=3u64 {
            std::fs::write(&growing, vec![0u8; usize::try_from(n * 1000).unwrap()]).unwrap();
            tokio::time::sleep(Duration::from_millis(600)).await;
        }
        Ok::<(), OfflineError>(())
    };
    let code = offline::follow(&models, BASE, done, std::future::pending(), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Done);

    // Ctrl+C: the download is cancelled, ends as cancelled, and its part stays.
    let stopped = async {
        tokio::time::sleep(Duration::from_millis(300)).await;
        Err::<(), OfflineError>(OfflineError::Cancelled)
    };
    let code = offline::follow(&models, BASE, stopped, std::future::ready(()), OUT)
        .await
        .unwrap();
    assert_eq!(code, Code::Interrupted);
    assert!(
        part.exists(),
        "what came down is kept for the next download"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_is_removed_only_when_asked() {
    let f = Folder::new();
    let shell = f.shell();
    let file = installed(&f);
    let remove = |yes| {
        Some(OfflineAction::Remove {
            model: BASE.into(),
            yes,
        })
    };
    let refused = offline::dispatch(&shell, remove(false), OUT).await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert!(file.exists());
    assert_eq!(
        offline::dispatch(&shell, remove(true), OUT).await.unwrap(),
        Code::Done
    );
    assert!(!file.exists());
    let refused = offline::dispatch(
        &shell,
        Some(OfflineAction::Remove {
            model: "nothing".into(),
            yes: true,
        }),
        OUT,
    )
    .await;
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_decision_model_is_one_of_the_offline_models_with_its_licence_named() {
    let f = Folder::new();
    let offline = engines(&f);
    // Found among the engines' files, in its own folder, as the app's Settings finds them.
    let models = kalamu_shell::offline::manager(&offline, "d1-2b");
    assert!(models.find("d1-2b").is_some());
    assert!(offline.decisions.find("d1-2b").is_some());
    assert!(offline.models.find("d1-2b").is_none());
    let omni = kalamu_shell::offline::manager(&offline, "d1-omni-2b");
    assert!(omni.find("d1-omni-2b").is_some());
    assert!(offline.decisions.find("d1-omni-2b").is_some());
    let nemotron = kalamu_shell::offline::manager(&offline, "nemotron-3.5-decision-8b");
    assert!(nemotron.find("nemotron-3.5-decision-8b").is_some());
    assert!(offline.decisions.find("nemotron-3.5-decision-8b").is_some());
    // Its licence, named and linked where the download is asked.
    assert_eq!(kalamu_offline::DECISION_LICENCE, "LFM Open License v1.0");
    assert!(kalamu_offline::DECISION_LICENCE_URL.starts_with("https://huggingface.co/LiquidAI/"));
    assert!(kalamu_offline::decision_has_non_free_licence("d1-2b"));
    assert!(kalamu_offline::decision_has_non_free_licence("d1-omni-2b"));
    assert!(!kalamu_offline::decision_has_non_free_licence(
        "nemotron-3.5-decision-8b"
    ));
    let mistral = kalamu_shell::offline::manager(&offline, "mistral-5-nano");
    assert!(mistral.find("mistral-5-nano").is_some());
    assert!(offline.llm.models().find("mistral-5-nano").is_some());
    assert_eq!(
        kalamu_offline::LLM_LICENCE,
        "Mistral 5 Ecosystem Open-Weight License"
    );
    assert!(
        kalamu_offline::LLM_LICENCE_URL
            .starts_with("https://huggingface.co/ggml-org/NemoChonk-Nano-95B-A7B-Preview-GGUF/")
    );
    assert!(kalamu_offline::llm_has_non_free_licence("mistral-5-nano"));
    assert!(!kalamu_offline::llm_has_non_free_licence("qwen-4-35b-a3b"));
    for id in ["afrique-qwen-8b", "sunflower-9b"] {
        let models = kalamu_shell::offline::manager(&offline, id);
        assert!(models.find(id).is_some());
        assert!(!kalamu_offline::llm_has_non_free_licence(id));
    }
    // The list says it with the others.
    assert_eq!(
        offline::dispatch(&f.shell(), None, OUT).await.unwrap(),
        Code::Done
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_speech_model_is_downloaded_and_run_by_its_id_whichever_its_engine() {
    let f = Folder::new();
    let offline = engines(&f);
    let catalog = f.shell().engine.catalog();
    for (id, provider) in [
        (BASE, "whisper"),
        ("gigaam-multilingual-v2", "gigaam"),
        ("omnilingual-asr-1b", "omnilingual"),
    ] {
        let models = kalamu_shell::offline::manager(&offline, id);
        assert!(models.find(id).is_some(), "{id}");
        let model = crate::choose::model(&catalog, id).unwrap();
        assert_eq!(model.provider.as_str(), provider);
        assert!(model.does(kalamu_core::Task::AudioTranscription));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn run_finds_the_offline_decision_model_by_its_id() {
    let f = Folder::new();
    let shell = f.shell();
    let catalog = shell.engine.catalog();
    let model = crate::choose::model(&catalog, "d1-2b").unwrap();
    assert_eq!(model.provider.as_str(), "local-llm");
    assert!(model.does(kalamu_core::Task::QuickDecision));
    let omni = crate::choose::model(&catalog, "d1-omni-2b").unwrap();
    assert_eq!(omni.provider.as_str(), "local-llm");
    assert!(omni.does(kalamu_core::Task::QuickDecision));
    let nemotron = crate::choose::model(&catalog, "nemotron-3.5-decision-8b").unwrap();
    assert_eq!(nemotron.provider.as_str(), "local-llm");
    assert!(nemotron.does(kalamu_core::Task::QuickDecision));
}
