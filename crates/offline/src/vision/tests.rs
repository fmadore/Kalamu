#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::device::Backend;
use crate::llama::{Llama, page_image};
use kalamu_core::LanguageCode;

/// A page from the repository's samples.
fn sample(name: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../samples")
        .join(name)
}

/// Results are cached under the model's id, which holds neither the files' revision nor
/// llama.cpp's build: a new conversion of a model, or a new llama.cpp in
/// `scripts/llama.json`, would otherwise reuse pages read by the old one. When this fails,
/// decide whether the new one reads differently; if it may, give the model a new id (here
/// and in the catalogue) so earlier results stay theirs, then update the values below.
///
/// The engine the ids were decided for: b13598 (docs/decisions/2026-12-22-mistral-5-nano.md),
/// which reads a page at the size 1.2.0 and b12110 did (`image_max_tokens`) and wrote the same
/// text in the workflow's comparison (`glm-ocr` identical, `lightonocr-3-1b` identical text with
/// three 1/1000 box-coordinate roundings), so pages earlier builds read stay the model's. A
/// branch that moves to a newer one lists both until the workflow has pinned it there, after its
/// builds pass.
#[test]
fn a_new_engine_or_model_file_is_a_decision_about_the_model_id() {
    let pin: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scripts/llama.json"),
        )
        .unwrap(),
    )
    .unwrap();
    let version = pin["version"].as_str().unwrap();
    assert!(["b13598"].contains(&version), "{version}");
    let files: Vec<(&str, &str)> = VISION_MODELS
        .iter()
        .flat_map(|m| std::iter::once(m).chain(m.pair))
        .map(|f| (f.id, &f.sha256[..8]))
        .collect();
    assert_eq!(
        files,
        [
            ("lightonocr-3-1b", "2cf9771a"),
            ("lightonocr-3-1b-encoder", "7bbf40e6"),
            ("lightonocr-3-4b", "eb9f84e8"),
            ("lightonocr-3-4b-encoder", "fd5acde1"),
            ("glm-ocr", "45bc244a"),
            ("glm-ocr-encoder", "9c4b58e3"),
            ("soma-1x-lite", "389ee2aa"),
            ("soma-1x-lite-encoder", "39682081"),
            ("german-handwriting-1b", "94c54222"),
            ("german-handwriting-1b-encoder", "419421b9"),
            ("nuqta-ocr-0.8b", "9e668a31"),
            ("nuqta-ocr-0.8b-encoder", "ca24aaf3"),
            ("urdu-nastaliq-2b", "569cf9a5"),
            ("urdu-nastaliq-2b-encoder", "f282698d"),
        ]
    );
}

#[test]
fn every_model_has_a_recipe_and_an_encoder() {
    for model in &VISION_MODELS {
        assert!(recipe(model.id).is_some(), "{} has no recipe", model.id);
        assert!(model.pair.is_some(), "{} has no image encoder", model.id);
    }
    assert_eq!(RECIPES.len(), VISION_MODELS.len());
}

#[test]
fn a_large_page_is_sent_at_the_size_the_model_reads() {
    let page = image::DynamicImage::new_luma8(3000, 2000);
    let mut jpeg = std::io::Cursor::new(Vec::new());
    page.write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
    let (bytes, extension) = page_image(jpeg.get_ref(), "image/jpeg", 1540).unwrap();
    assert_eq!(extension, "png");
    let resized = image::load_from_memory(&bytes).unwrap();
    assert_eq!((resized.width(), resized.height()), (1540, 1027));
    let (same, extension) = page_image(jpeg.get_ref(), "image/jpeg", 4000).unwrap();
    assert_eq!((same.len(), extension), (jpeg.get_ref().len(), "jpg"));
}

