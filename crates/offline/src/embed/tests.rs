//! The embedding server played by the decision models' stand-in (`decide::tests::fake`), which
//! answers `/embedding` in the shape recorded from llama.cpp v1.2.0.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::time::Duration;

use kalamu_core::{EmbedRole, StopSignal};

use super::*;
use crate::llama::Llama;

/// As for the OCR and language models: vectors are kept under the model's id, so a new file
/// that embeds differently needs a new id (here and in the catalogue), or the index would
/// compare vectors of two models.
#[test]
fn a_new_model_file_is_a_decision_about_the_model_id() {
    let files: Vec<(&str, &str)> = EMBEDDING_MODELS
        .iter()
        .map(|f| (f.id, &f.sha256[..8]))
        .collect();
    assert_eq!(
        files,
        [
            ("embeddinggemma-2", "2188ac1d"),
            ("embeddinggemma-2-media", "05313094"),
        ]
    );
}

/// A model file small enough for a test, pinned as the real one is.
static TINY: [ModelFile; 1] = [ModelFile {
    id: "embeddinggemma-2",
    file: "tiny.gguf",
    bytes: 3,
    // The SHA-256 of "abc".
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    source: "",
    languages: &[],
    pair: None,
    memory: None,
}];
static TINY_SET: ModelSet = ModelSet {
    files: &TINY,
    companion: None,
};

struct Setup {
    dir: tempfile::TempDir,
    embedder: LocalEmbedder,
}

impl Setup {
    /// What the server was asked, or started with, a line each.
    fn lines(&self, name: &str) -> Vec<String> {
        std::fs::read_to_string(self.dir.path().join("seen").join(name))
            .map(|text| text.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    /// The texts it read, in their order.
    fn texts_read(&self) -> Vec<String> {
        self.lines("requests")
            .iter()
            .map(|line| {
                let body: serde_json::Value = serde_json::from_str(line).unwrap();
                body["content"].as_str().unwrap().to_owned()
            })
            .collect()
    }
}

fn setup(role: &str, downloaded: bool) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let models = dir.path().join("models");
    std::fs::create_dir_all(&models).unwrap();
    if downloaded {
        std::fs::write(models.join("tiny.gguf"), b"abc").unwrap();
    }
    let seen = dir.path().join("seen");
    std::fs::create_dir_all(&seen).unwrap();
    let llama = crate::decide::tests::fake(role, &seen);
    let host = Arc::new(LlamaHost::new(
        Some(llama),
        Vec::new(),
        false,
        None,
        PathBuf::new(),
        dir.path().join("scratch"),
    ));
    let embedder = LocalEmbedder::new(ModelManager::new(models, &TINY_SET), host);
    Setup { dir, embedder }
}

fn request<'a>(
    texts: &'a [String],
    role: EmbedRole,
    dimensions: Option<u32>,
    stop: &'a StopSignal,
) -> EmbedRequest<'a> {
    EmbedRequest {
        model: "embeddinggemma-2",
        role,
        texts,
        dimensions,
        stop,
    }
}

#[tokio::test]
async fn texts_come_back_as_unit_vectors_with_their_prefix_and_intact() {
    let setup = setup("echo", true);
    let texts = vec![
        "Le Gouverneur a dit : « \"Non\" ».\nDeuxième ligne\\n".to_owned(),
        "مدرسة دينية في تمبكتو 📜".to_owned(),
    ];
    let stop = StopSignal::default();
    let embedded = setup
        .embedder
        .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
        .await
        .unwrap();
    assert_eq!(embedded.input_tokens, 0);
    assert_eq!(embedded.vectors.len(), 2);
    for vector in &embedded.vectors {
        assert_eq!(vector.len(), 768);
        assert!((vector[0] - 0.6).abs() < 1e-6 && (vector[1] - 0.8).abs() < 1e-6);
        let norm: f32 = vector.iter().map(|x| x * x).sum();
        assert!((norm - 1.0).abs() < 1e-5, "{norm}");
    }
    assert_eq!(
        setup.texts_read(),
        texts
            .iter()
            .map(|t| format!("title: none | text: {t}"))
            .collect::<Vec<_>>()
    );

    // A query, cut to 256 numbers.
    let query = vec!["les écoles coraniques".to_owned()];
    let embedded = setup
        .embedder
        .embed(None, request(&query, EmbedRole::Query, Some(256), &stop))
        .await
        .unwrap();
    assert_eq!(embedded.vectors[0].len(), 256);
    assert_eq!(
        setup.texts_read().last().map(String::as_str),
        Some("task: search result | query: les écoles coraniques")
    );
    // One server for the two calls, its model loaded once.
    assert_eq!(setup.lines("starts").len(), 1);
}

