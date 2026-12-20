//! The crate table in `AGENTS.md`, checked: each crate depends only on the internal crates the
//! table lets it use, so dependencies keep pointing inwards.
//!
//! It lives here because every crate depends on `core`, which is also the cheapest to build, so
//! the check runs in every `cargo test`. Dev-dependencies are not checked: a crate's tests may
//! use a real store or exporter as a fixture without the crate itself depending on it.
//!
//! The table also says which crates do no I/O: those name no dependency that would bring a
//! runtime, a network client, a database or a decoder with it (`no_io_crates_stay_light`).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const CORE: &str = "kalamu-core";
const CATALOG: &str = "kalamu-catalog";
const PROMPTS: &str = "kalamu-prompts";
const MEDIA: &str = "kalamu-media";
const PROVIDERS: &str = "kalamu-providers";
const OFFLINE: &str = "kalamu-offline";
const STORE: &str = "kalamu-store";
const PROJECTS: &str = "kalamu-projects";
const DICTIONARY: &str = "kalamu-dictionary";
const SEARCH: &str = "kalamu-search";
const EXPORT: &str = "kalamu-export";
const ENGINE: &str = "kalamu-engine";
const DIAGNOSTICS: &str = "kalamu-diagnostics";
const STORAGE: &str = "kalamu-storage";
const IIIF: &str = "kalamu-iiif";
const REFERENCES: &str = "kalamu-references";
const CLI: &str = "kalamu-cli";
const SPEECH_PROTOCOL: &str = "kalamu-speech-protocol";
const SHELL: &str = "kalamu-shell";

/// The engine may use every library crate; the app, everything.
const LIBRARIES: &[&str] = &[
    CORE, CATALOG, PROMPTS, MEDIA, PROVIDERS, OFFLINE, STORE, PROJECTS, DICTIONARY, SEARCH, EXPORT,
    IIIF, REFERENCES,
];

/// The internal crates each workspace member may depend on, as the table in `AGENTS.md` says.
fn allowed(member: &str) -> Option<Vec<&'static str>> {
    Some(match member {
        CORE | DIAGNOSTICS | SPEECH_PROTOCOL => vec![],
        CATALOG | PROMPTS | MEDIA | PROVIDERS | STORE | PROJECTS | DICTIONARY | SEARCH | EXPORT
        | IIIF | REFERENCES => {
            vec![CORE]
        }
        OFFLINE => vec![CORE, MEDIA, SPEECH_PROTOCOL],
        STORAGE => vec![CORE],
        ENGINE => LIBRARIES.to_vec(),
        // What both shells do without a window: wires the engine and the library crates, and
        // knows neither shell.
        SHELL => [LIBRARIES, &[ENGINE, DIAGNOSTICS, STORAGE]].concat(),
        "kalamu" => [LIBRARIES, &[ENGINE, DIAGNOSTICS, STORAGE, SHELL, CLI]].concat(),
        // A second shell beside the app, wiring the engine as the app does; only the app uses
        // its runner over the local IPC channel (#345).
        "kalamu-cli" => [LIBRARIES, &[ENGINE, DIAGNOSTICS, STORAGE, SHELL]].concat(),
        // Programs beside the crates: they speak to `offline` through the speech protocol's
        // crate, and never depend on `offline` itself (`whisper-vulkan` includes its
        // `whisper/engine.rs` by path).
        "whisper-vulkan" | "transcribe-helper" => vec![SPEECH_PROTOCOL],
        _ => return None,
    })
}

/// The workspace's members as `cargo metadata` lists them, their own dependencies only.
fn workspace() -> serde_json::Value {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.toml");
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
        ])
        .arg("--manifest-path")
        .arg(&manifest)
        .output()
        .expect("cargo metadata runs");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn dependencies_point_inwards() {
    let metadata = workspace();
    let packages = metadata["packages"].as_array().unwrap();
    let members: BTreeSet<&str> = packages
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();

    let mut wrong = Vec::new();
    for package in packages {
        let name = package["name"].as_str().unwrap();
        let Some(allowed) = allowed(name) else {
            wrong.push(format!(
                "{name} is not in the crate table: add it to AGENTS.md and here"
            ));
            continue;
        };
        for dependency in package["dependencies"].as_array().unwrap() {
            let dependency_name = dependency["name"].as_str().unwrap();
            let is_dev = dependency["kind"].as_str() == Some("dev");
            if members.contains(dependency_name) && !is_dev && !allowed.contains(&dependency_name) {
                wrong.push(format!("{name} may not depend on {dependency_name}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The crates the table says do no I/O: they are handed bytes and values, and hand values back.
const NO_IO: &[&str] = &[
    CORE,
    DIAGNOSTICS,
    REFERENCES,
    SEARCH,
    PROJECTS,
    DICTIONARY,
    SPEECH_PROTOCOL,
];

/// What a crate that does no I/O never names: an async runtime, a network client or server, a
/// database, an index kept in files, a shell, a decoder of pictures, sound or PDF.
const HEAVY: &[&str] = &[
    "tokio",
    "tokio-util",
    "tokio-stream",
    "async-std",
    "futures",
    "reqwest",
    "hyper",
    "h2",
    "rustls",
    "rusqlite",
    "tantivy",
    "tauri",
    "image",
    "lopdf",
    "hayro",
    "tempfile",
    "walkdir",
    "keyring",
    "tracing-appender",
];

#[test]
fn no_io_crates_stay_light() {
    let metadata = workspace();
    let mut wrong = Vec::new();
    for package in metadata["packages"].as_array().unwrap() {
        let name = package["name"].as_str().unwrap();
        if !NO_IO.contains(&name) {
            continue;
        }
        for dependency in package["dependencies"].as_array().unwrap() {
            let dependency_name = dependency["name"].as_str().unwrap();
            let is_dev = dependency["kind"].as_str() == Some("dev");
            let heavy = HEAVY.contains(&dependency_name) || dependency_name.starts_with("tauri-");
            if heavy && !is_dev {
                wrong.push(format!(
                    "{name} does no I/O and may not depend on {dependency_name}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn every_no_io_crate_is_a_member() {
    let metadata = workspace();
    let members: BTreeSet<&str> = metadata["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    for name in NO_IO {
        assert!(
            members.contains(name),
            "{name} is no longer a workspace member"
        );
    }
}
