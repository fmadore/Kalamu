//! A server's decision models: offered for quick decisions from their trial alone, beside the
//! downloaded list's, with the questions a request takes and no price or resolutions invented.

use super::*;
use crate::Catalog;

fn decider(id: &str, pictures: bool) -> OwnModel {
    OwnModel {
        id: id.into(),
        reads_pages: false,
        fills_forms: false,
        transcribes_audio: false,
        context: 8_192,
        max_output: 0,
        input_per_mtok: None,
        output_per_mtok: None,
        tried_at: Some("2026-12-17".into()),
        digest: Some("sha256:d1".into()),
        think: None,
        think_values: None,
        image_max_side: DEFAULT_IMAGE_SIDE,
        embeds: None,
        decides: true,
        decides_pictures: pictures,
    }
}

fn list(models: Vec<OwnModel>) -> OwnServers {
    OwnServers {
        servers: vec![OwnServer {
            id: ProviderId::new("own-0000d1d1"),
            name: "Lab PC".into(),
            address: "http://localhost:8080/v1".into(),
            dialect: Dialect::OpenAi,
            key: false,
            at_once: 1,
            models,
            another_computer: false,
            memory_gb: None,
        }],
    }
}

#[test]
fn a_decision_model_is_offered_for_quick_decisions_alone_with_its_limits() {
    let servers = list(vec![decider("texts-only", false), decider("d1-2b", true)]);
    assert!(servers.problems().is_empty(), "{:?}", servers.problems());
    let merged = Catalog::bundled().with_servers(&servers);
    let provider = ProviderId::new("own-0000d1d1");

    let texts = merged
        .model(&provider, "texts-only")
        .unwrap_or_else(|| panic!("listed"));
    assert_eq!(texts.tasks, [Task::QuickDecision]);
    assert_eq!(texts.inputs, ["text/plain"]);
    assert_eq!(texts.limits.max_questions, Some(DECISION_QUESTIONS));
    assert!(texts.resolutions.is_empty(), "no levels of detail invented");
    assert!(!texts.accepts_prompt);
    assert_eq!(texts.image_max_side, None);
    assert_eq!(texts.pricing.input_per_mtok, None);

    let pictures = merged
        .model(&provider, "d1-2b")
        .unwrap_or_else(|| panic!("listed"));
    assert_eq!(pictures.inputs, ["text/plain", "image/png", "image/jpeg"]);
    assert_eq!(pictures.image_max_side, Some(DEFAULT_IMAGE_SIDE));
    for task in Task::ALL {
        assert_eq!(pictures.does(task), task == Task::QuickDecision, "{task:?}");
    }

    // Beside Google's, for New job and the command line alike.
    let offered: Vec<&str> = merged
        .models_for(Task::QuickDecision)
        .into_iter()
        .map(|m| m.id.as_str())
        .collect();
    assert!(offered.contains(&"gemini-decision-2"), "{offered:?}");
    assert!(offered.contains(&"texts-only") && offered.contains(&"d1-2b"));
}

#[test]
fn a_model_that_also_reads_pages_keeps_its_answers_and_adds_quick_decisions() {
    let both = OwnModel {
        reads_pages: true,
        max_output: 4_096,
        ..decider("gemma-d", true)
    };
    let merged = Catalog::bundled().with_servers(&list(vec![both]));
    let m = merged
        .model(&ProviderId::new("own-0000d1d1"), "gemma-d")
        .unwrap_or_else(|| panic!("listed"));
    assert_eq!(m.tasks, [Task::TextExtraction, Task::QuickDecision]);
    assert_eq!(m.limits.max_output_tokens, Some(4_096));
    assert_eq!(m.limits.max_questions, Some(DECISION_QUESTIONS));
}

#[test]
fn a_model_that_did_not_earn_quick_decisions_is_not_offered_them() {
    let untried = OwnModel {
        decides: false,
        decides_pictures: true,
        ..decider("not-yet", true)
    };
    let merged = Catalog::bundled().with_servers(&list(vec![untried]));
    assert!(
        merged
            .model(&ProviderId::new("own-0000d1d1"), "not-yet")
            .is_none()
    );
}
