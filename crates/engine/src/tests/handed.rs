//! What a reviewed selection would give a saved pipeline (#671): the text of each result as it
//! stands now, recorded only once it is approved; a document's own file only while it is the one
//! that was added; what the pipeline takes and what is too long for it; and which changes make
//! it another version of itself.

use kalamu_catalog::CannotRun;
use kalamu_core::{CannotReadWhy, LanguageChoice, LanguageCode, Preparation};
use kalamu_prompts::Pipeline;

use super::*;
use crate::prepared_as;

fn ok<T, E: std::fmt::Display>(made: Result<T, E>) -> T {
    made.unwrap_or_else(|e| panic!("{e}"))
}

/// A saved analysis of the fake model with one of the ready-made prompts.
fn pipeline(preset: &str) -> Pipeline {
    Pipeline {
        id: "p1".into(),
        name: "Names".into(),
        task: Task::Analysis,
        setups: vec![SetupRequest {
            question_set: None,
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            preset_id: Some(preset.into()),
            label: None,
            options: Default::default(),
            merge: None,
        }],
        settings: Default::default(),
        formats: vec![ExportFormat::Txt],
        destination: OutputDestination::BesideSources,
        updated_at: Timestamp(0),
    }
}

impl Fixture {
    fn note(&self, name: &str, text: &str) -> SourceFile {
        let path = self.dir.path().join(name);
        ok(std::fs::write(&path, text));
        ok(kalamu_media::inspect(&path, None))
    }

    /// A picture `width` wide, another for each width.
    fn picture(&self, name: &str, width: u32) -> SourceFile {
        let path = self.dir.path().join(name);
        ok(image::RgbImage::new(width, 60).save(&path));
        ok(kalamu_media::inspect(&path, None))
    }
}

#[tokio::test]
async fn a_text_is_read_as_it_stands_and_recorded_only_when_it_is_kept() {
    let f = fixture();
    f.fake.fail(2, vec![ProviderError::blocked("refused"); 4]);
    let job = f.new_job(
        vec![f.pdf("registre.pdf", 3), f.pdf("vide.pdf", 1)],
        &["fake-model"],
    );
    f.run(job.id).await;
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    ok(f.engine.save_correction(kalamu_core::Correction {
        job_id: job.id,
        setup_id: setup,
        source_id: source,
        index: 0,
        text: Some("As I read it.".into()),
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    }));

    let gone = (JobId::new(), setup, source);
    let no_such_setup = (job.id, SetupId::new(), source);
    let asked = [(job.id, setup, source), gone, no_such_setup];
    let texts = ok(f.engine.result_texts(&asked));
    assert_eq!(texts.len(), 3);
    let Some(text) = &texts[0] else {
        panic!("a text that was read");
    };
    assert!(texts[1].is_none(), "a job deleted since gives nothing");
    assert!(texts[2].is_none());
    assert_eq!(text.missing(), [2], "the page not read is said");
    let read = ok(std::fs::read_to_string(&text.source.path));
    assert!(read.contains("As I read it."), "{read}");

    // Looked at twice it is the same text, under an id of its own each time.
    let again = ok(f.engine.result_texts(&asked[..1])).remove(0);
    let again = again.unwrap_or_else(|| panic!("read again"));
    assert_eq!(again.source.sha256, text.source.sha256);
    assert_ne!(again.source.id, text.source.id);

    // It is nobody's input until it is kept.
    let from = text.source.derived_from.clone();
    let snapshot = from.unwrap_or_else(|| panic!("derived")).snapshot_id;
    assert!(f.store.snapshot(&snapshot).is_err());
    ok(f.engine.keep_texts([text]));
    assert_eq!(ok(f.store.snapshot(&snapshot)).missing, [2]);
}

#[tokio::test]
async fn a_documents_own_file_is_given_only_while_it_is_the_one_added() {
    let f = fixture();
    let note = f.note("note.txt", "The strike of May 1932.");
    let own = ok(ok(f.engine.own_file(&note)).map_err(|w| w.as_str()));
    assert_eq!(own.sha256, note.sha256);
    assert_ne!(own.id, note.id, "a source of its own in the new job");
    assert!(!f.engine.file_changed(&note));

    ok(std::fs::write(&note.path, "Another text altogether."));
    assert_eq!(
        ok(f.engine.own_file(&note)).err(),
        Some(CannotReadWhy::FileChanged)
    );
    assert!(f.engine.file_changed(&note));
    ok(std::fs::remove_file(&note.path));
    assert_eq!(
        ok(f.engine.own_file(&note)).err(),
        Some(CannotReadWhy::FileMissing)
    );
    assert!(
        !f.engine.file_changed(&note),
        "one that is not there to look at is not said to have changed"
    );
}

