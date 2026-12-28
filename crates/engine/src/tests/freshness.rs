//! Whether the text an analysis read changed since, told without reading its answers again
//! (#584): the project search asks it of every analysis it lists. Each answer is held against
//! the text made anew, so knowing it sooner never says anything else.

use std::collections::{BTreeMap, HashSet};

use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::speakers::SpeakerRole;
use kalamu_core::test_support::WatchedStore;
use kalamu_core::{Correction, SpeakerNames};

use super::*;
use crate::Freshness::{Changed, Current};

/// A fixture, two scans of three and two pages read in it, and what their job is.
struct Bench {
    f: Fixture,
    /// How many answers were read from the store.
    read: Arc<AtomicUsize>,
    extraction: Job,
}

impl Bench {
    async fn new() -> Self {
        let inner = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
        let read = Arc::new(AtomicUsize::new(0));
        let count = read.clone();
        let store = Arc::new(WatchedStore::new(inner.clone(), move |call| {
            if call == "cached_result" {
                count.fetch_add(1, Ordering::SeqCst);
            }
            Ok(())
        }));
        let fake = Fake::new();
        let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
        let engine = test_engine(
            store,
            vec![fake.clone()],
            kalamu_catalog::Catalog::bundled(),
            test_config(dir.path()),
        );
        let f = Fixture {
            engine,
            fake,
            store: inner,
            dir,
        };
        let scans = vec![f.pdf("registre.pdf", 3), f.pdf("lettre.pdf", 2)];
        let extraction = f.new_job(scans, &["fake-model"]);
        assert_eq!(f.run(extraction.id).await, JobStatus::Completed);
        Self {
            f,
            read,
            extraction,
        }
    }

    fn frozen(&self) -> Vec<SourceFile> {
        self.f
            .engine
            .snapshot(self.extraction.id, self.extraction.setups[0].id)
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn analysis(&self, sources: Vec<SourceFile>) -> Job {
        super::snapshot::analysis_of(&self.f, sources)
    }

    /// Page `index` of the scan numbered `scan`, as the researcher leaves it.
    fn leave(&self, scan: usize, index: u32, text: Option<&str>) {
        self.f
            .engine
            .save_correction(Correction {
                job_id: self.extraction.id,
                setup_id: self.extraction.setups[0].id,
                source_id: self.extraction.sources[scan].id,
                index,
                text: text.map(str::to_string),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }

    /// The name, or the role alone, given to *Speaker 1* in the first scan.
    fn name(&self, name: Option<&str>, role: Option<SpeakerRole>) {
        let label = || "Speaker 1".to_string();
        let names = name.map(|name| (label(), name.to_string()));
        let roles = role.map(|role| (label(), role));
        self.f
            .engine
            .save_speaker_names(
                self.extraction.id,
                SpeakerNames {
                    setup_id: self.extraction.setups[0].id,
                    source_id: self.extraction.sources[0].id,
                    names: names.into_iter().collect::<BTreeMap<_, _>>(),
                    roles: roles.into_iter().collect::<BTreeMap<_, _>>(),
                },
            )
            .unwrap_or_else(|e| panic!("{e}"));
    }

    /// How each text `job` read stands, and how many answers were read to tell it. What is told
    /// is what the text made anew says.
    fn stands(&self, job: &Job) -> (Vec<Freshness>, usize) {
        let before = self.read.load(Ordering::SeqCst);
        let states = self
            .f
            .engine
            .derived_states(job.id)
            .unwrap_or_else(|e| panic!("{e}"));
        let read = self.read.load(Ordering::SeqCst) - before;
        for (state, source) in states.iter().zip(&job.sources) {
            let from = &state.from;
            let now = self
                .f
                .engine
                .corrected_text(from.job_id, from.setup_id, from.source_id)
                .unwrap_or_else(|e| panic!("{e}"));
            let then = from.upstream_sha256.as_ref().unwrap_or(&source.sha256);
            let same = sha256_hex(now.as_bytes()) == *then;
            assert_eq!(state.freshness, if same { Current } else { Changed });
        }
        (states.iter().map(|s| s.freshness).collect(), read)
    }
}

#[tokio::test]
async fn a_text_is_made_again_only_when_what_it_is_made_from_changed() {
    let b = Bench::new().await;
    let analysis = b.analysis(b.frozen());
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 0));

    // Marked as reviewed, a role given: the document changes, its text does not.
    b.leave(0, 0, None);
    b.name(None, Some(SpeakerRole::Interviewer));
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 0));

    // A page corrected: its document's three pages are read, once, and the other's never.
    b.leave(0, 1, Some("Speaker 1: Bonjour."));
    assert_eq!(b.stands(&analysis), (vec![Changed, Current], 3));
    assert_eq!(b.stands(&analysis), (vec![Changed, Current], 0));
    b.name(Some("Awa"), None);
    assert_eq!(b.stands(&analysis), (vec![Changed, Current], 3));

    // The correction taken back: the name is on no line, so the text is the one frozen again.
    b.leave(0, 1, None);
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 3));
    b.name(None, None);
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 0));
}

