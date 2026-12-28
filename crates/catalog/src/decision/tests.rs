use kalamu_core::{ProviderId, Task, Usage};
use serde_json::{Value, json};

use crate::{BUNDLED, Catalog, CatalogError, OwnServers};

fn parse(text: &str) -> Result<Value, CatalogError> {
    serde_json::from_str(text).map_err(|e| CatalogError::Invalid(e.to_string()))
}

/// A decision model as a downloaded list would write it.
fn entry(id: &str) -> Value {
    json!({
        "provider": "gemini",
        "id": id,
        "name": "Test Decision",
        "inputs": ["image/png", "image/jpeg", "application/pdf", "text/plain"],
        "status": "stable",
        "tier": "light",
        "input_price": 0.1,
        "max_questions": 1000,
        "limits": { "max_request_mb": 100 },
        "a_field_not_yet_known": true
    })
}

/// The bundled list with decision models added, one revision later: what a list downloaded
/// once the first decision model is served brings.
fn with_decisions(entries: Vec<Value>) -> Result<Value, CatalogError> {
    let mut list = parse(BUNDLED)?;
    let revision = list["revision"].as_u64().unwrap_or_default();
    list["revision"] = (revision + 1).into();
    list["decision_models"] = Value::Array(entries);
    Ok(list)
}

fn read(list: &Value) -> Result<Catalog, CatalogError> {
    Catalog::from_json(&list.to_string())
}

fn gemini() -> ProviderId {
    ProviderId::new("gemini")
}

#[test]
fn the_bundled_list_brings_gemini_decision_2_and_no_job_model_decides() -> Result<(), CatalogError>
{
    let bundled = Catalog::bundled();
    let ids: Vec<&str> = bundled
        .decision_models()
        .iter()
        .map(|m| m.0.id.as_str())
        .collect();
    assert_eq!(
        ids,
        [
            "gemini-decision-2",
            "d1-2b",
            "d1-omni-2b",
            "nemotron-3.5-decision-8b"
        ]
    );
    // d1-2B, run on this computer by llama.cpp's server: nothing billed, texts and pictures only
    // (no PDF: its pages reach it as pictures), and no resolution to choose.
    let local = bundled.model(&ProviderId::new("local-llm"), "d1-2b");
    assert_eq!(local.and_then(|m| m.pricing.input_per_mtok), Some(0.0));
    assert!(local.is_some_and(|m| m.does(Task::QuickDecision)));
    assert!(local.is_some_and(|m| m.resolutions.is_empty()));
    // d1-Omni-2B adds audio (WAV, MP3, FLAC) at 5-minute pieces, still offline and free.
    let omni = bundled.model(&ProviderId::new("local-llm"), "d1-omni-2b");
    assert_eq!(omni.and_then(|m| m.pricing.input_per_mtok), Some(0.0));
    assert_eq!(omni.and_then(|m| m.limits.max_audio_minutes), Some(5));
    assert!(omni.is_some_and(|m| m.inputs.iter().any(|i| i == "audio/wav")));
    // Nemotron 3.5 Decision 8B is text-only, larger (16 GB+), offline and free (OpenMDW-1.1).
    let nemotron = bundled.model(&ProviderId::new("local-llm"), "nemotron-3.5-decision-8b");
    assert_eq!(nemotron.and_then(|m| m.pricing.input_per_mtok), Some(0.0));
    assert_eq!(
        nemotron.map(|m| m.inputs.as_slice()),
        Some(["text/plain".to_string()].as_slice())
    );
    assert_eq!(nemotron.and_then(|m| m.limits.max_questions), Some(64));
    assert_eq!(nemotron.and_then(|m| m.limits.max_input_tokens), Some(6000));
    let model = bundled.model(&gemini(), "gemini-decision-2");
    // As Google's documentation gives it: 262,144 tokens, 1,000 questions, $0.10 a million
    // input tokens and nothing for output, pictures and pages read at medium by default.
    assert_eq!(model.and_then(|m| m.limits.max_input_tokens), Some(262_144));
    assert_eq!(model.and_then(|m| m.limits.max_questions), Some(1000));
    assert_eq!(model.and_then(|m| m.pricing.input_per_mtok), Some(0.1));
    assert_eq!(model.and_then(|m| m.pricing.output_per_mtok), Some(0.0));
    assert_eq!(
        model.and_then(|m| m.resolution(None)).as_deref(),
        Some("medium")
    );
    assert_eq!(
        model.and_then(|m| m.resolution(Some("low"))).as_deref(),
        Some("low")
    );
    assert_eq!(
        model
            .and_then(|m| m.resolution(Some("ultra_high")))
            .as_deref(),
        Some("medium"),
        "a resolution it does not offer for pages falls back to its default"
    );
    assert_eq!(
        model.and_then(|m| m.page_tokens_at(Some("high"))),
        Some(1120)
    );
    assert_eq!(model.and_then(|m| m.page_tokens_at(None)), Some(560));
    assert_eq!(
        bundled
            .recommended(Task::QuickDecision, &[])
            .map(|m| m.id.as_str()),
        Some("gemini-decision-2")
    );
    // A list without decision models reads as listing none.
    let mut list = parse(BUNDLED)?;
    if let Some(top) = list.as_object_mut() {
        top.remove("decision_models");
    }
    let none = read(&list)?;
    assert!(none.decision_models().is_empty());
    assert!(none.models_for(Task::QuickDecision).is_empty());
    assert!(none.recommended(Task::QuickDecision, &[]).is_none());
    // No job model answers for a quick decision, nor lists a question limit.
    assert!(bundled.models.iter().all(|m| !m.does(Task::QuickDecision)));
    assert!(
        bundled
            .models
            .iter()
            .all(|m| m.limits.max_questions.is_none())
    );
    Ok(())
}