#[tokio::test]
async fn a_document_of_photographs_is_each_of_them_as_it_is_prepared() {
    let f = fixture();
    let pages = [f.picture("f1.png", 40), f.picture("f2.png", 50)];
    let register = ok(f.engine.image_document("Register", &pages)).source;
    let own = ok(ok(f.engine.own_file(&register)).map_err(|w| w.as_str()));
    assert_eq!(prepared_as(&own), None);

    // Its second page turned since: the same photographs, read otherwise.
    let turned = Preparation {
        turns: 1,
        ..Default::default()
    };
    ok(f.engine.save_preparation(&register, 2, turned));
    let now = ok(ok(f.engine.own_file(&register)).map_err(|w| w.as_str()));
    assert_eq!(now.sha256, own.sha256);
    assert!(prepared_as(&now).is_some());

    // One of its photographs replaced.
    f.picture("f2.png", 70);
    assert_eq!(
        ok(f.engine.own_file(&register)).err(),
        Some(CannotReadWhy::FileChanged)
    );
    assert!(f.engine.file_changed(&register));
}

#[tokio::test]
async fn a_pipeline_takes_what_its_task_and_its_prompt_can_read() {
    let f = fixture();
    let sources = [
        f.note("note.txt", "The strike of May 1932."),
        f.pdf("lettre.pdf", 1),
    ];
    let names = pipeline("analysis.entities");
    assert_eq!(ok(f.engine.taken(&names, &sources)), [true, true]);
    assert!(!ok(f.engine.quotes(&names)));
    // A prompt that quotes what it reads needs a text.
    let evidence = pipeline("analysis.literature_evidence");
    assert_eq!(ok(f.engine.taken(&evidence, &sources)), [true, false]);
    assert!(ok(f.engine.quotes(&evidence)));
    // Where its results would go is not what keeps it from taking them.
    let mut new = NewJob::from_pipeline(&names, vec![sources[0].clone()]);
    assert!(!new.needs_folder());
    let link = f.engine.inspect_links(&["https://youtu.be/dQw4w9WgXcQ"]);
    new.sources = link.into_iter().flatten().collect();
    assert!(new.needs_folder(), "a video has no folder of its own");

    // A prompt deleted since keeps the pipeline from anything: said, not taken for a file it
    // does not read.
    let deleted = pipeline("mine.deleted");
    assert!(f.engine.taken(&deleted, &sources).is_err());
    assert!(f.engine.pipeline_as_it_stands(&deleted).is_err());
}

#[tokio::test]
async fn only_what_it_asks_makes_a_pipeline_another_version() {
    let f = fixture();
    let version = |p: &Pipeline| ok(f.engine.pipeline_as_it_stands(p)).version;
    let saved = pipeline("analysis.entities");
    let before = version(&saved);

    let mut elsewhere = saved.clone();
    elsewhere.name = "Names, renamed".into();
    elsewhere.formats = vec![ExportFormat::Json];
    elsewhere.destination = OutputDestination::Folder("results".into());
    elsewhere.updated_at = Timestamp(5);
    assert_eq!(version(&elsewhere), before);

    let mut asks = vec![pipeline("analysis.tone")];
    asks.push(saved.clone());
    asks[1].setups[0].model = "fake-model-2".into();
    asks.push(saved.clone());
    asks[2].setups[0].options.question = Some("Who struck?".into());
    asks.push(saved.clone());
    asks[3].settings.languages = LanguageChoice::Explicit(vec![LanguageCode::new("fr")]);
    asks.push(saved.clone());
    asks[4].settings.sample_pages = Some(2);
    let mut versions: Vec<String> = asks.iter().map(version).collect();
    versions.push(before);
    versions.sort();
    versions.dedup();
    assert_eq!(versions.len(), asks.len() + 1, "each asks otherwise");

    // Whom it sends to, and under which prompt.
    let stands = ok(f.engine.pipeline_as_it_stands(&saved));
    assert_eq!(stands.setups.len(), 1);
    assert!(stands.setups[0].leaves, "a company's service");
    assert_eq!(
        stands.setups[0].prompt_name,
        "People, places and organisations"
    );
    assert!(!stands.setups[0].combines);
}

#[tokio::test]
async fn a_model_that_cannot_run_is_named_once() {
    let f = fixture();
    let mut two = pipeline("analysis.entities");
    let mut other = two.setups[0].clone();
    other.provider = ProviderId::new("nobody");
    two.setups.push(other.clone());
    two.setups.push(other);
    let missing = f.engine.models_missing(&two);
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert_eq!(missing[0].provider, ProviderId::new("nobody"));
    assert_eq!(missing[0].why, CannotRun::Unavailable);
    assert!(!f.engine.leaves(&ProviderId::new("nobody")));
}
