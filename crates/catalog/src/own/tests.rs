use super::*;
use crate::{CostEstimate, Workload};

fn model(id: &str, reads_pages: bool, fills_forms: bool) -> OwnModel {
    OwnModel {
        id: id.into(),
        reads_pages,
        places_text: false,
        fills_forms,
        transcribes_audio: false,
        context: 32_768,
        max_output: 8_192,
        input_per_mtok: None,
        output_per_mtok: None,
        tried_at: Some("2026-11-26".into()),
        digest: Some("sha256:abc".into()),
        think: None,
        think_values: None,
        image_max_side: DEFAULT_IMAGE_SIDE,
        embeds: None,
        decides: false,
        decides_pictures: false,
    }
}

fn server(id: &str, name: &str, address: &str, models: Vec<OwnModel>) -> OwnServer {
    OwnServer {
        id: ProviderId::new(id),
        name: name.into(),
        address: address.into(),
        dialect: Dialect::Ollama,
        key: false,
        at_once: 1,
        models,
        another_computer: false,
        memory_gb: None,
    }
}

/// Two servers: one on this computer with a model of each kind, one on the network with a
/// model that reads and fills and has prices.
fn servers() -> OwnServers {
    let mut priced = model("qwen3-vl:8b", true, true);
    priced.input_per_mtok = Some(0.5);
    priced.output_per_mtok = Some(1.5);
    OwnServers {
        servers: vec![
            server(
                "own-0000abcd",
                "My Mac",
                "http://localhost:11434",
                vec![
                    model("pages-only", true, false),
                    model("forms-only", false, true),
                    model("neither", false, false),
                ],
            ),
            OwnServer {
                dialect: Dialect::OpenAi,
                key: true,
                at_once: 4,
                ..server(
                    "own-1234beef",
                    "University",
                    "https://LLM.Uni.example/v1",
                    vec![priced],
                )
            },
        ],
    }
}

fn find<'a>(catalog: &'a Catalog, provider: &str, id: &str) -> &'a ModelInfo {
    catalog
        .model(&ProviderId::new(provider), id)
        .unwrap_or_else(|| panic!("no model {provider}/{id}"))
}

#[test]
fn a_saved_key_goes_only_to_the_address_it_was_saved_for() {
    let servers = servers();
    let university = ProviderId::new("own-1234beef");
    // The address as saved, and as the address check writes it (the host in lower case).
    assert!(servers.saved_key_goes_to(&university, "https://LLM.Uni.example/v1"));
    assert!(servers.saved_key_goes_to(&university, "https://llm.uni.example/v1/"));
    // Another address, a server without a key, a server not saved: no key.
    assert!(!servers.saved_key_goes_to(&university, "https://elsewhere.example/v1"));
    assert!(!servers.saved_key_goes_to(&university, "http://llm.uni.example/v1"));
    assert!(!servers.saved_key_goes_to(&ProviderId::new("own-0000abcd"), "http://localhost:11434"));
    assert!(!servers.saved_key_goes_to(
        &ProviderId::new("own-99999999"),
        "https://LLM.Uni.example/v1"
    ));
}

/// *This server asks for a key* ticked with the key left empty connects to nothing (#388),
/// unless the key saved for the server goes to this very address: an empty field then keeps it.
#[test]
fn a_server_that_asks_for_a_key_is_sent_none_until_one_is_typed_or_saved_here() {
    let servers = servers();
    let university = ProviderId::new("own-1234beef");
    let here = "https://llm.uni.example/v1";
    let new = |typed: Option<&str>| servers.key_from(true, typed, None, here);
    assert_eq!(new(None), KeyFrom::Missing);
    assert_eq!(new(Some("   ")), KeyFrom::Missing);
    assert_eq!(new(Some(" sk-1 ")), KeyFrom::Typed("sk-1".into()));
    assert_eq!(
        servers.key_from(false, Some("sk-1"), None, here),
        KeyFrom::NotAsked
    );
    // Editing a server saved with a key: kept at its address, asked again at another.
    assert_eq!(
        servers.key_from(true, Some(""), Some(&university), here),
        KeyFrom::Saved(university.clone())
    );
    assert_eq!(
        servers.key_from(
            true,
            None,
            Some(&university),
            "https://elsewhere.example/v1"
        ),
        KeyFrom::Missing
    );
    // A server saved without a key, now said to ask for one.
    assert_eq!(
        servers.key_from(
            true,
            None,
            Some(&ProviderId::new("own-0000abcd")),
            "http://localhost:11434"
        ),
        KeyFrom::Missing
    );
}

