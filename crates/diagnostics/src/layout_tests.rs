#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Cursor, Read};

use super::*;
use crate::{LoadedModel, SERVERS_RUNNING, ServerRunning};

const KEY: &str = "sk-proj-Zx9Qw3Er5Ty7Ui9Op1As3Df5Gh7Jk9L";
const GOOGLE_KEY: &str = "AIzaSyB4n7Q2wE9rT1yU3iO5pA7sD9fG1hJ3kL5";
const SENTENCE: &str = "Le commandant de cercle a convoqué les chefs de canton à Bamako";

/// Logs, a crash and settings as Kalamu could write them, with a key, a home folder, a document
/// sentence and a server of the researcher's own planted in them.
fn planted() -> Inputs {
    let day = format!(
        "2026-11-27T09:12:03.120Z  INFO kalamu_lib::setup: data folder path=\"C:\\\\Users\\\\Aminata Traoré\\\\AppData\\\\Local\\\\Kalamu Data\"
2026-11-27T09:13:44.002Z  WARN kalamu_engine: piece failed job=7c1d2a52-3f2b-4c1e-9a3b-0d4e5f6a7b8c error=OpenAI refused the request: Incorrect API key provided: {KEY}
2026-11-27T09:13:45.310Z  WARN kalamu_providers: request failed url=https://generativelanguage.googleapis.com/v1beta/files?key={GOOGLE_KEY} error=timed out
2026-11-27T09:14:02.551Z  WARN kalamu_engine: answer not read error=expected value at line 1 column 1, got \"{SENTENCE}\"
2026-11-27T09:14:02.552Z DEBUG kalamu_engine: kept for review text={SENTENCE} job=12
2026-11-27T09:15:10.000Z  WARN kalamu_media: could not read C:\\Users\\Aminata Traoré\\Documents\\Archives Dakar\\lettre 12.pdf: Access is denied. (os error 5)
2026-11-27T09:16:00.000Z  WARN kalamu_providers::own: server Labo GPU did not answer at http://10.0.0.5:11434/api/chat
2026-11-27T09:17:00.000Z  INFO kalamu_lib: header Authorization: Bearer {KEY}
"
    );
    let mac = "2026-11-28T08:00:00.000Z  WARN kalamu_lib::grants: a folder granted earlier is out of reach path=/Users/aminata/Documents/Terrain 2019\n";
    let panic = format!(
        "1764320000 panic in thread 'main': called `Result::unwrap()` on an `Err` value: \"{SENTENCE}\" at C:\\Users\\Aminata Traoré\\x.rs:3:1
   0: std::backtrace::Backtrace::force_capture
             at /rustc/90b35a6239c3d8bdabc530a6a0816f7ff89a0aaf/library/std/src/backtrace.rs:331:13
   1: kalamu_engine::queue::run
             at D:\\a\\Kalamu\\Kalamu\\crates\\engine\\src\\queue.rs:120:9
"
    );
    Inputs {
        about: serde_json::json!({
            "app": "1.12.0",
            "data_folder": "C:\\Users\\Aminata Traoré\\AppData\\Local\\Kalamu Data",
            "servers": [{ "dialect": "ollama", "models": 2 }],
        }),
        settings: serde_json::json!({
            "concurrency": 2,
            "destination": { "kind": "folder", "path": "C:\\Users\\Aminata Traoré\\Résultats" },
            "last_folder": "/Users/aminata/Résultats",
            "language": "fr",
        }),
        logs: vec![
            NamedText {
                name: "kalamu.log.2026-11-27".into(),
                text: day,
            },
            NamedText {
                name: "kalamu.log.2026-11-28".into(),
                text: mac.into(),
            },
        ],
        panics: vec![NamedText {
            name: "panic.log".into(),
            text: panic,
        }],
        private: vec![
            "Aminata Traoré".into(),
            "aminata".into(),
            "Labo GPU".into(),
            "http://10.0.0.5:11434".into(),
        ],
        servers: vec![ServerRunning {
            server: 0,
            version: Some("0.40.21".into()),
            loaded: vec![LoadedModel {
                model: "gemma3:4b".into(),
                size_bytes: 3_100_000_000,
                graphics_bytes: 0,
                context: Some(32_768),
            }],
        }],
    }
}

