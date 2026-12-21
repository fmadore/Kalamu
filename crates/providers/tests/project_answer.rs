//! A question asked of a project's passages (#323), through every provider with structured
//! output: the passages a search found sent numbered with the question, the answer's fields (a
//! choice and sentences that cite the passages) asked for by schema, and the recorded answer in
//! `fixtures/cited/project_answer.json` read back the same by each. Its first sentence quotes a
//! French and an Arabic passage word for word; its second quotes words no passage holds: looked
//! for in the passages, the first is kept with both quotations and the second kept apart.

use kalamu_core::project_answer::{self, Passages, place_all, read, request, schema};
use kalamu_core::{
    ApiKey, FieldAnswer, LanguageChoice, PieceRef, PreparedInput, ProcessRequest, Provider,
    SetupOptions, StopSignal, Task, Tuning,
};
use kalamu_providers::{Anthropic, Gemini, Mistral, OpenAi, client};
use wiremock::matchers::{body_string_contains, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn answer() -> String {
    let path = format!(
        "{}/tests/fixtures/cited/project_answer.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str::<serde_json::Value>(&text)
        .map(|v| v.to_string())
        .unwrap_or_default()
}

fn passages() -> Passages {
    Passages::new(&[
        "L’association des étudiants a demandé au recteur une salle de prière.\nIl a promis \
         de répondre avant la rentrée."
            .to_string(),
        "طلبت الجمعية قاعة للصلاة في الحرم الجامعي.".to_string(),
    ])
}

static STOP: std::sync::LazyLock<StopSignal> = std::sync::LazyLock::new(StopSignal::default);
static TUNING: std::sync::LazyLock<Tuning> = std::sync::LazyLock::new(Tuning::default);

/// Mounts each provider's endpoint, answering when the request holds the numbered passages,
/// the question and the answer's fields.
async fn serve(server: &MockServer, answer: &str) {
    let ok = |body: serde_json::Value| ResponseTemplate::new(200).set_body_json(body);
    let sent = |m: wiremock::MockBuilder| {
        m.and(body_string_contains("[2] طلبت الجمعية"))
            .and(body_string_contains("The researcher's question: Pourquoi"))
            .and(body_string_contains("\"sentences\""))
            .and(body_string_contains("\"answered\""))
    };
    sent(Mock::given(method("POST")).and(path("/models/gemini-3.8-flash:streamGenerateContent")))
        .respond_with(ok(serde_json::json!({
            "candidates": [{ "finishReason": "STOP",
                "content": { "parts": [{ "text": answer }] } }],
        })))
        .mount(server)
        .await;
    sent(Mock::given(method("POST")).and(path("/responses")))
        .respond_with(ok(serde_json::json!({
            "model": "gpt-6-luna",
            "output": [{ "type": "message",
                "content": [{ "type": "output_text", "text": answer }] }],
        })))
        .mount(server)
        .await;
    sent(Mock::given(method("POST")).and(path("/messages")))
        .respond_with(ok(serde_json::json!({
            "model": "claude-haiku-5-5", "stop_reason": "end_turn",
            "content": [{ "type": "text", "text": answer }],
        })))
        .mount(server)
        .await;
    sent(Mock::given(method("POST")).and(path("/chat/completions")))
        .respond_with(ok(serde_json::json!({
            "model": "mistral-small-2603",
            "choices": [{ "index": 0, "finish_reason": "stop",
                "message": { "role": "assistant", "content": answer } }],
            "usage": { "prompt_tokens": 900, "completion_tokens": 120, "total_tokens": 1020 },
        })))
        .mount(server)
        .await;
}

async fn read_by_every_provider(answer: &str) -> Vec<Vec<FieldAnswer>> {
    let server = MockServer::start().await;
    serve(&server, answer).await;
    let providers: [(Box<dyn Provider>, &str); 4] = [
        (
            Box::new(Gemini::with_base_url(client(), &server.uri())),
            "gemini-3.8-flash",
        ),
        (
            Box::new(OpenAi::with_base_url(client(), &server.uri())),
            "gpt-6-luna",
        ),
        (
            Box::new(Anthropic::with_base_url(client(), &server.uri())),
            "claude-haiku-5-5",
        ),
        (
            Box::new(Mistral::with_base_url(client(), &server.uri())),
            "mistral-small-2603",
        ),
    ];
    let input = PreparedInput {
        piece: PieceRef::Whole,
        mime: "text/plain".into(),
        bytes: passages().numbered().into_bytes().into(),
        file_name: "passages.txt".into(),
    };
    let (fields, languages, options) = (schema(), LanguageChoice::Auto, SetupOptions::default());
    let user_prompt = request("Pourquoi l’association a-t-elle demandé une salle ?");
    let mut out = Vec::new();
    for (provider, model) in providers {
        let output = provider
            .process(
                &ApiKey::new("k"),
                ProcessRequest {
                    questions: None,
                    task: Task::Analysis,
                    model,
                    prompt: project_answer::INSTRUCTIONS,
                    user_prompt: &user_prompt,
                    input: &input,
                    languages: &languages,
                    options: &options,
                    tuning: &TUNING,
                    analysis: Some(&fields),
                    stop: &STOP,
                },
            )
            .await
            .unwrap_or_else(|e| panic!("{model}: {e}"));
        out.push(output.fields);
    }
    out
}

#[tokio::test]
async fn every_provider_reads_the_answer_and_its_quotations_are_looked_for_in_the_passages() {
    let read_back = read_by_every_provider(&answer()).await;
    assert!(
        read_back.windows(2).all(|w| w[0] == w[1]),
        "every provider alike"
    );
    let p = passages();
    let mut fields = read_back[0].clone();
    place_all(&mut fields, &p);
    let checked = read(&fields, &p);
    assert!(checked.answered);
    assert_eq!(checked.sentences.len(), 1);
    let quotes = &checked.sentences[0].quotes;
    assert_eq!(quotes.iter().map(|q| q.passage).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(quotes[1].quote, "طلبت الجمعية قاعة للصلاة");
    assert_eq!(
        checked.unchecked,
        ["Elle invoquait le manque de place à la mosquée du quartier."]
    );
    assert_eq!(checked.left_out, 1);

    // Passages that do not answer: said so, nothing invented.
    let none = r#"{"answered":"no","sentences":[]}"#;
    let mut fields = read_by_every_provider(none).await.remove(0);
    place_all(&mut fields, &p);
    let checked = read(&fields, &p);
    assert!(!checked.answered);
    assert!(checked.sentences.is_empty() && checked.unchecked.is_empty());
}
