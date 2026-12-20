//! The jobs the app made before they were built here: `fixtures/starts.json` was written by
//! `screeningStart.svelte.ts`'s, `research.ts`'s `suggestedName`) on the catalogue in
//! `crates/catalog/fixtures/choice_catalog.json`, so each case is what the app sent.

use kalamu_catalog::Catalog;
use kalamu_core::{LanguageChoice, LanguageCode, ProviderId, StepInput};
use serde::Deserialize;

use super::*;
use crate::setup::NewJob;

#[derive(Deserialize)]
struct Fixture {
    export_options: ExportOptions,
    /// The sources of the cases, which name them by their place here.
    sources: Vec<serde_json::Value>,
    interviews: Vec<serde_json::Value>,
    screenings: Vec<serde_json::Value>,
    names: Vec<Name>,
}

#[derive(Deserialize)]
struct Case<A> {
    ask: A,
    usual: Vec<ExportFormat>,
    job: NewJob,
}

#[derive(Deserialize)]
struct Name {
    description: String,
    project: Option<String>,
    name: String,
}

fn fixture() -> (Catalog, Fixture) {
    let catalog = Catalog::from_json(include_str!(
        "../../../catalog/fixtures/choice_catalog.json"
    ));
    let fixture = serde_json::from_str(include_str!("../../fixtures/starts.json"));
    match (catalog, fixture) {
        (Ok(c), Ok(f)) => (c, f),
        (c, f) => panic!("fixtures unreadable: {:?} {:?}", c.err(), f.err()),
    }
}

/// A case with its sources put back into what was asked and the job made.
fn case<A: serde::de::DeserializeOwned>(f: &Fixture, value: &serde_json::Value) -> Case<A> {
    let mut value = value.clone();
    let sources = value["sources"]
        .as_u64()
        .and_then(|i| f.sources.get(i as usize))
        .cloned()
        .unwrap_or_default();
    value["ask"]["sources"] = sources.clone();
    value["job"]["sources"] = sources;
    match serde_json::from_value(value) {
        Ok(c) => c,
        Err(e) => panic!("{e}"),
    }
}

fn usual(f: &Fixture, formats: &[ExportFormat]) -> Usual {
    Usual {
        text_formats: formats.to_vec(),
        audio_formats: formats.to_vec(),
        export_options: f.export_options.clone(),
    }
}

#[test]
fn an_interview_is_the_job_the_app_made() {
    let (catalog, f) = fixture();
    assert!(f.interviews.len() > 50);
    for case in f.interviews.iter().map(|v| case::<InterviewAsk>(&f, v)) {
        let made = interview_job(&catalog, &case.ask, &usual(&f, &case.usual));
        assert_eq!(made, case.job, "{:?}", case.ask.setup);
    }
}

#[test]
fn a_screening_is_the_job_the_app_made() {
    let (catalog, f) = fixture();
    assert!(f.screenings.len() > 50);
    for case in f.screenings.iter().map(|v| case::<ScreeningAsk>(&f, v)) {
        let made = screening_job(&catalog, &case.ask, &usual(&f, &case.usual));
        assert_eq!(made, case.job, "{:?}", case.ask.question);
    }
}

#[test]
fn a_name_is_made_from_a_question_as_the_app_made_it() {
    let (_, f) = fixture();
    for case in &f.names {
        assert_eq!(
            suggested_name(&case.description, case.project.as_deref()),
            case.name
        );
    }
}

