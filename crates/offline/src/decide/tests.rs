//! The decision model's server played by the test executable itself (`fake_server`), as the
//! other llama.cpp programs are in their tests: it listens on `127.0.0.1`, says so on its
//! standard error as llama.cpp's server does, answers `/health` and `/v1/systemone` in the
//! shape of llama.cpp v1.2.0's README and `server-decision.cpp` (written from them, not
//! recorded from a real model), and ends when its standard input closes, as a router's child
//! does. What it was started with and asked is written to a folder the test reads.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use kalamu_core::{
    LanguageChoice, PieceRef, PreparedInput, Probabilities, Question, QuestionKind, SetupOptions,
    StopSignal, Task, Tuning,
};
use serde_json::{Value, json};

use super::*;
use crate::llama::Llama;
use kalamu_core::decision::ChoiceOption;

const ROLE: &str = "KALAMU_TEST_DECIDE_ROLE";
const SEEN: &str = "KALAMU_TEST_DECIDE_SEEN";

fn append(path: &Path, line: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

/// Plays llama.cpp's server when started by a test with its role set; does nothing otherwise.
#[test]
fn fake_server() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    let seen = PathBuf::from(std::env::var(SEEN).unwrap());
    let args: Vec<String> = std::env::args().collect();
    // The build's version, asked for provenance: no server started.
    if args.iter().any(|a| a == "--version") {
        eprintln!("version: 1.2.0 (build 13368, commit 7b923e6)");
        return;
    }
    append(&seen.join("starts"), &args.join(" "));
    let child = std::env::var("LLAMA_SERVER_ROUTER_PORT").is_ok();
    append(&seen.join("router-child"), &child.to_string());
    if role == "broken" {
        eprintln!("0.00.010.466 E llama_model_load_from_file_impl: failed to load model");
        std::process::exit(1);
    }
    let key = std::env::var("LLAMA_API_KEY").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    eprintln!("0.00.512.001 I srv  server_on_li: listening on http://127.0.0.1:{port}");
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            serve(stream.unwrap(), &role, &key, &seen);
        }
    });
    // A router's child: ends when its input closes.
    let mut line = String::new();
    while std::io::stdin().read_line(&mut line).is_ok_and(|n| n > 0) {
        line.clear();
    }
    append(
        &PathBuf::from(std::env::var(SEEN).unwrap()).join("ended"),
        "input closed",
    );
    std::process::exit(1);
}

fn serve(mut stream: TcpStream, role: &str, key: &str, seen: &Path) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let mut length = 0;
    let mut authorised = false;
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap();
            }
            if name.eq_ignore_ascii_case("authorization") && value.trim() == format!("Bearer {key}")
            {
                authorised = true;
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let (status, answer) = if !authorised {
        (401, json!({ "error": { "message": "Invalid API Key" } }))
    } else if first.starts_with("GET /health") {
        (200, json!({ "status": "ok" }))
    } else if first.starts_with("POST /embedding") {
        append(
            &seen.join("requests"),
            &String::from_utf8(body.clone()).unwrap(),
        );
        embedding(role)
    } else if first.starts_with("POST /v1/chat/completions") {
        append(
            &seen.join("requests"),
            &String::from_utf8(body.clone()).unwrap(),
        );
        (200, chat(&serde_json::from_slice(&body).unwrap()))
    } else {
        append(
            &seen.join("requests"),
            &String::from_utf8(body.clone()).unwrap(),
        );
        let request: Value = serde_json::from_slice(&body).unwrap();
        match role {
            "long" => (
                400,
                json!({ "error": { "code": 400, "type": "invalid_request_error", "message":
                    "input (9001 tokens) is too large to process. increase the physical batch size (8192)" } }),
            ),
            "crash" => std::process::exit(3),
            "slow" => {
                std::thread::sleep(Duration::from_secs(30));
                (200, answers(&request))
            }
            _ => (200, answers(&request)),
        }
    };
    let text = answer.to_string();
    let reply = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\n\r\n{text}",
        text.len()
    );
    let _ = stream.write_all(reply.as_bytes());
}

/// The vector of the text or picture asked (`embed/`), as llama.cpp v1.2.0 answers it, and its
/// refusal of a text too long; not of length 1.
fn embedding(role: &str) -> (u16, Value) {
    let numbers = match role {
        "long" => {
            return (
                500,
                json!({ "error": { "code": 500, "type": "server_error", "message":
                    "input (9003 tokens) is too large to process. increase the physical batch size (current batch size: 4096)" } }),
            );
        }
        "slow" => {
            std::thread::sleep(Duration::from_secs(30));
            768
        }
        "short" => 767,
        _ => 768,
    };
    let mut vector = vec![0.0; numbers];
    (vector[0], vector[1]) = (3.0, 4.0);
    (200, json!([{ "index": 0, "embedding": [vector] }]))
}

