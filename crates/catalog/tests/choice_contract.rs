//! The model a new set-up starts with, and what a set-up as chosen sends, as New job chose and
//! sent them before these rules moved from the interface (`src/lib/newJobModels.ts`) to Rust:
//! `fixtures/setup_choices.json` was written by running the interface's functions on the
//! catalogue in `fixtures/choice_catalog.json`, so each case here is what the app did. A new
//! draft is written as its model and merge model, the rest of it being always the same (checked
//! when the fixture was written, and by `a_new_set_up_asks_what_new_job_asked`).

use std::collections::BTreeMap;

use kalamu_catalog::{Catalog, ModelInfo, SetupChoice, needs_of, vocabulary_of};
use kalamu_core::{ExportFormat, ProviderId, SetupRequest, SourceFile, Task};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct Fixture {
    providers: Vec<String>,
    file_sets: Vec<Vec<SourceFile>>,
    source_sets: Vec<Option<Vec<SourceFile>>>,
    choices: Vec<ChoiceCase>,
    bases: BTreeMap<String, Value>,
    variants: Vec<Value>,
    requests: Vec<RequestCase>,
    formats: Vec<FormatCase>,
    vocabulary: Vec<VocabularyCase>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Usable {
    All(#[allow(dead_code)] String),
    Some(Vec<String>),
}

impl Usable {
    fn can(&self, m: &ModelInfo) -> bool {
        match self {
            Self::All(_) => true,
            Self::Some(list) => list.iter().any(|p| p == m.provider.as_str()),
        }
    }
}

#[derive(Deserialize)]
struct ChoiceCase {
    task: Task,
    file_set: usize,
    needs: Vec<String>,
    usable: Usable,
    preset: String,
    /// Provider, model, merge model.
    draft: [String; 3],
    second: Second,
    /// Each provider's, in `providers`' order; empty for none.
    provider_defaults: Vec<String>,
}

#[derive(Deserialize)]
struct Second {
    used: Vec<String>,
    draft: [String; 3],
}

#[derive(Deserialize)]
struct RequestCase {
    task: Task,
    model: [String; 2],
    variant: usize,
    request: SetupRequest,
}

#[derive(Deserialize)]
struct FormatCase {
    task: Task,
    model: [String; 2],
    sources: usize,
    formats: Vec<ExportFormat>,
}

#[derive(Deserialize)]
struct VocabularyCase {
    text: String,
    vocabulary: String,
}

fn fixture() -> (Catalog, Fixture) {
    let catalog = Catalog::from_json(include_str!("../fixtures/choice_catalog.json"));
    let fixture = serde_json::from_str(include_str!("../fixtures/setup_choices.json"));
    match (catalog, fixture) {
        (Ok(c), Ok(f)) => (c, f),
        (c, f) => panic!("fixtures unreadable: {:?} {:?}", c.err(), f.err()),
    }
}

fn brief(d: &SetupChoice) -> [String; 3] {
    [
        d.provider.as_str().to_string(),
        d.model.clone(),
        d.merge_model.clone(),
    ]
}

fn choice(model: &[String; 2]) -> SetupChoice {
    SetupChoice {
        provider: ProviderId::new(&model[0]),
        model: model[1].clone(),
        preset_id: None,
        label: String::new(),
        diarize: true,
        timestamps: true,
        vocabulary: String::new(),
        translate: false,
        reasoning: None,
        merge_provider: ProviderId::new(&model[0]),
        merge_model: String::new(),
        page_before: false,
        question: None,
        with_page: false,
        glossary: None,
        questions: None,
        resolution: None,
        question_set: None,
    }
}

#[test]
fn the_files_ask_what_new_job_asked() {
    let (_, f) = fixture();
    for case in &f.choices {
        assert_eq!(
            needs_of(case.task, &f.file_sets[case.file_set]),
            case.needs,
            "{:?}",
            case.task
        );
    }
}

#[test]
fn a_new_set_up_asks_what_new_job_asked() {
    let catalog = Catalog::bundled();
    let draft = catalog.new_choice(Task::Analysis, Some("p"), &[], &|_| true, &[]);
    assert_eq!(draft.preset_id.as_deref(), Some("p"));
    assert!(draft.diarize && draft.timestamps && !draft.translate);
    assert!(draft.label.is_empty() && draft.vocabulary.is_empty() && draft.reasoning.is_none());
    assert_eq!(draft.merge_provider, draft.provider);
    assert!(!draft.page_before && !draft.with_page && draft.question.is_none());
}

#[test]
fn a_new_set_up_starts_on_the_model_new_job_chose() {
    let (catalog, f) = fixture();
    assert!(f.choices.len() > 100);
    for case in &f.choices {
        let usable = |m: &ModelInfo| case.usable.can(m);
        let draft = catalog.new_choice(case.task, Some(&case.preset), &case.needs, &usable, &[]);
        assert_eq!(
            brief(&draft),
            case.draft,
            "{:?} {:?}",
            case.task,
            case.needs
        );
        let second = catalog.new_choice(case.task, None, &case.needs, &usable, &case.second.used);
        // The earlier TS fixture recorded `gemma-4-e4b` as the combining model even when
        // `local-llm/gemma-4-e2b` was chosen, which blocked offline Contents jobs whenever
        // `gemma-4-e4b` was not downloaded; local/own providers now combine with the chosen model.
        let mut expected_second = case.second.draft.clone();
        if case.task == Task::Contents && expected_second[0] == "local-llm" {
            expected_second[2] = expected_second[1].clone();
        }
        assert_eq!(brief(&second), expected_second, "{:?} second", case.task);
        for (provider, id) in f.providers.iter().zip(&case.provider_defaults) {
            let chosen = catalog
                .provider_choice(case.task, &ProviderId::new(provider), &case.needs, &usable)
                .map_or("", |m| m.id.as_str());
            assert_eq!(chosen, id, "{:?} {provider}", case.task);
        }
    }
}

#[test]
fn a_set_up_sends_what_new_job_sent() {
    let (catalog, f) = fixture();
    assert!(f.requests.len() > 100);
    for case in &f.requests {
        let mut draft = f.bases[case.task.as_str()].clone();
        draft["provider"] = Value::from(case.model[0].as_str());
        draft["model"] = Value::from(case.model[1].as_str());
        if let (Some(draft), Some(variant)) =
            (draft.as_object_mut(), f.variants[case.variant].as_object())
        {
            for (k, v) in variant {
                draft.insert(k.clone(), v.clone());
            }
        }
        let draft: SetupChoice = match serde_json::from_value(draft) {
            Ok(d) => d,
            Err(e) => panic!("{e}"),
        };
        assert_eq!(
            catalog.request(case.task, &draft),
            case.request,
            "{:?} {:?}",
            case.task,
            draft
        );
    }
}

#[test]
fn the_formats_offered_are_new_jobs() {
    let (catalog, f) = fixture();
    for case in &f.formats {
        let mut offered = catalog.offered_formats(
            case.task,
            &[choice(&case.model)],
            f.source_sets[case.sources].as_deref(),
        );
        // TEI came after the rules moved to Rust (#37): offered last, for every task whose
        // result is a text.
        if matches!(
            case.task,
            Task::TextExtraction
                | Task::AudioTranscription
                | Task::TextCorrection
                | Task::Translation
        ) {
            assert_eq!(offered.pop(), Some(ExportFormat::Tei), "{:?}", case.task);
        }
        assert_eq!(offered, case.formats, "{:?} {:?}", case.task, case.model);
    }
}

#[test]
fn names_to_spell_are_read_as_new_job_read_them() {
    let (_, f) = fixture();
    for case in &f.vocabulary {
        assert_eq!(vocabulary_of(&case.text), case.vocabulary);
    }
}

/// A quick decision's set-up, checked here and by the interface's own test
/// (`src/lib/newJobDecision.test.ts`) against one fixture, so New job's copy of these rules
/// (#498) cannot drift from this one.
#[derive(Deserialize)]
struct DecisionFixture {
    drafts: Vec<DecisionDraft>,
    requests: Vec<DecisionRequest>,
}

#[derive(Deserialize)]
struct DecisionDraft {
    needs: Vec<String>,
    model: [String; 2],
}

#[derive(Deserialize)]
struct DecisionRequest {
    choice: SetupChoice,
    request: SetupRequest,
}

#[test]
fn a_quick_decision_starts_and_sends_as_new_job_does() {
    let catalog = Catalog::bundled();
    let f: DecisionFixture =
        serde_json::from_str(include_str!("../fixtures/decision_choices.json"))
            .unwrap_or_else(|e| panic!("fixture unreadable: {e}"));
    for case in &f.drafts {
        let draft = catalog.new_choice(Task::QuickDecision, None, &case.needs, &|_| true, &[]);
        assert_eq!(
            [draft.provider.as_str().to_string(), draft.model],
            case.model,
            "{:?}",
            case.needs
        );
    }
    for case in &f.requests {
        assert_eq!(
            catalog.request(Task::QuickDecision, &case.choice),
            case.request
        );
    }
}

#[test]
fn task_choices_matches_offered_defaults_last_offline_and_kept_here() {
    let catalog = Catalog::bundled();
    let local_only = catalog.on_this_computer();
    assert!(!local_only.providers.is_empty());
    assert!(local_only.providers.iter().all(|p| p.stays_here()));
    assert!(
        local_only
            .models
            .iter()
            .all(|m| local_only.providers.iter().any(|p| p.id == m.provider))
    );
    assert!(
        local_only
            .decision_models
            .iter()
            .all(|m| local_only.providers.iter().any(|p| p.id == m.0.provider))
    );

    // Quick decision on this computer offers local decision models (d1-2B first for text/images,
    // d1-Omni-2B only for audio, none for video files).
    let local_qd = local_only.task_choices(Task::QuickDecision, &[], &|_| None, &[], None, None);
    assert!(local_qd.providers.iter().all(|p| p.as_str() == "local-llm"));
    assert_eq!(local_qd.first_choice.provider.as_str(), "local-llm");
    assert_eq!(local_qd.first_choice.model, "d1-2b");
    assert!(local_qd.first_choice_fresh);
    assert!(!local_qd.used_last_offline);

    let audio_qd = catalog.task_choices(
        Task::QuickDecision,
        &[kalamu_catalog::AUDIOS.to_string()],
        &|_| None,
        &[],
        None,
        None,
    );
    assert_eq!(audio_qd.first_choice.model, "gemini-decision-2");
    assert_eq!(
        audio_qd.offered.get("local-llm").map(Vec::as_slice),
        Some(["d1-omni-2b".to_string()].as_slice())
    );
    let local_audio = local_only.task_choices(
        Task::QuickDecision,
        &[kalamu_catalog::AUDIOS.to_string()],
        &|_| None,
        &[],
        None,
        None,
    );
    assert_eq!(local_audio.first_choice.model, "d1-omni-2b");

    // Video files and YouTube links in quick decisions offer Gemini Decision 2 only.
    let video_qd = catalog.task_choices(
        Task::QuickDecision,
        &[kalamu_catalog::VIDEOS.to_string()],
        &|_| None,
        &[],
        None,
        None,
    );
    assert_eq!(video_qd.offered_count, 1);
    assert_eq!(video_qd.first_choice.model, "gemini-decision-2");
    let yt_qd = catalog.task_choices(
        Task::QuickDecision,
        &[kalamu_core::YOUTUBE_LINK.to_string()],
        &|_| None,
        &[],
        None,
        None,
    );
    assert_eq!(yt_qd.offered_count, 1);
    assert_eq!(yt_qd.first_choice.model, "gemini-decision-2");

    // Remembered offline model takes precedence over cloud default when still offered & usable.
    let tesseract = ProviderId::new("tesseract");
    let with_last = catalog.task_choices(
        Task::TextExtraction,
        &[],
        &|_| None,
        &[],
        Some("text_extraction.printed"),
        Some((&tesseract, "tesseract-5")),
    );
    assert!(with_last.used_last_offline);
    assert_eq!(with_last.first_choice.provider, tesseract);
    assert_eq!(with_last.first_choice.model, "tesseract-5");

    // When the remembered offline model is not usable, falls back to first_choice.
    let not_usable = catalog.task_choices(
        Task::TextExtraction,
        &[],
        &|m| (m.provider == tesseract).then_some(kalamu_catalog::CannotRun::NotDownloaded),
        &[],
        Some("text_extraction.printed"),
        Some((&tesseract, "tesseract-5")),
    );
    assert!(!not_usable.used_last_offline);
    assert_ne!(not_usable.first_choice.provider, tesseract);
    // The form is told which offered models cannot run, and why.
    assert_eq!(
        not_usable
            .cannot_run
            .get("tesseract")
            .and_then(|models| models.get("tesseract-5")),
        Some(&kalamu_catalog::CannotRun::NotDownloaded)
    );
    assert_eq!(not_usable.cannot_run.len(), 1);
    assert!(with_last.cannot_run.is_empty());

    // Table of contents populates merge providers, offered lists, and defaults.
    let toc = catalog.task_choices(Task::Contents, &[], &|_| None, &[], None, None);
    assert!(!toc.merge_providers.is_empty());
    assert!(!toc.merge_defaults.is_empty());
    for p in &toc.merge_providers {
        let key = p.as_str();
        assert!(!toc.merge_offered[key].is_empty());
        assert!(toc.merge_defaults.contains_key(key));
    }

    // within_catalog moves a cloud choice onto a local provider, and changes nothing else: what
    // the researcher chose went back to its defaults (#581).
    let mut cloud = catalog.new_choice(
        Task::Analysis,
        Some("analysis.screening"),
        &[],
        &|_| true,
        &[],
    );
    cloud.label = "Cloud run".into();
    cloud.question = Some("Trade".into());
    let Some(moved) = local_only.within_catalog(Task::Analysis, &cloud, &[], &|_| true, &[]) else {
        panic!("cloud choice moved onto local catalogue");
    };
    assert!(local_only.providers.iter().any(|p| p.id == moved.provider));
    assert_eq!(moved.label, "Cloud run");
    assert_eq!(moved.question.as_deref(), Some("Trade"));
    let chosen = SetupChoice {
        diarize: false,
        timestamps: false,
        translate: true,
        reasoning: Some("high".into()),
        page_before: true,
        with_page: true,
        resolution: Some("high".into()),
        ..cloud
    };
    let Some(moved) = local_only.within_catalog(Task::Analysis, &chosen, &[], &|_| true, &[])
    else {
        panic!("cloud choice moved onto local catalogue");
    };
    assert_ne!(moved.provider, chosen.provider);
    assert_eq!(
        moved,
        SetupChoice {
            provider: moved.provider.clone(),
            model: moved.model.clone(),
            merge_provider: moved.merge_provider.clone(),
            merge_model: moved.merge_model.clone(),
            ..chosen
        }
    );
    assert!(
        local_only
            .within_catalog(Task::Analysis, &moved, &[], &|_| true, &[])
            .is_none()
    );
}