/// Every file in a zip, by name.
fn unzip(bytes: Vec<u8>) -> Vec<(String, String)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|i| {
            let mut file = archive.by_index(i).unwrap();
            let mut text = String::new();
            file.read_to_string(&mut text).unwrap();
            (file.name().unwrap().into_owned(), text)
        })
        .collect()
}

fn written(inputs: &Inputs) -> Vec<(String, String)> {
    let mut bytes = Cursor::new(Vec::new());
    prepare(inputs).write(&mut bytes).unwrap();
    unzip(bytes.into_inner())
}

#[test]
fn the_file_holds_no_key_no_document_text_and_no_user_name() {
    let files = written(&planted());
    let everything: String = files
        .iter()
        .map(|(name, text)| format!("== {name}\n{text}"))
        .collect();
    for planted in [
        KEY,
        "sk-proj",
        GOOGLE_KEY,
        "AIza",
        SENTENCE,
        "commandant de cercle",
        "chefs de canton",
        "Aminata",
        "aminata",
        "Traoré",
        "Résultats",
        "Labo GPU",
        "10.0.0.5",
        "11434",
    ] {
        assert!(
            !everything.contains(planted),
            "{planted:?} is in the file:\n{everything}"
        );
    }
    // What says where Kalamu failed is kept.
    assert!(everything.contains("job=7c1d2a52-3f2b-4c1e-9a3b-0d4e5f6a7b8c"));
    assert!(everything.contains("Incorrect API key provided: (a key)"));
    assert!(everything.contains("https://generativelanguage.googleapis.com/v1beta/files?…"));
    // A path keeps its last two parts: a file's name and its folder's.
    assert!(everything.contains("path=\"…\\Local\\Kalamu Data\""));
    assert!(everything.contains("…\\(user)\\x.rs:3:1"));
    assert!(
        everything.contains("…\\Archives Dakar\\lettre 12.pdf: Access is denied. (os error 5)")
    );
    assert!(everything.contains("path=…/Documents/Terrain 2019"));
    assert!(everything.contains("kalamu_engine::queue::run"));
    assert!(everything.contains("…\\src\\queue.rs:120:9"));
    assert!(everything.contains("…/src/backtrace.rs:331:13"));
    assert!(everything.contains("server (private) did not answer at (a server's address)"));
}

/// What a server said of its models goes into `about.json`, matched to its entry by place, with
/// nothing of its name or address (#375).
#[test]
fn what_a_server_holds_in_memory_is_said_without_naming_it() {
    let files = written(&planted());
    let about = &files
        .iter()
        .find(|(name, _)| name == "about.json")
        .unwrap()
        .1;
    let json: serde_json::Value = serde_json::from_str(about).unwrap();
    let running = &json[SERVERS_RUNNING][0];
    assert_eq!(running["server"], 0);
    assert_eq!(running["version"], "0.40.21");
    assert_eq!(running["loaded"][0]["model"], "gemma3:4b");
    assert_eq!(running["loaded"][0]["size_bytes"], 3_100_000_000u64);
    assert_eq!(running["loaded"][0]["graphics_bytes"], 0);
    assert_eq!(running["loaded"][0]["context"], 32_768);
    for planted in ["Labo GPU", "10.0.0.5", "11434"] {
        assert!(!about.contains(planted), "{planted:?} in {about}");
    }
    // A server that said nothing adds nothing.
    let quiet = Inputs {
        about: serde_json::json!({ "app": "1.13.0" }),
        ..Inputs::default()
    };
    let files = written(&quiet);
    let about = &files
        .iter()
        .find(|(name, _)| name == "about.json")
        .unwrap()
        .1;
    assert!(!about.contains(SERVERS_RUNNING));
}