#[test]
fn the_file_is_read_with_its_defaults_and_written_back_the_same() {
    let json = r#"{"servers": [{
        "id": "own-0000abcd", "name": "My Mac", "address": "http://localhost:11434",
        "dialect": "ollama",
        "models": [{"id": "gemma3:12b", "reads_pages": true, "context": 32768, "max_output": 8192}]
    }]}"#;
    let read = OwnServers::from_json(json).unwrap_or_else(|e| panic!("{e}"));
    let first = &read.servers[0];
    assert_eq!(first.at_once, 1);
    assert!(!first.key);
    assert!(first.models[0].reads_pages && !first.models[0].fills_forms);
    assert_eq!(first.models[0].input_per_mtok, None);
    // Saved before the server's word on thinking was kept: sent `think: false`, as it was.
    assert_eq!(first.models[0].think, Some(false));
    // …and before the values of `think` were kept: no levels until it is tried again, and the
    // same `think` sent as before.
    assert_eq!(first.models[0].think_values, None);
    let info = first.models[0]
        .model_info(&first.id)
        .unwrap_or_else(|| panic!("offered"));
    assert_eq!(info.reasoning, None);
    assert_eq!(info.tuning(Task::TextExtraction, None).think, Some(false));
    // Saved before a picture's largest side was a setting: the default, so that provenance
    // records the side the engine makes a page fit.
    assert_eq!(first.models[0].image_max_side, DEFAULT_IMAGE_SIDE);
    assert_eq!(DEFAULT_IMAGE_SIDE, 2_048);

    let again = OwnServers::from_json(&read.to_json().unwrap_or_default());
    assert_eq!(again.ok(), Some(read));
    let both = servers();
    let json = both.to_json().unwrap_or_default();
    assert!(json.contains("\"dialect\": \"open_ai\""), "{json}");
    assert_eq!(OwnServers::from_json(&json).ok(), Some(both));
    assert_eq!(
        OwnServers::from_json("{}").ok(),
        Some(OwnServers::default())
    );
}

#[test]
fn a_file_that_cannot_be_read_is_invalid() {
    assert!(matches!(
        OwnServers::from_json("{\"servers\": [{\"id\": 3}]}"),
        Err(OwnServersError::Invalid(_))
    ));
    assert!(matches!(
        OwnServers::from_json(&" ".repeat(crate::MAX_BYTES + 1)),
        Err(OwnServersError::Refused(_))
    ));
}

/// The list with one change is refused whole, for a reason that says `why`.
fn refused(why: &str, change: impl FnOnce(&mut OwnServers)) {
    let mut list = servers();
    change(&mut list);
    let json = list.to_json().unwrap_or_default();
    match OwnServers::from_json(&json) {
        Err(OwnServersError::Refused(problems)) => {
            assert!(problems.contains(why), "{problems:?} does not say {why:?}");
        }
        other => panic!("not refused for {why:?}: {other:?}"),
    }
}

