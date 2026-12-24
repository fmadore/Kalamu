//! What a job cost: answers billed but refused, an answer cut off paid once, a
//! transcription costed from its tokens.

use super::*;

/// An answer the provider billed but the engine refused, for breaking its fields, is paid for:
/// it counts in what the job spent, with the answers kept, and so do one a filter stopped after
/// the provider counted it and one that holds no text; a failure the provider did not bill adds
/// nothing.
#[tokio::test]
async fn answers_billed_but_refused_count_in_the_cost() {
    let f = fixture();
    // The fake model, priced as Gemini 3.8 Flash: $0.75 and $3.75 per million tokens.
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut priced = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a priced model"));
    priced.provider = ProviderId::new("fake");
    priced.id = "priced-model".into();
    priced.pricing.batch_discount = None;
    catalog.models.push(priced);
    f.engine.set_catalog(catalog);
    let usage = Usage {
        input_tokens: 1000,
        output_tokens: 100,
        ..Usage::default()
    };
    f.fake.fail(
        2,
        vec![ProviderError::InvalidAnswer {
            reason: "not valid JSON".into(),
            usage: usage.clone(),
        }],
    );
    f.fake.fail(3, vec![ProviderError::Transient("503".into())]);
    // A filter stopped page 4 after the model wrote; refusals are not tried again.
    f.fake.fail(
        4,
        vec![ProviderError::Blocked {
            reason: "RECITATION".into(),
            usage: Some(usage.clone()),
        }],
    );
    // Page 5's answer held no text: billed, and not asked again at once.
    f.fake.fail(
        5,
        vec![ProviderError::Unusable {
            reason: "Claude returned no text".into(),
            usage,
        }],
    );
    let job = f.new_job(vec![f.pdf("letters.pdf", 5)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(f.fake.calls(), 7);

    // Each call read 1,000 tokens and wrote 100: $0.001125. Three kept, three refused.
    let call = 0.001_125;
    let charges = f.store.charges(job.id).unwrap_or_default();
    assert_eq!(charges.len(), 3, "only the billed failures: {charges:?}");
    let mut charged: Vec<u32> = charges.iter().map(|c| c.index).collect();
    charged.sort_unstable();
    assert_eq!(charged, [1, 3, 4]);
    assert!(
        charges
            .iter()
            .all(|c| c.cost_usd.is_some_and(|c| (c - call).abs() < 1e-12))
    );
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - 6.0 * call).abs() < 1e-12, "{spent}");
    let listed = f.store.list_jobs().unwrap_or_default();
    assert!(
        listed[0]
            .cost_usd
            .is_some_and(|c| (c - 6.0 * call).abs() < 1e-12)
    );

    // Provenance lists the refused answer apart from the results kept.
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("letters.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["refused"]["answers"], 3);
    assert_eq!(provenance["refused"]["usage"]["input_tokens"], 3000);
    assert!(
        provenance["cost_usd"]
            .as_f64()
            .is_some_and(|c| (c - 3.0 * call).abs() < 1e-12)
    );
}

/// A structured answer cut off at the model's output limit is not asked for again, which would
/// stop at the same place and be billed again: it is sent once, fails with the reason, and what
/// it was billed counts in the cost and among the refused answers.
#[tokio::test]
async fn an_answer_cut_off_at_the_output_limit_is_sent_once_and_paid_for() {
    let f = fixture();
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut priced = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-3.8-flash")
        .cloned()
        .unwrap_or_else(|| panic!("a priced model"));
    priced.provider = ProviderId::new("fake");
    priced.id = "priced-model".into();
    priced.pricing.batch_discount = None;
    catalog.models.push(priced);
    f.engine.set_catalog(catalog);
    let usage = Usage {
        input_tokens: 1000,
        output_tokens: 100,
        ..Usage::default()
    };
    // Were it retried, the later calls would succeed.
    f.fake.fail(
        2,
        vec![ProviderError::CutOff {
            usage,
            reason: kalamu_core::CutReason::Limit,
        }],
    );
    let job = f.new_job(vec![f.pdf("letters.pdf", 2)], &["priced-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(f.fake.calls(), 2, "the cut-off answer is sent once");

    let pieces = f.store.pieces(job.id).unwrap_or_default();
    let failed = pieces
        .iter()
        .find(|p| p.status == PieceStatus::Failed)
        .unwrap_or_else(|| panic!("the cut-off page failed"));
    assert_eq!(failed.attempts, 1);
    assert!(
        failed
            .error
            .as_deref()
            .is_some_and(|e| e.contains("output limit")),
        "{:?}",
        failed.error
    );

    // Each call read 1,000 tokens and wrote 100: $0.001125, one kept and one refused.
    let call = 0.001_125;
    let charges = f.store.charges(job.id).unwrap_or_default();
    assert_eq!(charges.len(), 1, "{charges:?}");
    let spent = f.store.spent(job.id).unwrap_or_default();
    assert!((spent - 2.0 * call).abs() < 1e-12, "{spent}");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(f.dir.path().join("letters.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["refused"]["answers"], 1);
}

/// Gemini 3.5 Transcribe, as it answered live: priced by the minute in the catalogue, but its
/// usage counted in tokens, not seconds.
struct TranscribeFake;

#[async_trait]
impl Provider for TranscribeFake {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["audio/wav"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        _request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        Ok(ProcessOutput {
            text: "Speaker 1: Bonjour.".into(),
            usage: kalamu_core::Usage {
                input_tokens: 1_307,
                output_tokens: 177,
                ..Default::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(Vec::new())
    }
}

/// A transcription billed in tokens is costed from them through a whole job, its cost in the
/// job's total and in provenance, not left at nothing because no seconds were reported.
#[tokio::test]
async fn gemini_transcribe_is_costed_from_its_tokens_through_a_whole_job() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![Arc::new(TranscribeFake)],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    let path = dir.path().join("interview.wav");
    std::fs::write(&path, tone_wav()).unwrap_or_else(|_| panic!("write recording"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    let job = engine
        .create_job(NewJob {
            name: "Interview".into(),
            task: Task::AudioTranscription,
            sources: vec![source],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("gemini"),
                model: "gemini-3.5-transcribe".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let mut events = engine.subscribe();
    engine.start(job.id).unwrap_or_else(|e| panic!("{e}"));
    let status = finished(&mut events, job.id).await;
    assert_eq!(status, JobStatus::Completed);
    // Google's token prices: $2 a million read, $12 a million written.
    let expected = (1_307.0 * 2.0 + 177.0 * 12.0) / 1_000_000.0;
    let spent = store.spent(job.id).unwrap_or_default();
    assert!(
        (spent - expected).abs() < 1e-9,
        "{spent} against {expected}"
    );
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(dir.path().join("interview.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    let cost = provenance["cost_usd"]
        .as_f64()
        .or_else(|| provenance["usage"]["cost_usd"].as_f64())
        .unwrap_or_default();
    assert!((cost - expected).abs() < 1e-9, "{provenance}");
}
