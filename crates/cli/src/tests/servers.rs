//! `servers`: a stand-in for Ollama on 127.0.0.1 (never a real server) found, its model tried
//! and the server saved with what the trial showed, never what is declared; tried again at
//! another address, which withdraws the consent given to it; its key read as typed and kept in
//! a keychain in memory; removed with its key and consent.

use std::collections::HashMap;
use std::sync::Mutex;

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Respond, ResponseTemplate};

use super::*;
use crate::keys::{KeyPlaces, Keychain};
use crate::servers::{self, AddArgs, Reach, ServersAction, TryArgs};

pub(super) const READER: &str = "glm-ocr:latest";

#[derive(Default)]
struct InMemory {
    keys: Mutex<HashMap<ProviderId, String>>,
    refuse_save: std::sync::atomic::AtomicBool,
}

impl Keychain for InMemory {
    fn read(&self, provider: &ProviderId) -> Result<Option<String>, String> {
        Ok(self.keys.lock().unwrap().get(provider).cloned())
    }

    fn save(&self, provider: &ProviderId, key: &str) -> Result<(), String> {
        if self.refuse_save.load(Ordering::SeqCst) {
            return Err("keychain locked".into());
        }
        self.keys
            .lock()
            .unwrap()
            .insert(provider.clone(), key.to_string());
        Ok(())
    }

    fn remove(&self, provider: &ProviderId) -> Result<(), String> {
        self.keys.lock().unwrap().remove(provider);
        Ok(())
    }
}

/// A streamed answer of one line, as Ollama sends one.
pub(super) fn says(content: &str) -> ResponseTemplate {
    let line = json!({
        "model": READER,
        "message": { "role": "assistant", "content": content },
        "done": false,
    });
    let last = json!({
        "model": READER,
        "message": { "role": "assistant", "content": "" },
        "done": true, "done_reason": "stop",
        "prompt_eval_count": 40, "eval_count": 5,
    });
    ResponseTemplate::new(200).set_body_raw(format!("{line}\n{last}\n"), "application/x-ndjson")
}

/// Ollama on this computer with one model that says it reads pictures; every question it is
/// asked is answered with what the trial's picture holds, so it reads pages and fills no form.
/// `answers` false: it answers nothing at all.
pub(super) async fn ollama(answers: bool) -> MockServer {
    ollama_answering(if answers {
        says("4729\nKALAMU")
    } else {
        ResponseTemplate::new(400).set_body_json(json!({ "error": "model failed to load" }))
    })
    .await
}

/// The same model, every question answered by `chat`.
pub(super) async fn ollama_answering(chat: impl Respond + 'static) -> MockServer {
    let mock = server_here().await;
    Mock::given(method("GET"))
        .and(path("/api/version"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "version": "0.40.21" })))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "models": [{
            "name": READER, "model": READER, "size": 2_200_000_000_u64,
            "digest": "68ceab7e468a31c988b44d5a4984a0e21f58c4f7158c6ce29c1804babac38df7",
            "details": { "family": "glm", "parameter_size": "1.1B", "quantization_level": "Q8_0" },
            "capabilities": ["completion", "vision"],
        }]})))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/show"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "capabilities": ["completion", "vision"],
            "model_info": { "general.architecture": "glm", "glm.context_length": 16_384 },
        })))
        .mount(&mock)
        .await;
    Mock::given(method("POST"))
        .and(path("/api/chat"))
        .respond_with(chat)
        .mount(&mock)
        .await;
    mock
}

fn no_env(_: &str) -> Option<String> {
    None
}

/// `servers` with `keychain` (none: `--no-keychain`), the key typed being `typed`.
pub(super) async fn run(
    shell: &mut Shell,
    action: Option<ServersAction>,
    keychain: Option<&dyn Keychain>,
    typed: &str,
) -> Result<Code, CliError> {
    let given = CliKeys::given(&[]);
    let places = KeyPlaces {
        keychain,
        env: &no_env,
        keys: &given,
    };
    let typed = typed.to_string();
    let read = move |_: &str| Ok(typed.clone());
    let http = kalamu_providers::client();
    let reach = Reach {
        places: &places,
        typed: &read,
        http: &http,
    };
    servers::dispatch(shell, action, &reach, OUT).await
}