#[test]
fn every_problem_refuses_the_file() {
    assert!(
        servers().problems().is_empty(),
        "{:?}",
        servers().problems()
    );
    for bad in [
        "gemini",
        "own-",
        "own-1234",
        "own-1234ABCD",
        "own-1234abcg",
        "own-1234abcd0",
    ] {
        refused("not own- and 8 hex digits", |l| {
            l.servers[0].id = ProviderId::new(bad);
        });
    }
    refused("listed twice under the id", |l| {
        l.servers[1].id = l.servers[0].id.clone();
    });
    refused("has no name", |l| l.servers[0].name = "  ".into());
    refused("two servers are called “my mac”", |l| {
        l.servers[1].name = "my mac".into();
    });
    for (address, why) in [
        ("localhost:11434", "must start with http:// or https://"),
        ("ftp://localhost", "must start with http:// or https://"),
        ("http://", "not an address Kalamu can read"),
        ("http://:11434", "not an address Kalamu can read"),
        (
            "http://me:secret@server.lan",
            "Leave the user name and password out",
        ),
        ("http://server lan", "not an address Kalamu can read"),
        ("http://server.lan\\x", "not an address Kalamu can read"),
        (" http://server.lan", "not an address Kalamu can read"),
        ("http://server.lan/?x=1", "Leave out what follows ? or #"),
    ] {
        refused(why, |l| l.servers[0].address = address.into());
    }
    refused("from 1 to 8", |l| l.servers[0].at_once = 0);
    refused("from 1 to 8", |l| l.servers[0].at_once = 9);
    refused("model “pages-only” is listed twice", |l| {
        l.servers[0].models[1].id = "pages-only".into();
    });
    refused("a model without a name", |l| {
        l.servers[0].models[0].id = String::new();
    });
    refused("the longest answer is 0 tokens", |l| {
        l.servers[0].models[0].max_output = 0;
    });
    refused("must read more tokens than its longest answer", |l| {
        l.servers[0].models[0].context = 8_192;
    });
    refused("a price is negative", |l| {
        l.servers[1].models[0].input_per_mtok = Some(-1.0);
    });
    refused("not YYYY-MM-DD", |l| {
        l.servers[0].models[0].tried_at = Some("26/11/2026".into());
    });
    for side in [0, 511, 7_681] {
        refused(
            "the largest side of a picture must be from 512 to 7680 pixels",
            |l| {
                l.servers[0].models[0].image_max_side = side;
            },
        );
    }
    // HTTPS and HTTP in capitals are addresses too.
    let mut list = servers();
    list.servers[0].address = "HTTP://192.168.1.20:11434".into();
    assert!(list.problems().is_empty(), "{:?}", list.problems());
}

#[test]
fn a_new_id_has_the_form_and_is_not_taken() {
    let list = servers();
    for _ in 0..100 {
        let id = list.new_id();
        assert!(is_own_id(id.as_str()), "{id}");
        assert!(list.server(&id).is_none());
    }
}

#[test]
fn each_server_becomes_a_provider_that_says_where_it_is() {
    let bundled = Catalog::bundled();
    let merged = bundled.with_servers(&servers());
    assert_eq!(merged.providers.len(), bundled.providers.len() + 2);

    let mac = merged.provider(&ProviderId::new("own-0000abcd"));
    let mac = mac.unwrap_or_else(|| panic!("no provider"));
    assert_eq!(mac.name, "My Mac");
    assert_eq!(mac.key_url, "");
    assert!(!mac.local);
    assert_eq!(
        mac.own,
        Some(OwnInfo {
            address: "http://localhost:11434".into(),
            host: "localhost".into(),
            this_computer: true,
            another_computer: false,
            key: false,
            dialect: Dialect::Ollama,
            asked_in_passing: true,
        })
    );
    let uni = merged.provider(&ProviderId::new("own-1234beef"));
    let uni = uni.and_then(|p| p.own.clone());
    let uni = uni.unwrap_or_else(|| panic!("no provider"));
    assert_eq!(uni.host, "llm.uni.example");
    assert!(!uni.this_computer && !uni.asked_in_passing);
    assert!(uni.key);
    assert_eq!(uni.dialect, Dialect::OpenAi);
    // The bundled providers say nothing of servers.
    assert!(bundled.providers.iter().all(|p| p.own.is_none()));
}

/// A server that starts when it is asked, and is paid for while it runs, was started by opening
/// Settings (#606): one on the internet waits to be asked, and one that never says which model
/// it holds is not asked for nothing.
#[test]
fn only_a_server_that_costs_nothing_and_can_tell_is_asked_in_passing() {
    let mut server = servers().servers.remove(0);
    assert!(server.models.iter().any(|m| m.digest.is_some()));
    assert!(server.asked_in_passing());
    server.another_computer = true;
    assert!(server.asked_in_passing(), "an SSH tunnel's end");
    for (address, asked) in [
        ("http://192.168.1.20:11434", true),
        ("http://lab-ollama:11434", true),
        ("https://ollama-abc.a.run.app", false),
        ("https://api.runpod.ai/v2/abc/openai/v1", false),
    ] {
        server.address = address.into();
        assert_eq!(server.asked_in_passing(), asked, "{address}");
    }
    server.address = "http://localhost:8080/v1".into();
    for model in &mut server.models {
        model.digest = None;
    }
    assert!(!server.asked_in_passing(), "nothing to learn");
}