#[test]
fn a_downloaded_list_brings_decision_models_that_answer_for_quick_decision_alone()
-> Result<(), CatalogError> {
    let mut recommended = entry("test-decision-2");
    recommended["recommended"] = true.into();
    let list = with_decisions(vec![entry("test-decision-1"), recommended])?;
    let catalog = read(&list)?;
    assert_eq!(catalog.decision_models().len(), 2);
    // Newer than the bundled one, so it is the one used.
    let newest = Catalog::newest(Some(&list.to_string()));
    assert_eq!(newest.decision_models().len(), 2);

    let decided = catalog.models_for(Task::QuickDecision);
    let ids: Vec<&str> = decided.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids, ["test-decision-1", "test-decision-2"]);
    assert_eq!(
        catalog
            .recommended(Task::QuickDecision, &[])
            .map(|m| m.id.as_str()),
        Some("test-decision-2")
    );
    for task in Task::ALL.into_iter().filter(|t| *t != Task::QuickDecision) {
        assert!(
            catalog
                .models_for(task)
                .iter()
                .all(|m| !m.id.starts_with("test-decision")),
            "{task:?}"
        );
    }
    assert!(
        catalog
            .merge_models()
            .iter()
            .all(|m| !m.id.starts_with("test"))
    );

    // Found as a job model is, with its limit, its prices and nothing it does not do.
    let model = catalog.model(&gemini(), "test-decision-1");
    assert!(model.is_some_and(|m| m.tasks == [Task::QuickDecision] && !m.accepts_prompt));
    assert_eq!(model.and_then(|m| m.limits.max_questions), Some(1000));
    assert_eq!(model.and_then(|m| m.limits.max_request_mb), Some(100));
    assert_eq!(
        catalog
            .decision_models()
            .iter()
            .find(|m| m.0.id == "test-decision-1")
            .map(super::DecisionModel::max_questions),
        Some(1000)
    );
    assert_eq!(model.and_then(|m| m.reasoning.clone()), None);
    // Billed for what it reads alone: a million tokens at 0.10 dollars.
    let usage = Usage {
        input_tokens: 1_000_000,
        output_tokens: 0,
        ..Usage::default()
    };
    let cost = model.and_then(|m| catalog.actual_cost(m, &usage));
    assert!(cost.is_some_and(|c| (c - 0.1).abs() < 1e-9), "{cost:?}");

    // New job's choice, and a provider's: a decision model for a quick decision alone.
    let usable = |_: &crate::ModelInfo| true;
    assert_eq!(
        catalog
            .first_choice(Task::QuickDecision, &[], &usable, &[])
            .map(|m| m.id.as_str()),
        Some("test-decision-2")
    );
    assert!(
        catalog
            .first_choice(Task::Analysis, &[], &usable, &[])
            .is_some_and(|m| !m.id.starts_with("test"))
    );
    assert_eq!(
        catalog
            .provider_choice(Task::QuickDecision, &gemini(), &[], &usable)
            .map(|m| m.id.as_str()),
        Some("test-decision-1")
    );

    // Written back as read, and kept when the researcher's servers are merged in.
    let again =
        serde_json::to_string(&catalog).map_err(|e| CatalogError::Invalid(e.to_string()))?;
    assert_eq!(Catalog::from_json(&again)?, catalog);
    let written = parse(&again)?;
    assert_eq!(written["decision_models"][1]["recommended"], true);
    assert_eq!(written["decision_models"][0]["max_questions"], 1000);
    assert!(
        written["decision_models"][0]["limits"]
            .get("max_questions")
            .is_none()
    );
    assert!(
        written["models"]
            .as_array()
            .is_some_and(|m| m.iter().all(|m| m["tasks"]
                .as_array()
                .is_some_and(|t| !t.contains(&json!("quick_decision")))))
    );
    let merged = catalog.with_servers(&OwnServers::default());
    assert_eq!(merged.decision_models().len(), 2);
    Ok(())
}

