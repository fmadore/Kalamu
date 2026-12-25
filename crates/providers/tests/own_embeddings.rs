//! A server's embedding models for the search by meaning (#373), against a local mock server:
//! Ollama's `/api/embed` sent several texts with the model's context and `truncate: false`, its
//! answer read as one vector of length 1 a text with the tokens it read; a text too long refused
//! in the server's words; the model's digest read now; a stop closing the request; the trial
//! asking for a vector of the length the server said; and discovery reading that length.
//!
//! `ollama_embed.json` and `ollama_embed_overflow.json` are written from Ollama's documentation
//! and source, not captured from a server: the first run by hand recorded no `/api/embed`.

mod common;

use std::time::{Duration, Instant};

use common::server_here;
use kalamu_core::{
    EmbedLimits, EmbedRequest, EmbedRole, Embedder, ProviderError, ProviderId, Reach, StopSignal,
};
use kalamu_providers::client;
use kalamu_providers::own::{
    Dialect, ModelConfig, OwnServer, Patience, ServerConfig, discover, embedders, try_embedding,
};
use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const MODEL: &str = "embeddinggemma:latest";

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}

fn config(address: &str) -> ServerConfig {
    ServerConfig {
        id: ProviderId::new("own-1a2b3c4d"),
        name: "Office Mac".into(),
        address: address.into(),
        dialect: Dialect::Ollama,
        key: false,
        at_once: 1,
        models: vec![ModelConfig {
            id: MODEL.into(),
            context: 2_048,
        }],
        another_computer: false,
    }
}

fn texts() -> Vec<String> {
    vec![
        "Réunion à la mosquée de Bamako, 3 mai 1957.".into(),
        "اجتماع في المسجد".into(),
    ]
}

fn request<'a>(texts: &'a [String], stop: &'a StopSignal) -> EmbedRequest<'a> {
    EmbedRequest {
        model: MODEL,
        role: EmbedRole::Passage,
        texts,
        dimensions: None,
        stop,
    }
}

fn length(v: &[f32]) -> f64 {
    v.iter()
        .map(|x| f64::from(*x) * f64::from(*x))
        .sum::<f64>()
        .sqrt()
}

async fn answering(template: ResponseTemplate) -> MockServer {
    let mock = server_here().await;
    Mock::given(method("POST"))
        .and(path("/api/embed"))
        .respond_with(template)
        .mount(&mock)
        .await;
    mock
}

#[tokio::test]
async fn several_texts_are_embedded_whole_with_the_model_s_context() {
    let mock =
        answering(ResponseTemplate::new(200).set_body_json(fixture("ollama_embed.json"))).await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    assert_eq!(
        Embedder::limits(&ollama, MODEL),
        EmbedLimits {
            texts: 8,
            // 2,048 tokens at two a character.
            chars: 1_000,
        }
    );
    let stop = StopSignal::default();
    let texts = texts();
    let out = ollama
        .embed(None, request(&texts, &stop))
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(out.vectors.len(), 2);
    for v in &out.vectors {
        assert_eq!(v.len(), 768);
        assert!((length(v) - 1.0).abs() < 1e-5);
    }
    assert_ne!(out.vectors[0], out.vectors[1]);
    assert_eq!(out.input_tokens, 31, "the tokens Ollama read");

    let sent = mock.received_requests().await.unwrap_or_default();
    let body: Value = sent[0].body_json().unwrap_or_default();
    assert_eq!(body["model"], MODEL);
    assert_eq!(body["input"], json!(texts));
    assert_eq!(body["truncate"], json!(false), "never embedded in part");
    assert_eq!(body["options"]["num_ctx"], json!(2_048));
    assert!(body.get("dimensions").is_none());
    assert!(
        sent[0].headers.get("authorization").is_none(),
        "no key for a server that asks none"
    );
}

#[tokio::test]
async fn a_text_longer_than_the_model_reads_is_refused_in_plain_words() {
    let mock =
        answering(ResponseTemplate::new(400).set_body_json(fixture("ollama_embed_overflow.json")))
            .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let stop = StopSignal::default();
    let texts = texts();
    let err = ollama.embed(None, request(&texts, &stop)).await;
    let Err(ProviderError::InvalidRequest(words)) = err else {
        panic!("{err:?}");
    };
    assert!(words.contains("longer than embeddinggemma:latest reads on Office Mac"));
    assert!(words.contains("nothing of it was embedded"));
    assert!(words.contains("exceeds the context length"));
}

#[tokio::test]
async fn a_text_over_the_limit_or_a_vector_of_zeros_is_never_taken() {
    let mock = answering(ResponseTemplate::new(200).set_body_json(json!({
        "model": MODEL, "embeddings": [[0.0, 0.0, 0.0]], "prompt_eval_count": 3
    })))
    .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let stop = StopSignal::default();
    // Refused before it is sent.
    let long = ["a".repeat(1_001)];
    assert!(matches!(
        ollama.embed(None, request(&long, &stop)).await,
        Err(ProviderError::InvalidRequest(m)) if m.contains("too long")
    ));
    assert!(
        mock.received_requests()
            .await
            .unwrap_or_default()
            .is_empty()
    );
    let short = ["a".to_string()];
    assert!(ollama.embed(None, request(&short, &stop)).await.is_err());
}