#[tokio::test]
async fn a_vector_of_another_length_is_refused() {
    let setup = setup("short", true);
    let texts = vec!["un".to_owned()];
    let stop = StopSignal::default();
    let refused = setup
        .embedder
        .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
        .await;
    assert!(
        matches!(refused, Err(ProviderError::Other(_))),
        "{refused:?}"
    );
}

/// The model's file removed in Settings, or its memory wanted back: the server ends, and the
/// next call starts another.
#[tokio::test]
async fn an_unused_server_is_ended_and_started_again() {
    let setup = setup("echo", true);
    let texts = vec!["un".to_owned()];
    let stop = StopSignal::default();
    let embed = || {
        setup
            .embedder
            .embed(None, request(&texts, EmbedRole::Query, None, &stop))
    };
    embed().await.unwrap();
    assert!(setup.embedder.inner.text.is_running());
    setup.embedder.inner.text.sweep_as_if_unused();
    assert!(!setup.embedder.inner.text.is_running());
    embed().await.unwrap();
    assert_eq!(setup.lines("starts").len(), 2);
}

#[tokio::test]
async fn a_stop_ends_the_run_within_a_second() {
    let setup = setup("slow", true);
    let texts = vec!["un".to_owned()];
    let stop = StopSignal::default();
    let raise = stop.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        raise.stop();
    });
    let started = Instant::now();
    let ended = setup
        .embedder
        .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
        .await;
    assert_eq!(ended, Err(ProviderError::Interrupted));
    assert!(
        started.elapsed() < Duration::from_millis(1_500),
        "{:?}",
        started.elapsed()
    );
    // Stopped before its turn came: nothing runs.
    let ended = setup
        .embedder
        .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
        .await;
    assert_eq!(ended, Err(ProviderError::Interrupted));
}

#[tokio::test]
async fn a_text_the_program_finds_too_long_is_the_requests_fault() {
    let setup = setup("long", true);
    let texts = vec!["un".to_owned()];
    let stop = StopSignal::default();
    let refused = setup
        .embedder
        .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
        .await;
    assert!(
        matches!(&refused, Err(ProviderError::InvalidRequest(m)) if m.contains("too long")),
        "{refused:?}"
    );
    // The text is at fault, not the server, which stays for the next one.
    assert!(setup.embedder.inner.text.is_running());
}

#[tokio::test]
async fn what_passes_the_limits_is_refused_before_running() {
    let setup = setup("echo", true);
    let stop = StopSignal::default();
    let long = vec!["é".repeat(MAX_CHARS + 1)];
    assert!(matches!(
        setup
            .embedder
            .embed(None, request(&long, EmbedRole::Passage, None, &stop))
            .await,
        Err(ProviderError::InvalidRequest(_))
    ));
    let many = vec!["un".to_owned(); MAX_TEXTS + 1];
    assert!(matches!(
        setup
            .embedder
            .embed(None, request(&many, EmbedRole::Passage, None, &stop))
            .await,
        Err(ProviderError::InvalidRequest(_))
    ));
    let one = vec!["un".to_owned()];
    assert!(matches!(
        setup
            .embedder
            .embed(None, request(&one, EmbedRole::Passage, Some(300), &stop))
            .await,
        Err(ProviderError::InvalidRequest(_))
    ));
    let none = setup
        .embedder
        .embed(None, request(&[], EmbedRole::Query, None, &stop))
        .await
        .unwrap();
    assert!(none.vectors.is_empty());
    assert!(setup.lines("starts").is_empty(), "nothing was run");
    assert_eq!(
        setup.embedder.limits("embeddinggemma-2"),
        EmbedLimits {
            texts: MAX_TEXTS,
            chars: MAX_CHARS
        }
    );
}

#[tokio::test]
async fn a_missing_model_or_engine_says_so() {
    let missing = setup("echo", false);
    assert!(!missing.embedder.needs_key());
    assert_eq!(
        missing.embedder.check_ready("embeddinggemma-2"),
        Err(ProviderError::NotInstalled("embeddinggemma-2".into()))
    );
    let texts = vec!["un".to_owned()];
    let stop = StopSignal::default();
    assert_eq!(
        missing
            .embedder
            .embed(None, request(&texts, EmbedRole::Passage, None, &stop))
            .await,
        Err(ProviderError::NotInstalled("embeddinggemma-2".into()))
    );
    let ready = setup("echo", true);
    assert_eq!(ready.embedder.check_ready("embeddinggemma-2"), Ok(()));
    assert!(ready.embedder.available());
    assert!(matches!(
        ready.embedder.check_ready("embeddinggemma-1"),
        Err(ProviderError::Unsupported(_))
    ));

    // No programs at all, or the processor build without its server.
    let dir = tempfile::tempdir().unwrap();
    let models = ModelManager::new(dir.path().to_owned(), &EMBEDDING);
    for host in [
        LlamaHost::none(),
        LlamaHost::new(
            Some(Llama::at(dir.path().join("llama-mtmd-cli"))),
            Vec::new(),
            false,
            None,
            PathBuf::new(),
            PathBuf::new(),
        ),
    ] {
        let embedder = LocalEmbedder::new(models.clone(), Arc::new(host));
        assert!(!embedder.available());
        assert!(matches!(
            embedder.check_ready("embeddinggemma-2"),
            Err(ProviderError::Unsupported(m)) if m.contains("no engine")
        ));
    }
}