/// A language model's answer (`llm/`): the last document of the conversation in capitals, its
/// paragraphs run together, and nothing at all for `(silence)`. Its counts are the whole
/// conversation's, as llama.cpp's are: a hundred tokens for each thing asked and ten for each
/// answer.
fn chat(request: &Value) -> Value {
    let messages = request["messages"].as_array().unwrap();
    let asked = messages.last().unwrap()["content"].as_str().unwrap();
    let text = asked.split_once(">\n").unwrap().1;
    let text = text.split_once("\n</document>").unwrap().0;
    let said = match text {
        "(silence)" => String::new(),
        text => text.replace("\n\n", " ").to_uppercase(),
    };
    let turns = messages.len() / 2;
    json!({
        "choices": [{ "finish_reason": "stop", "message": { "role": "assistant", "content": said } }],
        "usage": { "prompt_tokens": 100 * turns + 10 * (turns - 1), "completion_tokens": 10 },
    })
}

/// Answers to each question, as llama.cpp's server writes them for an `lfm3-d1` model.
fn answers(request: &Value) -> Value {
    let mut answers = serde_json::Map::new();
    for (key, question) in request["questions"].as_object().unwrap() {
        let answer = match question["type"].as_str().unwrap() {
            "noul" => json!({ "type": "noul", "noul": 0.8 }),
            "choice" => {
                let options: Vec<&String> =
                    question["criteria"].as_object().unwrap().keys().collect();
                let rest = 0.3 / (options.len() - 1) as f64;
                let probabilities: serde_json::Map<String, Value> = options
                    .iter()
                    .enumerate()
                    .map(|(i, o)| ((*o).clone(), json!(if i == 0 { 0.7 } else { rest })))
                    .collect();
                json!({ "type": "choice", "choice": options[0], "probabilities": probabilities, "confidence": 0.5 })
            }
            _ => {
                let levels = question["criteria"].as_array().unwrap();
                let legend: serde_json::Map<String, Value> = levels
                    .iter()
                    .enumerate()
                    .map(|(i, l)| (i.to_string(), l.clone()))
                    .collect();
                let probabilities: serde_json::Map<String, Value> = (0..levels.len())
                    .map(|i| (i.to_string(), json!(if i == 0 { 1.0 } else { 0.0 })))
                    .collect();
                json!({ "type": "score", "score": 0, "legend": legend, "probabilities": probabilities, "confidence": 1.0 })
            }
        };
        answers.insert(key.clone(), answer);
    }
    json!({ "model": "tiny.gguf", "answers": answers, "usage": { "input_tokens": 120, "output_tokens": 0 } })
}

/// The test executable as the server, playing `role`.
pub(crate) fn fake(role: &str, seen: &Path) -> Llama {
    Llama::server_at(
        std::env::current_exe().unwrap(),
        [
            "--exact",
            "--nocapture",
            "--test-threads",
            "1",
            "--",
            "decide::tests::fake_server",
        ]
        .iter()
        .map(|a| (*a).to_owned())
        .collect(),
    )
    .with_env(ROLE, role.into())
    .with_env(SEEN, seen.to_owned())
}

/// Files small enough for a test, pinned as the real ones are (the SHA-256 of "abc").
static TINY_ENCODER: ModelFile = ModelFile {
    id: "d1-2b-encoder",
    file: "tiny-encoder.gguf",
    bytes: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    source: "",
    languages: &[],
    pair: None,
    memory: None,
};
static TINY_OMNI_ENCODER: ModelFile = ModelFile {
    id: "d1-omni-2b-encoder",
    file: "tiny-omni-encoder.gguf",
    bytes: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    source: "",
    languages: &[],
    pair: None,
    memory: None,
};
static TINY: [ModelFile; 3] = [
    ModelFile {
        id: "d1-2b",
        file: "tiny.gguf",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        source: "",
        languages: &[],
        pair: Some(&TINY_ENCODER),
        memory: None,
    },
    ModelFile {
        id: "d1-omni-2b",
        file: "tiny-omni.gguf",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        source: "",
        languages: &[],
        pair: Some(&TINY_OMNI_ENCODER),
        memory: None,
    },
    ModelFile {
        id: "nemotron-3.5-decision-8b",
        file: "tiny-nemotron.gguf",
        bytes: 3,
        sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        source: "",
        languages: &[],
        pair: None,
        memory: None,
    },
];
static TINY_SET: ModelSet = ModelSet {
    files: &TINY,
    companion: None,
};

