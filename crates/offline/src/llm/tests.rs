#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use crate::llama::Llama;
use kalamu_core::{AnalysisSchema, Field, FieldKind, PieceRef, PreparedInput};

/// As for the OCR models: results are cached under the model's id, which holds neither the
/// files' revision nor llama.cpp's build. When this fails, decide whether the new files
/// answer differently; if they may, give the model a new id (here and in the catalogue).
#[test]
fn a_new_model_file_is_a_decision_about_the_model_id() {
    let files: Vec<(&str, &str)> = LLM_MODELS
        .iter()
        .flat_map(|m| std::iter::once(m).chain(m.pair))
        .map(|f| (f.id, &f.sha256[..8]))
        .collect();
    assert_eq!(
        files,
        [
            ("gemma-4-e4b", "676c3507"),
            ("gemma-4-e4b-encoder", "7498a37c"),
            ("gemma-4-e2b", "fa401b55"),
            ("gemma-4-e2b-encoder", "021059cc"),
            ("gemma-4-12b", "93567e57"),
            ("gemma-4-12b-encoder", "cb018338"),
            ("afrique-qwen-8b", "cde2428c"),
            ("sunflower-9b", "d5e6ce1b"),
            ("gemma-4-26b", "3eca3b8f"),
            ("gemma-4-26b-encoder", "a359953a"),
            ("gemma-4-31b", "179cfb99"),
            ("gemma-4-31b-encoder", "6bd60bdb"),
            ("qwen-4-35b-a3b", "e460b427"),
            ("qwen-4-35b-a3b-encoder", "96366d80"),
            ("mistral-5-nano", "ddd9c24d"),
            ("mistral-5-nano-encoder", "8684b6ce"),
        ]
    );
}

/// Every model has a recipe, and an encoder when it reads page images and only then; the catalogue
/// offers it for pages by the same rule.
#[test]
fn every_model_has_a_recipe_and_one_that_reads_pages_an_encoder() {
    let catalog = kalamu_catalog::Catalog::bundled();
    for model in &LLM_MODELS {
        let recipe = recipe(model.id).unwrap_or_else(|| panic!("{} has no recipe", model.id));
        let pages = recipe.pages.is_some();
        assert_eq!(model.pair.is_some(), pages, "{}'s encoder", model.id);
        let listed = catalog.model(&ProviderId::new(LLM_ID), model.id).unwrap();
        assert_eq!(
            listed.inputs.iter().any(|i| i.starts_with("image/")),
            pages,
            "{}'s inputs",
            model.id
        );
    }
    assert_eq!(RECIPES.len(), LLM_MODELS.len());
}

#[test]
fn the_catalogue_matches_what_the_models_can_do() {
    let catalog = kalamu_catalog::Catalog::bundled();
    let llm = LocalLlm::new(
        ModelManager::new(".".into(), &LLM),
        Arc::new(LlamaHost::none()),
    );
    for recipe in &RECIPES {
        let model = catalog
            .model(&ProviderId::new(LLM_ID), recipe.model)
            .unwrap();
        assert_eq!(model.tasks, [Task::Analysis], "{}", model.id);
        assert_eq!(
            model.limits.max_output_tokens,
            Some(MAX_TOKENS),
            "{}",
            model.id
        );
        assert!(model.reasoning.is_none(), "{}", model.id);
        assert_eq!(
            output_limit(&model.tuning(Task::Analysis, None)),
            MAX_TOKENS
        );
        for input in &model.inputs {
            assert!(
                llm.accepted_inputs(Task::Analysis)
                    .contains(&input.as_str()),
                "{input}"
            );
        }
    }
}

#[test]
fn a_model_needs_the_server_and_both_files() {
    let dir = tempfile::tempdir().unwrap();
    let without = LocalLlm::new(
        ModelManager::new(dir.path().to_owned(), &LLM),
        Arc::new(LlamaHost::none()),
    );
    assert!(!without.available());
    assert!(matches!(
        without.check_ready("gemma-4-e4b", &LanguageChoice::Auto),
        Err(ProviderError::Unsupported(_))
    ));
    // The multimodal program alone, without `llama-server`.
    let multimodal = LocalLlm::new(
        ModelManager::new(dir.path().to_owned(), &LLM),
        Arc::new(LlamaHost::new(
            Some(Llama::at(dir.path().join("llama-mtmd-cli"))),
            Vec::new(),
            true,
            None,
            dir.path().to_owned(),
            dir.path().join("scratch"),
        )),
    );
    assert!(!multimodal.available());
    assert!(matches!(
        multimodal.check_ready("gemma-4-e4b", &LanguageChoice::Auto),
        Err(ProviderError::Unsupported(_))
    ));
}

