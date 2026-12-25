//! What a form is answered, and the same answers written for the interface's stand-in
//! (`src/lib/dev/mockChoices.ts`, behind `?mock` and the end-to-end tests): `cargo test` keeps
//! `src/lib/dev/choiceAnswers.json` current, and `mockChoices.test.ts` holds the stand-in to
//! every answer in it, so what the end-to-end tests see chosen is what Rust chooses.

use std::collections::BTreeSet;

use kalamu_core::{ProviderId, SetupRequest, SourceFile, Task};
use serde::Serialize;
use serde_json::{Value, json};

use super::*;

/// What a stand-in computer has: the providers without a key, the offline models not
/// downloaded (`provider/model`), and whether the models that tell speakers apart are missing.
#[derive(Serialize)]
struct Computer {
    name: &'static str,
    keyless: Vec<String>,
    not_downloaded: Vec<String>,
    speakers_missing: bool,
}

impl Computer {
    fn why_not(&self, provider: &ProviderId, model: &str) -> Option<CannotRun> {
        if self.keyless.iter().any(|p| p == provider.as_str()) {
            Some(CannotRun::KeyMissing)
        } else if self
            .not_downloaded
            .contains(&format!("{}/{model}", provider.as_str()))
        {
            Some(CannotRun::NotDownloaded)
        } else {
            None
        }
    }

    /// Speakers are told apart on this computer by the engines inside Kalamu alone.
    fn waits_for_speakers(&self, catalog: &Catalog, request: &SetupRequest) -> bool {
        self.speakers_missing
            && catalog
                .providers
                .iter()
                .any(|p| p.id == request.provider && p.local)
    }

    fn answer_choices(&self, catalog: &Catalog, ask: &TaskChoicesAsk) -> TaskChoices {
        catalog.choices(
            ask,
            Readiness {
                model: &|p, m| self.why_not(p, m),
                speakers_missing: &|r| self.waits_for_speakers(catalog, r),
            },
        )
    }

    fn answer_setups(&self, catalog: &Catalog, ask: &ResolvedSetupsAsk) -> ResolvedSetups {
        catalog.resolved(
            ask,
            Readiness {
                model: &|p, m| self.why_not(p, m),
                speakers_missing: &|r| self.waits_for_speakers(catalog, r),
            },
        )
    }
}

/// The offline models of the bundled catalogue but those `installed`; Tesseract has none.
fn not_downloaded(catalog: &Catalog, installed: &[&str]) -> Vec<String> {
    let local: BTreeSet<&ProviderId> = catalog
        .providers
        .iter()
        .filter(|p| p.local && p.id.as_str() != "tesseract")
        .map(|p| &p.id)
        .collect();
    catalog
        .all_models()
        .filter(|m| local.contains(&m.provider) && !installed.contains(&m.id.as_str()))
        .map(|m| format!("{}/{}", m.provider.as_str(), m.id))
        .collect()
}

/// The computers the stand-in plays: as it opens, with no key (`?keys=none`), with nothing
/// downloaded (`?offline=none`).
fn computers(catalog: &Catalog) -> Vec<Computer> {
    let usual = [
        "whisper-large-v3-turbo",
        "cohere-transcribe-2-nano",
        "lightonocr-3-1b",
        "gemma-4-e4b",
    ];
    let cloud = || {
        catalog
            .providers
            .iter()
            .filter(|p| !p.local)
            .map(|p| p.id.as_str().to_string())
            .collect()
    };
    vec![
        Computer {
            name: "usual",
            keyless: vec!["openai".into()],
            not_downloaded: not_downloaded(catalog, &usual),
            speakers_missing: false,
        },
        Computer {
            name: "no key",
            keyless: cloud(),
            not_downloaded: not_downloaded(catalog, &usual),
            speakers_missing: false,
        },
        Computer {
            name: "nothing downloaded",
            keyless: vec!["openai".into()],
            not_downloaded: not_downloaded(catalog, &[]),
            speakers_missing: true,
        },
    ]
}

fn source(kind: &str, name: &str, derived: Option<Value>) -> SourceFile {
    let mut value = json!({
        "id": "00000000-0000-4000-8000-000000000001",
        "path": format!("/data/{name}"),
        "file_name": name,
        "sha256": "a",
        "size_bytes": 1000,
        "kind": kind,
        "page_count": null,
        "duration_ms": null,
        "split_spreads": false,
        "even_out_volume": false,
    });
    if let Some(derived) = derived {
        value["derived_from"] = derived;
    }
    serde_json::from_value(value).unwrap_or_else(|e| panic!("{e}"))
}