struct Setup {
    dir: tempfile::TempDir,
    decider: Decider,
}

impl Setup {
    fn seen(&self) -> PathBuf {
        self.dir.path().join("seen")
    }

    fn lines(&self, name: &str) -> Vec<String> {
        std::fs::read_to_string(self.seen().join(name))
            .map(|t| t.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    fn requests(&self) -> Vec<Value> {
        self.lines("requests")
            .iter()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    /// Waits a while for the server to say its input closed.
    async fn ended(&self) -> bool {
        for _ in 0..100 {
            if !self.lines("ended").is_empty() {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        false
    }
}

fn setup(role: &str, downloaded: bool) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let models = dir.path().join("models");
    std::fs::create_dir_all(&models).unwrap();
    std::fs::create_dir_all(dir.path().join("seen")).unwrap();
    if downloaded {
        std::fs::write(models.join("tiny.gguf"), b"abc").unwrap();
        std::fs::write(models.join("tiny-encoder.gguf"), b"abc").unwrap();
        std::fs::write(models.join("tiny-omni.gguf"), b"abc").unwrap();
        std::fs::write(models.join("tiny-omni-encoder.gguf"), b"abc").unwrap();
        std::fs::write(models.join("tiny-nemotron.gguf"), b"abc").unwrap();
    }
    let host = Arc::new(LlamaHost::new(
        Some(fake(role, &dir.path().join("seen"))),
        Vec::new(),
        false,
        None,
        PathBuf::new(),
        dir.path().join("scratch"),
    ));
    let decider = Decider::new(ModelManager::new(models, &TINY_SET), host);
    Setup { dir, decider }
}

fn questions() -> QuestionSet {
    QuestionSet {
        questions: vec![
            Question {
                key: "letter".into(),
                instructions: "Is this a letter?".into(),
                kind: QuestionKind::YesNo {
                    yes: None,
                    no: None,
                },
            },
            Question {
                key: "kind".into(),
                instructions: "What is it?".into(),
                kind: QuestionKind::Choice {
                    options: ["report", "letter"]
                        .iter()
                        .map(|id| ChoiceOption {
                            id: (*id).into(),
                            description: String::new(),
                        })
                        .collect(),
                },
            },
            Question {
                key: "damage".into(),
                instructions: "How damaged?".into(),
                kind: QuestionKind::Scale {
                    levels: vec!["Not".into(), "Badly".into()],
                },
            },
        ],
    }
}

fn input(mime: &str, bytes: Vec<u8>) -> PreparedInput {
    PreparedInput {
        piece: PieceRef::Whole,
        mime: mime.into(),
        bytes: bytes.into(),
        file_name: "lettre".into(),
    }
}

async fn decide(
    decider: &Decider,
    input: &PreparedInput,
    questions: &QuestionSet,
    stop: &StopSignal,
) -> Result<ProcessOutput, ProviderError> {
    decide_with(decider, "d1-2b", input, questions, stop).await
}

async fn decide_with(
    decider: &Decider,
    model: &str,
    input: &PreparedInput,
    questions: &QuestionSet,
    stop: &StopSignal,
) -> Result<ProcessOutput, ProviderError> {
    let request = ProcessRequest {
        task: Task::QuickDecision,
        model,
        prompt: "",
        user_prompt: "",
        input,
        languages: &LanguageChoice::default(),
        options: &SetupOptions::default(),
        tuning: &Tuning::default(),
        analysis: None,
        questions: Some(questions),
        stop,
    };
    decider.decide(&request).await
}

fn png() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(4, 3)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    png.into_inner()
}

/// One server for a job's pieces, on this computer's address, with a key of its own, no
/// network and no chat page; the answers are read as probabilities alone.
#[tokio::test]
async fn the_pieces_share_one_server_and_come_back_as_probabilities() {
    let s = setup("ok", true);
    let set = questions();
    let stop = StopSignal::default();
    let text = input(
        "text/plain",
        "Dear Sir, I write to you…".as_bytes().to_vec(),
    );
    let first = decide(&s.decider, &text, &set, &stop).await.unwrap();
    let second = decide(&s.decider, &text, &set, &stop).await.unwrap();
    assert_eq!(s.lines("starts").len(), 1, "one start for both pieces");
    assert_eq!(s.lines("router-child"), ["true"]);
    let started = &s.lines("starts")[0];
    for wanted in [
        "--host 127.0.0.1 --port 0",
        "-m ",
        "--mmproj ",
        "-ub 8192",
        "-b 8192",
        "-np 1",
        "--offline",
        "--no-webui",
    ] {
        assert!(started.contains(wanted), "{wanted} in {started}");
    }
    assert!(
        !started.contains("--api-key"),
        "secret must go through LLAMA_API_KEY, not argv: {started}"
    );
    let requests = s.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0]["state"], "Dear Sir, I write to you…");
    assert_eq!(requests[0]["questions"]["kind"]["type"], "choice");
    assert_eq!(first.usage.input_tokens, 120);
    assert_eq!(first.decisions, second.decisions);
    set.check_answers(&first.decisions).unwrap();
    assert_eq!(
        first.decisions[0].answer,
        Probabilities::YesNo { yes: 0.8 },
        "{:?}",
        first.decisions
    );
    assert_eq!(
        first.model_version.as_deref(),
        Some("tiny llama.cpp 1.2.0 (build 13368, commit 7b923e6)")
    );
    // Nothing asked it for long: ended, its input closed.
    s.decider.inner.warm.sweep_as_if_unused();
    assert!(s.ended().await);
    assert!(!s.decider.inner.warm.is_running());
}

#[tokio::test]
async fn a_picture_goes_as_an_image_and_is_the_whole_state() {
    let s = setup("ok", true);
    let picture = input("image/png", png());
    decide(&s.decider, &picture, &questions(), &StopSignal::default())
        .await
        .unwrap();
    let request = &s.requests()[0];
    assert_eq!(request["state"], Value::Null);
    let images = request["images"].as_array().unwrap();
    assert_eq!(images.len(), 1);
    assert!(
        images[0]
            .as_str()
            .unwrap()
            .starts_with("data:image/png;base64,")
    );
}

#[tokio::test]
async fn a_video_is_refused_and_d1_2b_refuses_recordings_without_starting() {
    let s = setup("ok", true);
    let recording = input("audio/mpeg", vec![1, 2, 3]);
    let refused = decide(&s.decider, &recording, &questions(), &StopSignal::default()).await;
    assert!(
        matches!(refused, Err(ProviderError::Unsupported(_))),
        "{refused:?}"
    );
    let video = input("video/mp4", vec![1, 2, 3]);
    let refused_video = decide_with(
        &s.decider,
        "d1-omni-2b",
        &video,
        &questions(),
        &StopSignal::default(),
    )
    .await;
    assert!(
        matches!(refused_video, Err(ProviderError::Unsupported(_))),
        "{refused_video:?}"
    );
    assert!(s.lines("starts").is_empty());
    assert!(INPUTS.iter().any(|m| m.starts_with("audio/")));
    assert!(!INPUTS.iter().any(|m| m.starts_with("video/")));
}

#[tokio::test]
async fn a_text_too_long_is_refused_in_words_a_researcher_can_act_on() {
    let s = setup("long", true);
    let text = input("text/plain", b"a long text".to_vec());
    let refused = decide(&s.decider, &text, &questions(), &StopSignal::default()).await;
    let Err(ProviderError::InvalidRequest(message)) = refused else {
        panic!("{refused:?}");
    };
    assert!(message.contains("too long"), "{message}");
    // The server is fine: kept for the next piece.
    assert!(s.decider.inner.warm.is_running());
}

#[tokio::test]
async fn a_server_that_does_not_start_says_why() {
    let s = setup("broken", true);
    let text = input("text/plain", b"text".to_vec());
    let failed = decide(&s.decider, &text, &questions(), &StopSignal::default()).await;
    let Err(ProviderError::Other(message)) = failed else {
        panic!("{failed:?}");
    };
    assert!(message.contains("failed to load model"), "{message}");
    assert!(!s.decider.inner.warm.is_running());
}

#[tokio::test]
async fn a_server_that_ends_mid_request_is_started_again_for_the_next_piece() {
    let s = setup("crash", true);
    let text = input("text/plain", b"text".to_vec());
    let failed = decide(&s.decider, &text, &questions(), &StopSignal::default()).await;
    assert!(matches!(failed, Err(ProviderError::Other(_))), "{failed:?}");
    assert!(!s.decider.inner.warm.is_running());
    let _ = decide(&s.decider, &text, &questions(), &StopSignal::default()).await;
    assert_eq!(s.lines("starts").len(), 2);
}

/// A stop in the middle of a request ends the server at once; a pause lets the request finish.
#[tokio::test]
async fn a_stop_ends_the_server_mid_request() {
    let s = setup("slow", true);
    let text = input("text/plain", b"text".to_vec());
    let stop = StopSignal::default();
    let stopping = stop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        stopping.stop();
    });
    let started = std::time::Instant::now();
    let stopped = decide(&s.decider, &text, &questions(), &stop).await;
    assert_eq!(stopped.unwrap_err(), ProviderError::Interrupted);
    assert!(started.elapsed() < Duration::from_secs(20));
    assert!(!s.decider.inner.warm.is_running());
}