#[test]
fn a_model_is_offered_only_for_what_it_did_in_its_trial() {
    let merged = Catalog::bundled().with_servers(&servers());
    let pages = find(&merged, "own-0000abcd", "pages-only");
    assert_eq!(pages.tasks, [Task::TextExtraction]);
    assert_eq!(pages.inputs, ["image/png", "image/jpeg"]);
    assert!(pages.does(Task::TextExtraction));
    for task in [
        Task::Analysis,
        Task::Contents,
        Task::TextCorrection,
        Task::Translation,
        Task::AudioTranscription,
    ] {
        assert!(!pages.does(task), "{task:?}");
    }

    let forms = find(&merged, "own-0000abcd", "forms-only");
    assert_eq!(forms.tasks, [Task::Analysis]);
    assert_eq!(forms.inputs, ["text/plain"]);
    for task in [Task::Analysis, Task::TextCorrection, Task::Translation] {
        assert!(forms.does(task), "{task:?}");
    }
    // A table of contents reads pages; a model that only fills forms does not.
    for task in [
        Task::TextExtraction,
        Task::Contents,
        Task::AudioTranscription,
    ] {
        assert!(!forms.does(task), "{task:?}");
    }

    let both = find(&merged, "own-1234beef", "qwen3-vl:8b");
    assert_eq!(both.tasks, [Task::TextExtraction, Task::Analysis]);
    assert_eq!(both.inputs, ["text/plain", "image/png", "image/jpeg"]);
    for task in Task::ALL {
        assert_eq!(
            both.does(task),
            !matches!(task, Task::AudioTranscription | Task::QuickDecision),
            "{task:?}"
        );
    }

    // A model that did neither is not listed.
    assert!(
        merged
            .model(&ProviderId::new("own-0000abcd"), "neither")
            .is_none()
    );
    let listed = |task| {
        merged
            .models_for(task)
            .into_iter()
            .filter(|m| m.provider.as_str().starts_with(ID_PREFIX))
            .map(|m| m.id.as_str())
            .collect::<Vec<_>>()
    };
    assert_eq!(listed(Task::TextExtraction), ["pages-only", "qwen3-vl:8b"]);
    assert_eq!(listed(Task::Analysis), ["forms-only", "qwen3-vl:8b"]);
    assert_eq!(listed(Task::Contents), ["qwen3-vl:8b"]);
    assert!(listed(Task::AudioTranscription).is_empty());
    // The pages' readings of a table of contents are combined by a model that fills forms.
    let merges: Vec<&str> = merged
        .merge_models()
        .into_iter()
        .filter(|m| m.provider.as_str().starts_with(ID_PREFIX))
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(merges, ["forms-only", "qwen3-vl:8b"]);
}

