//! Live integration check against real `llama-server` instances (single-model with an API key
//! and router mode), driven by `.github/workflows/llama-server-live.yml` and kept `#[ignore]` so
//! normal workspace runs never depend on external binaries or model downloads.

use kalamu_core::{
    ApiKey, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider, ProviderError,
    ProviderId, SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::client;
use kalamu_providers::own::{
    Dialect, DiscoverError, ModelConfig, Patience, ServerConfig, discover, try_model,
};

fn required_env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|e| panic!("missing {name}: {e}"))
}

#[ignore = "requires live llama-server instances"]
#[tokio::test]
async fn live_llama_server_single_model_and_router() {
    let single_url = required_env("LLAMA_SERVER_SINGLE_URL");
    let api_key = required_env("LLAMA_SERVER_API_KEY");
    let router_url = required_env("LLAMA_SERVER_ROUTER_URL");

    let http = client();
    let key = ApiKey::new(&api_key);
    let wrong_key = ApiKey::new("wrong-key");

    // 1. Key enforcement and single-model discovery.
    assert!(
        matches!(
            discover(&http, &single_url, None, Patience::IN_PASSING).await,
            Err(DiscoverError::KeyNeeded { .. })
        ),
        "expected KeyNeeded without key"
    );
    assert!(
        matches!(
            discover(&http, &single_url, Some(&wrong_key), Patience::IN_PASSING).await,
            Err(DiscoverError::KeyRefused { .. })
        ),
        "expected KeyRefused with wrong key"
    );

    let found = discover(&http, &single_url, Some(&key), Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("single-model discovery failed: {e}"));
    assert_eq!(found.dialect, Dialect::OpenAi);
    assert!(found.address.ends_with("/v1"), "{}", found.address);
    assert_eq!(found.models.len(), 1, "{:?}", found.models);

    let model = &found.models[0];
    assert_eq!(model.context, Some(131_072));
    assert_eq!(model.serving_context, Some(4_096));
    assert_eq!(model.vision, Some(true));
    assert_eq!(model.quantisation.as_deref(), Some("Q4_0"));

    // 2. Provenance / identity reading.
    let cfg = ServerConfig {
        id: ProviderId::new("own-livetest"),
        name: "Live llama-server".into(),
        address: found.address.clone(),
        dialect: Dialect::OpenAi,
        key: true,
        at_once: 1,
        models: vec![ModelConfig {
            id: model.id.clone(),
            context: 4_096,
        }],
        another_computer: false,
    };
    let own = kalamu_providers::own::OwnServer::new(http.clone(), cfg.clone());
    let identity = own
        .identity(&key, &model.id)
        .await
        .unwrap_or_else(|| panic!("expected identity for single-model server"));
    assert_eq!(identity.quantisation.as_deref(), Some("Q4_0"));
    assert!(!identity.listed.is_empty());

    // 3. Full model trial (text question, bundled picture, strict JSON-schema form).
    let trial = try_model(
        &http,
        &cfg,
        &model.id,
        model.vision,
        model.audio,
        None,
        Some(&key),
    )
    .await;
    assert_eq!(trial.answers, Ok(()), "{trial:?}");
    assert!(
        trial.reads_pages,
        "expected vision trial to pass: {trial:?}"
    );
    assert!(
        trial.fills_forms,
        "expected JSON-schema form trial to pass: {trial:?}"
    );

    // 4. Context overflow refusal (must refuse clearly, never cut silently).
    let long_input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: "Archive record entry in Bamako, 3 May 1957. "
            .repeat(650)
            .into_bytes()
            .into(),
        file_name: "overflow.txt".into(),
    };
    let tuning = Tuning::default();
    let options = SetupOptions::default();
    let stop = StopSignal::default();
    let err = own
        .process(
            &key,
            ProcessRequest {
                questions: None,
                task: Task::TextExtraction,
                model: &model.id,
                prompt: "Transcribe diplomatically.",
                user_prompt: "Transcribe this page.",
                input: &long_input,
                languages: &LanguageChoice::Auto,
                options: &options,
                tuning: &tuning,
                analysis: None,
                stop: &stop,
            },
        )
        .await;
    assert!(
        matches!(&err, Err(ProviderError::InvalidRequest(m)) if m.contains("is longer than")),
        "expected InvalidRequest overflow error, got: {err:?}"
    );

    // 5. Router mode discovery must read args/modalities and leave models unloaded.
    let router = discover(&http, &router_url, None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("router discovery failed: {e}"));
    assert_eq!(router.dialect, Dialect::OpenAi);

    let text_model = router
        .models
        .iter()
        .find(|m| m.id == "gemma4-text")
        .unwrap_or_else(|| panic!("missing gemma4-text in {:?}", router.models));
    assert_eq!(text_model.loaded, Some(false));
    assert_eq!(text_model.serving_context, Some(4_096));
    assert_eq!(text_model.vision, Some(false));

    let vision_model = router
        .models
        .iter()
        .find(|m| m.id == "gemma4-vision")
        .unwrap_or_else(|| panic!("missing gemma4-vision in {:?}", router.models));
    assert_eq!(vision_model.loaded, Some(false));
    assert_eq!(vision_model.serving_context, Some(4_096));
    assert_eq!(vision_model.vision, Some(true));

    // Repeating discovery immediately confirms discovery did not trigger router autoloading.
    let second = discover(&http, &router_url, None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("second router discovery failed: {e}"));
    for expected_id in ["gemma4-text", "gemma4-vision"] {
        let model = second
            .models
            .iter()
            .find(|m| m.id == expected_id)
            .unwrap_or_else(|| panic!("missing {expected_id} on second discovery"));
        assert_eq!(
            model.loaded,
            Some(false),
            "{expected_id} autoloaded during discovery"
        );
    }
}
