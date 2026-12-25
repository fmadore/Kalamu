//! Words of a page in letters of an alphabet that its languages do not use (#607): named in the
//! review and among the job's warnings, from what is stored, until they are corrected or the page
//! is marked reviewed.

use kalamu_core::{Alphabet, LanguageChoice, LanguageCode, OtherLetters, ResultWarning};

use super::*;
use crate::warnings::to_check;
use crate::{NewJob, Warned};

const PAGE: &str = "Adulterate, v.t. dáлары; bàjẹ́. Ọ̀rọ̀ yìí wà ní èdè Yorùbá, tí a túmọ̀ sí èdè \
                    Gẹ̀ẹ́sì fún àwọn akẹ́kọ̀ọ́ (۲).";

/// Reads every page as the same few words, two of them with letters that are not Yoruba's.
struct Slips;

#[async_trait]
impl Provider for Slips {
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
        Ok(ProcessOutput {
            text: PAGE.into(),
            warnings: vec![ResultWarning::BadTimestamps],
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["fake-model".into()])
    }
}

fn slipped() -> Vec<OtherLetters> {
    let of = |alphabet, word: &str| OtherLetters {
        alphabet,
        words: vec![word.into()],
        more: 0,
    };
    vec![of(Alphabet::Cyrillic, "dáлары"), of(Alphabet::Arabic, "۲")]
}

/// A job that reads two pages in `languages`, run to its end.
async fn read_in(languages: LanguageChoice) -> (Fixture, Job) {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let engine = test_engine(
        store.clone(),
        vec![Arc::new(Slips)],
        kalamu_catalog::Catalog::bundled(),
        test_config(dir.path()),
    );
    let f = Fixture {
        engine: engine.clone(),
        fake: Fake::new(),
        store,
        dir,
    };
    let job = engine
        .create_job(NewJob {
            name: "Dictionnaire".into(),
            task: Task::TextExtraction,
            sources: vec![f.pdf("dictionnaire.pdf", 2)],
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: kalamu_core::JobSettings {
                languages,
                ..Default::default()
            },
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    (f, job)
}

#[tokio::test]
async fn the_words_are_named_until_they_are_corrected_or_the_page_is_reviewed() {
    let yoruba = LanguageChoice::Explicit(vec![LanguageCode::new("yo"), LanguageCode::new("en")]);
    let (f, job) = read_in(yoruba).await;
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    let named = |index: u32| -> Vec<OtherLetters> {
        let views = f.engine.source_pieces(job.id, source).unwrap_or_default();
        let view = views.into_iter().find(|v| v.index == index);
        view.map(|v| v.other_letters).unwrap_or_default()
    };
    assert_eq!([named(0), named(1)], [slipped(), slipped()]);

    // Each page's, after what was noticed on its answer.
    let warned = || -> Vec<(u32, Warned)> {
        let warnings = f.engine.job_warnings(job.id).unwrap_or_default();
        warnings.into_iter().map(|w| (w.index, w.warning)).collect()
    };
    let noticed = || Warned::Answer(ResultWarning::BadTimestamps);
    assert_eq!(
        warned(),
        [
            (0, noticed()),
            (0, Warned::OtherLetters(slipped())),
            (1, noticed()),
            (1, Warned::OtherLetters(slipped())),
        ]
    );

    let keep = |index: u32, text: Option<String>, reviewed: bool| -> Vec<OtherLetters> {
        let kept = f.engine.save_correction_shown(Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: source,
            index,
            text,
            fields: None,
            reviewed,
            updated_at: Timestamp::now(),
        });
        kept.unwrap_or_else(|e| panic!("{e}")).other_letters
    };
    // One word corrected leaves the other to check; both, none.
    let half = PAGE.replace("dáлары", "dálare");
    assert_eq!(keep(0, Some(half.clone()), false), slipped()[1..]);
    assert_eq!(named(0), slipped()[1..]);
    assert_eq!(keep(0, Some(half.replace('۲', "2")), false), []);
    assert_eq!(warned().iter().filter(|(index, _)| *index == 0).count(), 1);
    // The correction taken back, the model's words are the page's again.
    assert_eq!(keep(0, None, false), slipped());
    // A page marked as reviewed was read, whatever it holds, until it is marked as not reviewed.
    assert_eq!(keep(1, None, true), []);
    assert_eq!(named(1), []);
    assert_eq!(keep(1, None, false), slipped());
}

#[tokio::test]
async fn a_text_that_is_not_the_source_s_own_and_unknown_languages_name_less() {
    // With the language detected, only the word that mixes two alphabets is sure.
    let (f, job) = read_in(LanguageChoice::Auto).await;
    let views = f.engine.source_pieces(job.id, job.sources[0].id);
    let views = views.unwrap_or_default();
    assert_eq!(views[0].other_letters.len(), 1);
    assert_eq!(views[0].other_letters[0].words, ["dáлары"]);
    // A translation or an analysis may write a word of the source in its own letters.
    for (task, named) in [
        (Task::TextExtraction, 1),
        (Task::AudioTranscription, 1),
        (Task::TextCorrection, 1),
        (Task::Translation, 0),
        (Task::Analysis, 0),
        (Task::Contents, 0),
    ] {
        let job = Job {
            task,
            ..job.clone()
        };
        assert_eq!(to_check(&job, None, Some(PAGE)).len(), named, "{task:?}");
    }
}