#[test]
fn the_question_and_the_themes_go_only_when_typed() {
    let catalog = Catalog::bundled();
    let setup = catalog.new_choice(
        Task::Analysis,
        Some(kalamu_core::INTERVIEW_PRESET),
        &[],
        &|_| true,
        &[],
    );
    let ask = InterviewAsk {
        sources: Vec::new(),
        setup: setup.clone(),
        prompt: "user-1".into(),
        question: "  Traders. ".into(),
        themes: " Savings groups\nFamily ".into(),
        counter_reading: true,
        languages: LanguageChoice::Auto,
        name: None,
    };
    let sent = interview_setup(&catalog, &ask);
    // A kept description's prompt in place of the ready-made one.
    assert_eq!(sent.preset_id.as_deref(), Some("user-1"));
    assert_eq!(sent.options.question.as_deref(), Some("Traders."));
    assert_eq!(
        sent.options.themes.as_deref(),
        Some("Savings groups\nFamily")
    );
    assert!(sent.options.counter_reading);
    let blank = InterviewAsk {
        question: "  ".into(),
        themes: " ".into(),
        counter_reading: false,
        ..ask
    };
    let sent = interview_setup(&catalog, &blank);
    assert!(sent.options.question.is_none() && sent.options.themes.is_none());
    let screening = |question: &str| {
        screening_setup(
            &catalog,
            &ScreeningAsk {
                sources: Vec::new(),
                setup: setup.clone(),
                question: question.into(),
                languages: LanguageChoice::Auto,
            },
        )
        .options
        .question
    };
    assert_eq!(
        screening("  Market women  ").as_deref(),
        Some("Market women")
    );
    assert!(screening("   ").is_none());
}

#[test]
fn an_interview_writes_its_formats_then_the_usual_ones() {
    use ExportFormat::*;
    let analysis = [Txt, Markdown, Docx, Json, Csv, Xlsx];
    assert_eq!(
        interview_formats(&analysis, &[]),
        [Markdown, Json, Xlsx, Csv]
    );
    assert_eq!(interview_formats(&[Txt, Json], &[]), [Json]);
    assert_eq!(interview_formats(&[Txt, Docx], &[]), [Txt]);
    assert!(interview_formats(&[], &[]).is_empty());
    assert_eq!(
        interview_formats(&analysis, &[Txt, Docx, Json]),
        [Markdown, Json, Xlsx, Csv, Txt, Docx]
    );
}

#[test]
fn example_workflows_check_first_step_and_wire_inputs() {
    let catalog = Catalog::bundled();
    let presets = kalamu_prompts::PromptLibrary::in_memory();
    let usual = Usual {
        text_formats: vec![ExportFormat::Txt],
        audio_formats: vec![ExportFormat::Txt],
        export_options: ExportOptions::default(),
    };
    let all = [
        WorkflowExample::Letters,
        WorkflowExample::Interviews,
        WorkflowExample::Library,
        WorkflowExample::Translated,
        WorkflowExample::OcrKeepLayout,
    ];
    for kind in all {
        let (name, step_labels) = kind.default_labels();
        let workflow = example_workflow(
            &catalog,
            &ExampleWorkflowAsk {
                kind,
                name: name.into(),
                steps: step_labels.iter().map(|s| (*s).into()).collect(),
                default_language: None,
            },
            &|_| true,
            &usual,
        );
        assert_eq!(workflow.name, name);
        assert_eq!(workflow.steps.len(), step_labels.len());
        for (i, step) in workflow.steps.iter().enumerate() {
            let expected_input = if i == 0 {
                StepInput::Sources
            } else {
                StepInput::Step {
                    step: (i - 1) as u32,
                }
            };
            assert_eq!(step.input, expected_input);
            assert_eq!(step.review, i == 0);
            assert!(!step.pipeline.setups[0].model.is_empty());
            if let Some(preset_id) = &step.pipeline.setups[0].preset_id {
                assert!(
                    presets.get(preset_id).is_ok(),
                    "unknown preset {preset_id} in {kind:?}"
                );
            }
        }
    }
}