#[tokio::test]
async fn a_stop_closes_the_request_and_the_server_s_work() {
    let mock = answering(
        ResponseTemplate::new(200)
            .set_body_json(fixture("ollama_embed.json"))
            .set_delay(Duration::from_secs(30)),
    )
    .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    let stop = StopSignal::default();
    let stopper = stop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(300)).await;
        stopper.stop();
    });
    let started = Instant::now();
    let texts = texts();
    let out = ollama.embed(None, request(&texts, &stop)).await;
    assert_eq!(out, Err(ProviderError::Interrupted));
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[tokio::test]
async fn the_model_s_version_is_the_digest_the_server_gives_now() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_tags.json")))
        .mount(&mock)
        .await;
    let ollama = OwnServer::new(client(), config(&mock.uri()));
    assert_eq!(
        ollama.version(None, MODEL).await,
        Ok(Some(
            "85462619ee721b466c5927d109d4cb765861907d5417b9109caebc4e614679f1".into()
        ))
    );
    assert_eq!(
        ollama.version(None, "embeddinggemma").await,
        Ok(Some(
            "85462619ee721b466c5927d109d4cb765861907d5417b9109caebc4e614679f1".into()
        )),
        "omitted :latest matches the :latest entry in /api/tags"
    );
    assert!(matches!(
        ollama.version(None, "nomic-embed-text:latest").await,
        Err(ProviderError::InvalidRequest(m)) if m.contains("no longer on Office Mac")
    ));
}

#[tokio::test]
async fn where_its_texts_go_is_decided_by_the_address_alone() {
    let here = OwnServer::new(client(), config("http://localhost:11434"));
    assert_eq!(Embedder::reach(&here), Reach::ThisComputer);
    let away = OwnServer::new(client(), config("http://192.168.1.20:11434"));
    assert_eq!(Embedder::reach(&away), Reach::Network);
    // A server that asks no key on the network is still on the network.
    assert!(!Embedder::needs_key(&away));
    // One embedder per server spoken to in Ollama's way.
    let open_ai = ServerConfig {
        dialect: Dialect::OpenAi,
        id: ProviderId::new("own-99999999"),
        ..config("http://localhost:8000/v1")
    };
    let listed = embedders(client(), &[config("http://localhost:11434"), open_ai]);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id(), ProviderId::new("own-1a2b3c4d"));
}

#[tokio::test]
async fn an_embedding_model_earns_the_search_by_meaning_in_a_trial() {
    let mock =
        answering(ResponseTemplate::new(200).set_body_json(fixture("ollama_embed.json"))).await;
    // The fixture answers two vectors for one text: refused, as every answer is.
    let tried = try_embedding(
        &client(),
        &config(&mock.uri()),
        MODEL,
        Some(768),
        None,
        None,
    )
    .await;
    assert!(tried.embeds.is_err());

    let one = |length: usize| {
        let v: Vec<f64> = (0..length).map(|i| ((i % 7) as f64) - 3.0).collect();
        ResponseTemplate::new(200)
            .set_body_json(json!({ "model": MODEL, "embeddings": [v], "prompt_eval_count": 20 }))
    };
    let mock = answering(one(768)).await;
    let tried = try_embedding(
        &client(),
        &config(&mock.uri()),
        MODEL,
        Some(768),
        None,
        None,
    )
    .await;
    assert_eq!(tried.embeds, Ok(768));
    let body: Value = mock.received_requests().await.unwrap_or_default()[0]
        .body_json()
        .unwrap_or_default();
    assert_eq!(
        body["options"]["num_ctx"],
        json!(4_096),
        "the trial's context when none is given"
    );
    assert_eq!(body["truncate"], json!(false));
    // A model with a smaller context is tried at its own context rather than 4,096.
    let tried = try_embedding(
        &client(),
        &config(&mock.uri()),
        MODEL,
        Some(768),
        Some(512),
        None,
    )
    .await;
    assert_eq!(tried.embeds, Ok(768));
    let body: Value = mock.received_requests().await.unwrap_or_default()[1]
        .body_json()
        .unwrap_or_default();
    assert_eq!(body["options"]["num_ctx"], json!(512));
    // Where the server does not say, what came back is kept.
    let tried = try_embedding(&client(), &config(&mock.uri()), MODEL, None, None, None).await;
    assert_eq!(tried.embeds, Ok(768));

    // Another length than the server said, or no number but zeros: not offered.
    let mock = answering(one(384)).await;
    let tried = try_embedding(
        &client(),
        &config(&mock.uri()),
        MODEL,
        Some(768),
        None,
        None,
    )
    .await;
    let Err(failed) = tried.embeds else {
        panic!("a vector of the wrong length was taken");
    };
    assert!(failed.words.contains("384 numbers where 768"));
    let zeros = answering(ResponseTemplate::new(200).set_body_json(
        json!({ "model": MODEL, "embeddings": [vec![0.0; 768]], "prompt_eval_count": 20 }),
    ))
    .await;
    let tried = try_embedding(
        &client(),
        &config(&zeros.uri()),
        MODEL,
        Some(768),
        None,
        None,
    )
    .await;
    assert!(tried.embeds.is_err());
    // A model that refuses: its failure, in its words.
    let refused = answering(
        ResponseTemplate::new(400)
            .set_body_json(json!({ "error": "\"gemma3:4b\" does not support embeddings" })),
    )
    .await;
    let tried = try_embedding(
        &client(),
        &config(&refused.uri()),
        MODEL,
        Some(768),
        None,
        None,
    )
    .await;
    let Err(failed) = tried.embeds else {
        panic!("a refusal was taken");
    };
    assert!(failed.words.contains("does not support embeddings"));
}

