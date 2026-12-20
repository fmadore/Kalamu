//! The System One request in each dialect and the answers read from the documentation's
//! examples (`tests/fixtures/own/systemone_*.json`, written from llama.cpp's README at v1.2.0
//! and Ollama's API reference, not recorded from a server).

#![allow(clippy::unwrap_used)]

use kalamu_core::decision::{ChoiceOption, Probabilities};
use kalamu_core::{
    LanguageChoice, PieceRef, PreparedInput, Question, QuestionKind, SetupOptions, StopSignal,
    Task, Tuning,
};

use super::*;

fn fixture(name: &str) -> Value {
    let path = format!("{}/tests/fixtures/own/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn asked(keys: [&str; 3], options: &[&str], levels: &[&str]) -> QuestionSet {
    QuestionSet {
        questions: vec![
            Question {
                key: keys[0].into(),
                instructions: "Which team should handle this?".into(),
                kind: QuestionKind::Choice {
                    options: options
                        .iter()
                        .map(|o| ChoiceOption {
                            id: (*o).into(),
                            description: String::new(),
                        })
                        .collect(),
                },
            },
            Question {
                key: keys[1].into(),
                instructions: "Is the customer angry?".into(),
                kind: QuestionKind::YesNo {
                    yes: Some("The message is angry.".into()),
                    no: None,
                },
            },
            Question {
                key: keys[2].into(),
                instructions: "How urgent is this?".into(),
                kind: QuestionKind::Scale {
                    levels: levels.iter().map(|l| (*l).into()).collect(),
                },
            },
        ],
    }
}

fn input(mime: &str, bytes: &[u8]) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::page(1),
        mime: mime.into(),
        bytes: bytes.to_vec().into(),
        file_name: "notes-p1.png".into(),
    }
}

fn sent(dialect: Dialect, input: &PreparedInput, questions: &QuestionSet) -> Value {
    let options = SetupOptions::default();
    let tuning = Tuning::default();
    let stop = StopSignal::default();
    let request = ProcessRequest {
        questions: Some(questions),
        task: Task::QuickDecision,
        model: "d1-2b",
        prompt: "",
        user_prompt: "",
        input,
        languages: &LanguageChoice::Auto,
        options: &options,
        tuning: &tuning,
        analysis: None,
        stop: &stop,
    };
    body(dialect, &request, questions, Some("30m"))
}

#[test]
fn each_dialect_is_spoken_at_its_own_address() {
    assert_eq!(
        url(Dialect::OpenAi, "http://localhost:8080/v1"),
        "http://localhost:8080/v1/systemone"
    );
    assert_eq!(
        url(Dialect::OpenAi, "http://localhost:8080"),
        "http://localhost:8080/v1/systemone"
    );
    assert_eq!(
        url(Dialect::Ollama, "http://localhost:11434"),
        "http://localhost:11434/v1/systemone"
    );
}

#[test]
fn a_text_and_its_questions_are_sent_alike_to_both() {
    let questions = asked(
        ["route", "angry", "urgency"],
        &["billing", "shipping"],
        &["can wait", "today"],
    );
    let text = input("text/plain", b"A parcel came twice.");
    let llama = sent(Dialect::OpenAi, &text, &questions);
    assert_eq!(llama["model"], "d1-2b");
    assert_eq!(llama["state"], "A parcel came twice.");
    assert!(llama.get("images").is_none());
    assert!(llama.get("keep_alive").is_none(), "Ollama's word alone");
    assert_eq!(
        llama["questions"]["route"],
        json!({ "type": "choice", "instructions": "Which team should handle this?",
                "criteria": { "billing": null, "shipping": null } })
    );
    assert_eq!(
        llama["questions"]["angry"],
        json!({ "type": "noul", "instructions": "Is the customer angry?",
                "criteria": { "true": "The message is angry." } })
    );
    assert_eq!(
        llama["questions"]["urgency"]["criteria"],
        json!(["can wait", "today"])
    );
    let ollama = sent(Dialect::Ollama, &text, &questions);
    assert_eq!(ollama["questions"], llama["questions"]);
    assert_eq!(ollama["keep_alive"], "30m");
}

#[test]
fn a_picture_is_a_data_url_for_llama_cpp_and_bare_base64_for_ollama() {
    let questions = asked(["a", "b", "c"], &["x", "y"], &["low", "high"]);
    let picture = input("image/png", b"\x89PNG");
    let llama = sent(Dialect::OpenAi, &picture, &questions);
    assert_eq!(llama["images"], json!(["data:image/png;base64,iVBORw=="]));
    assert_eq!(llama["state"], PICTURE_STATE);
    let ollama = sent(Dialect::Ollama, &picture, &questions);
    assert_eq!(ollama["images"], json!(["iVBORw=="]));
    assert_eq!(ollama["state"], PICTURE_STATE);
    assert_eq!(settings("image/png").len(), 1);
    assert!(settings("text/plain").is_empty());
}

#[test]
fn llama_cpp_s_answer_is_read_as_probabilities_alone() {
    let questions = asked(
        ["route", "angry", "urgency"],
        &["billing", "shipping", "technical"],
        &["can wait", "this week", "today", "right now"],
    );
    let read = parse(&fixture("systemone_llamacpp.json"), &questions, "Lab PC").unwrap();
    assert_eq!(read.usage.input_tokens, 239);
    assert_eq!(read.usage.output_tokens, 0);
    questions.check_answers(&read.decisions).unwrap();
    assert_eq!(
        read.decisions[1].answer,
        Probabilities::YesNo { yes: 0.6328 }
    );
    assert_eq!(
        read.decisions[2].answer,
        Probabilities::Scale {
            levels: vec![0.0023, 0.116, 0.6753, 0.2064]
        }
    );
    match &read.decisions[0].answer {
        Probabilities::Choice { options } => {
            assert_eq!(options.len(), 3);
            assert!(options.iter().any(|(o, p)| o == "billing" && *p == 0.9998));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn ollama_s_answer_is_read_the_same_way() {
    let questions = asked(
        ["label", "angry", "urgency"],
        &["billing", "bug", "account"],
        &["can wait", "this week", "today"],
    );
    let read = parse(&fixture("systemone_ollama.json"), &questions, "Office Mac").unwrap();
    assert_eq!(read.usage.input_tokens, 174);
    assert_eq!(read.usage.output_tokens, 1);
    questions.check_answers(&read.decisions).unwrap();
    assert_eq!(
        read.decisions[1].answer,
        Probabilities::YesNo { yes: 0.221 }
    );
    assert_eq!(
        read.decisions[2].answer,
        Probabilities::Scale {
            levels: vec![0.1, 0.7, 0.2]
        }
    );
}

#[test]
fn an_answer_that_cannot_be_read_is_a_broken_one() {
    let questions = asked(["route", "angry", "urgency"], &["a", "b"], &["x", "y"]);
    let none = parse(&json!({ "model": "m" }), &questions, "Lab PC");
    assert!(
        matches!(none, Err(ProviderError::InvalidAnswer { .. })),
        "{none:?}"
    );
    // A yes or no given as a word, not a probability.
    let worded = json!({ "answers": { "angry": { "type": "noul", "noul": true } } });
    assert!(matches!(
        parse(&worded, &questions, "Lab PC"),
        Err(ProviderError::InvalidAnswer { .. })
    ));
}