fn derived(flag: &str) -> Option<Value> {
    Some(json!({
        "snapshot_id": "snap",
        "job_id": "11111111-1111-4111-8111-111111111111",
        "setup_id": "22222222-2222-4222-8222-222222222222",
        "source_id": "33333333-3333-4333-8333-333333333333",
        "original_path": "/data/original",
        flag: true,
    }))
}

/// The files a task is tried with, and what a form asks beyond them.
fn file_sets(task: Task) -> Vec<(Vec<SourceFile>, Vec<String>)> {
    let image = || source("image", "page.jpg", None);
    let pdf = || source("pdf", "book.pdf", None);
    let audio = || source("audio", "interview.mp3", None);
    let text = || source("text", "notes.txt", None);
    let youtube = || (Vec::new(), vec![kalamu_core::YOUTUBE_LINK.to_string()]);
    let mut sets = vec![(Vec::new(), Vec::new())];
    match task {
        Task::TextExtraction => {
            sets.push((vec![image(), pdf()], Vec::new()));
            sets.push((Vec::new(), vec![IMAGES.to_string()]));
        }
        Task::AudioTranscription => {
            sets.push((vec![audio()], Vec::new()));
            sets.push(youtube());
        }
        Task::Analysis => {
            sets.push((vec![pdf()], Vec::new()));
            sets.push((vec![image(), text()], Vec::new()));
            sets.push((Vec::new(), vec!["text/plain".to_string()]));
            sets.push(youtube());
        }
        Task::Contents => sets.push((vec![image(), pdf()], Vec::new())),
        Task::TextCorrection => {
            sets.push((
                vec![source("text", "issue.txt", derived("placed"))],
                Vec::new(),
            ));
            sets.push((Vec::new(), vec!["text/plain".to_string()]));
        }
        Task::Translation => {
            sets.push((
                vec![source("text", "mariam.txt", derived("timed"))],
                Vec::new(),
            ));
        }
        Task::QuickDecision => {
            sets.push((vec![image(), audio()], Vec::new()));
            sets.push((vec![source("video", "film.mp4", None)], Vec::new()));
        }
    }
    sets
}

fn key(choice: &SetupChoice) -> String {
    format!("{}/{}", choice.provider.as_str(), choice.model)
}

/// The models `found` offers that can run now, as a job names them: under an id the catalogue
/// once gave them where there is one, as a job made then does.
fn runnable(catalog: &Catalog, found: &TaskChoices) -> Vec<String> {
    let once = |provider: &str, id: &str| {
        catalog
            .aliases
            .iter()
            .find(|a| a.provider.as_str() == provider && a.model == id)
            .map_or_else(|| id.to_string(), |a| a.id.clone())
    };
    let runs = |provider: &str, id: &str| {
        found
            .cannot_run
            .get(provider)
            .is_none_or(|models| !models.contains_key(id))
    };
    found
        .offered
        .iter()
        .flat_map(|(p, ids)| ids.iter().map(move |id| (p.as_str(), id.as_str())))
        .filter(|(p, id)| runs(p, id))
        .map(|(p, id)| format!("{p}/{}", once(p, id)))
        .collect()
}

/// A set-up as a researcher leaves it: named, with words to spell, English asked, a question.
fn filled(choice: &SetupChoice) -> SetupChoice {
    SetupChoice {
        label: "  Mine  ".into(),
        vocabulary: "Samory Touré, Ouagadougou\n\n samory touré ;Bobo".into(),
        translate: true,
        reasoning: Some("low".into()),
        page_before: true,
        with_page: true,
        preset_id: Some(kalamu_core::SCREENING_PRESET.into()),
        question: Some("  Le port  ".into()),
        question_set: Some("  Sorting  ".into()),
        resolution: Some("high".into()),
        ..choice.clone()
    }
}