#[test]
fn a_list_naming_quick_decision_among_its_job_models_is_refused() -> Result<(), CatalogError> {
    let mut list = parse(BUNDLED)?;
    if let Some(tasks) = list["models"][0]["tasks"].as_array_mut() {
        tasks.push(json!("quick_decision"));
    }
    let refused = read(&list);
    assert!(
        matches!(&refused, Err(CatalogError::Refused(p)) if p.contains("only decision_models")),
        "{refused:?}"
    );
    Ok(())
}

#[test]
fn a_decision_model_that_makes_no_sense_refuses_the_list() -> Result<(), CatalogError> {
    let refused = |edit: &dyn Fn(&mut Value)| -> Result<String, CatalogError> {
        let mut model = entry("test-decision-1");
        edit(&mut model);
        match read(&with_decisions(vec![model])?) {
            Err(CatalogError::Refused(problems)) => Ok(problems),
            other => Ok(format!("not refused: {other:?}")),
        }
    };
    assert!(refused(&|m| m["provider"] = "nobody".into())?.contains("unknown provider"));
    assert!(refused(&|m| m["max_questions"] = 0.into())?.contains("max_questions is 0"));
    assert!(refused(&|m| m["input_price"] = (-1.0).into())?.contains("input_price"));
    assert!(refused(&|m| m["inputs"] = json!([]))?.contains("reads no type"));
    assert!(refused(&|m| m["successor"] = "gemini-4-neon".into())?.contains("successor"));
    let resolutions = json!([
        { "name": "low", "page_tokens": 280 },
        { "name": "medium", "page_tokens": 560 }
    ]);
    assert!(
        refused(&|m| {
            m["resolutions"] = resolutions.clone();
            m["resolution"] = "high".into();
        })?
        .contains("not among its resolutions")
    );
    assert!(refused(&|m| m["resolutions"] = resolutions.clone())?.contains("without a default"));
    assert!(
        refused(&|m| {
            m["resolutions"] = json!([{ "name": "low", "page_tokens": 0 }]);
            m["resolution"] = "low".into();
        })?
        .contains("bills no tokens")
    );
    assert!(
        refused(&|m| {
            m["retired"] = true.into();
            m["recommended"] = true.into();
        })?
        .contains("recommended")
    );
    // A job model's id, or the same entry twice.
    let first = Catalog::bundled()
        .models
        .iter()
        .find(|m| m.provider.as_str() == "gemini")
        .map(|m| m.id.clone())
        .unwrap_or_default();
    assert!(refused(&|m| m["id"] = first.clone().into())?.contains("listed twice"));
    let twice = with_decisions(vec![entry("test-decision-1"), entry("test-decision-1")])?;
    assert!(read(&twice).is_err());
    // A successor among the decision models is fine, and an alias may name one.
    let mut old = entry("test-decision-1");
    old["successor"] = "test-decision-2".into();
    let mut list = with_decisions(vec![old, entry("test-decision-2")])?;
    let alias = json!({"provider": "gemini", "id": "test-decision", "model": "test-decision-2"});
    match list["aliases"].as_array_mut() {
        Some(aliases) => aliases.push(alias),
        None => list["aliases"] = json!([alias]),
    }
    let catalog = read(&list)?;
    let old = catalog.model(&gemini(), "test-decision-1");
    assert_eq!(
        old.and_then(|m| catalog.replacement(m))
            .map(|m| m.id.as_str()),
        Some("test-decision-2")
    );
    assert_eq!(
        catalog.canonical_id(&gemini(), "test-decision"),
        "test-decision-2"
    );
    let offered: Vec<&str> = catalog
        .offered_for(Task::QuickDecision, &[])
        .iter()
        .map(|m| m.id.as_str())
        .collect();
    assert_eq!(offered, ["test-decision-2"]);
    Ok(())
}