#[test]
fn ocr_keep_layout_uses_tesseract_and_falls_back_when_only_text_model_runs() {
    let mut catalog = Catalog::bundled();
    let usual = Usual {
        text_formats: vec![ExportFormat::Txt],
        audio_formats: vec![ExportFormat::Txt],
        export_options: ExportOptions::default(),
    };
    let (name, step_labels) = WorkflowExample::OcrKeepLayout.default_labels();
    let ocr_keep = example_workflow(
        &catalog,
        &ExampleWorkflowAsk {
            kind: WorkflowExample::OcrKeepLayout,
            name: name.into(),
            steps: step_labels.iter().map(|s| (*s).into()).collect(),
            default_language: Some("fr".into()),
        },
        &|_| true,
        &usual,
    );
    assert_eq!(ocr_keep.steps.len(), 2);
    assert_eq!(
        ocr_keep.steps[0].pipeline.setups[0].provider.as_str(),
        "tesseract"
    );
    assert_eq!(
        ocr_keep.steps[0].pipeline.settings.languages,
        LanguageChoice::Explicit(vec![LanguageCode::new("fr")])
    );
    assert_eq!(ocr_keep.steps[1].pipeline.task, Task::TextCorrection);
    assert_eq!(
        ocr_keep.steps[1].pipeline.setups[0].preset_id.as_deref(),
        Some("text_correction.keep_layout")
    );
    assert!(ocr_keep.steps[1].pipeline.setups[0].options.with_page);
    for fmt in [
        ExportFormat::Alto,
        ExportFormat::PageXml,
        ExportFormat::SearchablePdf,
    ] {
        assert!(ocr_keep.steps[1].pipeline.formats.contains(&fmt));
    }

    // When only a text-only own-server model is usable for text_correction, Step 2 falls
    // back to it without forcing `with_page: true`.
    let mut own_provider = catalog.providers[0].clone();
    own_provider.id = ProviderId::new("own-local");
    own_provider.name = "Ollama".into();
    let Some(mut own_model) = catalog
        .models
        .iter()
        .find(|m| catalog.offers(Task::TextCorrection, m))
        .cloned()
    else {
        panic!("bundled catalog has an offered text_correction model");
    };
    own_model.provider = ProviderId::new("own-local");
    own_model.id = "qwen3:4b".into();
    own_model.name = "qwen3:4b".into();
    own_model.tasks = vec![Task::Analysis];
    own_model.inputs = vec!["text/plain".into()];
    own_model.retired = false;
    own_model.recommended_for.clear();
    own_model.provider_default_for = vec![Task::TextCorrection];
    catalog.providers.push(own_provider);
    catalog.models.push(own_model);

    let fallback = example_workflow(
        &catalog,
        &ExampleWorkflowAsk {
            kind: WorkflowExample::OcrKeepLayout,
            name: name.into(),
            steps: step_labels.iter().map(|s| (*s).into()).collect(),
            default_language: Some("en".into()),
        },
        &|m| {
            m.provider.as_str() == "tesseract"
                || (m.provider.as_str() == "own-local" && m.id == "qwen3:4b")
        },
        &usual,
    );
    assert_eq!(
        fallback.steps[1].pipeline.setups[0].provider.as_str(),
        "own-local"
    );
    assert_eq!(fallback.steps[1].pipeline.setups[0].model, "qwen3:4b");
    assert!(!fallback.steps[1].pipeline.setups[0].options.with_page);
}

#[test]
fn preset_pipeline_picks_offered_model_and_usual_formats() {
    let catalog = Catalog::bundled();
    let usual = Usual {
        text_formats: vec![ExportFormat::Txt],
        audio_formats: vec![ExportFormat::Srt],
        export_options: ExportOptions::default(),
    };
    let p = preset_pipeline(
        &catalog,
        &PresetPipelineAsk {
            task: Task::Analysis,
            preset_id: "analysis.entities".into(),
            name: "People and places".into(),
            needs: Vec::new(),
        },
        &|_| true,
        &usual,
    );
    assert_eq!(p.name, "People and places");
    assert_eq!(p.setups.len(), 1);
    assert!(!p.setups[0].model.is_empty());
    assert_eq!(p.setups[0].preset_id.as_deref(), Some("analysis.entities"));
    assert_eq!(p.formats, vec![ExportFormat::Txt]);
}