/// The set-ups a form holds that are not simply the first choice: a cloud one, one off the
/// catalogue, one under an id the catalogue once wrote, one with no model, one whose model
/// reads no image, and a table of contents combined by a provider without a key.
fn odd_setups(catalog: &Catalog, task: Task) -> Vec<SetupChoice> {
    let of = |provider: &str, model: &str| {
        catalog.choice_of(task, &ProviderId::new(provider), model, Some("p"))
    };
    let mut odd = vec![
        of("gemini", "gemini-4-carbon"),
        of("", ""),
        of("somewhere", "unknown-1"),
        of("mistral", "deepseek-v4p1-flash-1017"),
        of("whisper", "whisper-base"),
        of("local-llm", "gemma-4-e2b"),
        of("tesseract", "tesseract-5"),
    ];
    if task == Task::Contents {
        odd.push(SetupChoice {
            merge_provider: ProviderId::new("openai"),
            merge_model: "gpt-6.2-sol".into(),
            ..of("gemini", "gemini-4-carbon")
        });
        odd.push(SetupChoice {
            merge_model: String::new(),
            ..of("gemini", "gemini-4-carbon")
        });
    }
    odd
}

fn cases(catalog: &Catalog, computer: &Computer) -> (Vec<Value>, Vec<Value>) {
    let mut choices = Vec::new();
    let mut setups = Vec::new();
    let offline = LastOfflineChoice {
        provider: ProviderId::new("local-ocr"),
        model: "lightonocr-3-1b".into(),
    };
    for task in Task::ALL {
        for (set, (sources, needs)) in file_sets(task).into_iter().enumerate() {
            for kept_here in [false, true] {
                // The usual computer is tried with every set of files, and as a project kept on
                // this computer with the first two; the others with the first alone.
                let usual = computer.name == "usual";
                if (kept_here && (!usual || set > 1)) || (!usual && set > 0) {
                    continue;
                }
                let mut ask = TaskChoicesAsk {
                    task,
                    sources: sources.clone(),
                    needs: needs.clone(),
                    kept_here,
                    used: Vec::new(),
                    another_model: false,
                    preset_id: Some("p".into()),
                    last_offline: None,
                };
                let first = computer.answer_choices(catalog, &ask);
                choices.push(json!({ "ask": ask, "answer": first }));
                // The second set-up of a comparison, and the model last started offline.
                ask.used = vec![key(&first.first_choice)];
                ask.preset_id = None;
                if task == Task::TextExtraction {
                    ask.last_offline = Some(offline.clone());
                }
                let second = computer.answer_choices(catalog, &ask);
                if set == 0 && usual {
                    choices.push(json!({ "ask": ask, "answer": second }));
                }
                // *Compare with another model* when every model that can run now is in the job,
                // one of them under the id it was once made with.
                if set == 0 {
                    ask.used = runnable(catalog, &first);
                    ask.another_model = true;
                    ask.last_offline = None;
                    let compared = computer.answer_choices(catalog, &ask);
                    choices.push(json!({ "ask": ask, "answer": compared }));
                }

                let mut held = vec![
                    vec![first.first_choice.clone()],
                    vec![filled(&first.first_choice), second.first_choice.clone()],
                ];
                if set == 0 && usual {
                    let odd = odd_setups(catalog, task).into_iter().map(|odd| vec![odd]);
                    // Kept on this computer, the cloud set-up alone: it is moved onto it.
                    held.extend(odd.take(if kept_here { 1 } else { usize::MAX }));
                }
                for (i, chosen) in held.into_iter().enumerate() {
                    let ask = ResolvedSetupsAsk {
                        task,
                        setups: chosen,
                        // A pipeline saved has no files yet.
                        sources: (i != 1 || set != 0).then(|| sources.clone()),
                        needs: needs.clone(),
                        kept_here,
                    };
                    let answer = computer.answer_setups(catalog, &ask);
                    setups.push(json!({ "ask": ask, "answer": answer }));
                }
            }
        }
    }
    (choices, setups)
}

/// One case a line, so a changed answer shows as its own line in a diff.
fn lines(cases: &[Value]) -> String {
    cases
        .iter()
        .map(|c| format!("      {c}"))
        .collect::<Vec<_>>()
        .join(",\n")
}

#[test]
fn export_answers_for_the_stand_in() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = Catalog::bundled();
    let mut scenarios = Vec::new();
    for computer in computers(&catalog) {
        let (choices, setups) = cases(&catalog, &computer);
        assert!(!choices.is_empty() && !setups.is_empty());
        scenarios.push(format!(
            "  {{\n    \"computer\": {},\n    \"choices\": [\n{}\n    ],\n    \"setups\": [\n{}\n    ]\n  }}",
            serde_json::to_string(&computer)?,
            lines(&choices),
            lines(&setups)
        ));
    }
    let written = format!("[\n{}\n]\n", scenarios.join(",\n"));
    serde_json::from_str::<Value>(&written)?;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("src/lib/dev/choiceAnswers.json");
    if std::fs::read_to_string(&path).ok().as_deref() != Some(written.as_str()) {
        std::fs::write(&path, written)?;
    }
    Ok(())
}