pub(super) fn add(address: &str, asks_key: bool) -> Option<ServersAction> {
    Some(ServersAction::Add(AddArgs::new(
        address,
        "Office Mac",
        asks_key,
    )))
}

/// The questions a model was asked: each trial asks some, finding none.
async fn chats(mock: &MockServer) -> usize {
    mock.received_requests()
        .await
        .unwrap_or_default()
        .iter()
        .filter(|r| r.url.path() == "/api/chat")
        .count()
}

pub(super) fn saved(f: &Folder) -> kalamu_catalog::OwnServers {
    kalamu_shell::servers::read(&f.data().join("servers.json")).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_is_saved_with_what_its_model_s_trial_showed() {
    let f = Folder::new();
    let mut shell = f.shell();
    let mock = ollama(true).await;
    assert_eq!(
        run(&mut shell, add(&mock.uri(), false), None, "")
            .await
            .unwrap(),
        Code::Done
    );
    let servers = saved(&f);
    let [server] = servers.servers.as_slice() else {
        panic!("{servers:?}");
    };
    assert_eq!(server.name, "Office Mac");
    assert_eq!(server.dialect, kalamu_core::Dialect::Ollama);
    assert!(!server.key);
    let [model] = server.models.as_slice() else {
        panic!("{:?}", server.models);
    };
    assert_eq!(model.id, READER);
    // Read the picture's number, filled no form: offered for reading pages only. Shown a page
    // then, it did not say where its text sits.
    assert!(model.reads_pages && !model.fills_forms, "{model:?}");
    assert!(!model.places_text, "{model:?}");
    assert!(model.tried_at.is_some());
    // Listed, and found again without anything tried: only the server's listing is asked.
    assert_eq!(run(&mut shell, None, None, "").await.unwrap(), Code::Done);
    let before = chats(&mock).await;
    let find = Some(ServersAction::Find(servers::FindArgs::new(&mock.uri())));
    assert_eq!(run(&mut shell, find, None, "").await.unwrap(), Code::Done);
    assert_eq!(chats(&mock).await, before, "finding tries nothing");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_model_that_earns_no_task_is_not_saved() {
    let f = Folder::new();
    let mut shell = f.shell();
    let mock = ollama(false).await;
    let refused = run(&mut shell, add(&mock.uri(), false), None, "").await;
    assert!(
        matches!(&refused, Err(CliError::Other(why)) if why.contains("no model earned")),
        "{refused:?}"
    );
    assert!(!f.data().join("servers.json").exists(), "nothing saved");
    // A model the server does not list cannot be named.
    let mock = ollama(true).await;
    let mut asked = AddArgs::new(&mock.uri(), "Office Mac", false);
    asked.models = vec!["gemma3:27b".into()];
    let refused = run(&mut shell, Some(ServersAction::Add(asked)), None, "").await;
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_address_is_tried_again_and_withdraws_the_consent_given() {
    let f = Folder::new();
    let mut shell = f.shell();
    let first = ollama(true).await;
    run(&mut shell, add(&first.uri(), false), None, "")
        .await
        .unwrap();
    let id = saved(&f).servers[0].id.clone();
    // The researcher agreed in the app to send files there.
    let mut settings = kalamu_shell::settings::Settings::load(&f.data().join("settings.json")).0;
    settings.ai_consent.push(id.clone());
    settings.save(&f.data().join("settings.json")).unwrap();
    let mut shell = f.shell();

    let second = ollama(true).await;
    // Make settings persistence fail after discovery. A retry must still revoke consent.
    let path = f.data().join("settings.json");
    let backup = f.data().join("old-settings.json");
    std::fs::rename(&path, &backup).unwrap();
    std::fs::create_dir(&path).unwrap();
    let mut blocked = TryArgs::new("office mac");
    blocked.address = Some(second.uri());
    let before = saved(&f).servers[0].address.clone();
    assert!(
        run(&mut shell, Some(ServersAction::Try(blocked)), None, "")
            .await
            .is_err()
    );
    assert_eq!(saved(&f).servers[0].address, before);
    assert!(shell.settings.ai_consent.contains(&id));
    std::fs::remove_dir(&path).unwrap();
    std::fs::rename(&backup, &path).unwrap();

    let mut asked = TryArgs::new("office mac");
    asked.address = Some(second.uri());
    asked.name = Some("Office Mac Studio".into());
    let code = run(&mut shell, Some(ServersAction::Try(asked)), None, "")
        .await
        .unwrap();
    assert_eq!(code, Code::Done);
    let server = saved(&f).servers.remove(0);
    assert_eq!(server.id, id, "the same server, under its id");
    assert_eq!(server.name, "Office Mac Studio");
    assert_eq!(
        kalamu_core::address::checked_address(&server.address).unwrap(),
        kalamu_core::address::checked_address(&second.uri()).unwrap()
    );
    assert!(
        second
            .received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .any(|r| r.url.path() == "/api/chat"),
        "its model tried at the new address"
    );
    let settings = kalamu_shell::settings::Settings::load(&f.data().join("settings.json")).0;
    assert!(
        !settings.ai_consent.contains(&id),
        "asked again before sending there"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn replacing_a_server_never_pairs_either_address_with_the_other_key() {
    let f = Folder::new();
    let mut shell = f.shell();
    let keys = InMemory::default();
    let first = ollama(true).await;
    let second = ollama(true).await;
    run(
        &mut shell,
        add(&first.uri(), true),
        Some(&keys),
        "first-key",
    )
    .await
    .unwrap();
    let old = saved(&f).servers.remove(0);
    let change = || {
        let mut asked = TryArgs::new("office mac");
        asked.address = Some(second.uri());
        asked.new_key = true;
        Some(ServersAction::Try(asked))
    };

    // Fail the temporary file write. The original endpoint and key must still work.
    let pending = f.data().join("servers.json.pending");
    std::fs::create_dir(&pending).unwrap();
    assert!(
        run(&mut shell, change(), Some(&keys), "second-key")
            .await
            .is_err()
    );
    assert_eq!(saved(&f).servers[0].address, old.address);
    assert_eq!(keys.read(&old.id).unwrap().as_deref(), Some("first-key"));
    std::fs::remove_dir(&pending).unwrap();

    // Once the new address is published, a failed key save must leave no fallback.
    keys.refuse_save.store(true, Ordering::SeqCst);
    assert!(
        run(&mut shell, change(), Some(&keys), "second-key")
            .await
            .is_err()
    );
    assert_eq!(
        saved(&f).servers[0].address,
        kalamu_core::address::checked_address(&second.uri()).unwrap()
    );
    assert!(keys.read(&old.id).unwrap().is_none());
    keys.refuse_save.store(false, Ordering::SeqCst);
    run(&mut shell, change(), Some(&keys), "second-key")
        .await
        .unwrap();
    assert_eq!(keys.read(&old.id).unwrap().as_deref(), Some("second-key"));
    assert!(!read_all(&f.data()).contains("second-key"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_s_key_is_read_as_typed_and_goes_with_the_server() {
    let f = Folder::new();
    let mut shell = f.shell();
    let mock = ollama(true).await;
    // Without the keychain, a key cannot be kept: refused before anything is sent.
    let refused = run(&mut shell, add(&mock.uri(), true), None, "server-key-1").await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert!(
        mock.received_requests()
            .await
            .unwrap_or_default()
            .is_empty()
    );

    let keychain = InMemory::default();
    let refused = run(
        &mut shell,
        add(&mock.uri(), true),
        Some(&keychain),
        "a key\u{200B}",
    )
    .await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if !why.contains("a key")),
        "a pasted invisible character is named, never the key: {refused:?}"
    );
    run(
        &mut shell,
        add(&mock.uri(), true),
        Some(&keychain),
        " server-key-1\n",
    )
    .await
    .unwrap();
    let server = saved(&f).servers.remove(0);
    assert!(server.key);
    assert_eq!(
        keychain.read(&server.id).unwrap().as_deref(),
        Some("server-key-1")
    );
    // The key went with each request, and is written nowhere in the data folder.
    assert!(
        mock.received_requests()
            .await
            .unwrap_or_default()
            .iter()
            .any(|r| r
                .headers
                .get("authorization")
                .is_some_and(|v| v.to_str().unwrap_or_default().contains("server-key-1")))
    );
    assert!(!read_all(&f.data()).contains("server-key-1"));

    // Removed: asked first, so a script says --yes; then the key goes with it.
    let remove = |yes| {
        Some(ServersAction::Remove {
            server: "OFFICE MAC".into(),
            yes,
        })
    };
    let refused = run(&mut shell, remove(false), Some(&keychain), "").await;
    assert!(matches!(refused, Err(CliError::Usage(_))), "{refused:?}");
    assert_eq!(saved(&f).servers.len(), 1);
    run(&mut shell, remove(true), Some(&keychain), "")
        .await
        .unwrap();
    assert!(saved(&f).servers.is_empty());
    assert!(keychain.read(&server.id).unwrap().is_none());
    let refused = run(&mut shell, remove(true), Some(&keychain), "").await;
    assert!(
        matches!(&refused, Err(e) if e.code() == Code::NotFound),
        "{refused:?}"
    );
}

/// `--another-computer` (#502): a stand-in on 127.0.0.1 is what an SSH tunnel's end looks like.
#[tokio::test(flavor = "multi_thread")]
async fn a_server_said_to_lead_to_another_computer_is_saved_so_with_its_memory() {
    let f = Folder::new();
    let mut shell = f.shell();
    let mock = ollama(true).await;
    let mut asked = AddArgs::new(&mock.uri(), "Mac mini", false);
    asked.another_computer = true;
    asked.memory = Some(128);
    run(&mut shell, Some(ServersAction::Add(asked)), None, "")
        .await
        .unwrap();
    let server = saved(&f).servers.remove(0);
    assert!(server.another_computer);
    assert_eq!(server.memory(), Some(128));
    assert!(!server.on_this_computer());
    // Listed, in lines and JSON alike.
    assert_eq!(run(&mut shell, None, None, "").await.unwrap(), Code::Done);

    // A memory that is no computer's is refused, and nothing changes.
    let mut asked = TryArgs::new("mac mini");
    asked.memory = Some(0);
    let refused = run(&mut shell, Some(ServersAction::Try(asked)), None, "").await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("memory")),
        "{refused:?}"
    );
    assert_eq!(saved(&f).servers[0].memory(), Some(128));

    // Changing the memory alone keeps the consent given.
    let id = server.id.clone();
    let agree = || {
        let mut settings =
            kalamu_shell::settings::Settings::load(&f.data().join("settings.json")).0;
        settings.ai_consent.push(id.clone());
        settings.save(&f.data().join("settings.json")).unwrap();
    };
    let consented = || {
        kalamu_shell::settings::Settings::load(&f.data().join("settings.json"))
            .0
            .ai_consent
            .contains(&id)
    };
    agree();
    let mut shell = f.shell();
    let mut asked = TryArgs::new("mac mini");
    asked.memory = Some(64);
    run(&mut shell, Some(ServersAction::Try(asked)), None, "")
        .await
        .unwrap();
    assert_eq!(saved(&f).servers[0].memory(), Some(64));
    assert!(consented(), "the memory changes nothing of where files go");

    // Unticked, the server is this computer again: its memory is dropped and consent is asked
    // again, as for a new address.
    let mut asked = TryArgs::new("mac mini");
    asked.this_computer = true;
    run(&mut shell, Some(ServersAction::Try(asked)), None, "")
        .await
        .unwrap();
    let server = saved(&f).servers.remove(0);
    assert!(!server.another_computer && server.memory_gb.is_none());
    assert!(server.on_this_computer());
    assert!(!consented(), "asked again before sending there");

    // A memory without the box is refused.
    let mut asked = TryArgs::new("mac mini");
    asked.memory = Some(32);
    let refused = run(&mut shell, Some(ServersAction::Try(asked)), None, "").await;
    assert!(
        matches!(&refused, Err(CliError::Usage(why)) if why.contains("--another-computer")),
        "{refused:?}"
    );

    // Ticked again: consent withdrawn once more.
    agree();
    let mut shell = f.shell();
    let mut asked = TryArgs::new("mac mini");
    asked.another_computer = true;
    run(&mut shell, Some(ServersAction::Try(asked)), None, "")
        .await
        .unwrap();
    assert!(saved(&f).servers[0].another_computer);
    assert!(!consented());
}
