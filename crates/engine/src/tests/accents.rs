//! A page whose accents a model wrote apart from some of their letters (#607): stored and written
//! with each letter in one character, its words still placed on the page.

use kalamu_core::{TextLine, TextRegion, TextWord};

use super::*;

const APART: &str = "o\u{323}\u{300}na\u{300} ro\u{301}, ẹ\u{300}kọ";
const JOINED: &str = "ọ\u{300}nà ró, ẹ\u{300}kọ";

/// Reads every page as the same three words, with where they sit.
struct Apart;

#[async_trait]
impl Provider for Apart {
    fn id(&self) -> ProviderId {
        ProviderId::new("fake")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        _request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        let words = APART.split(' ').enumerate().map(|(at, word)| TextWord {
            x: 0.1 + 0.2 * at as f32,
            y: 0.1,
            width: 0.15,
            height: 0.02,
            text: word.into(),
            confidence: None,
        });
        let line = TextLine {
            x: 0.1,
            y: 0.1,
            width: 0.6,
            height: 0.02,
            words: words.collect(),
        };
        let mut block = TextRegion::block(0.1, 0.1, 0.6, 0.02, APART);
        block.lines.push(line);
        Ok(ProcessOutput {
            text: APART.into(),
            regions: vec![block],
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["fake-model".into()])
    }
}

#[tokio::test]
async fn a_page_s_accents_are_stored_and_written_with_their_letters() {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![Arc::new(Apart)],
        kalamu_catalog::Catalog::bundled(),
        test_config(dir.path()),
    );
    let fixture = Fixture {
        engine: engine.clone(),
        fake: Fake::new(),
        store: store.clone(),
        dir,
    };
    let source = fixture.pdf("dictionnaire.pdf", 1);
    let job = fixture.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(fixture.run(job.id).await, JobStatus::Completed);

    let pieces = store.pieces(job.id).unwrap_or_default();
    let key = kalamu_core::CacheKey(pieces[0].cache_key.clone().unwrap_or_default());
    let stored = store.cached_result(&key).ok().flatten();
    assert_eq!(stored.map(|r| r.output.text).as_deref(), Some(JOINED));
    let written = std::fs::read_to_string(fixture.dir.path().join("dictionnaire.txt"));
    assert_eq!(written.unwrap_or_default().trim_end(), JOINED);
    let page = engine
        .page_regions(job.id, source.id, job.setups[0].id, 0)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(page.words.len(), 3);
    assert!(
        page.words.iter().all(|w| w.span.is_some()),
        "each in its place"
    );
}

#[test]
fn a_transcript_s_turns_and_speakers_follow_its_text() {
    let apart = || "Tolu\u{301}".to_string();
    let turn = kalamu_core::Segment {
        start_ms: 0,
        end_ms: 900,
        speaker: Some(apart()),
        text: apart(),
        cue: None,
    };
    let heard = ProcessOutput {
        text: apart(),
        segments: vec![turn],
        ..ProcessOutput::default()
    };
    let kept = crate::piece::finish(Task::AudioTranscription, heard);
    assert_eq!(kept.text, "Tolú");
    assert_eq!(kept.segments[0].text, "Tolú");
    assert_eq!(kept.segments[0].speaker.as_deref(), Some("Tolú"));
}