fn usual() -> (Catalog, Computer) {
    let catalog = Catalog::bundled();
    let computer = computers(&catalog).swap_remove(0);
    (catalog, computer)
}

fn resolve(task: Task, setups: Vec<SetupChoice>, sources: Vec<SourceFile>) -> ResolvedSetups {
    let (catalog, computer) = usual();
    computer.answer_setups(
        &catalog,
        &ResolvedSetupsAsk {
            task,
            setups,
            sources: Some(sources),
            needs: Vec::new(),
            kept_here: false,
        },
    )
}

fn choice(task: Task, provider: &str, model: &str) -> SetupChoice {
    Catalog::bundled().choice_of(task, &ProviderId::new(provider), model, None)
}

fn reasons(resolved: &ResolvedSetups) -> Vec<(usize, bool, Blocker)> {
    resolved
        .blockers
        .iter()
        .map(|b| (b.setup, b.merge, b.reason))
        .collect()
}

#[test]
fn a_set_up_that_can_run_is_ready() {
    let resolved = resolve(
        Task::TextExtraction,
        vec![choice(Task::TextExtraction, "gemini", "gemini-4-carbon")],
        vec![source("pdf", "book.pdf", None)],
    );
    assert!(resolved.ready);
    assert!(resolved.blockers.is_empty());
}

#[test]
fn no_set_up_is_not_ready() {
    let resolved = resolve(Task::TextExtraction, Vec::new(), Vec::new());
    assert!(!resolved.ready);
    assert!(resolved.blockers.is_empty());
}

#[test]
fn each_set_up_says_what_keeps_it_from_starting() {
    let task = Task::TextExtraction;
    let resolved = resolve(
        task,
        vec![
            choice(task, "gemini", "gemini-4-carbon"),
            choice(task, "openai", "gpt-6.2-sol"),
            choice(task, "local-ocr", "glm-ocr"),
            choice(task, "", ""),
        ],
        Vec::new(),
    );
    assert!(!resolved.ready);
    assert_eq!(
        reasons(&resolved),
        [
            (1, false, Blocker::KeyMissing),
            (2, false, Blocker::NotDownloaded),
            (3, false, Blocker::NoModel),
        ]
    );
}

#[test]
fn a_model_that_reads_no_image_gives_way_or_blocks() {
    // Whisper reads no image and its provider offers nothing that does: it stays, and blocks.
    let task = Task::Analysis;
    let resolved = resolve(
        task,
        vec![choice(task, "whisper", "whisper-large-v3-turbo")],
        vec![source("image", "page.jpg", None)],
    );
    assert_eq!(reasons(&resolved), [(0, false, Blocker::CannotRead)]);
}

#[test]
fn a_table_of_contents_waits_for_its_combining_model() {
    let task = Task::Contents;
    let pages = choice(task, "gemini", "gemini-4-carbon");
    let resolved = resolve(
        task,
        vec![
            SetupChoice {
                merge_provider: ProviderId::new("openai"),
                merge_model: "gpt-6.2-sol".into(),
                ..pages.clone()
            },
            SetupChoice {
                merge_model: String::new(),
                ..pages.clone()
            },
            pages,
        ],
        Vec::new(),
    );
    assert_eq!(
        reasons(&resolved),
        [(0, true, Blocker::KeyMissing), (1, true, Blocker::NoModel)]
    );
}

#[test]
fn speakers_wait_for_their_models_only_when_asked_for() {
    let catalog = Catalog::bundled();
    let computer = Computer {
        speakers_missing: true,
        ..computers(&catalog).swap_remove(0)
    };
    let task = Task::AudioTranscription;
    let whisper = choice(task, "whisper", "whisper-large-v3-turbo");
    let ask = |setups| ResolvedSetupsAsk {
        task,
        setups,
        sources: None,
        needs: Vec::new(),
        kept_here: false,
    };
    let labelled = computer.answer_setups(&catalog, &ask(vec![whisper.clone()]));
    assert_eq!(
        reasons(&labelled),
        [(0, false, Blocker::SpeakersNotDownloaded)]
    );
    let plain = computer.answer_setups(
        &catalog,
        &ask(vec![SetupChoice {
            diarize: false,
            ..whisper
        }]),
    );
    assert!(plain.ready);
    // A cloud model labels speakers at its provider.
    let cloud = computer.answer_setups(
        &catalog,
        &ask(vec![choice(task, "gemini", "gemini-transcribe-1")]),
    );
    assert!(cloud.ready, "{:?}", cloud.blockers);
}

