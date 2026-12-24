//! A quick decision on a server of the researcher's own: a stand-in for llama.cpp's server on
//! 127.0.0.1 (never a real one) that lists a decision model and answers System One
//! (`/v1/systemone`), added with `servers add`, its model earning quick decisions in its trial
//! and nothing else, then asked a file's questions by `run` as the app would ask them.

use std::sync::Arc;

use kalamu_core::{JobStatus, Task};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use super::decisions::QUESTIONS;
use super::{Folder, OUT, server_here};
use crate::commands::{self, RunAsked};
use crate::exit::Code;
use crate::keys::{CliKeys, KeyPlaces};
use crate::servers::{self, AddArgs, Reach, ServersAction};
use crate::shell::{Shell, Wiring};

const MODEL: &str = "d1-2b";

/// A decision model: yes to every yes or no, the option the trial knows (or the first a set
/// lists), the top level.
struct Decides;

impl Respond for Decides {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let body: Value = request.body_json().unwrap_or_default();
        let mut answers = serde_json::Map::new();
        for (key, q) in body["questions"].as_object().into_iter().flatten() {
            let answer = match q["type"].as_str() {
                Some("noul") => json!({ "type": "noul", "noul": 0.9 }),
                Some("choice") => {
                    let options: Vec<&String> = q["criteria"]
                        .as_object()
                        .into_iter()
                        .flatten()
                        .map(|(k, _)| k)
                        .collect();
                    let picked = options
                        .iter()
                        .find(|o| o.as_str() == "letter")
                        .unwrap_or(&options[0]);
                    let probabilities: serde_json::Map<String, Value> = options
                        .iter()
                        .map(|o| {
                            let p = if o == picked {
                                0.8
                            } else {
                                0.2 / (options.len() - 1) as f64
                            };
                            ((*o).clone(), json!(p))
                        })
                        .collect();
                    json!({ "type": "choice", "probabilities": probabilities })
                }
                _ => {
                    let n = q["criteria"].as_array().map_or(2, Vec::len);
                    let probabilities: serde_json::Map<String, Value> = (0..n)
                        .map(|i| (i.to_string(), json!(if i + 1 == n { 1.0 } else { 0.0 })))
                        .collect();
                    json!({ "type": "score", "probabilities": probabilities })
                }
            };
            answers.insert(key.clone(), answer);
        }
        ResponseTemplate::new(200).set_body_json(json!({
            "model": MODEL, "answers": answers,
            "usage": { "input_tokens": 80, "output_tokens": 0 }
        }))
    }
}

/// llama.cpp's server with one decision model, which reads texts only and answers no chat.
async fn llama_server() -> MockServer {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/v1/models"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{ "id": MODEL, "object": "model",
                       "architecture": { "input_modalities": ["text"],
                                         "output_modalities": ["decisions"] },
                       "meta": { "n_ctx_train": 8192 } }]
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/systemone"))
        .respond_with(Decides)
        .mount(&mock)
        .await;
    mock
}

fn no_env(_: &str) -> Option<String> {
    None
}

async fn add(shell: &mut Shell, address: &str) -> Code {
    let given = CliKeys::given(&[]);
    let places = KeyPlaces {
        keychain: None,
        env: &no_env,
        keys: &given,
    };
    let read = |_: &str| Ok(String::new());
    let http = kalamu_providers::client();
    let reach = Reach {
        places: &places,
        typed: &read,
        http: &http,
    };
    let action = Some(ServersAction::Add(AddArgs::new(address, "Lab PC", false)));
    servers::dispatch(shell, action, &reach, OUT).await.unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_s_decision_model_earns_quick_decisions_and_answers_a_run() {
    let f = Folder::new();
    let mock = llama_server().await;
    let mut shell = f.shell();
    assert_eq!(
        add(&mut shell, &format!("{}/v1", mock.uri())).await,
        Code::Done
    );

    // Saved for quick decisions on texts alone: it answered the letter's questions, wrote no
    // chat answer, and its server does not say it reads pictures.
    let servers = kalamu_shell::servers::read(&f.data().join("servers.json")).unwrap();
    let [server] = servers.servers.as_slice() else {
        panic!("{servers:?}");
    };
    let [model] = server.models.as_slice() else {
        panic!("{:?}", server.models);
    };
    assert!(model.decides && !model.decides_pictures, "{model:?}");
    assert!(!model.reads_pages && !model.fills_forms, "{model:?}");

    // A run with the server's model, as `--model <server>/<model>` names it.
    let http = kalamu_providers::client();
    let shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(kalamu_shell::servers::providers(&[], &http, &servers)),
            keys: Arc::new(CliKeys::given(&[])),
        },
    )
    .unwrap();
    std::fs::write(f.dir.path().join("questions.json"), QUESTIONS).unwrap();
    let note = f.dir.path().join("note.txt");
    std::fs::write(
        &note,
        "Dear Ana, the seeds arrived on Tuesday. With love, Tomas.",
    )
    .unwrap();
    let mut asked = RunAsked {
        files: vec![note],
        out: Some(f.results()),
        allow_send: true,
        ..RunAsked::default()
    };
    asked.choices.task = Some("quick-decision".into());
    asked.choices.questions_file = Some(f.dir.path().join("questions.json"));
    asked.choices.models = vec![format!("{}/{MODEL}", server.id)];
    assert_eq!(commands::run(&shell, asked, OUT).await.unwrap(), Code::Done);

    let job = shell.engine.jobs().unwrap().remove(0);
    let job = shell.engine.job(job.id).unwrap();
    assert_eq!(job.status, JobStatus::Completed);
    assert_eq!(job.task, Task::QuickDecision);
    assert_eq!(job.setups[0].provider, server.id);
    // No level of detail: the server has none to choose.
    assert_eq!(job.setups[0].options.resolution, None);
    let lines = commands::decision_lines(&shell, job.id).unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0].0,
        "note.txt: handwritten: yes (yes 0.90); kind: letter (0.80); legible: Fully (1.00; mean \
         level 3.00 of 3)"
    );
}