/// Removing the model in Settings ends the server that holds its files open, so they can go.
#[tokio::test]
async fn removing_the_model_ends_its_server() {
    let s = setup("ok", true);
    let text = input("text/plain", b"text".to_vec());
    decide(&s.decider, &text, &questions(), &StopSignal::default())
        .await
        .unwrap();
    s.decider.models().remove("d1-2b").unwrap();
    assert!(s.ended().await);
    assert!(!s.decider.inner.warm.is_running());
    assert!(!s.dir.path().join("models").join("tiny.gguf").exists());
}

#[test]
fn a_model_not_downloaded_is_said_before_the_job_starts() {
    let s = setup("ok", false);
    assert_eq!(
        s.decider.check_ready("d1-2b"),
        Err(ProviderError::NotInstalled("d1-2b".into()))
    );
    assert!(s.decider.available());
    assert!(s.decider.list_models().is_empty());
    let identity = s.decider.identity("d1-2b").unwrap();
    assert_eq!(
        identity.digest.as_deref(),
        Some("sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
}

/// The catalogue's entry and the files Kalamu downloads describe the same model.
#[test]
fn the_catalogue_matches_what_the_model_reads() {
    let catalog = kalamu_catalog::Catalog::bundled();
    for file in &DECISION_MODELS {
        let model = catalog
            .decision_models()
            .iter()
            .find(|m| m.0.provider.as_str() == crate::LLM_ID && m.0.id == file.id)
            .unwrap_or_else(|| panic!("{} is not a decision model in the catalogue", file.id))
            .0
            .clone();
        let r = recipe(file.id).unwrap();
        assert_eq!(
            file.pair.is_some(),
            r.pictures,
            "multimodal models carry an encoder; text-only models do not ({})",
            file.id
        );
        for mime in &model.inputs {
            assert!(
                INPUTS.contains(&mime.as_str()) || mime == "application/pdf",
                "{mime}: the engine draws PDF pages as pictures, and nothing else is read"
            );
        }
        // A text the catalogue lets through fits one pass with room for the questions.
        let most = model.limits.max_input_tokens.unwrap();
        assert!((BATCH / 2..BATCH).contains(&most), "{most}");
        assert_eq!(model.pricing.input_per_mtok, Some(0.0));
    }
}

/// As for the other offline models: results are cached under the model's id, which holds
/// neither the files' revision nor llama.cpp's build, though the identity's digest tells a new
/// file apart. When this fails, decide whether the new files deserve a new id.
#[test]
fn a_new_model_file_is_a_decision_about_the_model_id() {
    let pinned: Vec<(&str, &str)> = DECISION_MODELS
        .iter()
        .flat_map(|m| std::iter::once(m).chain(m.pair))
        .map(|m| (m.id, m.sha256))
        .collect();
    assert_eq!(
        pinned,
        [
            (
                "d1-2b",
                "21ae6d9eb6cbb9f5817786b95f3b08f9ea307abef91acc7726ce852c4d7fa687"
            ),
            (
                "d1-2b-encoder",
                "577bf3ff355e0d68c3c6e06897e4aa3554b371114e063aabc8c8839fc2f3eecc"
            ),
            (
                "d1-omni-2b",
                "a8c0c2ecddd5276b3301c1065f0a65b6146ac237864e6efdf778d70815160d53"
            ),
            (
                "d1-omni-2b-encoder",
                "df82c605f811ab76c6ad27dcdadb7573630a4e7fd8207b527bf5184beb2669b3"
            ),
            (
                "nemotron-3.5-decision-8b",
                "70d8ea741be0d1a896dac4b4dc57c750ac62a994dc919e5c47e6c72e8c0a0768"
            ),
        ]
    );
}

#[tokio::test]
async fn nemotron_starts_without_mmproj_and_refuses_pictures_and_audio() {
    let s = setup("ok", true);
    let set = questions();
    let stop = StopSignal::default();

    // Pictures and audio are refused before starting the server.
    let picture = input("image/png", png());
    let refused_pic = decide_with(
        &s.decider,
        "nemotron-3.5-decision-8b",
        &picture,
        &set,
        &stop,
    )
    .await;
    assert!(matches!(refused_pic, Err(ProviderError::Unsupported(_))));
    let wav = input("audio/wav", b"RIFFfakewav".to_vec());
    let refused_audio =
        decide_with(&s.decider, "nemotron-3.5-decision-8b", &wav, &set, &stop).await;
    assert!(matches!(refused_audio, Err(ProviderError::Unsupported(_))));
    assert!(s.lines("starts").is_empty());

    // Text runs cleanly with a single-file GGUF and no `--mmproj` flag.
    let text = input("text/plain", b"Dakar, le 3 mai 1957.".to_vec());
    let out = decide_with(&s.decider, "nemotron-3.5-decision-8b", &text, &set, &stop)
        .await
        .unwrap();
    assert_eq!(out.decisions.len(), 3);
    let started = &s.lines("starts")[0];
    assert!(started.contains("tiny-nemotron.gguf"), "{started}");
    assert!(
        !started.contains("--mmproj"),
        "text-only decision model must not pass --mmproj: {started}"
    );
    assert!(!has_non_free_licence("nemotron-3.5-decision-8b"));
    assert!(has_non_free_licence("d1-2b"));
    assert!(has_non_free_licence("d1-omni-2b"));
}

#[tokio::test]
async fn d1_omni_2b_sends_audio_in_files_and_d1_2b_refuses_audio() {
    let s = setup("ok", true);
    let set = questions();
    let stop = StopSignal::default();
    let wav = input("audio/wav", b"RIFFfakewav".to_vec());

    // d1-2B refuses audio clearly before starting a server.
    let refused = decide_with(&s.decider, "d1-2b", &wav, &set, &stop).await;
    assert!(matches!(refused, Err(ProviderError::Unsupported(_))));

    // d1-Omni-2B sends audio as a data URI in `files` with `state: null`.
    let out = decide_with(&s.decider, "d1-omni-2b", &wav, &set, &stop)
        .await
        .unwrap();
    assert_eq!(out.decisions.len(), 3);
    let reqs = s.requests();
    assert_eq!(reqs.len(), 1);
    assert!(reqs[0]["state"].is_null());
    let files = reqs[0]["files"].as_array().unwrap();
    assert_eq!(files.len(), 1);
    assert!(
        files[0]
            .as_str()
            .unwrap()
            .starts_with("data:audio/wav;base64,")
    );
}

/// A real decision through the real server, when both are at hand: `DECIDE_SMOKE_DIR` names a
/// folder holding the pinned model and image encoder, and `KALAMU_LLAMA_DIR` the folder with
/// `llama-server`. Run with `cargo test -p kalamu-offline decide::tests::smoke -- --ignored
/// --nocapture`. Not run in CI, and not yet run anywhere: the model is downloaded with the
/// maintainer's leave.
#[tokio::test]
#[ignore = "needs the engine and the model"]
async fn smoke() {
    let dir = std::env::var("DECIDE_SMOKE_DIR").unwrap();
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
    let decider = Decider::new(ModelManager::new(dir.into(), &DECISION), host);
    decider.check_ready("d1-2b").unwrap();
    let set = questions();
    let stop = StopSignal::default();
    let letter = input(
        "text/plain",
        "Dakar, le 3 mai 1957. Monsieur le Gouverneur, j'ai l'honneur de vous écrire au sujet de \
         la grève des cheminots."
            .as_bytes()
            .to_vec(),
    );
    let started = std::time::Instant::now();
    let answer = decide(&decider, &letter, &set, &stop).await.unwrap();
    println!(
        "{:.1} s: {:?}",
        started.elapsed().as_secs_f32(),
        answer.decisions
    );
    set.check_answers(&answer.decisions).unwrap();
    let again = std::time::Instant::now();
    decide(&decider, &input("image/png", png()), &set, &stop)
        .await
        .unwrap();
    println!(
        "a picture, the server kept: {:.1} s",
        again.elapsed().as_secs_f32()
    );
}