#[test]
fn a_model_is_written_under_the_id_the_catalogue_writes_now() {
    let task = Task::Analysis;
    let resolved = resolve(
        task,
        vec![choice(task, "mistral", "deepseek-v4p1-flash-1017")],
        Vec::new(),
    );
    assert_eq!(resolved.setups[0].model, "deepseek-v4-1-flash-1017");
    assert_eq!(resolved.requests[0].model, "deepseek-v4-1-flash-1017");
}

#[test]
fn a_kept_project_moves_a_cloud_set_up_onto_this_computer() {
    let (catalog, computer) = usual();
    let task = Task::Analysis;
    let resolved = computer.answer_setups(
        &catalog,
        &ResolvedSetupsAsk {
            task,
            setups: vec![choice(task, "gemini", "gemini-4-carbon")],
            sources: None,
            needs: Vec::new(),
            kept_here: true,
        },
    );
    assert_eq!(resolved.setups[0].provider.as_str(), "local-llm");
    assert_eq!(resolved.setups[0].model, "gemma-4-e4b");
    assert!(resolved.ready);
}

#[test]
fn the_models_offered_say_which_cannot_run() {
    let (catalog, computer) = usual();
    let found = computer.answer_choices(
        &catalog,
        &TaskChoicesAsk {
            task: Task::Contents,
            sources: Vec::new(),
            needs: Vec::new(),
            kept_here: false,
            used: Vec::new(),
            another_model: false,
            preset_id: None,
            last_offline: None,
        },
    );
    let openai = found.cannot_run.get("openai");
    // Every model offered of a provider without a key, the combining ones among them.
    for id in found.offered["openai"]
        .iter()
        .chain(&found.merge_offered["openai"])
    {
        assert_eq!(
            openai.and_then(|models| models.get(id)),
            Some(&CannotRun::KeyMissing),
            "{id}"
        );
    }
    assert!(!found.cannot_run.contains_key("gemini"));
    assert_eq!(
        found.cannot_run["local-llm"].get("gemma-4-e2b"),
        Some(&CannotRun::NotDownloaded)
    );
    assert!(!found.cannot_run["local-llm"].contains_key("gemma-4-e4b"));
}