#[tokio::test]
async fn discovery_reads_the_length_of_an_embedding_model_s_vectors() {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_version.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_tags.json")))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .and(body_partial_json(json!({ "model": MODEL })))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_show_embedding.json")),
        )
        .mount(&mock)
        .await;
    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let gemma = found
        .models
        .iter()
        .find(|m| m.id == MODEL)
        .unwrap_or_else(|| panic!("{:?}", found.models));
    assert_eq!(gemma.embedding, Some(true));
    assert_eq!(gemma.completion, Some(false));
    assert_eq!(gemma.vector_length, Some(768), "gemma3.embedding_length");
    assert_eq!(gemma.context, Some(2_048));
    assert_eq!(gemma.serving_context, Some(2_048));
    // Models listed with `details.embedding_length` in `/api/tags` still carry it even when
    // `/api/show` is not read; a model without it in `/api/tags` or `/api/show` has none.
    let without_details = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_version.json")))
        .mount(&without_details)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "models": [{ "name": "bare-embed:latest", "capabilities": ["embedding"] }]
        })))
        .mount(&without_details)
        .await;
    let bare = discover(
        &client(),
        &without_details.uri(),
        None,
        Patience::IN_PASSING,
    )
    .await
    .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(bare.models[0].vector_length, None);
}

#[tokio::test]
async fn embeddinggemma_2_prefers_projected_output_length_over_backbone_width() {
    // Recorded from Ollama 0.40.23 (Apple Silicon MLX): `/api/show` reports the 512-dim backbone
    // width (`embedding_gemma2.embedding_length`), while `/api/tags` (`details.embedding_length`)
    // and `/api/embed` report the projected 768-dim output vector.
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_version.json")))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_tags_embeddinggemma_2.json")),
        )
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .and(body_partial_json(
            json!({ "model": "embeddinggemma-2:270m" }),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_show_embeddinggemma_2.json")),
        )
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/embed"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(fixture("ollama_embed_embeddinggemma_2.json")),
        )
        .mount(&mock)
        .await;

    let found = discover(&client(), &mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    let eg2 = found
        .models
        .iter()
        .find(|m| m.id == "embeddinggemma-2:270m")
        .unwrap_or_else(|| panic!("{:?}", found.models));
    assert_eq!(eg2.embedding, Some(true));
    assert_eq!(eg2.completion, Some(false));
    assert_eq!(
        eg2.vector_length,
        Some(768),
        "projected output length from details.embedding_length, not 512 backbone width"
    );
    assert_eq!(eg2.context, Some(262_144));

    let tried = try_embedding(
        &client(),
        &config(&mock.uri()),
        "embeddinggemma-2:270m",
        eg2.vector_length,
        eg2.context,
        None,
    )
    .await;
    assert_eq!(tried.embeds, Ok(768));

    // GGUF builds expose `<arch>.embedding_length_out` (768) beside `<arch>.embedding_length` (512)
    // in `/api/show`'s `model_info`; prefer `embedding_length_out` even when `/api/tags` omits
    // `details.embedding_length`.
    let gguf_mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(fixture("ollama_version.json")))
        .mount(&gguf_mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "models": [{
                "name": "embeddinggemma-2:270m",
                "details": { "format": "gguf" },
                "capabilities": ["embedding"]
            }]
        })))
        .mount(&gguf_mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "capabilities": ["embedding"],
            "model_info": {
                "general.architecture": "gemma-embedding2",
                "gemma-embedding2.context_length": 262_144,
                "gemma-embedding2.embedding_length": 512,
                "gemma-embedding2.embedding_length_out": 768
            }
        })))
        .mount(&gguf_mock)
        .await;
    let found_gguf = discover(&client(), &gguf_mock.uri(), None, Patience::IN_PASSING)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(found_gguf.models[0].vector_length, Some(768));
}
