//! A model of the researcher's own server whose trial placed its text (#84): asked for its pages
//! in blocks with the prompt it was trained with, whatever was chosen in New job, its files
//! written with the text's places, and each job read as it was asked, whatever a later trial says.

use kalamu_catalog::{Catalog, OwnModel, OwnServers};
use kalamu_core::page_blocks::{INSTRUCTION, SYSTEM_PROMPT};
use kalamu_core::{Reach, ReadingTarget, RegionAsk, SetupOptions, TextRegion};

use super::own::{SERVER, servers};
use super::*;

/// What a page was asked with: the prompt, the request and the set-up's options.
type Asked = (String, String, SetupOptions);

/// A server that places its text where it is asked for blocks, as the provider reads them, and
/// writes the text alone otherwise.
#[derive(Default)]
struct Places {
    asked: Mutex<Vec<Asked>>,
}

impl Places {
    fn asked(&self) -> Vec<Asked> {
        self.asked.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }
}

#[async_trait]
impl Provider for Places {
    fn id(&self) -> ProviderId {
        ProviderId::new(SERVER)
    }

    fn needs_key(&self) -> bool {
        false
    }

    fn reach(&self) -> Reach {
        Reach::ThisComputer
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["image/png", "image/jpeg"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.asked.lock().unwrap_or_else(|p| p.into_inner()).push((
            request.prompt.to_string(),
            request.user_prompt.to_string(),
            request.options.clone(),
        ));
        let text = "Bamako, le 3 mai";
        Ok(ProcessOutput {
            text: text.into(),
            regions: if request.options.page_blocks {
                vec![TextRegion::block(0.1, 0.2, 0.4, 0.1, text)]
            } else {
                Vec::new()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["pages-only".into()])
    }
}

/// The catalogue with the server's model as a trial found it: placing its text, or not.
fn tried(places_text: bool) -> Catalog {
    let list = servers("http://localhost:8000/v1");
    let mut models: Vec<OwnModel> = list.servers[0].models.clone();
    models[0].places_text = places_text;
    models[0].input_per_mtok = Some(1.0);
    let mut server = list.servers[0].clone();
    server.models = models;
    Catalog::bundled().with_servers(&OwnServers {
        servers: vec![server],
    })
}

struct Bench {
    engine: Arc<Engine>,
    server: Arc<Places>,
    dir: tempfile::TempDir,
}

fn bench(places_text: bool) -> Bench {
    let store = Arc::new(SqliteStore::in_memory().unwrap_or_else(|_| panic!("store")));
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let server = Arc::new(Places::default());
    let engine = test_engine(
        store,
        vec![Fake::new(), server.clone()],
        tried(places_text),
        test_config(dir.path()),
    );
    Bench {
        engine,
        server,
        dir,
    }
}

/// A set-up of the server's model as New job sends one, with a prompt chosen for it.
fn setup() -> SetupRequest {
    SetupRequest {
        question_set: None,
        provider: ProviderId::new(SERVER),
        model: "pages-only".into(),
        preset_id: Some("text_extraction.handwritten".into()),
        label: None,
        options: Default::default(),
        merge: None,
    }
}

impl Bench {
    fn request(&self, file: &str) -> NewJob {
        let path = self.dir.path().join(file);
        let bytes = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
        std::fs::write(&path, bytes).unwrap_or_else(|_| panic!("write pdf"));
        NewJob {
            name: "Letters".into(),
            task: Task::TextExtraction,
            sources: vec![kalamu_media::inspect(&path, None).unwrap_or_else(|_| panic!("inspect"))],
            setups: vec![setup()],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![
                    ExportFormat::Txt,
                    ExportFormat::Alto,
                    ExportFormat::PageXml,
                    ExportFormat::SearchablePdf,
                ],
                ..Default::default()
            },
        }
    }

    async fn read(&self, file: &str) -> Job {
        let job = self
            .engine
            .create_job(self.request(file))
            .unwrap_or_else(|e| panic!("create job: {e}"));
        assert_eq!(run_to_end(&self.engine, job.id).await, JobStatus::Completed);
        self.engine
            .job(job.id)
            .unwrap_or_else(|e| panic!("job: {e}"))
    }

    /// The files written beside the source, by their endings.
    fn written(&self, stem: &str) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.dir.path())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|n| n.strip_prefix(&format!("{stem}.")).map(str::to_string))
            .filter(|n| n != "pdf" && n != "provenance.json")
            .collect();
        names.sort();
        names
    }
}