#[test]
fn media_needs_server_and_both_files() {
    let dir = tempfile::tempdir().unwrap();
    let fake_server = dir.path().join("llama-server");
    std::fs::write(&fake_server, b"").unwrap();
    let llama = Llama::at(dir.path().join("llama-mtmd-cli"));
    // Without llama-server beside llama-mtmd-cli (no executable), media is unsupported unless
    // server_command succeeds; test both missing engine and missing model files.
    let host_no_server = Arc::new(LlamaHost::none());
    let models = ModelManager::new(dir.path().to_owned(), &EMBEDDING);
    let no_server = LocalEmbedder::new(models.clone(), host_no_server);
    assert!(no_server.supports_media("embeddinggemma-2"));
    assert!(!no_server.supports_media("other"));
    assert!(!no_server.available());
    assert!(matches!(
        no_server.check_media_ready("embeddinggemma-2"),
        Err(ProviderError::Unsupported(m)) if m.contains("no engine")
    ));

    let host_with_server = Arc::new(LlamaHost::new(
        Some(llama),
        Vec::new(),
        false,
        None,
        PathBuf::new(),
        dir.path().join("scratch"),
    ));
    let embedder = LocalEmbedder::new(models, host_with_server);
    if embedder.available() && cpu::missing_features().is_empty() {
        assert_eq!(
            embedder.check_media_ready("embeddinggemma-2"),
            Err(ProviderError::NotInstalled("embeddinggemma-2".into()))
        );
        std::fs::write(dir.path().join("embeddinggemma-2-Q8_0.gguf"), b"base").unwrap();
        assert_eq!(
            embedder.check_media_ready("embeddinggemma-2"),
            Err(ProviderError::NotInstalled(EMBEDDING_MEDIA_ID.into()))
        );
    }
}

/// A real embedding through the real engine, when both are at hand: `EMBED_SMOKE_DIR` names
/// a folder holding the pinned model file, and `KALAMU_LLAMA_DIR` the folder with
/// `llama-server`. Run with `cargo test -p kalamu-offline embed::tests::smoke --
/// --ignored --nocapture`.
#[tokio::test]
#[ignore = "needs the engine and the model"]
async fn smoke() {
    let dir = std::env::var("EMBED_SMOKE_DIR").unwrap();
    let llama = Llama::locate(&[]).expect("KALAMU_LLAMA_DIR names the engine's folder");
    assert!(llama.serves(), "llama-server is beside llama-mtmd-cli");
    let host = Arc::new(LlamaHost::new(
        Some(llama),
        Vec::new(),
        false,
        None,
        std::env::temp_dir(),
        std::env::temp_dir().join("kalamu-offline-scratch"),
    ));
    let embedder = LocalEmbedder::new(ModelManager::new(dir.into(), &EMBEDDING), host);
    embedder.check_ready("embeddinggemma-2").unwrap();
    let stop = StopSignal::default();
    let passages = vec![
        "Dakar, le 3 mai 1957. Les cheminots de la ligne Dakar-Niger sont en grève pour leurs \
         salaires."
            .to_owned(),
        "La récolte d'arachide de la région de Kaolack a été abondante cette année.".to_owned(),
    ];
    let query = vec!["grève des travailleurs du chemin de fer".to_owned()];
    let started = Instant::now();
    let p = embedder
        .embed(None, request(&passages, EmbedRole::Passage, None, &stop))
        .await
        .unwrap();
    let q = embedder
        .embed(None, request(&query, EmbedRole::Query, None, &stop))
        .await
        .unwrap();
    let dot = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let (strike, harvest) = (
        dot(&q.vectors[0], &p.vectors[0]),
        dot(&q.vectors[0], &p.vectors[1]),
    );
    println!(
        "{:.2} s: strike {strike:.3}, harvest {harvest:.3}",
        started.elapsed().as_secs_f32()
    );
    assert!(strike > harvest);
}