#[test]
fn the_arguments_name_the_files_and_the_fixed_settings() {
    let lighton = recipe("lightonocr-3-1b").unwrap();
    let args = arguments(
        std::path::Path::new("m.gguf"),
        std::path::Path::new("e.gguf"),
        std::path::Path::new("p.png"),
        lighton,
        4,
    );
    let pair = |flag: &str| {
        let i = args.iter().position(|a| a == flag).unwrap();
        args[i + 1].clone()
    };
    assert_eq!(pair("-m"), "m.gguf");
    assert_eq!(pair("--mmproj"), "e.gguf");
    assert_eq!(pair("--image"), "p.png");
    assert_eq!(pair("-p"), "<__media__>grounding\n");
    assert_eq!(pair("--temp"), "0");
    assert_eq!(pair("-t"), "4");
    assert_eq!(pair("--image-max-tokens"), "3025");
    assert!(args.iter().any(|a| a == "--no-warmup"));
    assert!(
        !args
            .iter()
            .any(|a| a == "-sys" || a == "--chat-template" || a == "--repeat-penalty")
    );

    let soma = recipe("soma-1x-lite").unwrap();
    let soma_args = arguments(
        std::path::Path::new("s.gguf"),
        std::path::Path::new("se.gguf"),
        std::path::Path::new("p.png"),
        soma,
        4,
    );
    let spair = |flag: &str| {
        let i = soma_args.iter().position(|a| a == flag).unwrap();
        soma_args[i + 1].clone()
    };
    assert_eq!(spair("--image-max-tokens"), "3136");
    assert_eq!(spair("-c"), "12288");
    assert!(spair("-sys").contains("<block label="));
    assert!(spair("--chat-template").contains("<think>\n\n</think>"));

    let path = std::path::Path::new("p");
    let german = arguments(
        path,
        path,
        path,
        recipe("german-handwriting-1b").unwrap(),
        4,
    );
    let after = |flag: &str| {
        let i = german.iter().position(|a| a == flag).unwrap();
        german[i + 1].as_str()
    };
    assert_eq!(after("-p"), "<__media__>");
    assert_eq!(
        (after("--repeat-penalty"), after("--repeat-last-n")),
        ("1.1", "20")
    );
}

/// The page image's tokens are read in one batch, and leave the answer its room.
#[test]
fn a_page_image_fits_the_batch_and_the_context() {
    for recipe in &RECIPES {
        assert!(recipe.image_max_tokens <= BATCH, "{}", recipe.model);
        let sys_tokens = recipe
            .system_prompt
            .map_or(0, |s| (s.len() as u32).div_ceil(3));
        assert!(
            recipe.image_max_tokens + sys_tokens + recipe.max_tokens <= recipe.context,
            "{}",
            recipe.model
        );
    }
}

#[test]
fn the_catalogue_matches_what_the_models_can_do() {
    let catalog = kalamu_catalog::Catalog::bundled();
    for recipe in &RECIPES {
        let model = catalog
            .model(&ProviderId::new(VISION_ID), recipe.model)
            .unwrap();
        assert!(!model.accepts_prompt && !model.takes_language);
        assert_eq!(
            model.layout,
            matches!(recipe.reading, Reading::Grounded | Reading::Blocks),
            "{}",
            model.id
        );
        let vision = Vision::new(
            ModelManager::new(".".into(), &VISION),
            Arc::new(LlamaHost::none()),
        );
        for input in &model.inputs {
            assert!(
                vision
                    .accepted_inputs(Task::TextExtraction)
                    .contains(&input.as_str())
            );
        }
    }
}

#[test]
fn a_model_needs_the_engine_and_both_files() {
    let dir = tempfile::tempdir().unwrap();
    let without = Vision::new(
        ModelManager::new(dir.path().to_owned(), &VISION),
        Arc::new(LlamaHost::none()),
    );
    assert!(!without.available());
    assert!(matches!(
        without.check_ready("glm-ocr", &LanguageChoice::Auto),
        Err(ProviderError::Unsupported(_))
    ));
    let engine = Llama::at(dir.path().join("llama-mtmd-cli"));
    let with = Vision::new(
        ModelManager::new(dir.path().to_owned(), &VISION),
        Arc::new(LlamaHost::new(
            Some(engine),
            Vec::new(),
            true,
            None,
            dir.path().to_owned(),
            dir.path().join("scratch"),
        )),
    );
    let french = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    if cpu::missing_features().is_empty() {
        assert_eq!(
            with.check_ready("glm-ocr", &french),
            Err(ProviderError::NotInstalled("glm-ocr".into()))
        );
    }
    assert!(matches!(
        with.check_ready("nothing", &french),
        Err(ProviderError::Unsupported(_))
    ));
}