#[test]
fn a_decision_model_of_a_status_this_build_does_not_know_is_hidden() -> Result<(), CatalogError> {
    let mut unknown = entry("test-decision-1");
    unknown["status"] = "experimental".into();
    let catalog = read(&with_decisions(vec![unknown, entry("test-decision-2")])?)?;
    let ids: Vec<&str> = catalog
        .decision_models()
        .iter()
        .map(|m| m.0.id.as_str())
        .collect();
    assert_eq!(ids, ["test-decision-2"]);
    Ok(())
}

#[test]
fn the_interface_finds_the_decision_models_among_the_others() {
    let catalog = Catalog::bundled();
    let models = catalog.models.len();
    let decided = catalog.decision_models().len();
    assert!(decided > 0);
    let shown = catalog.for_interface();
    assert_eq!(shown.models.len(), models + decided);
    assert!(shown.decision_models().is_empty());
    let Some(model) = shown.models.iter().find(|m| m.id == "gemini-decision-2") else {
        panic!("no decision model among the models");
    };
    assert_eq!(model.tasks, [Task::QuickDecision]);
    assert_eq!(model.resolutions.len(), 3);
    assert_eq!(model.image_detail.as_deref(), Some("medium"));
    // Found by the lookups as before: nothing changes for the engine.
    assert!(
        shown
            .model(&ProviderId::new("gemini"), "gemini-decision-2")
            .is_some()
    );
}

/// The bundled decision models as the interface is handed them among the others
/// ([`Catalog::for_interface`]), written for its tests and sample data as ts-rs writes the
/// types: `cargo test` keeps `src/lib/dev/decisionModels.json` current.
#[test]
fn export_decision_models_for_the_interface() -> Result<(), Box<dyn std::error::Error>> {
    let shown = Catalog::bundled().for_interface();
    let decided: Vec<_> = shown
        .models
        .iter()
        .filter(|m| m.tasks.contains(&Task::QuickDecision))
        .collect();
    kalamu_core::test_support::write_interface_json("src/lib/dev/decisionModels.json", &decided)
}