#[test]
fn a_servers_model_claims_nothing_the_module_does_not_do() {
    let merged = Catalog::bundled().with_servers(&servers());
    let m = find(&merged, "own-1234beef", "qwen3-vl:8b");
    assert_eq!(m.name, "qwen3-vl:8b");
    assert_eq!(m.description, "");
    assert_eq!(m.summary, None);
    assert_eq!(m.languages, LanguageSupport::Any("any".into()));
    assert_eq!((m.status, m.tier), (ModelStatus::Stable, Tier::Balanced));
    assert!(m.recommended_for.is_empty() && m.provider_default_for.is_empty());
    assert!(m.accepts_prompt && m.takes_language && m.detects_language);
    assert!(!m.speakers && !m.layout && !m.vocabulary && !m.translates);
    assert!(!m.costly && !m.refusal_fallback && !m.disable_cache_writes && m.is_offered());
    assert_eq!(m.reasoning, None);
    assert_eq!(m.pricing.batch_discount, None);
    assert_eq!(m.limits.max_pages, Some(1));
    assert_eq!(m.limits.max_output_tokens, Some(8_192));
    assert_eq!(m.limits.max_input_tokens, Some(32_768 - 8_192));
    assert_eq!(m.limits.max_request_mb, None);

    // What a request is sent: the longest answer, no reasoning, an ordinary prompt.
    let tuning = m.tuning(Task::Analysis, Some("high"));
    assert_eq!(tuning.reasoning, None);
    assert_eq!(tuning.max_output_tokens, Some(8_192));
    assert!(
        !tuning.no_prompt
            && !tuning.speakers
            && !tuning.refusal_fallback
            && !tuning.disable_cache_writes
    );
    assert_eq!(
        tuning.think, None,
        "a model whose server did not say it thinks"
    );
    // A model that reads pages is sent its pictures no larger than its side; one that reads
    // none is sent no picture.
    assert_eq!(m.image_max_side, Some(DEFAULT_IMAGE_SIDE));
    assert_eq!(tuning.image_max_side, Some(DEFAULT_IMAGE_SIDE));
    let forms = find(&merged, "own-0000abcd", "forms-only");
    assert_eq!(forms.image_max_side, None);

    // What a text may hold is measured against what it reads.
    assert_eq!(m.most_chars(), Some((32_768 - 8_192) * 4));
    assert!(m.too_long(&"x".repeat(200_000)).is_some());
    assert!(m.too_long("a short text").is_none());
}

/// Soma-1X Lite on a server of the researcher's own (#84): it takes no prompt of theirs, and its
/// pages can be written with their places. A model that fills forms keeps their prompts, even
/// one whose entry says it places its text.
#[test]
fn a_model_that_placed_the_trials_page_is_read_in_blocks_and_takes_no_prompt() {
    let placing = |id: &str, fills_forms: bool| OwnModel {
        places_text: true,
        ..model(id, true, fills_forms)
    };
    let list = OwnServers {
        servers: vec![server(
            "own-0000abcd",
            "Rented",
            "http://gpu.example:8000/v1",
            vec![
                placing("soma-1x-lite", false),
                placing("reads-and-fills", true),
                OwnModel {
                    places_text: true,
                    ..model("reads-nothing", false, true)
                },
            ],
        )],
    };
    let merged = Catalog::bundled().with_servers(&list);
    let soma = find(&merged, "own-0000abcd", "soma-1x-lite");
    assert!(soma.page_blocks && soma.layout);
    assert!(!soma.accepts_prompt && !soma.takes_language && soma.detects_language);
    assert_eq!(soma.tasks, [Task::TextExtraction]);
    assert!(soma.tuning(Task::TextExtraction, None).no_prompt);
    for id in ["reads-and-fills", "reads-nothing"] {
        let other = find(&merged, "own-0000abcd", id);
        assert!(!other.page_blocks && !other.layout, "{id}");
        assert!(other.accepts_prompt && other.takes_language, "{id}");
    }
    // A model that reads pages without their places is asked as before.
    let plain = Catalog::bundled().with_servers(&servers());
    let plain = find(&plain, "own-0000abcd", "pages-only");
    assert!(!plain.page_blocks && !plain.layout && plain.accepts_prompt);
}

