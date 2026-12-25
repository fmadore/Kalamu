use super::*;
use crate::own::{DEFAULT_IMAGE_SIDE, is_own_id};
use kalamu_core::address::AddressError;

const DAY: &str = "2026-11-26";

fn trial(reads_pages: bool, fills_forms: bool) -> OwnTrial {
    OwnTrial {
        reads_pages,
        places_text: false,
        fills_forms,
        transcribes_audio: false,
        embeds: None,
        decides: false,
        decides_pictures: false,
        digest: Some("sha256:abc".into()),
        think: None,
        think_values: None,
        tried_at: DAY.into(),
    }
}

fn model(id: &str) -> ModelDraft {
    ModelDraft {
        id: id.into(),
        context: 32_768,
        max_output: 8_192,
        input_per_mtok: None,
        output_per_mtok: None,
        image_max_side: None,
    }
}

fn draft(name: &str, address: &str, models: Vec<ModelDraft>) -> ServerDraft {
    ServerDraft {
        id: None,
        name: name.into(),
        address: address.into(),
        dialect: Dialect::Ollama,
        asks_key: false,
        at_once: 1,
        models,
        another_computer: false,
        memory_gb: None,
    }
}

/// A list with the office Mac saved, its two models tried.
fn saved() -> (OwnServers, OwnServer) {
    let mut trials = Trials::default();
    trials.record("http://192.168.1.20:11434", "gemma3:12b", trial(true, true));
    trials.record("http://192.168.1.20:11434", "llama3", trial(false, true));
    let mut list = OwnServers::default();
    let saved = list
        .apply(
            draft(
                " Office Mac ",
                "HTTP://192.168.1.20:11434/",
                vec![model("gemma3:12b"), model("llama3")],
            ),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    (list, saved.server)
}

#[test]
fn a_new_server_is_saved_under_a_new_id_each_model_doing_what_its_trial_showed() {
    let (list, server) = saved();
    assert!(is_own_id(server.id.as_str()));
    assert_eq!(server.name, "Office Mac");
    assert_eq!(server.address, "http://192.168.1.20:11434");
    assert_eq!(list.servers, std::slice::from_ref(&server));
    let gemma = &server.models[0];
    assert!(gemma.reads_pages && gemma.fills_forms);
    assert_eq!(gemma.tried_at.as_deref(), Some(DAY));
    assert_eq!(gemma.digest.as_deref(), Some("sha256:abc"));
    // A draft that names no largest side of a picture takes the default.
    assert_eq!(gemma.image_max_side, DEFAULT_IMAGE_SIDE);
    assert!(!server.models[1].reads_pages && server.models[1].fills_forms);
    assert!(list.problems().is_empty());
}

#[test]
fn a_model_without_a_trial_there_or_that_did_nothing_is_not_saved() {
    let mut list = OwnServers::default();
    let mut trials = Trials::default();
    trials.record("http://localhost:11434", "blind", trial(false, false));
    trials.record("http://elsewhere:11434", "gemma3:12b", trial(true, true));
    let refused = list.apply(
        draft("Mac", "http://localhost:11434", vec![model("gemma3:12b")]),
        &trials,
    );
    assert_eq!(
        refused,
        Err(DraftError::NotTried {
            model: "gemma3:12b".into()
        })
    );
    let refused = list.apply(
        draft("Mac", "http://localhost:11434", vec![model("blind")]),
        &trials,
    );
    let refused = refused.err().unwrap_or_else(|| panic!("saved"));
    assert_eq!(refused.code(), "server.did_nothing");
    assert_eq!(refused.params(), [("model", "blind".to_string())]);
    assert!(list.servers.is_empty(), "nothing saved");
}

#[test]
fn a_server_changed_keeps_its_id_and_its_trials_while_its_address_stays() {
    let (mut list, server) = saved();
    let mut cheaper = model("gemma3:12b");
    cheaper.context = 16_384;
    cheaper.input_per_mtok = Some(0.25);
    let changed = ServerDraft {
        id: Some(server.id.clone()),
        asks_key: true,
        at_once: 2,
        ..draft("Office", "http://192.168.1.20:11434", vec![cheaper])
    };
    let saved = list
        .apply(changed, &Trials::default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(saved.server.id, server.id);
    assert!(!saved.address_changed());
    assert_eq!(saved.previous.as_ref(), Some(&server));
    assert!(saved.server.key);
    assert_eq!(saved.server.models.len(), 1, "llama3 was unticked");
    let gemma = &saved.server.models[0];
    assert!(gemma.reads_pages && gemma.fills_forms);
    assert_eq!((gemma.context, gemma.input_per_mtok), (16_384, Some(0.25)));
    assert_eq!(list.servers, std::slice::from_ref(&saved.server));

    // At another address, the models must be tried again there; once they are, consent is
    // asked again.
    let moved = ServerDraft {
        id: Some(server.id.clone()),
        ..draft("Office", "http://10.0.0.5:11434", vec![model("gemma3:12b")])
    };
    assert_eq!(
        list.apply(moved.clone(), &Trials::default()),
        Err(DraftError::NotTried {
            model: "gemma3:12b".into()
        })
    );
    let mut trials = Trials::default();
    trials.record("http://10.0.0.5:11434/", "gemma3:12b", trial(false, true));
    let saved = list.apply(moved, &trials).unwrap_or_else(|e| panic!("{e}"));
    assert!(saved.address_changed());
    assert!(!saved.server.models[0].reads_pages, "the new trial's word");
}

#[test]
fn a_server_in_use_changes_under_its_jobs_only_where_they_rely_on_it() {
    let (mut list, server) = saved();
    let mut trials = Trials::default();
    trials.record("http://192.168.1.20:11434", "gemma3:12b", trial(true, true));
    trials.record("http://10.0.0.5:11434", "gemma3:12b", trial(true, true));
    let edit = |name: &str, address: &str, models: Vec<ModelDraft>| ServerDraft {
        id: Some(server.id.clone()),
        ..draft(name, address, models)
    };
    let in_use = ["gemma3:12b".to_string()];

    // Renamed, its limits changed, llama3 (not in use) unticked: nothing a job relies on.
    let mut smaller = model("gemma3:12b");
    smaller.context = 16_384;
    let renamed = list
        .clone()
        .apply(
            edit("Lab", "http://192.168.1.20:11434", vec![smaller]),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!renamed.changes_under(&in_use));

    // The model in use unticked, or the server moved: refused while a job runs.
    let unticked = list
        .clone()
        .apply(
            edit(
                "Office Mac",
                "http://192.168.1.20:11434",
                vec![model("llama3")],
            ),
            &{
                let mut t = trials.clone();
                t.record("http://192.168.1.20:11434", "llama3", trial(false, true));
                t
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(unticked.changes_under(&in_use));
    let moved = list
        .clone()
        .apply(
            edit(
                "Office Mac",
                "http://10.0.0.5:11434",
                vec![model("gemma3:12b")],
            ),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(moved.changes_under(&in_use));
    // Spoken to another way at the same address.
    let mut other = edit(
        "Office Mac",
        "http://192.168.1.20:11434",
        vec![model("gemma3:12b")],
    );
    other.dialect = Dialect::OpenAi;
    let respoken = list.apply(other, &trials).unwrap_or_else(|e| panic!("{e}"));
    assert!(respoken.changes_under(&in_use));

    // Nothing running on it: every change is free; a new server is used by nothing.
    assert!(!moved.changes_under(&[]));
    let new = OwnServers::default()
        .apply(
            draft("New", "http://10.0.0.5:11434", vec![model("gemma3:12b")]),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!new.changes_under(&in_use));
}

#[test]
fn a_draft_refused_leaves_the_list_as_it_was_and_says_why_with_its_values() {
    let (mut list, server) = saved();
    let before = list.clone();
    let mut trials = Trials::default();
    trials.record("http://localhost:11434", "gemma3:12b", trial(true, true));
    let same_name = list.apply(
        draft(
            "office mac",
            "http://localhost:11434",
            vec![model("gemma3:12b")],
        ),
        &trials,
    );
    let same_name = same_name.err().unwrap_or_else(|| panic!("saved"));
    assert_eq!(same_name.code(), "server.same_name");
    assert_eq!(same_name.params(), [("name", "office mac".to_string())]);
    assert_eq!(list, before);

    let bad_address = list.apply(draft("Uni", "ftp://uni", vec![]), &trials);
    let bad_address = bad_address.err().unwrap_or_else(|| panic!("saved"));
    assert_eq!(
        bad_address,
        DraftError::Problem(ServerProblem::Address {
            server: "Uni".into(),
            reason: AddressError::Scheme
        })
    );
    assert_eq!(bad_address.code(), "server.address_scheme");

    let too_many = ServerDraft {
        at_once: 9,
        ..draft("Uni", "https://llm.uni.example/v1", vec![])
    };
    let too_many = list.apply(too_many, &trials).err();
    let too_many = too_many.unwrap_or_else(|| panic!("saved"));
    assert_eq!(too_many.code(), "server.at_once");
    assert_eq!(
        too_many.params(),
        [("server", "Uni".to_string()), ("most", "8".to_string())]
    );

    let huge = ModelDraft {
        image_max_side: Some(9_000),
        ..model("gemma3:12b")
    };
    let huge = list.apply(draft("Uni", "http://localhost:11434", vec![huge]), &trials);
    let huge = huge.err().unwrap_or_else(|| panic!("saved"));
    assert_eq!(huge.code(), "server.picture_side");
    assert_eq!(
        huge.params(),
        [
            ("server", "Uni".to_string()),
            ("model", "gemma3:12b".to_string()),
            ("least", "512".to_string()),
            ("most", "7680".to_string())
        ]
    );
    assert_eq!(list, before);

    let gone = ServerDraft {
        id: Some(ProviderId::new("own-ffffffff")),
        ..draft("Gone", "http://localhost:11434", vec![])
    };
    assert_eq!(
        list.apply(gone, &trials).map_err(|e| e.code()),
        Err("server.not_found")
    );
    assert_eq!(list, before);

    assert_eq!(list.remove(&server.id), Some(server.clone()));
    assert!(list.servers.is_empty());
    assert_eq!(list.remove(&server.id), None);
}

#[test]
fn a_server_found_shows_the_models_already_added_with_their_limits() {
    let (_, server) = saved();
    let found_model = |id: &str| FoundServerModel {
        id: id.into(),
        vision: Some(true),
        audio: None,
        trained_context: Some(131_072),
        elsewhere: None,
        size_bytes: Some(8_000_000_000),
        digest: None,
        think: None,
        think_values: Vec::new(),
        parameter_size: Some("12.2B".into()),
        quantisation: Some("Q4_K_M".into()),
        apart: None,
        embeds: false,
        decides: false,
        vector_length: None,
        context: 32_768,
        max_output: 8_192,
        image_max_side: DEFAULT_IMAGE_SIDE,
        added: false,
        loaded: None,
    };
    let mut mac = server.clone();
    mac.models[0].context = 12_000;
    mac.models[0].image_max_side = 1_600;
    let list = OwnServers {
        servers: vec![mac.clone()],
    };
    let found = FoundServer::new(
        Dialect::Ollama,
        "http://192.168.1.20:11434".into(),
        Some("0.40.18".into()),
        vec![found_model("gemma3:12b"), found_model("qwen3:8b")],
    );
    assert_eq!(found.host, "192.168.1.20");
    assert!(!found.this_computer);
    for shown in [
        list.found(None, found.clone()),
        list.found(Some(&mac.id), found.clone()),
    ] {
        assert!(shown.models[0].added);
        assert_eq!(shown.models[0].context, 12_000);
        assert_eq!(shown.models[0].image_max_side, 1_600);
        assert!(!shown.models[1].added);
        assert_eq!(shown.models[1].context, 32_768);
        assert_eq!(shown.models[1].image_max_side, DEFAULT_IMAGE_SIDE);
    }
    // A new server at another address has nothing added.
    let elsewhere = FoundServer {
        address: "http://localhost:11434".into(),
        ..found
    };
    assert!(list.found(None, elsewhere).models.iter().all(|m| !m.added));
}

#[test]
fn a_model_tried_has_its_trial_s_day_and_no_price() {
    let tried = OwnModel::tried(" gemma3:12b ", true, false, 32_768, 8_192, None, DAY);
    assert_eq!(tried.id, "gemma3:12b");
    assert!(tried.reads_pages && !tried.fills_forms);
    assert_eq!(tried.tried_at.as_deref(), Some(DAY));
    assert_eq!((tried.input_per_mtok, tried.output_per_mtok), (None, None));
    assert!(tried.model_info(&ProviderId::new("own-0000abcd")).is_some());
}

/// The address Settings keeps and the address `servers.json` may hold are one rule: what
/// `checked_address` keeps is never refused by the list's checks, and an address it refuses
/// never passes them.
#[test]
fn the_list_takes_exactly_the_addresses_kalamu_keeps() {
    let with = |address: &str| OwnServers {
        servers: vec![OwnServer {
            id: ProviderId::new("own-0000abcd"),
            name: "Mac".into(),
            address: address.into(),
            dialect: Dialect::Ollama,
            key: false,
            at_once: 1,
            models: Vec::new(),
            another_computer: false,
            memory_gb: None,
        }],
    };
    for typed in [
        "http://localhost:11434",
        "HTTP://LocalHost:11434/",
        "https://llm.uni.example/v1",
        "http://127.1",
        "http://[::1]:11434",
        "http://192.168.1.20:11434/api/",
        "",
        "localhost:11434",
        "ftp://host",
        "http://",
        "http://:11434",
        "http://me@host",
        "http://host/?x=1",
        "http://host/#x",
        "http://host lan",
        "http://host\\x",
        "http://host:99999",
        "not an address",
    ] {
        let kept = checked_address(typed);
        assert_eq!(
            kept.is_ok(),
            with(typed).problems().is_empty(),
            "{typed:?}: {:?}",
            with(typed).problems()
        );
        if let Ok(kept) = kept {
            assert!(with(&kept).problems().is_empty(), "{kept}");
        }
    }
}

#[test]
fn a_model_keeps_the_think_its_trial_was_sent_and_its_entry_hands_it_on() {
    let mut trials = Trials::default();
    let thinks = OwnTrial {
        think: Some(false),
        ..trial(false, true)
    };
    trials.record("http://localhost:11434", "qwen3:8b", thinks);
    trials.record("http://localhost:11434", "gemma3:12b", trial(true, true));
    let mut list = OwnServers::default();
    let saved = list
        .apply(
            draft(
                "Mac",
                "http://localhost:11434",
                vec![model("qwen3:8b"), model("gemma3:12b")],
            ),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let [qwen, gemma] = saved.server.models.as_slice() else {
        panic!("{:?}", saved.server.models);
    };
    assert_eq!((qwen.think, gemma.think), (Some(false), None));
    let tuning = |m: &OwnModel| {
        m.model_info(&saved.server.id)
            .map(|info| info.tuning(kalamu_core::Task::Analysis, None).think)
    };
    assert_eq!(tuning(qwen), Some(Some(false)));
    assert_eq!(tuning(gemma), Some(None));

    // Written as `null` and read back as nothing sent, not as an entry saved before the field.
    let json = list.to_json().unwrap_or_default();
    assert!(json.contains("\"think\": null"), "{json}");
    assert_eq!(OwnServers::from_json(&json).ok(), Some(list.clone()));

    // Saved again without a new trial, at the same address: the stored trial's think stays.
    let again = list
        .apply(
            ServerDraft {
                id: Some(saved.server.id.clone()),
                ..draft(
                    "Mac",
                    "http://localhost:11434",
                    vec![model("qwen3:8b"), model("gemma3:12b")],
                )
            },
            &Trials::default(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.server.models[0].think, Some(false));
    assert_eq!(again.server.models[1].think, None);
}

#[test]
fn a_thinking_model_s_levels_come_from_its_trial_and_survive_a_save_without_one() {
    let mut trials = Trials::default();
    let on_off = OwnTrial {
        think: Some(false),
        think_values: Some(vec!["true".into(), "false".into()]),
        ..trial(false, true)
    };
    let only_on = OwnTrial {
        think: None,
        think_values: Some(vec!["true".into()]),
        ..trial(true, true)
    };
    trials.record("http://localhost:11434", "qwen3:8b", on_off);
    trials.record("http://localhost:11434", "qwen3:4b", only_on);
    let mut list = OwnServers::default();
    let saved = list
        .apply(
            draft(
                "Mac",
                "http://localhost:11434",
                vec![model("qwen3:8b"), model("qwen3:4b")],
            ),
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let info = |m: &OwnModel| {
        m.model_info(&saved.server.id)
            .unwrap_or_else(|| panic!("{} is offered", m.id))
    };
    let [eight, four] = saved.server.models.as_slice() else {
        panic!("{:?}", saved.server.models);
    };
    let eight = info(eight);
    let levels = eight.reasoning.as_ref().map(|r| r.levels.clone());
    assert_eq!(levels, Some(vec!["none".to_string(), "high".to_string()]));
    // Off by default, for an analysis as for a page; the level chosen is what is sent.
    let tuning = eight.tuning(kalamu_core::Task::Analysis, None);
    assert_eq!(
        (
            tuning.reasoning.as_deref(),
            tuning.think,
            tuning.think_levels
        ),
        (Some("none"), None, false)
    );
    assert_eq!(
        eight
            .tuning(kalamu_core::Task::Analysis, Some("high"))
            .reasoning
            .as_deref(),
        Some("high")
    );
    // One that cannot stop: its one level, for pages too.
    let four = info(four);
    assert_eq!(
        four.tuning(kalamu_core::Task::TextExtraction, None)
            .reasoning
            .as_deref(),
        Some("high")
    );

    // Saved again without a new trial: the stored trial's values stay, in the file too.
    let again = list
        .apply(
            ServerDraft {
                id: Some(saved.server.id.clone()),
                ..draft(
                    "Mac",
                    "http://localhost:11434",
                    vec![model("qwen3:8b"), model("qwen3:4b")],
                )
            },
            &Trials::default(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        again.server.models[1].think_values,
        Some(vec!["true".to_string()])
    );
    let json = list.to_json().unwrap_or_default();
    assert_eq!(OwnServers::from_json(&json).ok(), Some(list));
}

#[test]
fn a_model_that_writes_no_answer_is_shown_apart_with_what_it_is() {
    assert_eq!(
        Apart::of(Dialect::Ollama, Some(true), None, None, false),
        None
    );
    // The server does not say: its trial decides.
    assert_eq!(
        Apart::of(Dialect::Ollama, None, Some(true), None, false),
        None
    );
    // An embedding model is tried for the search by meaning on Ollama (#373), and shown apart on OpenAI-style servers.
    assert_eq!(
        Apart::of(Dialect::Ollama, Some(false), Some(true), None, false),
        None
    );
    assert_eq!(
        Apart::of(Dialect::OpenAi, Some(false), Some(true), None, false),
        Some(Apart::Embeddings)
    );
    assert_eq!(
        Apart::of(Dialect::Ollama, Some(false), None, Some(true), false),
        Some(Apart::Speech)
    );
    // Speech models on OpenAI-style servers are tried on `/audio/transcriptions` (#283 / #466).
    assert_eq!(
        Apart::of(Dialect::OpenAi, Some(false), None, Some(true), false),
        None
    );
    assert_eq!(
        Apart::of(Dialect::Ollama, Some(false), None, None, false),
        Some(Apart::Other)
    );
    // A decision model writes no answer, and is tried for quick decisions.
    assert_eq!(
        Apart::of(Dialect::Ollama, Some(false), None, None, true),
        None
    );
}

#[test]
fn an_audio_model_on_an_openai_server_is_saved_and_offered_for_audio_transcription() {
    let mut list = OwnServers::default();
    let mut trials = Trials::default();
    let address = "http://localhost:8000/v1";
    let draft = |models: Vec<ModelDraft>| ServerDraft {
        id: None,
        name: "Speaches".into(),
        address: address.into(),
        dialect: Dialect::OpenAi,
        asks_key: false,
        at_once: 1,
        models,
        another_computer: false,
        memory_gb: None,
    };
    let whisper = ModelDraft {
        context: 0,
        max_output: 0,
        ..model("Systran/faster-whisper-large-v3")
    };
    trials.record(
        address,
        "Systran/faster-whisper-large-v3",
        OwnTrial {
            transcribes_audio: true,
            ..trial(false, false)
        },
    );
    let saved = list
        .apply(draft(vec![whisper]), &trials)
        .unwrap_or_else(|e| panic!("{e}"));
    let own = &saved.server.models[0];
    assert!(own.transcribes_audio);
    assert!(own.audio_only());
    let info = own
        .model_info(&saved.server.id)
        .unwrap_or_else(|| panic!("offered"));
    assert_eq!(info.tasks, [kalamu_core::Task::AudioTranscription]);
    assert!(info.inputs.iter().any(|m| m == "audio/wav"));
    assert!(!info.accepts_prompt);
    assert!(info.timestamps && info.vocabulary && info.two_letter_codes);
    assert_eq!(info.limits.max_audio_minutes, Some(20));
    assert_eq!(info.limits.max_pages, None);
    // Saved again without a new trial: keeps its stored audio trial.
    let again = list
        .apply(
            ServerDraft {
                id: Some(saved.server.id.clone()),
                ..draft(vec![ModelDraft {
                    context: 0,
                    max_output: 0,
                    ..model_draft_of(own)
                }])
            },
            &Trials::default(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(again.server.models[0].transcribes_audio);
}

#[test]
fn an_embedding_model_is_saved_from_its_trial_alone() {
    let mut list = OwnServers::default();
    let mut trials = Trials::default();
    let address = "http://localhost:11434";
    let draft = |models: Vec<ModelDraft>| ServerDraft {
        id: None,
        name: "This PC".into(),
        address: address.into(),
        dialect: Dialect::Ollama,
        asks_key: false,
        at_once: 1,
        models,
        another_computer: false,
        memory_gb: None,
    };
    let embedding = ModelDraft {
        max_output: 0,
        ..model("embeddinggemma:latest")
    };
    // Not tried: refused. Tried and no vector: it did nothing.
    assert!(matches!(
        list.apply(draft(vec![embedding.clone()]), &trials),
        Err(DraftError::NotTried { .. })
    ));
    trials.record(address, "embeddinggemma:latest", trial(false, false));
    assert!(matches!(
        list.apply(draft(vec![embedding.clone()]), &trials),
        Err(DraftError::DidNothing { .. })
    ));
    trials.record(
        address,
        "embeddinggemma:latest",
        OwnTrial {
            embeds: Some(768),
            ..trial(false, false)
        },
    );
    let saved = list
        .apply(draft(vec![embedding]), &trials)
        .unwrap_or_else(|e| panic!("{e}"));
    let model = &saved.server.models[0];
    assert_eq!(model.embeds, Some(768));
    assert!(model.embeds_only());
    // Saved again without a new trial, it keeps what the stored one showed.
    let again = list
        .apply(
            ServerDraft {
                id: Some(saved.server.id.clone()),
                ..draft(vec![ModelDraft {
                    max_output: 0,
                    ..model_draft_of(model)
                }])
            },
            &Trials::default(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again.server.models[0].embeds, Some(768));
}

fn model_draft_of(model: &OwnModel) -> ModelDraft {
    ModelDraft {
        id: model.id.clone(),
        context: model.context,
        max_output: model.max_output,
        input_per_mtok: None,
        output_per_mtok: None,
        image_max_side: None,
    }
}

/// A server reached through an SSH tunnel (#502): its address is `localhost`, and only the
/// researcher's word moves it off this computer.
#[test]
fn an_entry_saved_before_the_box_reads_as_this_computer_and_without_memory() {
    let old = OwnServers::from_json(
        r#"{"servers": [{"id": "own-0000abcd", "name": "Tunnel",
            "address": "http://localhost:11435", "dialect": "ollama", "models": []}]}"#,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let server = &old.servers[0];
    assert!(!server.another_computer);
    assert_eq!((server.memory_gb, server.memory()), (None, None));
    assert!(server.on_this_computer());
    assert!(server.provider_info().own.is_some_and(|o| o.this_computer));
    // Written again, an entry that never ticked the box says no memory.
    assert!(!old.to_json().unwrap_or_default().contains("memory_gb"));
}

#[test]
fn a_server_said_to_lead_to_another_computer_is_not_this_computer_and_keeps_its_memory() {
    let mut trials = Trials::default();
    trials.record("http://localhost:11435", "gemma3:12b", trial(true, true));
    let mut list = OwnServers::default();
    let saved = list
        .apply(
            ServerDraft {
                another_computer: true,
                memory_gb: Some(128),
                ..draft(
                    "Mac mini",
                    "http://localhost:11435",
                    vec![model("gemma3:12b")],
                )
            },
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let server = &saved.server;
    assert!(server.another_computer);
    assert!(!server.on_this_computer());
    assert_eq!(server.memory(), Some(128));
    assert!(server.provider_info().own.is_some_and(|o| !o.this_computer));
    // Read back from the file as written.
    let again = OwnServers::from_json(&list.to_json().unwrap_or_default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again, list);

    // Unticked, the memory is not kept: it meant the other computer's.
    let back = list
        .apply(
            ServerDraft {
                id: Some(server.id.clone()),
                another_computer: false,
                memory_gb: Some(128),
                ..draft(
                    "Mac mini",
                    "http://localhost:11435",
                    vec![model("gemma3:12b")],
                )
            },
            &trials,
        )
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(back.server.memory_gb, None);
    assert!(back.server.on_this_computer());
    assert!(
        back.consent_lapses(),
        "the box changed: consent is asked again"
    );
    assert!(
        !back.address_changed(),
        "the key stays with the same address"
    );

    // A file that holds a memory without the box: never used.
    let odd = OwnServer {
        memory_gb: Some(64),
        ..back.server.clone()
    };
    assert_eq!(odd.memory(), None);
}

#[test]
fn the_memory_alone_changing_withdraws_no_consent_but_the_box_does() {
    let mut trials = Trials::default();
    trials.record("http://localhost:11435", "gemma3:12b", trial(true, true));
    let mut list = OwnServers::default();
    let tunnel =
        |id: Option<ProviderId>, another_computer: bool, memory_gb: Option<u32>| ServerDraft {
            id,
            another_computer,
            memory_gb,
            ..draft(
                "Mac mini",
                "http://localhost:11435",
                vec![model("gemma3:12b")],
            )
        };
    let first = list
        .apply(tunnel(None, true, Some(64)), &trials)
        .unwrap_or_else(|e| panic!("{e}"));
    let id = Some(first.server.id.clone());
    let memory = list
        .apply(tunnel(id.clone(), true, Some(128)), &trials)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(!memory.consent_lapses());
    assert!(!memory.changes_under(&["gemma3:12b".into()]));
    let unticked = list
        .apply(tunnel(id, false, None), &trials)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(unticked.consent_lapses());
    // Running work on it would be sent elsewhere than it was promised: refused while it runs.
    assert!(unticked.changes_under(&["gemma3:12b".into()]));
}

#[test]
fn a_memory_that_is_no_computers_is_refused() {
    let mut trials = Trials::default();
    trials.record("http://localhost:11435", "gemma3:12b", trial(true, true));
    for gb in [0, 4_097, u32::MAX] {
        let mut list = OwnServers::default();
        let refused = list
            .apply(
                ServerDraft {
                    another_computer: true,
                    memory_gb: Some(gb),
                    ..draft(
                        "Mac mini",
                        "http://localhost:11435",
                        vec![model("gemma3:12b")],
                    )
                },
                &trials,
            )
            .err()
            .unwrap_or_else(|| panic!("{gb} saved"));
        assert_eq!(refused.code(), "server.memory", "{gb}");
        assert_eq!(
            refused.params(),
            [
                ("server", "Mac mini".to_string()),
                ("least", "1".to_string()),
                ("most", "4096".to_string())
            ]
        );
    }
    // Unticked, a figure typed is dropped, never refused.
    let mut list = OwnServers::default();
    assert!(
        list.apply(
            ServerDraft {
                memory_gb: Some(0),
                ..draft(
                    "Mac mini",
                    "http://localhost:11435",
                    vec![model("gemma3:12b")]
                )
            },
            &trials,
        )
        .is_ok()
    );
}

#[test]
fn a_server_found_through_a_tunnel_is_said_on_another_computer_only_when_ticked() {
    let found = FoundServer::new(
        Dialect::Ollama,
        "http://localhost:11435".into(),
        Some("0.40.22".into()),
        Vec::new(),
    );
    assert!(found.this_computer && found.address_here && !found.another_computer);
    let away = found.clone().leading_to(true);
    assert!(!away.this_computer && away.address_here && away.another_computer);
    // On the network, the box changes nothing.
    let network = FoundServer::new(
        Dialect::Ollama,
        "http://192.168.1.20:11434".into(),
        None,
        Vec::new(),
    )
    .leading_to(false);
    assert!(!network.this_computer && !network.address_here);
}