#[tokio::test]
async fn a_text_frozen_before_its_making_was_kept_is_read_once() {
    let b = Bench::new().await;
    let mut frozen = b.frozen();
    for source in &mut frozen {
        let from = source.derived_from.as_mut();
        from.unwrap_or_else(|| panic!("lineage")).made_from = None;
    }
    let analysis = b.analysis(frozen);
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 5));
    assert_eq!(b.stands(&analysis), (vec![Current, Current], 0));
    b.leave(1, 0, Some("Cher Moussa,"));
    assert_eq!(b.stands(&analysis), (vec![Current, Changed], 2));
}

#[tokio::test]
async fn a_list_asks_only_for_the_documents_it_shows() {
    let b = Bench::new().await;
    let analysis = b.analysis(b.frozen());
    b.leave(0, 0, Some("Registre des arrivées"));
    b.leave(1, 0, Some("Cher Moussa,"));
    let before = b.read.load(Ordering::SeqCst);
    let shown = HashSet::from([analysis.sources[1].id]);
    let states =
        b.f.engine
            .derived_states_of(analysis.id, &shown)
            .unwrap_or_else(|e| panic!("{e}"));
    let told: Vec<_> = states.iter().map(|s| (s.source_id, s.freshness)).collect();
    assert_eq!(told, [(analysis.sources[1].id, Changed)]);
    assert_eq!(b.read.load(Ordering::SeqCst) - before, 2);
}

#[tokio::test]
async fn a_copy_with_pseudonyms_follows_the_text_it_was_made_from() {
    let b = Bench::new().await;
    let (setup, scan) = (b.extraction.setups[0].id, b.extraction.sources[1].id);
    let copy =
        b.f.engine
            .snapshot_pseudonymised(
                b.extraction.id,
                setup,
                scan,
                "copie.txt".into(),
                "Cher Informateur 1,".into(),
                "names".into(),
                BTreeMap::new(),
            )
            .unwrap_or_else(|e| panic!("{e}"));
    let analysis = b.analysis(vec![copy]);
    assert_eq!(b.stands(&analysis), (vec![Current], 0));
    b.leave(1, 0, Some("Cher Moussa,"));
    assert_eq!(b.stands(&analysis), (vec![Changed], 2));
}

#[tokio::test]
async fn a_page_read_since_changes_the_text() {
    let b = Bench::new().await;
    b.f.fake
        .fail(2, vec![ProviderError::InvalidRequest("no text".into())]);
    let scan = b.f.pdf("carnet.pdf", 3);
    let extraction = b.f.new_job(vec![scan], &["other-model"]);
    assert_eq!(b.f.run(extraction.id).await, JobStatus::CompletedWithErrors);
    let frozen = b.f.engine.snapshot(extraction.id, extraction.setups[0].id);
    let analysis = b.analysis(frozen.unwrap_or_else(|e| panic!("{e}")));
    assert_eq!(b.stands(&analysis), (vec![Current], 0));
    let mut events = b.f.engine.subscribe();
    b.f.engine
        .retry_failed(extraction.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        finished(&mut events, extraction.id).await,
        JobStatus::Completed
    );
    assert_eq!(b.stands(&analysis), (vec![Changed], 3));
}