#[test]
fn a_model_without_a_price_is_not_priced_and_one_with_is() {
    let merged = Catalog::bundled().with_servers(&servers());
    let work = Workload {
        pages: 10,
        documents: 1,
        prompt_chars: 400,
        text_chars: 4_000,
        ..Workload::default()
    };
    let free = find(&merged, "own-0000abcd", "pages-only");
    let not_priced = CostEstimate {
        usd: None,
        economy_usd: None,
    };
    assert_eq!(
        merged.estimate(free, Task::TextExtraction, &work),
        not_priced
    );
    let forms = find(&merged, "own-0000abcd", "forms-only");
    assert_eq!(merged.estimate(forms, Task::Analysis, &work), not_priced);
    let usage = kalamu_core::Usage {
        input_tokens: 1_000,
        output_tokens: 100,
        ..Default::default()
    };
    assert_eq!(merged.actual_cost(free, &usage), None);

    let priced = find(&merged, "own-1234beef", "qwen3-vl:8b");
    for task in [Task::TextExtraction, Task::Analysis, Task::Contents] {
        let estimate = merged.estimate(priced, task, &work);
        assert!(estimate.usd.is_some_and(|usd| usd > 0.0), "{task:?}");
        assert_eq!(estimate.economy_usd, None, "no batches: {task:?}");
    }
    let cost = merged.actual_cost(priced, &usage).unwrap_or_default();
    assert!((cost - (1_000.0 * 0.5 + 100.0 * 1.5) / 1_000_000.0).abs() < 1e-12);

    // One price typed alone is used, the other counting as nothing.
    for (read, written, expected) in [(Some(0.5), None, 500.0), (None, Some(1.5), 150.0)] {
        let mut typed = servers();
        let model = &mut typed.servers[1].models[0];
        (model.input_per_mtok, model.output_per_mtok) = (read, written);
        let merged = Catalog::bundled().with_servers(&typed);
        let one = find(&merged, "own-1234beef", "qwen3-vl:8b");
        let cost = merged.actual_cost(one, &usage).unwrap_or_default();
        assert!((cost * 1_000_000.0 - expected).abs() < 1e-9, "{cost}");
        let estimate = merged.estimate(one, Task::Analysis, &work).usd;
        assert!(estimate.is_some_and(|usd| usd > 0.0), "{estimate:?}");
    }
}

#[test]
fn merging_again_or_into_a_refreshed_list_gives_the_same_catalogue() {
    let list = servers();
    let once = Catalog::bundled().with_servers(&list);
    assert_eq!(once.with_servers(&list), once);
    // A refresh is a fresh catalogue, merged again.
    assert_eq!(Catalog::bundled().with_servers(&list), once);
    // A server removed leaves with its models.
    let fewer = OwnServers {
        servers: list.servers[1..].to_vec(),
    };
    let after = once.with_servers(&fewer);
    assert!(after.provider(&ProviderId::new("own-0000abcd")).is_none());
    assert!(
        after
            .models
            .iter()
            .all(|m| m.provider.as_str() != "own-0000abcd")
    );
    assert_eq!(
        Catalog::bundled().with_servers(&OwnServers::default()),
        Catalog::bundled()
    );
    // The model's own lookups still find every bundled model.
    let bundled = Catalog::bundled();
    for m in &bundled.models {
        assert_eq!(once.model(&m.provider, &m.id), Some(m));
    }
}

#[test]
fn a_server_that_could_pass_for_another_provider_is_left_out() {
    let mut list = servers();
    list.servers[0].id = ProviderId::new("gemini");
    list.servers.push(server(
        "own-1234beef",
        "Second under the same id",
        "http://10.0.0.2",
        vec![model("other", true, true)],
    ));
    list.servers[1]
        .models
        .push(model("qwen3-vl:8b", false, true));
    let merged = Catalog::bundled().with_servers(&list);
    let gemini = merged.provider(&ProviderId::new("gemini"));
    assert!(gemini.is_some_and(|p| p.own.is_none()));
    let named: Vec<&str> = merged
        .providers
        .iter()
        .filter(|p| p.own.is_some())
        .map(|p| p.name.as_str())
        .collect();
    assert_eq!(named, ["University"]);
    let models: Vec<(&str, &[Task])> = merged
        .models
        .iter()
        .filter(|m| m.provider.as_str() == "own-1234beef")
        .map(|m| (m.id.as_str(), m.tasks.as_slice()))
        .collect();
    assert_eq!(
        models,
        [(
            "qwen3-vl:8b",
            [Task::TextExtraction, Task::Analysis].as_slice()
        )]
    );
}