#[test]
fn the_list_shown_is_the_zip_written() {
    let inputs = planted();
    let prepared = prepare(&inputs);
    let mut bytes = Cursor::new(Vec::new());
    prepared.write(&mut bytes).unwrap();
    let files = unzip(bytes.into_inner());
    let entries = prepared.entries();
    assert_eq!(
        entries.iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
        [
            "README.txt",
            "about.json",
            "settings.json",
            "logs/kalamu.log.2026-11-27",
            "logs/kalamu.log.2026-11-28",
            "panic.log",
        ]
    );
    assert_eq!(
        entries.iter().map(|e| e.part).collect::<Vec<_>>(),
        [
            DiagnosticsPart::Readme,
            DiagnosticsPart::About,
            DiagnosticsPart::Settings,
            DiagnosticsPart::Log,
            DiagnosticsPart::Log,
            DiagnosticsPart::Panic,
        ]
    );
    for (entry, (name, text)) in entries.iter().zip(&files) {
        assert_eq!(&entry.name, name);
        assert_eq!(entry.bytes, text.len() as u64);
    }
}

#[test]
fn the_settings_keep_their_choices_and_lose_their_folders() {
    let files = written(&planted());
    let settings = &files.iter().find(|(n, _)| n == "settings.json").unwrap().1;
    let value: serde_json::Value = serde_json::from_str(settings).unwrap();
    assert_eq!(value["concurrency"], 2);
    assert_eq!(value["language"], "fr");
    assert_eq!(value["destination"]["kind"], "folder");
    assert_eq!(value["destination"]["path"], FOLDER_SET);
    assert_eq!(value["last_folder"], FOLDER_SET);

    let none = Inputs {
        settings: serde_json::json!({ "last_folder": null }),
        ..Inputs::default()
    };
    let files = written(&none);
    let settings = &files.iter().find(|(n, _)| n == "settings.json").unwrap().1;
    assert!(settings.contains("\"last_folder\": null"));
}

#[test]
fn only_daily_logs_and_panic_logs_go_in_under_their_own_names() {
    let inputs = Inputs {
        logs: vec![
            NamedText {
                name: "../settings.json".into(),
                text: "x".into(),
            },
            NamedText {
                name: "kalamu.log.2026-11-28".into(),
                text: "ok".into(),
            },
        ],
        panics: vec![NamedText {
            name: "other.log".into(),
            text: "x".into(),
        }],
        ..Inputs::default()
    };
    let names: Vec<String> = prepare(&inputs)
        .entries()
        .into_iter()
        .map(|e| e.name)
        .collect();
    assert_eq!(
        names,
        [
            "README.txt",
            "about.json",
            "settings.json",
            "logs/kalamu.log.2026-11-28"
        ]
    );
}

#[test]
fn the_newest_seven_daily_logs_are_chosen() {
    let mut names: Vec<String> = (1..=10)
        .map(|d| format!("kalamu.log.2026-11-{d:02}"))
        .collect();
    names.push("panic.log".into());
    names.push("kalamu.log".into());
    names.push("kalamu.log.2026-11-1x".into());
    let chosen = recent_logs(&names);
    assert_eq!(chosen.len(), LOG_FILES);
    assert_eq!(chosen[0], "kalamu.log.2026-11-10");
    assert_eq!(chosen[6], "kalamu.log.2026-11-04");
}

#[test]
fn a_log_read_from_its_middle_loses_its_first_line() {
    assert_eq!(text_from_tail(b"ial line\nnext\n", true), "next\n");
    assert_eq!(text_from_tail(b"whole\n", false), "whole\n");
    assert_eq!(text_from_tail(b"no end", true), "");
}

#[test]
fn a_crash_record_is_cut_where_a_character_starts() {
    assert_eq!(cut_to_bytes("abc", 10), "abc");
    assert_eq!(cut_to_bytes("aé", 2), "a");
    assert!(!panic_log_full(PANIC_LOG_LIMIT));
    assert!(panic_log_full(PANIC_LOG_LIMIT + 1));
}