#[tokio::test]
async fn a_job_asks_for_blocks_and_writes_the_files_that_need_places() {
    let b = bench(true);
    let job = b.read("letters.pdf").await;
    // Its own prompt and temperature, whatever prompt was chosen.
    let asked = b.server.asked();
    assert_eq!(asked.len(), 1);
    let (prompt, request, options) = &asked[0];
    assert_eq!(
        (prompt.as_str(), request.as_str()),
        (SYSTEM_PROMPT, INSTRUCTION)
    );
    assert!(options.page_blocks);
    assert_eq!(options.temperature, Some(0.0));
    let frozen = &job.setups[0];
    assert_eq!(frozen.prompt.preset_id, None);
    assert_eq!(
        frozen.prompt.preset_name,
        "Pages in blocks (the model's own prompt)"
    );

    assert_eq!(b.engine.unplaced(&job), None);
    let written = b.written("letters");
    assert_eq!(
        written,
        ["alto.xml", "p0001.page.xml", "searchable.pdf", "txt"]
    );
    let alto = std::fs::read_to_string(b.dir.path().join("letters.alto.xml")).unwrap_or_default();
    assert!(alto.contains("CONTENT=\"Bamako,\""), "{alto}");
    let provenance: serde_json::Value = serde_json::from_slice(
        &std::fs::read(b.dir.path().join("letters.provenance.json")).unwrap_or_default(),
    )
    .unwrap_or_default();
    assert_eq!(provenance["prompt"]["text"], SYSTEM_PROMPT);
    assert_eq!(provenance["prompt"]["user_prompt"], INSTRUCTION);
}

/// The model tried again since: a job keeps the places it was read with, one read before the
/// trial showed any has none to write, and neither is asked again for the other's answer.
#[tokio::test]
async fn a_job_keeps_what_it_was_read_with_when_its_model_is_tried_again() {
    let b = bench(false);
    let before = b.read("before.pdf").await;
    assert_eq!(b.written("before"), ["txt"]);
    assert!(!before.setups[0].options.page_blocks);
    let (prompt, _, options) = b.server.asked().remove(0);
    assert_ne!(prompt, SYSTEM_PROMPT);
    assert_eq!(options.temperature, None);

    b.engine.set_catalog(tried(true));
    let left = |job: &Job| b.engine.unplaced(job).map(|u| u.setups);
    assert_eq!(left(&before), None, "no such format was kept in its choice");
    let mut wanted = before.clone();
    wanted.output.formats = vec![ExportFormat::Alto];
    assert_eq!(left(&wanted), Some(vec![before.setups[0].id]));
    // The same page again is another question, whose answer the cache does not hold.
    let after = b.read("before.pdf").await;
    assert_eq!(b.server.asked().len(), 2);
    assert!(after.setups[0].options.page_blocks);

    b.engine.set_catalog(tried(false));
    assert_eq!(left(&after), None, "its places are still there");
}