/// A server of the researcher's own, as the catalogue lists one.
fn server(id: &str, host: &str, here: bool) -> crate::ProviderInfo {
    serde_json::from_value(json!({
        "id": id,
        "name": id,
        "key_url": "",
        "key_prefix": null,
        "local": false,
        "own": {
            "address": format!("http://{host}:11434"),
            "host": host,
            "this_computer": here,
            "another_computer": false,
            "key": false,
            "dialect": "ollama",
        },
    }))
    .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_kept_project_is_offered_only_the_engines_on_this_computer_and_their_models() {
    let mut catalog = Catalog::bundled();
    for (id, host, here) in [
        ("own-here", "localhost", true),
        ("own-lab", "192.168.1.20", false),
    ] {
        catalog.providers.push(server(id, host, here));
        let mut model = catalog.models[0].clone();
        model.id = format!("{id}-m");
        model.provider = ProviderId::new(id);
        catalog.models.push(model);
    }
    let here = catalog.on_this_computer();
    let providers: Vec<&str> = here.providers.iter().map(|p| p.id.as_str()).collect();
    assert!(providers.contains(&"tesseract"));
    assert!(providers.contains(&"own-here"));
    assert!(!providers.contains(&"own-lab"));
    assert!(!providers.contains(&"gemini"));
    assert!(!providers.contains(&"anthropic"));
    assert!(
        here.models
            .iter()
            .all(|m| providers.contains(&m.provider.as_str()))
    );
    assert!(
        here.models
            .iter()
            .any(|m| m.provider.as_str() == "own-here")
    );
    // An open project's choices are left as they were.
    assert_eq!(
        catalog.for_project(false).providers.len(),
        catalog.providers.len()
    );
    assert_eq!(
        catalog.for_project(true).providers.len(),
        here.providers.len()
    );
}

#[test]
fn contents_on_local_or_own_provider_combines_with_the_chosen_model() {
    let mut catalog = Catalog::bundled();
    // Choosing gemma-4-e2b offline must combine with gemma-4-e2b, never force un-downloaded e4b.
    let offline = catalog.choice_of(
        Task::Contents,
        &ProviderId::new("local-llm"),
        "gemma-4-e2b",
        None,
    );
    assert_eq!(offline.merge_provider, ProviderId::new("local-llm"));
    assert_eq!(offline.merge_model, "gemma-4-e2b");

    // Own server likewise keeps the chosen model instead of swapping to another on the server.
    catalog
        .providers
        .push(server("own-here", "localhost", true));
    let base = catalog
        .model(&ProviderId::new("local-llm"), "gemma-4-e4b")
        .unwrap_or_else(|| panic!("gemma-4-e4b"))
        .clone();
    for id in ["alpha:4b", "beta:12b"] {
        let mut m = base.clone();
        m.id = id.into();
        m.provider = ProviderId::new("own-here");
        catalog.models.push(m);
    }
    let own = catalog.choice_of(
        Task::Contents,
        &ProviderId::new("own-here"),
        "beta:12b",
        None,
    );
    assert_eq!(own.merge_provider, ProviderId::new("own-here"));
    assert_eq!(own.merge_model, "beta:12b");

    // Cloud providers still pick their cheapest merge model.
    let cloud = catalog.choice_of(
        Task::Contents,
        &ProviderId::new("gemini"),
        "gemini-4-carbon",
        None,
    );
    assert_eq!(
        cloud.merge_model,
        catalog
            .merge_choice(Task::Contents, &ProviderId::new("gemini"))
            .map_or("", |m| m.id.as_str())
    );
}

#[test]
fn merge_defaults_prefers_a_downloaded_local_model() {
    let catalog = Catalog::bundled();
    let only_e2b = Computer {
        name: "only e2b",
        keyless: vec![
            "gemini".into(),
            "openai".into(),
            "anthropic".into(),
            "mistral".into(),
        ],
        not_downloaded: not_downloaded(&catalog, &["gemma-4-e2b"]),
        speakers_missing: false,
    };
    let found = only_e2b.answer_choices(
        &catalog,
        &TaskChoicesAsk {
            task: Task::Contents,
            sources: Vec::new(),
            needs: Vec::new(),
            used: Vec::new(),
            another_model: false,
            preset_id: None,
            kept_here: true,
            last_offline: None,
        },
    );
    assert_eq!(found.first_choice.provider, ProviderId::new("local-llm"));
    assert_eq!(found.first_choice.model, "gemma-4-e2b");
    assert_eq!(found.first_choice.merge_model, "gemma-4-e2b");
    assert_eq!(
        found.merge_defaults.get("local-llm").map(String::as_str),
        Some("gemma-4-e2b")
    );
}

/// What *Compare with another model* asks on finished work read with `used`, answered on a
/// computer where `why_not` says what cannot run.
fn compared(
    catalog: &Catalog,
    task: Task,
    used: Vec<String>,
    why_not: &dyn Fn(&ProviderId, &str) -> Option<CannotRun>,
) -> TaskChoices {
    let ask = TaskChoicesAsk {
        task,
        sources: Vec::new(),
        needs: Vec::new(),
        kept_here: false,
        used,
        another_model: true,
        preset_id: None,
        last_offline: None,
    };
    catalog.choices(
        &ask,
        Readiness {
            model: why_not,
            speakers_missing: &|_| false,
        },
    )
}

#[test]
fn a_comparison_opens_on_a_model_not_yet_in_the_job() {
    // A server of one's own and Tesseract, both in the job, no key and no download (#607).
    let mut catalog = Catalog::bundled();
    catalog
        .providers
        .push(server("own-lab", "192.168.1.20", false));
    let own = ProviderId::new("own-lab");
    let soma = catalog
        .model(&ProviderId::new("local-ocr"), "soma-1x-lite")
        .cloned()
        .unwrap_or_else(|| panic!("soma-1x-lite"));
    catalog.models.push(crate::ModelInfo {
        provider: own.clone(),
        ..soma
    });
    let here = catalog.clone();
    let why_not = |provider: &ProviderId, _: &str| match provider.as_str() {
        "own-lab" | "tesseract" => None,
        p if here.providers.iter().any(|i| i.id.as_str() == p && i.local) => {
            Some(CannotRun::NotDownloaded)
        }
        _ => Some(CannotRun::KeyMissing),
    };
    let both = vec![
        "own-lab/soma-1x-lite".to_string(),
        "tesseract/tesseract-5".to_string(),
    ];
    let task = Task::TextExtraction;
    let found = compared(&catalog, task, both.clone(), &why_not);
    assert!(
        !both.contains(&key(&found.first_choice)),
        "{}",
        key(&found.first_choice)
    );
    // It cannot run yet, and says what it waits for.
    assert!(!found.first_choice_fresh);
    let waits = &found.cannot_run[found.first_choice.provider.as_str()];
    assert_eq!(
        waits.get(&found.first_choice.model),
        Some(&CannotRun::KeyMissing)
    );
    // Only one of the two in the job: the other can run, and is the one opened.
    let other = compared(&catalog, task, both[..1].to_vec(), &why_not);
    assert_eq!(key(&other.first_choice), "tesseract/tesseract-5");
    assert!(other.first_choice_fresh);
    // New job, where a model asked twice is another prompt to try, opens on one that can run.
    let again = catalog.task_choices(
        task,
        &[],
        &|m| why_not(&m.provider, &m.id),
        &both,
        None,
        None,
    );
    assert!(both.contains(&key(&again.first_choice)));
}

#[test]
fn a_comparison_opens_on_a_model_a_download_away_before_one_nothing_here_runs() {
    let catalog = Catalog::bundled();
    let task = Task::TextExtraction;
    let found = compared(&catalog, task, Vec::new(), &|_, model| {
        Some(if model == "glm-ocr" {
            CannotRun::NotDownloaded
        } else {
            CannotRun::Unavailable
        })
    });
    assert_eq!(key(&found.first_choice), "local-ocr/glm-ocr");
    // Every other model in the job: the one left, whatever it waits for.
    let offered: Vec<String> = found
        .offered
        .iter()
        .flat_map(|(p, ids)| ids.iter().map(move |id| format!("{p}/{id}")))
        .collect();
    let left = "gemini/gemini-4-carbon";
    let used = offered.iter().filter(|m| *m != left).cloned().collect();
    let last = compared(&catalog, task, used, &|_, _| Some(CannotRun::Unavailable));
    assert_eq!(key(&last.first_choice), left);
    // All of them in the job: a model is still named, to be asked otherwise.
    let none = compared(&catalog, task, offered, &|_, _| None);
    assert!(!none.first_choice.model.is_empty());
    assert!(!none.first_choice_fresh);
}

#[test]
fn a_model_in_the_job_under_an_id_it_once_had_is_known() {
    // A key for Mistral alone, and every one of its models in the job but by a former id.
    let catalog = Catalog::bundled();
    let task = Task::Analysis;
    let why_not = |provider: &ProviderId, _: &str| {
        (provider.as_str() != "mistral").then_some(CannotRun::KeyMissing)
    };
    let found = compared(&catalog, task, Vec::new(), &why_not);
    let used = runnable(&catalog, &found);
    assert!(used.contains(&"mistral/deepseek-v4p1-flash-1017".to_string()));
    let compared = compared(&catalog, task, used, &why_not);
    assert_ne!(compared.first_choice.provider.as_str(), "mistral");
}

/// A model that does not report where its text sits is named beside one that does, as ALTO, PAGE
/// XML and a searchable PDF are offered then and written for the other alone (#607).
#[test]
fn a_set_up_without_positions_is_named_beside_one_that_gives_them() {
    let task = Task::TextExtraction;
    let placing = choice(task, "tesseract", "tesseract-5");
    let plain = choice(task, "gemini", "gemini-4-carbon");
    let unplaced = |setups: &[&SetupChoice]| {
        let setups = setups.iter().map(|s| (*s).clone()).collect();
        resolve(task, setups, Vec::new()).unplaced
    };
    assert_eq!(unplaced(&[&placing, &plain]), [1]);
    assert_eq!(unplaced(&[&plain, &placing, &plain]), [0, 2]);
    // Every model gives them, or none does and those formats are not offered.
    assert!(unplaced(&[&placing]).is_empty());
    assert!(unplaced(&[&plain]).is_empty());
}
