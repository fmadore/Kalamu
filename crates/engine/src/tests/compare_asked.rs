//! What the researcher chose in *Compare with another model*, made into the engine's request
//! once for both shells: the same choices make the request the app's dialog built before.

use kalamu_core::SetupOptions;

use super::*;
use crate::{CompareAsked, CompareDocuments, CompareRequest, ReviewedSource};

/// The earlier job, what was chosen, and what the app's dialog built from them in TypeScript
/// before the request was built here: `compareRequest` and `chosenSources` in
/// `src/lib/compareWith.ts`, run as they were, one case per branch.
#[derive(serde::Deserialize)]
struct Recorded {
    job: Earlier,
    reviewed: Vec<ReviewedSource>,
    cases: Vec<Case>,
}

#[derive(serde::Deserialize)]
struct Earlier {
    id: JobId,
    setups: Vec<EarlierSetup>,
}

#[derive(serde::Deserialize)]
struct EarlierSetup {
    prompt: EarlierPrompt,
    options: serde_json::Value,
}

#[derive(serde::Deserialize)]
struct EarlierPrompt {
    preset_id: Option<String>,
}

#[derive(serde::Deserialize)]
struct Case {
    about: String,
    choice: Choice,
    takes_prompt: bool,
    scope: String,
    reviewed_some: bool,
    fixed: Option<Vec<SourceId>>,
    name: String,
    request: serde_json::Value,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Choice {
    provider: String,
    model: String,
    preset_id: Option<String>,
    reasoning: Option<String>,
}

fn recorded() -> Recorded {
    serde_json::from_str(include_str!("fixtures/compare_requests.json"))
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The fixture's earlier job: a job of this engine given its id, prompts and options.
fn earlier_of(f: &super::Fixture, given: &Earlier) -> Job {
    let mut job = f.new_job(vec![f.pdf("a.pdf", 1)], &["fake-model", "pro"]);
    job.id = given.id;
    for (setup, from) in job.setups.iter_mut().zip(&given.setups) {
        setup.prompt.preset_id = from.prompt.preset_id.clone();
        setup.options =
            serde_json::from_value(from.options.clone()).unwrap_or_else(|e| panic!("{e}"));
        // What the dialog read is what Rust writes: the request's options compare word for word.
        assert_eq!(
            serde_json::to_value(&setup.options).unwrap_or_else(|e| panic!("{e}")),
            from.options
        );
    }
    job
}

#[test]
fn the_requests_are_the_ones_the_app_built_before() {
    let f = fixture();
    let given = recorded();
    let earlier = earlier_of(&f, &given.job);
    assert!(given.cases.len() >= 7);
    for case in given.cases {
        let asked = CompareAsked {
            job: earlier.id,
            provider: ProviderId::new(&case.choice.provider),
            model: case.choice.model.clone(),
            preset_id: case.choice.preset_id.clone(),
            reasoning: case.choice.reasoning.clone(),
            documents: match (case.fixed, case.scope.as_str()) {
                (Some(sources), _) => CompareDocuments::Chosen { sources },
                (None, "reviewed") => CompareDocuments::Reviewed,
                (None, _) => CompareDocuments::All,
            },
            name: case.name.clone(),
        };
        let reviewed: &[ReviewedSource] = if case.reviewed_some {
            &given.reviewed
        } else {
            &[]
        };
        let made = CompareRequest::of_choice(&earlier, asked, case.takes_prompt, reviewed);
        assert_eq!(
            serde_json::to_value(&made).unwrap_or_else(|e| panic!("{e}")),
            case.request,
            "{}",
            case.about
        );
    }
}

/// The engine reads what the choice leaves to it: the documents with a reference, and whether
/// the model takes a prompt.
#[tokio::test]
async fn the_engine_reads_the_reviewed_documents_and_whether_the_model_takes_a_prompt() {
    let f = fixture();
    let (letter, register) = (f.pdf("lettre.pdf", 2), f.pdf("registre.pdf", 2));
    let earlier = f.new_job(vec![letter.clone(), register.clone()], &["fake-model"]);
    assert_eq!(f.run(earlier.id).await, JobStatus::Completed);
    let asked = |provider: &str, model: &str, documents| CompareAsked {
        job: earlier.id,
        provider: ProviderId::new(provider),
        model: model.into(),
        preset_id: Some("text_extraction.newspaper".into()),
        reasoning: None,
        documents,
        name: "Deux modèles".into(),
    };
    let request = |a| {
        f.engine
            .compare_request(a)
            .unwrap_or_else(|e| panic!("{e}"))
    };

    // Nothing corrected yet: those reviewed are every one.
    let none = request(asked("fake", "pro", CompareDocuments::Reviewed));
    assert_eq!(none.sources, None);
    // A model the catalogue does not list takes the prompt chosen.
    assert_eq!(none.preset_id.as_deref(), Some("text_extraction.newspaper"));
    assert_eq!(none.options, None::<SetupOptions>);

    f.engine
        .save_correction(kalamu_core::Correction {
            job_id: earlier.id,
            setup_id: earlier.setups[0].id,
            source_id: register.id,
            index: 0,
            text: None,
            fields: None,
            reviewed: true,
            updated_at: kalamu_core::Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let some = request(asked("fake", "pro", CompareDocuments::Reviewed));
    assert_eq!(some.sources, Some(vec![register.id]));
    let all = request(asked("fake", "pro", CompareDocuments::All));
    assert_eq!(all.sources, None);

    // A model that reads pages without a prompt is sent none.
    let ocr = request(asked("mistral", "mistral-ocr-4-1", CompareDocuments::All));
    assert_eq!(ocr.preset_id, None);
}
