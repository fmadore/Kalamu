//! *Compare with another model*, from finished work (#361): the earlier set-ups come from the
//! cache, a retired model's included, only the new one is paid, and the scores are measured
//! at once against the earlier job's corrections, frozen when the comparison was made.

use kalamu_core::{Correction, FrozenReference, PieceRef, SetupOptions, Timestamp};

use super::rest::CALL;
use super::*;
use crate::compare::Tally;
use crate::{CompareRequest, JobScores};

/// A letter corrected in French on its first page, a register in Arabic on its first page.
const LETTRE: &str = "Lettre de l'imam à Ségou, le 3 mai 1957";
const REGISTRE: &str = "قال الإمام: السلام عليكم";

/// A comparison of `earlier` with `model` of the fake provider, on `sources` (all by default).
pub(super) fn asked(earlier: &Job, model: &str, sources: Option<Vec<SourceId>>) -> CompareRequest {
    CompareRequest {
        job: earlier.id,
        provider: ProviderId::new("fake"),
        model: model.into(),
        preset_id: None,
        options: None,
        sources,
        name: "Deux modèles".into(),
    }
}

impl Fixture {
    fn mark(&self, job: &Job, setup: usize, source: SourceId, index: u32, text: Option<&str>) {
        self.engine
            .save_correction(Correction {
                job_id: job.id,
                setup_id: job.setups[setup].id,
                source_id: source,
                index,
                text: text.map(Into::into),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }

    fn scores(&self, job: JobId) -> JobScores {
        self.engine
            .job_scores(job)
            .unwrap_or_else(|e| panic!("{e}"))
    }

    /// A finished job of two documents read by `model`, with a letter of three pages (its
    /// first corrected in French, its second reviewed as it stands) and a register of two (its
    /// first corrected in Arabic).
    async fn corrected_job(&self, model: &str) -> (Job, SourceFile, SourceFile) {
        let (letter, register) = (self.pdf("lettre.pdf", 3), self.pdf("registre.pdf", 2));
        let job = self.new_job(vec![letter.clone(), register.clone()], &[model]);
        assert_eq!(self.run(job.id).await, JobStatus::Completed);
        self.mark(&job, 0, letter.id, 0, Some(LETTRE));
        self.mark(&job, 0, letter.id, 1, None);
        self.mark(&job, 0, register.id, 0, Some(REGISTRE));
        (job, letter, register)
    }
}

/// Edits and lengths as scoring counts them, over pairs of (hypothesis, reference).
fn tally(pairs: &[(&str, &str)]) -> Tally {
    let mut tally = Tally::default();
    for (hypothesis, reference) in pairs {
        tally.add(hypothesis, reference);
    }
    tally
}

#[tokio::test]
async fn a_finished_job_compared_pays_only_the_new_model_and_is_scored_against_its_corrections() {
    let f = fixture();
    f.priced();
    let (earlier, letter, register) = f.corrected_job("fake-model").await;
    assert_eq!(f.fake.calls(), 5);

    // The documents a comparison is scored on, offered first.
    let offered = f
        .engine
        .reviewed_sources(earlier.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let counts: Vec<(SourceId, u32, u32, u32)> = offered
        .iter()
        .map(|s| (s.source_id, s.pages, s.corrected_pages, s.of_pages))
        .collect();
    assert_eq!(counts, [(letter.id, 2, 1, 3), (register.id, 1, 1, 2)]);

    // The estimate prices the new model alone; the earlier pages come from the cache.
    let estimate = f
        .engine
        .compare_estimate(&asked(&earlier, "priced-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(estimate.estimate.rows.len(), 1);
    assert_eq!(estimate.estimate.rows[0].model, "priced-model");
    assert_eq!(estimate.estimate.rows[0].pages, 5);
    assert_eq!((estimate.cached_pieces, estimate.read_again_pieces), (5, 0));
    assert!(estimate.retired.is_empty());

    let compared = f
        .engine
        .compare_job(asked(&earlier, "priced-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(compared.settings, earlier.settings, "a job, not a sample");
    assert_eq!(compared.setups.len(), 2);
    assert_eq!(compared.setups[0].prompt, earlier.setups[0].prompt);
    assert_ne!(compared.setups[0].id, earlier.setups[0].id);

    // Measured against the earlier corrections as soon as it is made, nothing corrected again.
    let expected_old = tally(&[
        ("fake-model page 1", LETTRE),
        ("fake-model page 2", "fake-model page 2"),
        ("fake-model page 1", REGISTRE),
    ]);
    let before = f.scores(compared.id);
    let against = before
        .against
        .clone()
        .unwrap_or_else(|| panic!("measured against the earlier job"));
    assert_eq!(against.job_id, earlier.id);
    assert_eq!(against.job_name.as_deref(), Some("Test"));
    assert_eq!(against.from.len(), 1);
    assert_eq!(
        (against.pages, against.corrected_pages, against.documents),
        (3, 2, 2)
    );
    // A comparison made from this one is scored on the same pages, nothing corrected in it:
    // its dialog is offered the reference it carries on, not told nothing was corrected.
    let carried: Vec<(SourceId, u32, u32, u32)> = f
        .engine
        .reviewed_sources(compared.id)
        .unwrap_or_else(|e| panic!("{e}"))
        .iter()
        .map(|s| (s.source_id, s.pages, s.corrected_pages, s.of_pages))
        .collect();
    assert_eq!(carried, counts);

    assert_eq!(f.run(compared.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 10, "only the new model read the five pages");
    let pieces = f.store.pieces(compared.id).unwrap_or_default();
    let copied = compared.setups[0].id;
    assert!(
        pieces
            .iter()
            .filter(|p| p.setup_id == copied)
            .all(|p| p.status == PieceStatus::Cached),
        "the earlier set-up comes from the cache"
    );
    let spent = f.store.spent(compared.id).unwrap_or_default();
    assert!((spent - 5.0 * CALL).abs() < 1e-9, "{spent}");

    let scores = f.scores(compared.id);
    let expected_new = tally(&[
        ("priced-model page 1", LETTRE),
        ("priced-model page 2", "fake-model page 2"),
        ("priced-model page 1", REGISTRE),
    ]);
    for (score, expected) in scores.total.iter().zip([expected_old, expected_new]) {
        assert_eq!(score.scored_pages, 3);
        assert_eq!(score.unscored_pages, Some(0));
        assert_eq!(score.whole_documents, Some(0));
        assert!(
            score
                .cer
                .is_some_and(|c| (c - expected.cer()).abs() < 1e-12),
            "{score:?}"
        );
        assert!(
            score
                .wer
                .is_some_and(|w| (w - expected.wer()).abs() < 1e-12)
        );
    }
    // Before the run the reference is there, nothing of the comparison read against it yet.
    assert!(before.total.iter().all(|s| s.cer.is_none()));
    assert_eq!(before.total[0].unscored_pages, Some(3));
    assert_eq!(scores.sources.len(), 2);

    // A correction made in the earlier job afterwards changes nothing here.
    f.mark(&earlier, 0, letter.id, 2, Some("Une autre page"));
    f.mark(&earlier, 0, letter.id, 0, Some("Une autre lecture"));
    assert_eq!(f.scores(compared.id), scores);

    // A page marked reviewed in the comparison, where the copied set-up shows the model's own
    // text, does not replace the page the researcher corrected earlier.
    f.mark(&compared, 0, letter.id, 0, None);
    assert_eq!(f.scores(compared.id), scores);
    // The comparison's own review serves the pages the reference does not cover.
    f.mark(&compared, 1, register.id, 1, None);
    assert_eq!(f.scores(compared.id).total[1].scored_pages, 4);

    // Provenance names the reference, its origin and fingerprint.
    let provenance = f
        .engine
        .export_document(&compared, compared.setups[1].id, letter.id)
        .unwrap_or_else(|e| panic!("{e}"))
        .provenance;
    let references = f.store.references(compared.id).unwrap_or_default();
    let frozen: Vec<&FrozenReference> = references
        .iter()
        .filter(|r| r.source_id == letter.id)
        .collect();
    assert_eq!(frozen.len(), 1);
    assert_eq!(provenance.reference.len(), 1);
    let named = &provenance.reference[0];
    assert_eq!(named.job_id, earlier.id);
    assert_eq!(named.setup_id, earlier.setups[0].id);
    assert_eq!((named.pieces, named.corrected), (2, 1));
    assert_eq!(named.missing, [3]);
    assert_eq!(
        named.sha256,
        kalamu_core::fingerprint::sha256_hex(frozen[0].text.as_bytes())
    );
    let json = serde_json::to_string(&provenance).unwrap_or_default();
    assert!(json.contains("\"reference\""), "{json}");

    // The earlier job deleted: the reference stays, and says it is gone.
    let kept = f.scores(compared.id);
    f.engine
        .delete_job(earlier.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let after = f.scores(compared.id);
    assert_eq!((&after.total, &after.sources), (&kept.total, &kept.sources));
    let gone = after.against.unwrap_or_else(|| panic!("still measured"));
    assert_eq!((gone.job_id, gone.job_name), (earlier.id, None));
    // An ordinary job says nothing of a reference.
    let plain = f.new_job(vec![f.pdf("autre.pdf", 1)], &["fake-model"]);
    let plain_scores = f.scores(plain.id);
    assert!(plain_scores.against.is_none());
    assert!(plain_scores.total[0].unscored_pages.is_none());
}

#[tokio::test]
async fn a_comparison_reads_the_documents_chosen_and_another_setting_of_the_same_model() {
    let f = fixture();
    let (earlier, letter, register) = f.corrected_job("fake-model").await;

    // The same model asked the same thing would be compared with itself: said with the price,
    // so that a shell never offers it, and refused.
    let same = |request: &CompareRequest| {
        f.engine
            .compare_estimate(request)
            .unwrap_or_else(|e| panic!("{e}"))
            .same_setup
    };
    assert!(same(&asked(&earlier, "fake-model", None)));
    assert!(!same(&asked(&earlier, "pro", None)));
    assert!(matches!(
        f.engine.compare_job(asked(&earlier, "fake-model", None)),
        Err(e @ EngineError::SameSetup(_)) if e.code() == "job.same_setup"
    ));
    // A document the earlier job did not read, and none at all, are refused.
    assert!(matches!(
        f.engine
            .compare_job(asked(&earlier, "pro", Some(vec![SourceId::new()]))),
        Err(EngineError::Store(StoreError::NotFound))
    ));
    assert!(matches!(
        f.engine
            .compare_job(asked(&earlier, "pro", Some(Vec::new()))),
        Err(EngineError::EmptyJob)
    ));

    // The same model thinking more, on the letter alone.
    let mut more = asked(&earlier, "fake-model", Some(vec![letter.id]));
    more.options = Some(SetupOptions {
        reasoning: Some("high".into()),
        ..SetupOptions::default()
    });
    assert!(!same(&more));
    let compared = f.engine.compare_job(more).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(compared.sources.len(), 1);
    assert_eq!(compared.sources[0].id, letter.id);
    assert_eq!(compared.setups[1].model, "fake-model");
    assert_eq!(
        compared.setups[1].options.reasoning.as_deref(),
        Some("high")
    );
    assert_ne!(compared.setups[0].label, compared.setups[1].label);
    let references = f.store.references(compared.id).unwrap_or_default();
    assert!(references.iter().all(|r| r.source_id == letter.id));
    let before = f.fake.calls();
    assert_eq!(f.run(compared.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls() - before, 3, "the letter's three pages, once");
    let against = f
        .scores(compared.id)
        .against
        .unwrap_or_else(|| panic!("measured"));
    assert_eq!((against.pages, against.documents), (2, 1));

    // The same model with another prompt, on the register.
    let other = f.engine.with_prompts(|p| {
        p.list(Some(Task::TextExtraction))
            .into_iter()
            .map(|preset| preset.id)
            .find(|id| Some(id) != earlier.setups[0].prompt.preset_id.as_ref())
    });
    let mut prompt = asked(&earlier, "fake-model", Some(vec![register.id]));
    prompt.preset_id = other.clone();
    assert!(!same(&prompt));
    let compared = f
        .engine
        .compare_job(prompt)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(compared.setups[1].prompt.preset_id, other);
}

#[tokio::test]
async fn a_retired_model_is_copied_from_the_cache_and_never_asked_again() {
    let f = fixture();
    f.priced();
    // Page 2 refused by the provider: its answer was never kept.
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let earlier = f.new_job(vec![f.pdf("lettre.pdf", 2)], &["priced-model"]);
    f.run(earlier.id).await;
    let calls = f.fake.calls();
    // Since then, its provider stopped serving the model.
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    for model in catalog.models.iter_mut().filter(|m| m.id == "priced-model") {
        model.retired = true;
    }
    f.engine.set_catalog(catalog);
    let name = f
        .engine
        .catalog()
        .models
        .iter()
        .find(|m| m.id == "priced-model")
        .map(|m| m.name.clone())
        .unwrap_or_default();

    // Not offered as the new model, as New job would refuse it.
    assert!(matches!(
        f.engine.compare_job(asked(&earlier, "priced-model", None)),
        Err(EngineError::RetiredModel(_))
    ));
    let estimate = f
        .engine
        .compare_estimate(&asked(&earlier, "fake-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(estimate.retired, std::slice::from_ref(&name));
    assert_eq!((estimate.cached_pieces, estimate.read_again_pieces), (1, 1));

    // But copied: its first page from the cache, its second failed, saying why, never sent.
    let compared = f
        .engine
        .compare_job(asked(&earlier, "fake-model", None))
        .unwrap_or_else(|e| panic!("{e}"));
    f.run(compared.id).await;
    assert_eq!(f.fake.calls() - calls, 2, "only the new model was asked");
    let copied: Vec<kalamu_core::PieceState> = f
        .store
        .pieces(compared.id)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.setup_id == compared.setups[0].id)
        .collect();
    let first = copied.iter().find(|p| p.piece == PieceRef::page(1));
    let second = copied.iter().find(|p| p.piece == PieceRef::page(2));
    assert_eq!(first.map(|p| p.status), Some(PieceStatus::Cached));
    assert_eq!(second.map(|p| p.status), Some(PieceStatus::Failed));
    let said = second.and_then(|p| p.error.clone()).unwrap_or_default();
    assert!(
        said.contains(&name) && said.contains("no longer served"),
        "{said}"
    );
}

#[tokio::test]
async fn an_audio_comparison_preserves_the_earlier_set_up_s_cached_segments() {
    let f = fixture();
    // Two audio models on `fake` with different piece lengths: `long-audio` sends up to 60 min
    // pieces, while `short-audio` is capped at 15 min (12 min pieces).
    let mut catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let mut long_audio = catalog
        .models
        .iter()
        .find(|m| m.id == "gemini-transcribe-1")
        .cloned()
        .unwrap_or_else(|| panic!("gemini-transcribe-1 in catalog"));
    long_audio.provider = ProviderId::new("fake");
    long_audio.id = "long-audio".into();
    long_audio.limits.max_audio_minutes = Some(75);
    long_audio.limits.max_audio_minutes_without_speakers = None;
    let mut short_audio = long_audio.clone();
    short_audio.id = "short-audio".into();
    short_audio.limits.max_audio_minutes = Some(15);
    catalog.models.extend([long_audio, short_audio]);
    f.engine.set_catalog(catalog);
    f.fake.takes_audio.store(true, Ordering::SeqCst);

    // An Ogg file on disk with two segments seeded in cache on `earlier` (different from the
    // single whole segment `try_pieces` plans without FFmpeg), proving each set-up keeps its
    // own segment cuts when compared.
    let path = f.dir.path().join("interview.ogg");
    std::fs::write(&path, b"OggS-fake-audio-bytes").unwrap_or_else(|e| panic!("{e}"));
    let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    source.duration_ms = Some(36 * 60_000);

    let earlier = f.new_job_for(
        Task::AudioTranscription,
        vec![source.clone()],
        &["long-audio"],
    );
    let earlier_segments = [
        PieceRef::Segment {
            index: 0,
            start_ms: 0,
            end_ms: 18 * 60_000,
        },
        PieceRef::Segment {
            index: 1,
            start_ms: 18 * 60_000,
            end_ms: 36 * 60_000,
        },
    ];
    for (idx, seg) in earlier_segments.iter().enumerate() {
        let (content, at) = source.cache_identity(seg);
        let key = kalamu_core::CacheKey::compute(
            Task::AudioTranscription,
            content,
            &at,
            &earlier.setups[0],
            &earlier.settings.languages,
            &[],
        );
        let stored = kalamu_core::StoredResult {
            cache_key: key.0.clone(),
            provider: earlier.setups[0].provider.clone(),
            model: earlier.setups[0].model.clone(),
            read_on: None,
            output: kalamu_core::ProcessOutput {
                text: format!("Segment {}", idx + 1),
                ..Default::default()
            },
            cost_usd: Some(0.05),
            created_at: Timestamp::now(),
            request: Vec::new(),
            duration_ms: 0,
        };
        f.store
            .put_result(&stored)
            .unwrap_or_else(|e| panic!("{e}"));
        f.store
            .upsert_piece(&kalamu_core::PieceState {
                job_id: earlier.id,
                setup_id: earlier.setups[0].id,
                source_id: source.id,
                index: idx as u32,
                piece: seg.clone(),
                status: PieceStatus::Done,
                cache_key: Some(key.0.clone()),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }

    let compared = f
        .engine
        .compare_job(asked(&earlier, "short-audio", None))
        .unwrap_or_else(|e| panic!("{e}"));

    // Earlier set-up's two segments are preserved on the comparison job.
    let seeded: Vec<PieceRef> = f
        .store
        .pieces(compared.id)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.setup_id == compared.setups[0].id)
        .map(|p| p.piece)
        .collect();
    assert_eq!(seeded, earlier_segments);

    // Running the comparison hits the cache for `long-audio` (0 calls) and calls `fake` only
    // for `short-audio`'s freshly planned segment.
    let calls_before = f.fake.calls();
    assert_eq!(f.run(compared.id).await, JobStatus::Completed);
    let pieces = f.store.pieces(compared.id).unwrap_or_default();
    let old_pieces: Vec<_> = pieces
        .iter()
        .filter(|p| p.setup_id == compared.setups[0].id)
        .collect();
    let new_pieces: Vec<_> = pieces
        .iter()
        .filter(|p| p.setup_id == compared.setups[1].id)
        .collect();
    assert_eq!(old_pieces.len(), 2);
    assert!(old_pieces.iter().all(|p| p.status == PieceStatus::Cached));
    assert_eq!(new_pieces.len(), 1);
    assert_eq!(
        f.fake.calls() - calls_before,
        new_pieces.len(),
        "earlier set-up must come from cache without being re-called"
    );
}

#[tokio::test]
async fn a_chained_comparison_merges_newly_reviewed_missing_pages_into_its_reference() {
    let f = fixture();
    let doc = f.pdf("dossier.pdf", 2);
    let j1 = f.new_job_for(Task::TextExtraction, vec![doc.clone()], &["fake-model"]);
    assert_eq!(f.run(j1.id).await, JobStatus::Completed);

    // Review only page 1 on J1 (page 2 missing from the frozen reference).
    f.store
        .put_correction(&kalamu_core::Correction {
            job_id: j1.id,
            setup_id: j1.setups[0].id,
            source_id: doc.id,
            index: 0,
            text: Some("Corrected page 1".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));

    let c1 = f
        .engine
        .compare_job(asked(&j1, "pro", None))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(c1.id).await, JobStatus::Completed);

    // Now correct the missing page 2 inside C1.
    f.store
        .put_correction(&kalamu_core::Correction {
            job_id: c1.id,
            setup_id: c1.setups[1].id,
            source_id: doc.id,
            index: 1,
            text: Some("Corrected page 2".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));

    // `reviewed_sources` on C1 reports both pages reviewed (0 missing).
    let reviewed = f
        .engine
        .reviewed_sources(c1.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reviewed.len(), 1);
    assert_eq!(
        (
            reviewed[0].pages,
            reviewed[0].corrected_pages,
            reviewed[0].of_pages
        ),
        (2, 2, 2)
    );

    // Making C2 from C1, on a later day, merges page 2 into the frozen reference so both pages
    // are scored.
    let first_frozen = f.store.references(c1.id).unwrap_or_default()[0]
        .snapshot
        .created_at;
    std::thread::sleep(std::time::Duration::from_millis(2));
    let c2 = f
        .engine
        .compare_job(crate::CompareRequest {
            job: c1.id,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: Some("text_extraction.handwritten".into()),
            options: None,
            sources: None,
            name: "Third".into(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(c2.id).await, JobStatus::Completed);

    let scores = f.engine.job_scores(c2.id).unwrap_or_else(|e| panic!("{e}"));
    let against = scores.against.unwrap_or_else(|| panic!("frozen reference"));
    assert_eq!((against.pages, against.corrected_pages), (2, 2));
    assert!(scores.total.iter().all(|s| s.scored_pages == 2));

    // Each page is said to come from the job it was corrected in, as it stood when that one was
    // compared (#643); of the one document as of the whole job.
    let given = |against: &crate::MeasuredAgainst| -> Vec<(JobId, Option<String>, [u32; 3])> {
        let from = against.from.iter();
        from.map(|from| {
            let counted = [from.pages, from.corrected_pages, from.documents];
            (from.job_id, from.job_name.clone(), counted)
        })
        .collect()
    };
    let both = [
        (j1.id, Some("Test".to_string()), [1, 1, 1]),
        (c1.id, Some("Deux modèles".to_string()), [1, 1, 1]),
    ];
    assert_eq!(given(&against), both);
    assert_eq!(against.documents, 1);
    assert_eq!(against.from[0].frozen_at, first_frozen);
    assert!(against.from[1].frozen_at > first_frozen);
    let report = f
        .engine
        .compare(c2.id, doc.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(report.against, Some(against));

    // The first job deleted: what it gave stays, and the second is still named.
    f.engine.delete_job(j1.id).unwrap_or_else(|e| panic!("{e}"));
    let after = f.scores(c2.id);
    assert_eq!(after.total, scores.total);
    let after = after.against.unwrap_or_else(|| panic!("still measured"));
    let [mut gone, kept] = both;
    gone.1 = None;
    assert_eq!(given(&after), [gone, kept]);
}

#[tokio::test]
async fn compare_starts_when_earlier_server_was_removed_and_pages_are_cached() {
    use super::own::{Own, SERVER, servers};
    use kalamu_core::Reach;

    let f = fixture();
    let base_catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let address = "http://127.0.0.1:11434";
    let own = Own::new(Reach::ThisComputer, address, false);
    f.engine
        .set_catalog(base_catalog.clone().with_servers(&servers(address)));
    f.engine.set_providers(vec![f.fake.clone(), own.clone()]);

    let pdf = f.pdf("lettre.pdf", 2);
    let earlier = f
        .engine
        .create_job(NewJob {
            name: "Sur un serveur".into(),
            task: Task::TextExtraction,
            sources: vec![pdf],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new(SERVER),
                model: "pages-only".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Json],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(earlier.id).await, JobStatus::Completed);
    assert_eq!(own.calls.load(Ordering::SeqCst), 2);

    // Remove the researcher's server as when deleted in Settings (#497).
    f.engine.set_catalog(base_catalog);
    f.engine.set_providers(vec![f.fake.clone()]);

    let compared = f
        .engine
        .compare_job(asked(&earlier, "fake-model", None))
        .unwrap_or_else(|e| panic!("{e}"));

    // Only `fake` is ahead of the job; the removed server is not asked for consent or readiness
    // because all of its pages are already cached.
    assert_eq!(
        f.engine
            .providers_ahead(compared.id)
            .unwrap_or_else(|e| panic!("{e}")),
        vec![ProviderId::new("fake")]
    );
    assert_eq!(f.run(compared.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2);
    assert_eq!(own.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn compare_refuses_before_creating_job_when_removed_server_has_uncached_pages() {
    use super::own::{Own, SERVER, servers};
    use kalamu_core::Reach;

    let f = fixture();
    let base_catalog = kalamu_catalog::Catalog::clone(&f.engine.catalog());
    let address = "http://127.0.0.1:11434";
    let own = Own::new(Reach::ThisComputer, address, false);
    f.engine
        .set_catalog(base_catalog.clone().with_servers(&servers(address)));
    f.engine.set_providers(vec![f.fake.clone(), own]);

    let pdf = f.pdf("lettre.pdf", 2);
    let earlier = f
        .engine
        .create_job(NewJob {
            name: "Partiel".into(),
            task: Task::TextExtraction,
            sources: vec![pdf],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new(SERVER),
                model: "pages-only".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Json],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(earlier.id).await, JobStatus::Completed);

    // Mark page 2 as failed so the earlier set-up is no longer wholly cached.
    let mut pieces = f.store.pieces(earlier.id).unwrap_or_else(|e| panic!("{e}"));
    pieces[1].status = PieceStatus::Failed;
    pieces[1].cache_key = None;
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));

    // Remove the researcher's server.
    f.engine.set_catalog(base_catalog);
    f.engine.set_providers(vec![f.fake.clone()]);

    let jobs_before = f.store.list_jobs().unwrap_or_else(|e| panic!("{e}")).len();
    let Err(err) = f.engine.compare_job(asked(&earlier, "fake-model", None)) else {
        panic!("removed server with uncached pages must be refused");
    };
    assert!(
        matches!(err, EngineError::UnknownProvider(ref p) if p == SERVER),
        "unexpected error: {err:?}"
    );
    // No unstartable job left behind.
    assert_eq!(
        f.store.list_jobs().unwrap_or_else(|e| panic!("{e}")).len(),
        jobs_before
    );
}