fn request<'a>(
    input: &'a PreparedInput,
    fields: &'a AnalysisSchema,
    options: &'a kalamu_core::SetupOptions,
    tuning: &'a Tuning,
    stop: &'a kalamu_core::StopSignal,
) -> ProcessRequest<'a> {
    ProcessRequest {
        questions: None,
        task: Task::Analysis,
        model: "gemma-4-e4b",
        prompt: "You analyse historical documents.",
        user_prompt: "Fill in the fields.",
        input,
        languages: &LanguageChoice::Auto,
        options,
        tuning,
        analysis: Some(fields),
        stop,
    }
}

pub(super) fn summary() -> AnalysisSchema {
    let mut schema = AnalysisSchema {
        fields: vec![Field {
            key: String::new(),
            label: "Summary".into(),
            instructions: String::new(),
            kind: FieldKind::Text,
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    };
    schema.assign_keys();
    schema
}

#[test]
fn a_text_is_sent_whole_after_its_name_and_a_long_one_is_refused() {
    let fields = summary();
    let (options, tuning, stop) = Default::default();
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: "Le conseil s'est réuni.".as_bytes().to_vec().into(),
        file_name: "lettre.txt".into(),
    };
    let recipe = recipe("gemma-4-e4b").unwrap();
    let Reading::Text { system, user } = Reading::of(
        &request(&input, &fields, &options, &tuning, &stop),
        &fields,
        recipe,
    )
    .unwrap() else {
        panic!("a text reads as a text");
    };
    assert_eq!(system, "You analyse historical documents.");
    assert_eq!(
        user,
        "<document name=\"lettre.txt\">\nLe conseil s'est réuni.\n</document>\n\nFill in the fields."
    );
    let long = PreparedInput {
        bytes: "mot ".repeat(MAX_CHARS / 4 + 1).into_bytes().into(),
        ..input
    };
    let Err(ProviderError::InvalidRequest(message)) = Reading::of(
        &request(&long, &fields, &options, &tuning, &stop),
        &fields,
        recipe,
    ) else {
        panic!("a long text is refused");
    };
    assert!(message.contains("too long"), "{message}");
}

/// A page is refused before anything is loaded, by a model that has no encoder to read it with.
#[test]
fn a_model_for_texts_is_not_given_a_page() {
    let fields = summary();
    let (options, tuning, stop) = Default::default();
    let page = PreparedInput {
        piece: PieceRef::Whole,
        mime: "image/jpeg".into(),
        bytes: b"jpeg".to_vec().into(),
        file_name: "page.jpg".into(),
    };
    let of = |model: &str| {
        let recipe = recipe(model).unwrap();
        Reading::of(
            &request(&page, &fields, &options, &tuning, &stop),
            &fields,
            recipe,
        )
    };
    assert!(matches!(of("gemma-4-e4b"), Ok(Reading::Page { .. })));
    for texts_only in ["afrique-qwen-8b", "sunflower-9b"] {
        let Err(ProviderError::Unsupported(message)) = of(texts_only) else {
            panic!("a page is refused");
        };
        assert_eq!(
            message,
            format!("{texts_only} reads texts, not page images")
        );
    }
}

#[test]
fn the_output_limit_follows_the_catalogue_within_bounds() {
    let tuning = |n| Tuning {
        max_output_tokens: n,
        ..Tuning::default()
    };
    assert_eq!(output_limit(&tuning(None)), MAX_TOKENS);
    assert_eq!(output_limit(&tuning(Some(2048))), 2048);
    assert_eq!(output_limit(&tuning(Some(100))), MIN_TOKENS);
    assert_eq!(output_limit(&tuning(Some(128_000))), MAX_TOKENS);
}

#[tokio::test]
#[ignore = "needs the engine and a model"]
async fn smoke() {
    let dir = std::env::var("LLM_SMOKE_DIR").unwrap();
    let llama = Llama::locate(&[]).expect("KALAMU_LLAMA_DIR names the engine's folder");
    assert!(llama.serves(), "llama-server is beside llama-mtmd-cli");
    let host = Arc::new(LlamaHost::new(
        Some(llama),
        Vec::new(),
        true,
        None,
        std::env::temp_dir(),
        std::env::temp_dir().join("kalamu-offline-scratch"),
    ));
    let llm = LocalLlm::new(ModelManager::new(dir.into(), &LLM), host);
    let fields = summary();
    let (options, tuning, stop) = Default::default();
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: "Dakar, le 3 mai 1957. Le Gouverneur général a reçu ce matin les délégués \
                des syndicats, qui lui ont remis un mémoire sur les salaires."
            .as_bytes()
            .to_vec()
            .into(),
        file_name: "bulletin.txt".into(),
    };
    for model in LLM_MODELS.iter().filter(|m| llm.models().is_ready(m)) {
        let started = std::time::Instant::now();
        let mut req = request(&input, &fields, &options, &tuning, &stop);
        req.model = model.id;
        let output = llm.process(&ApiKey::new(""), req).await.unwrap();
        println!(
            "== {} ({:.1} s)\n{}",
            model.id,
            started.elapsed().as_secs_f32(),
            output.text
        );
        assert!(!output.fields.is_empty());
    }
}