/// The bounds Settings › Ollama and other servers checks as it is typed: requests at the same time,
/// and a picture's largest side with the one suggested. `cargo test` keeps
/// `src/lib/serverLimits.json` current, as core does `coreLists.json`; the interface imports it, so
/// the two cannot drift.
#[test]
fn export_limits_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    let limits = serde_json::json!({
        "most_at_once": MOST_AT_ONCE,
        "memory_gb": {
            "least": SERVER_MEMORY_GB.start(),
            "most": SERVER_MEMORY_GB.end(),
        },
        "image_sides": {
            "least": IMAGE_SIDES.start(),
            "most": IMAGE_SIDES.end(),
            "suggested": DEFAULT_IMAGE_SIDE,
        },
    });
    kalamu_core::test_support::write_interface_json("src/lib/serverLimits.json", &limits)
}

/// The server form's rules that are checked as they are typed, each case with this crate's own
/// answer: whether a saved key still goes to an address, whether a name is taken, what is wrong
/// with a model's two limits. `cargo test` keeps `src/lib/serverCases.json` current and
/// `servers.test.ts` runs `servers.ts` over it, so the form never says other than saving does.
#[test]
fn export_the_forms_rules_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    let with = |change: &dyn Fn(&mut OwnServer)| {
        let mut list = servers();
        list.servers.truncate(1);
        change(&mut list.servers[0]);
        list
    };
    let addresses: Vec<serde_json::Value> = [
        ("https://llm.uni.example/v1", "https://LLM.uni.example/v1/"),
        ("https://llm.uni.example/v1", " https://llm.uni.example/v1 "),
        (
            "https://llm.uni.example/v1",
            "HTTPS://llm.uni.example:443/v1",
        ),
        ("https://llm.uni.example/v1", "http://llm.uni.example/v1"),
        (
            "https://llm.uni.example/v1",
            "https://llm.uni.example:8443/v1",
        ),
        ("https://llm.uni.example/v1", "https://llm.uni.example/V1"),
        ("https://llm.uni.example/v1", "https://llm.uni.example"),
        ("https://llm.uni.example/v1", "https://elsewhere.example/v1"),
        ("https://llm.uni.example/v1", "llm.uni.example/v1"),
        ("https://llm.uni.example/v1", ""),
        ("http://localhost:11434", "http://localhost:11434/"),
        ("http://localhost:11434", "http://127.0.0.1:11434"),
        ("http://localhost:11434", "http://localhost"),
    ]
    .into_iter()
    .map(|(saved, typed)| {
        let list = with(&|s| {
            s.key = true;
            s.address = saved.to_string();
        });
        let same = list.saved_key_goes_to(&list.servers[0].id, typed);
        serde_json::json!({ "saved": saved, "typed": typed, "same": same })
    })
    .collect();
    let names: Vec<serde_json::Value> = [
        ("Ollama on this computer", "  ollama ON this computer "),
        ("Ollama on this computer", "Mac mini"),
        ("Université", "UNIVERSITÉ"),
        ("Université", "Universite"),
        ("Ollama", "Ollama 2"),
    ]
    .into_iter()
    .map(|(saved, typed)| {
        let mut list = with(&|s| s.name = saved.to_string());
        let mut other = list.servers[0].clone();
        other.id = ProviderId("own-0000000f".into());
        other.name = typed.to_string();
        list.servers.push(other);
        let taken = list
            .problems()
            .iter()
            .any(|p| matches!(p, ServerProblem::SameName { .. }));
        serde_json::json!({ "saved": saved, "typed": typed, "taken": taken })
    })
    .collect();
    let limits: Vec<serde_json::Value> = [
        (32_768, 8_192),
        (8_193, 8_192),
        (8_192, 8_192),
        (400, 8_192),
        (32_768, 0),
        (0, 0),
        (0, 1),
        (2, 1),
    ]
    .into_iter()
    .map(|(context, max_output)| {
        let list = with(&|s| {
            s.models.truncate(1);
            s.models[0].context = context;
            s.models[0].max_output = max_output;
        });
        // The first said is the one the form shows.
        let problem = list
            .problems()
            .first()
            .map(|p| p.code().trim_start_matches("server.").to_string());
        serde_json::json!({ "context": context, "max_output": max_output, "problem": problem })
    })
    .collect();
    kalamu_core::test_support::write_interface_json(
        "src/lib/serverCases.json",
        &serde_json::json!({ "addresses": addresses, "names": names, "limits": limits }),
    )
}