/// A page is made ready before the model's turn is waited for, so the model reads the next page
/// as soon as it ends one: here a page that cannot be read is refused while another holds the
/// turn.
#[tokio::test]
async fn a_page_is_made_ready_while_another_is_read() {
    if !cpu::missing_features().is_empty() {
        return;
    }
    let host = Arc::new(LlamaHost::none());
    let vision = Vision::new(ModelManager::new(".".into(), &VISION), host.clone());
    let input = kalamu_core::PreparedInput {
        piece: kalamu_core::PieceRef::page(1),
        mime: "image/png".into(),
        bytes: b"not a picture".to_vec().into(),
        file_name: "p1.png".into(),
    };
    let (held, holding) = std::sync::mpsc::channel();
    let (done, wait) = std::sync::mpsc::channel::<()>();
    let reading = std::thread::spawn(move || {
        let _turn = host.turn();
        held.send(()).unwrap();
        let _ = wait.recv();
    });
    holding.recv().unwrap();
    let refused = tokio::time::timeout(
        std::time::Duration::from_secs(20),
        vision.process(
            &ApiKey::new(""),
            ProcessRequest {
                questions: None,
                task: Task::TextExtraction,
                model: "glm-ocr",
                prompt: "",
                user_prompt: "",
                input: &input,
                languages: &LanguageChoice::Auto,
                options: &kalamu_core::SetupOptions::default(),
                tuning: &Tuning::default(),
                analysis: None,
                stop: &kalamu_core::StopSignal::default(),
            },
        ),
    )
    .await;
    drop(done);
    reading.join().unwrap();
    let Ok(Err(ProviderError::InvalidRequest(message))) = refused else {
        panic!("refused without waiting for the turn");
    };
    assert!(message.contains("unreadable"), "{message}");
}

/// A real page through the real engine, when both are at hand: `VISION_SMOKE_DIR` names a
/// folder holding the pinned model files, and `KALAMU_LLAMA_DIR` the engine. Run with
/// `cargo test -p kalamu-offline vision::tests::smoke -- --ignored --nocapture`. A model that
/// reads one script or one kind of page is given its own in `VISION_SMOKE_PAGE` (a JPEG or PNG),
/// and what it read is printed to be judged by eye.
#[tokio::test]
#[ignore = "needs the engine and a model"]
async fn smoke() {
    let dir = std::env::var("VISION_SMOKE_DIR").unwrap();
    let llama = Llama::locate(&[]).expect("KALAMU_LLAMA_DIR names the engine's folder");
    // The graphics builds too, when they are in the same folder and find a device.
    let graphics = [
        Llama::locate_vulkan(&[]).map(|p| (Backend::Vulkan, p)),
        Llama::locate_opencl(&[]).map(|p| (Backend::OpenCl, p)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let host = Arc::new(LlamaHost::new(
        Some(llama),
        graphics,
        true,
        None,
        std::env::temp_dir().join("kalamu-opencl-kernels"),
        std::env::temp_dir().join("kalamu-offline-scratch"),
    ));
    host.find_graphics_processor();
    let vision = Vision::new(ModelManager::new(dir.into(), &VISION), host);
    println!("== reading on {:?}", vision.placements());
    let own = std::env::var_os("VISION_SMOKE_PAGE").map(std::path::PathBuf::from);
    let page = own
        .clone()
        .unwrap_or_else(|| sample("bulletin-page.jpg").into());
    let png = page.extension().is_some_and(|e| e == "png");
    let page = std::fs::read(page).unwrap();
    let input = kalamu_core::PreparedInput {
        piece: kalamu_core::PieceRef::page(1),
        mime: if png { "image/png" } else { "image/jpeg" }.into(),
        bytes: page.into(),
        file_name: "bulletin-p1.jpg".into(),
    };
    for model in VISION_MODELS.iter().filter(|m| vision.models().is_ready(m)) {
        let started = std::time::Instant::now();
        let output = vision
            .process(
                &ApiKey::new(""),
                ProcessRequest {
                    questions: None,
                    task: Task::TextExtraction,
                    model: model.id,
                    prompt: "",
                    user_prompt: "",
                    input: &input,
                    languages: &LanguageChoice::Auto,
                    options: &kalamu_core::SetupOptions::default(),
                    tuning: &Tuning::default(),
                    analysis: None,
                    stop: &kalamu_core::StopSignal::default(),
                },
            )
            .await
            .unwrap();
        println!(
            "== {} ({:.1} s, {} blocks)\n{}",
            model.id,
            started.elapsed().as_secs_f32(),
            output.regions.len(),
            output.text
        );
        assert!(
            own.is_some() || output.text.to_uppercase().contains("BULLETIN"),
            "{}",
            output.text
        );
    }
}
