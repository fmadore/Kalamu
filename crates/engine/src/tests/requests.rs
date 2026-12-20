//! What a request carries: the formats a model takes, the prompt a pipeline records, the
//! reasoning level and the model's id as the catalogue writes it.

use super::*;

#[tokio::test]
async fn a_text_only_model_is_not_sent_the_formats_its_provider_takes() {
    let f = fixture();
    let mut catalog = kalamu_catalog::Catalog::bundled();
    let mut model = catalog.models[0].clone();
    model.provider = ProviderId::new("fake");
    model.id = "fake-text".into();
    model.inputs = vec!["text/plain".into()];
    catalog.models.push(model);
    f.engine.set_catalog(catalog);
    let source = f.pdf("scan.pdf", 1);
    let job = f.engine.create_job(NewJob {
        name: "Text only".into(),
        task: Task::Analysis,
        sources: vec![source],
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-text".into(),
            preset_id: Some("analysis.entities".into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        output: OutputSettings {
            formats: vec![ExportFormat::Txt],
            ..Default::default()
        },
    });
    // The fake provider takes PDFs, the model does not: the job is refused before anything is
    // sent, with the reason each piece would have failed with.
    match job {
        Err(e @ EngineError::CannotRead { .. }) => {
            assert!(e.to_string().contains("reads text only"), "{e}");
        }
        other => panic!("expected CannotRead, got {other:?}"),
    }
    assert_eq!(f.fake.calls(), 0);
}

#[test]
fn a_pipeline_record_carries_the_prompt_a_job_would_send() {
    let f = fixture();
    let pipeline = kalamu_prompts::Pipeline {
        id: String::new(),
        name: "Places".into(),
        task: Task::Analysis,
        setups: vec![kalamu_core::SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: Some("analysis.entities".into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        formats: vec![ExportFormat::Csv],
        destination: Default::default(),
        updated_at: Timestamp(0),
    };
    let file = f
        .engine
        .pipeline_file(pipeline)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = f
        .engine
        .create_job(NewJob {
            name: "Places".into(),
            task: Task::Analysis,
            sources: vec![f.pdf("a.pdf", 1)],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: Some("analysis.entities".into()),
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: Default::default(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let recorded = file.setups[0]
        .prompt
        .clone()
        .unwrap_or_else(|| panic!("no prompt"));
    assert_eq!(
        recorded,
        kalamu_core::provenance::ProvenancePrompt::from_snapshot(&job.setups[0].prompt)
    );
    assert_eq!(file.presets.len(), 1);
    assert_eq!(file.presets[0].id, "analysis.entities");
    assert!(file.to_markdown().contains("## Model and prompt"));
}

#[tokio::test]
async fn a_set_up_s_reasoning_level_is_settled_and_sent_with_the_model_s_output_limit() {
    let f = fixture();
    // The fake model as the catalogue would list it: two levels, a documented output limit.
    let mut catalog = kalamu_catalog::Catalog::bundled();
    let mut fake = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("model"));
    fake.provider = ProviderId::new("fake");
    fake.id = "fake-model".into();
    fake.reasoning = Some(kalamu_catalog::Reasoning {
        levels: vec!["none".into(), "high".into()],
        default: None,
        lowest_first: false,
    });
    fake.limits.max_output_tokens = Some(4_096);
    // Its abilities reach the provider with the level, whatever it is called.
    fake.refusal_fallback = true;
    fake.speakers = false;
    catalog.models.push(fake);
    f.engine.set_catalog(catalog);

    let job = f.new_job(vec![f.pdf("lettre.pdf", 1)], &["fake-model"]);
    assert_eq!(
        job.setups[0].options.reasoning.as_deref(),
        Some("none"),
        "reading a page: the lowest"
    );
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let sent = f
        .fake
        .tunings
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .clone();
    assert_eq!(
        sent.last(),
        Some(&kalamu_core::Tuning {
            reasoning: Some("none".into()),
            max_output_tokens: Some(4_096),
            refusal_fallback: true,
            speakers: false,
            no_prompt: false,
            ..Default::default()
        })
    );

    // A level the model lacks becomes the nearest it has, and is part of the answer's key.
    let chosen = f
        .engine
        .create_job(NewJob {
            name: "Higher".into(),
            task: Task::TextExtraction,
            sources: job.sources.clone(),
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: kalamu_core::SetupOptions {
                    reasoning: Some("xhigh".into()),
                    ..Default::default()
                },
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(chosen.setups[0].options.reasoning.as_deref(), Some("high"));
    let calls = f.fake.calls();
    assert_eq!(f.run(chosen.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), calls + 1, "another level is another answer");

    // Names to spell and translation are kept only for a model that uses them (Whisper), so
    // they never change another model's answer or its key.
    let ignored = f
        .engine
        .create_job(NewJob {
            name: "Names".into(),
            task: Task::TextExtraction,
            sources: job.sources.clone(),
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: kalamu_core::SetupOptions {
                    vocabulary: Some("Samory Touré".into()),
                    translate: true,
                    ..Default::default()
                },
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(ignored.setups[0].options.vocabulary, None);
    assert!(!ignored.setups[0].options.translate);
}

/// A pipeline saved with an id the catalogue has since corrected runs the same model, and the
/// job records and sends the id as it is now.
#[tokio::test]
async fn an_old_model_id_is_sent_as_the_catalogue_writes_it_now() {
    let f = fixture();
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut model = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a model to copy"));
    model.provider = ProviderId::new("fake");
    model.id = "fake-model-1".into();
    catalog.models.push(model);
    catalog.aliases.push(kalamu_catalog::ModelAlias {
        provider: ProviderId::new("fake"),
        id: "fake-model-one".into(),
        model: "fake-model-1".into(),
    });
    f.engine.set_catalog(catalog);
    let job = f.new_job(vec![f.pdf("letters.pdf", 1)], &["fake-model-one"]);
    assert_eq!(job.setups[0].model, "fake-model-1");
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
}