/// A set-up carried from a job to another model, or to the same one tried again, is asked as
/// its model is now: neither the blocks nor their temperature are left behind.
#[tokio::test]
async fn a_set_up_carried_elsewhere_leaves_the_blocks_behind() {
    let b = bench(true);
    let job = b.read("letters.pdf").await;
    b.engine.set_catalog(tried(false));
    let mut request = b.request("other.pdf");
    request.setups[0].options = job.setups[0].options.clone();
    request.output.formats = vec![ExportFormat::Txt];
    let carried = b
        .engine
        .create_job(request)
        .unwrap_or_else(|e| panic!("create job: {e}"));
    let options = &carried.setups[0].options;
    assert!(!options.page_blocks);
    assert_eq!(options.temperature, None);
    assert_ne!(carried.setups[0].prompt.text, SYSTEM_PROMPT);
    // Chosen by the researcher, a temperature stays.
    let mut request = b.request("third.pdf");
    request.setups[0].options.temperature = Some(0.7);
    request.output.formats = vec![ExportFormat::Txt];
    let chosen = b
        .engine
        .create_job(request)
        .unwrap_or_else(|e| panic!("create job: {e}"));
    assert_eq!(chosen.setups[0].options.temperature, Some(0.7));
}

/// A region read again with such a model is asked for as a page is.
#[tokio::test]
async fn a_region_is_read_again_in_blocks_too() {
    let b = bench(true);
    let job = b.read("letters.pdf").await;
    let ask = RegionAsk {
        id: "again".into(),
        job_id: job.id,
        source_id: job.sources[0].id,
        page: 1,
        half: None,
        x: 0.1,
        y: 0.1,
        width: 0.5,
        height: 0.2,
        region_id: String::new(),
        target: ReadingTarget::Nowhere,
        provider: ProviderId::new(SERVER),
        model: "pages-only".into(),
        preset_id: Some("text_extraction.handwritten".into()),
    };
    let reading = b
        .engine
        .ask_region_reading(ask)
        .await
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reading.answer.as_deref(), Some("Bamako, le 3 mai"));
    assert_eq!(reading.prompt.text, SYSTEM_PROMPT);
    let (_, request, options) = b.server.asked().remove(1);
    assert_eq!(request, INSTRUCTION);
    assert!(options.page_blocks);
}

/// A pipeline's record states the prompt its jobs send.
#[test]
fn a_pipeline_s_record_states_the_model_s_own_prompt() {
    let b = bench(true);
    let file = b
        .engine
        .pipeline_file(kalamu_prompts::Pipeline {
            id: String::new(),
            name: "Dictionary".into(),
            task: Task::TextExtraction,
            setups: vec![setup()],
            settings: Default::default(),
            formats: vec![ExportFormat::Alto],
            destination: Default::default(),
            updated_at: Timestamp(0),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let prompt = file.setups[0]
        .prompt
        .clone()
        .unwrap_or_else(|| panic!("no prompt"));
    assert_eq!(
        (prompt.preset_id, prompt.text.as_str()),
        (None, SYSTEM_PROMPT)
    );
    assert!(file.presets.is_empty(), "no preset of the researcher's");
    let md = file.to_markdown();
    assert!(
        md.contains("- Prompt: Pages in blocks (the model's own prompt)\n"),
        "{md}"
    );
    assert!(md.contains(INSTRUCTION));
}

/// The estimate counts the prompt sent: the one chosen for a model that takes it, the model's
/// own whatever was chosen for one read in blocks.
#[test]
fn the_estimate_counts_the_prompt_sent() {
    let price = |places_text: bool, preset: &str| {
        let b = bench(places_text);
        let mut request = b.request("letters.pdf");
        request.setups[0].preset_id = Some(preset.into());
        let estimate = b.engine.estimate(&EstimateRequest {
            task: request.task,
            sources: request.sources.clone(),
            setups: request.setups.clone(),
            sample_pages: None,
            sample_spread: false,
        });
        estimate.rows[0]
            .estimate
            .usd
            .unwrap_or_else(|| panic!("no price"))
    };
    let (manuscript, print) = ("text_extraction.handwritten", "text_extraction.printed");
    assert!((price(false, manuscript) - price(false, print)).abs() > 1e-9);
    assert!((price(true, manuscript) - price(true, print)).abs() < 1e-12);
    assert!((price(true, print) - price(false, print)).abs() > 1e-9);
}
