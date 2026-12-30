//! `kalamu-cli projects search`, `meaning` and `themes` on a data folder of their own, with a
//! stand-in that reads pages and writes analyses, and stand-in embedders: the word search sends
//! nothing; a question, a preparation, an answer, a synthesis and a brief are refused without
//! consent (given for one run and never recorded) and for a project kept on this computer,
//! where a model on it still works. Never a live service.

use std::sync::Mutex;
use std::time::Duration;

use kalamu_core::test_support::FakeEmbedder;
use kalamu_core::{EmbedLimits, EmbeddingLog, FieldAnswer, FieldValue, ProjectId};
use kalamu_engine::{CrossPassage, NextInterviewRequest, ThemeSynthesisRequest};

use super::*;
use crate::projects::themes;

/// A company's service standing in for Gemini that reads PDF pages and writes analyses of
/// text, counting its calls.
pub(super) struct Reader {
    calls: AtomicU32,
    /// Answers only once this is put down, as a service that takes its time does.
    pub(super) held: AtomicBool,
    /// Asks the next call to come back after this long, once.
    pub(super) later: Mutex<Option<Duration>>,
}

#[async_trait::async_trait]
impl Provider for Reader {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(retry_after) = self.later.lock().unwrap().take() {
            return Err(ProviderError::RateLimited {
                retry_after: Some(retry_after),
                message: "slow down".into(),
            });
        }
        while self.held.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        // A brief's one part said: all of them empty, it would be refused.
        let brief = (request.analysis)
            .is_some_and(|schema| schema.fields.iter().any(|f| f.key == "follow_up_probes"));
        let probes = FieldAnswer {
            key: "follow_up_probes".into(),
            value: FieldValue::List(vec!["Who bought the salt?".into()]),
            reason: None,
            inferred: None,
            context: None,
        };
        Ok(ProcessOutput {
            text: format!("{} read a page about the market of Kankan", request.model),
            fields: Vec::from_iter(brief.then_some(probes)),
            usage: Usage {
                input_tokens: 1_000,
                output_tokens: 100,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into()])
    }
}

const LIMITS: EmbedLimits = EmbedLimits {
    texts: 4,
    chars: 4000,
};

pub(super) struct Set {
    pub(super) f: Folder,
    pub(super) reader: Arc<Reader>,
    pub(super) cloud: Arc<FakeEmbedder>,
    local: Arc<FakeEmbedder>,
}

impl Set {
    pub(super) fn new() -> Self {
        Self {
            f: Folder::new(),
            reader: Arc::new(Reader {
                calls: AtomicU32::new(0),
                held: AtomicBool::new(false),
                later: Mutex::new(None),
            }),
            cloud: Arc::new(FakeEmbedder::cloud("openai", LIMITS)),
            local: Arc::new(FakeEmbedder::local("local-llm", LIMITS)),
        }
    }

    /// A shell on the folder, as each command makes it: a new one is a new run.
    pub(super) fn shell(&self) -> Shell {
        let mut shell = Shell::assemble(
            self.f.data(),
            None,
            Wiring {
                providers: Some(vec![self.reader.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "k"), ("openai", "k")])),
            },
        )
        .unwrap();
        shell.embedders = vec![self.cloud.clone(), self.local.clone()];
        shell
    }

    pub(super) fn calls(&self) -> u32 {
        self.reader.calls.load(Ordering::SeqCst)
    }

    /// A project *Letters* with the letter read by a finished job tied to it.
    pub(super) async fn letters(&self, shell: &Shell) -> ProjectId {
        let code = commands::run(shell, self.f.run(true, None), OUT)
            .await
            .unwrap();
        assert_eq!(code, Code::Done);
        let job = shell.engine.jobs().unwrap()[0].id.to_string();
        ok(shell, &["new", "Letters"]);
        ok(shell, &["link", "letters", &job[..8]]);
        kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
            .list()
            .unwrap()[0]
            .project
            .id
    }
}

fn projects(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    said(shell, args, OUT)
}

fn said(shell: &Shell, args: &[&str], out: Out) -> Result<Code, CliError> {
    let cli = command_line(["projects"].iter().chain(args)).unwrap();
    let crate::Command::Projects(asked) = cli.command else {
        panic!("not a projects command");
    };
    crate::projects::dispatch(shell, asked, out)
}

pub(super) fn ok(shell: &Shell, args: &[&str]) {
    assert_eq!(projects(shell, args).unwrap(), Code::Done, "{args:?}");
}

pub(super) fn code(shell: &Shell, args: &[&str]) -> Code {
    match projects(shell, args) {
        Ok(code) => code,
        Err(e) => e.code(),
    }
}

/// The jobs whose text the search's index in the data folder holds.
pub(super) fn indexed(data: &std::path::Path) -> Vec<kalamu_core::JobId> {
    let index = kalamu_shell::search::index(data).unwrap();
    index.indexed_jobs().unwrap()
}

/// `delete` takes the job's text out of the search's index at once, as the app does, rather
/// than leaving it there until the next search or launch.
#[tokio::test(flavor = "multi_thread")]
async fn a_deleted_jobs_text_leaves_the_search_index() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    s.letters(&shell).await;
    ok(&shell, &["search", "letters", "kankan"]);
    let job = shell.engine.jobs().unwrap()[0].id;
    assert_eq!(indexed(&s.f.data()), [job]);

    let asked = crate::jobs::DeleteArgs {
        jobs: vec![job.to_string()],
        yes: true,
    };
    crate::jobs::delete(&shell, asked, OUT).await.unwrap();
    assert!(indexed(&s.f.data()).is_empty());
}

/// The vectors made of a picture or a recording itself leave with its document, however the
/// document goes: deleted, merged into another, or with its project.
#[tokio::test(flavor = "multi_thread")]
async fn a_documents_own_vectors_leave_with_it() {
    let s = Set::new();
    let shell = s.shell();
    let folder = s.f.data().join("photographs");
    std::fs::create_dir_all(&folder).unwrap();
    ok(&shell, &["new", "Photographs"]);
    for name in ["mosque", "market", "school", "station"] {
        let file = folder.join(format!("{name}.pdf"));
        std::fs::write(&file, kalamu_media::sample_pdf(&[(595.0, 842.0)], false)).unwrap();
        ok(&shell, &["add", "photographs", &file.to_string_lossy()]);
    }
    let documents = {
        let all = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
        let project = all.list().unwrap()[0].project.id;
        all.view(project).unwrap().documents
    };
    let ids: Vec<_> = documents.iter().map(|d| d.document.id).collect();
    assert_eq!(ids.len(), 4);
    let vectors = kalamu_shell::search::vectors(&s.f.data()).unwrap();
    let space = kalamu_core::EmbeddingSpace {
        provider: ProviderId::new("local-llm"),
        model: "embeddinggemma-2".into(),
        dimensions: 3,
    };
    let made = ids.iter().map(|id| kalamu_core::MediaVector {
        document_id: *id,
        sha256: "photograph".into(),
        kind: kalamu_core::MediaKind::Image,
        part: 0,
        of: 1,
        page: Some(1),
        start_ms: None,
        end_ms: None,
        vector: vec![1.0, 0.0, 0.0],
    });
    vectors
        .put_media(&space, &made.collect::<Vec<_>>())
        .unwrap();
    let held = || {
        let all = kalamu_shell::search::vectors(&s.f.data()).unwrap();
        all.media_stamps(&space, &ids).unwrap().len()
    };
    assert_eq!(held(), 4);

    ok(&shell, &["delete-documents", "photographs", "mosque"]);
    assert_eq!(held(), 3);
    ok(
        &shell,
        &["merge-documents", "photographs", "market", "school"],
    );
    assert_eq!(held(), 2);
    ok(&shell, &["delete", "photographs"]);
    assert_eq!(held(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_is_searched_its_index_prepared_and_rebuilt_sending_nothing() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    s.letters(&shell).await;
    let read = s.calls();

    ok(&shell, &["prepare-search", "letters"]);
    assert!(s.f.data().join("search.sqlite").exists());
    ok(&shell, &["search", "letters", "market", "of", "Kankan"]);
    ok(
        &shell,
        &[
            "search",
            "letters",
            "kankan",
            "market",
            "--mode",
            "near",
            "--near",
            "3",
            "--task",
            "text_extraction",
            "--review",
            "not-reviewed",
            "--all-results",
        ],
    );
    ok(&shell, &["rebuild-search-index"]);
    ok(
        &shell,
        &["search", "letters", "market", "--mode", "all-words"],
    );
    assert_eq!(code(&shell, &["search", "letters", "a"]), Code::Usage);
    assert_eq!(
        code(&shell, &["search", "nothing", "market"]),
        Code::NotFound
    );
    assert_eq!(
        code(&shell, &["search", "letters", "market", "--tag", "none"]),
        Code::NotFound
    );
    assert_eq!(s.calls(), read, "searching sends nothing");

    // What the search finds, as the app's search finds it.
    let opened = kalamu_shell::search::search(
        &shell.store,
        kalamu_shell::search::index(&s.f.data()).unwrap(),
        kalamu_shell::search::vectors(&s.f.data()).unwrap(),
    );
    let p = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .list()
        .unwrap()[0]
        .project
        .id;
    let view = opened
        .search(
            p,
            &kalamu_search::SearchRequest {
                query: "market of Kankan".into(),
                mode: kalamu_search::MatchMode::Phrase,
                near: 10,
                collection: None,
                tag: None,
                task: None,
                review: kalamu_search::ReviewFilter::Any,
                results: kalamu_search::ResultPolicy::Preferred,
                generated: false,
            },
            &|| false,
            &|_, _| {},
        )
        .unwrap();
    assert_eq!(view.matches, 3, "one on each page");
}

/// Two files read in one job by one set-up, their documents merged: each file's matches are a
/// result of its own, named by its file, for a person and in `--json`.
#[tokio::test(flavor = "multi_thread")]
async fn a_merged_document_s_matches_keep_the_file_they_are_in() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let verso = s.f.dir.path().join("verso.pdf");
    std::fs::write(
        &verso,
        kalamu_media::sample_pdf(&[(420.0, 595.0); 3], false),
    )
    .unwrap();
    let asked = RunAsked {
        files: vec![s.f.letter(), verso],
        ..s.f.run(true, None)
    };
    assert_eq!(commands::run(&shell, asked, OUT).await.unwrap(), Code::Done);
    let job = shell.engine.jobs().unwrap()[0].id.to_string();
    ok(&shell, &["new", "Letters"]);
    ok(&shell, &["link", "letters", &job[..8]]);
    ok(&shell, &["merge-documents", "letters", "verso", "letter"]);

    let search = async { code(&shell, &["search", "letters", "kankan"]) };
    let (ended, lines) = printed(search).await;
    assert_eq!(ended, Code::Done);
    let found: Vec<_> = lines
        .iter()
        .filter(|line| line["event"] == "search_document")
        .collect();
    let [line] = found.as_slice() else {
        panic!("one document: {lines:?}");
    };
    let results = line["document"]["results"].as_array().unwrap();
    let names: Vec<_> = results.iter().map(|r| &r["file_name"]).collect();
    assert_eq!(names, ["letter.pdf", "verso.pdf"]);
    assert_eq!(results[0]["job_id"], results[1]["job_id"]);
    assert_eq!(results[0]["setup_id"], results[1]["setup_id"]);
    assert_ne!(results[0]["source_id"], results[1]["source_id"]);
    for result in results {
        assert_eq!(result["hits"].as_array().unwrap().len(), 3);
    }

    // A person reads the file's name, on the search's lines and on the document's.
    let person = Out {
        json: false,
        said: false,
    };
    let search = async { said(&shell, &["search", "letters", "kankan"], person) };
    let (_, lines) = written(search).await;
    for file in ["letter.pdf", "verso.pdf"] {
        let named = format!(" › {file} [text_extraction]");
        assert!(lines.iter().any(|l| l.contains(&named)), "{lines:?}");
    }
    let page = async { said(&shell, &["document", "letters", "letter"], person) };
    let (_, lines) = written(page).await;
    for file in ["letter.pdf", "verso.pdf"] {
        let named = format!(") › {file}, 3/3 pieces");
        assert!(lines.iter().any(|l| l.contains(&named)), "{lines:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_theme_matrix_is_listed_and_written_where_asked() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    s.letters(&shell).await;
    ok(&shell, &["themes", "letters"]);
    let matrix = s.f.dir.path().join("matrix.xlsx");
    ok(
        &shell,
        &[
            "themes",
            "letters",
            "export-matrix",
            matrix.to_str().unwrap(),
        ],
    );
    assert!(matrix.exists() && matrix.with_extension("csv").exists());
    let quotations = s.f.dir.path().join("quotations.xlsx");
    ok(
        &shell,
        &[
            "themes",
            "letters",
            "export-quotations",
            quotations.to_str().unwrap(),
        ],
    );
    assert!(quotations.exists());
    // No analysis listed themes: none to synthesise or export alone.
    assert_eq!(
        code(
            &shell,
            &["themes", "letters", "synthesise", "trade", "--model", MODEL]
        ),
        Code::NotFound
    );
    assert_eq!(
        code(
            &shell,
            &[
                "themes",
                "letters",
                "export-quotations",
                quotations.to_str().unwrap(),
                "--theme",
                "trade"
            ]
        ),
        Code::NotFound
    );
    // The brief needs no theme: its estimate sends nothing.
    let read = s.calls();
    ok(
        &shell,
        &[
            "themes",
            "letters",
            "next-interview",
            "--model",
            MODEL,
            "--question",
            "How did trade change?",
            "--lead",
            "the caravans",
            "--estimate",
        ],
    );
    assert_eq!(s.calls(), read);
}

/// What a synthesis of *Trade* over two interviews sends.
pub(super) fn trade(project: ProjectId) -> ThemeSynthesisRequest {
    let passage = |doc: &str, quote: &str| CrossPassage {
        document_name: doc.into(),
        speaker: Some("Speaker 1".into()),
        turn: Some(3),
        quote: quote.into(),
        description: None,
    };
    ThemeSynthesisRequest {
        project_id: project,
        read_from: kalamu_engine::ReadFrom::Project,
        theme: "Trade".into(),
        passages: vec![
            passage("Interview 1", "the caravans came every spring"),
            passage("Interview 2", "salt was traded for gold"),
        ],
        language: None,
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
        counter_reading: false,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_synthesis_and_a_brief_go_through_the_engine_only_once_agreed_and_never_from_a_kept_project()
 {
    let s = Set::new();
    s.f.agree_in_settings();
    let setup = s.shell();
    let p = s.letters(&setup).await;
    drop(setup);
    // The researcher has not agreed to send to Gemini in the app.
    std::fs::write(s.f.data().join("settings.json"), "{}").unwrap();
    let shell = s.shell();
    let read = s.calls();

    // The estimate sends nothing; without consent nothing is sent either.
    assert_eq!(
        themes::synthesise(&shell, trade(p), true, false, OUT).unwrap(),
        Code::Done
    );
    let refused = themes::synthesise(&shell, trade(p), false, false, OUT).unwrap_err();
    assert_eq!(refused.code(), Code::Consent);
    assert!(refused.to_string().contains("--allow-send"), "{refused}");
    assert_eq!(s.calls(), read);
    // Agreed for this run: sent once through the engine, then taken from the cache.
    assert_eq!(
        themes::synthesise(&shell, trade(p), false, true, OUT).unwrap(),
        Code::Done
    );
    assert_eq!(s.calls(), read + 1);
    assert_eq!(
        themes::synthesise(&shell, trade(p), false, true, OUT).unwrap(),
        Code::Done
    );
    assert_eq!(s.calls(), read + 1, "the same synthesis is answered once");
    // Never recorded: Settings still hold no consent.
    assert!(
        kalamu_shell::settings::Settings::load(&s.f.data().join("settings.json"))
            .0
            .ai_consent
            .is_empty()
    );

    let brief = NextInterviewRequest {
        project_id: p,
        read_from: kalamu_engine::ReadFrom::Project,
        research_question: Some("How did trade change?".into()),
        guide: None,
        covered_themes: vec![("Trade".into(), 2)],
        absent_guide_themes: Vec::new(),
        unexplored_leads: vec!["the caravans".into()],
        language: None,
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
    };
    assert_eq!(
        themes::brief(&shell, brief.clone(), false, false, OUT)
            .unwrap_err()
            .code(),
        Code::Consent
    );
    assert_eq!(
        themes::brief(&shell, brief.clone(), false, true, OUT).unwrap(),
        Code::Done
    );
    assert_eq!(s.calls(), read + 2);

    // Kept on this computer: refused whatever was agreed, and nothing sent.
    ok(&shell, &["keep", "letters"]);
    let mut other = trade(p);
    other.theme = "Salt".into();
    let refused = themes::synthesise(&shell, other, false, true, OUT).unwrap_err();
    assert_eq!(refused.code(), Code::KeptHere);
    let mut again = brief;
    again.research_question = Some("Who traded?".into());
    assert_eq!(
        themes::brief(&shell, again, false, true, OUT)
            .unwrap_err()
            .code(),
        Code::KeptHere
    );

    // The same letters in a project that is not kept: refused there too, the estimate as the
    // call, in a sentence naming the document and the project that keeps it.
    let job = shell.engine.jobs().unwrap()[0].id.to_string();
    ok(&shell, &["new", "Presse"]);
    ok(&shell, &["link", "presse", &job[..8]]);
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let projects = projects.list().unwrap();
    let open = projects.iter().find(|p| p.project.name == "Presse");
    let open = open.unwrap().project.id;
    for estimate_only in [true, false] {
        let mut shared = trade(open);
        shared.theme = "Gold".into();
        let refused = themes::synthesise(&shell, shared, estimate_only, true, OUT).unwrap_err();
        assert_eq!(refused.code(), Code::KeptHere);
        assert!(
            refused
                .to_string()
                .contains("also in “Letters”, which is kept"),
            "{refused}"
        );
    }
    assert_eq!(s.calls(), read + 2);
}

#[test]
fn a_synthesis_sends_every_quotation_of_its_theme_as_the_app_does() {
    use kalamu_projects::{ThemeCell, ThemeOrigin, ThemeQuotation, ThemeRow};
    let quotation = |speakers: Vec<String>| ThemeQuotation {
        document_id: kalamu_core::DocumentId::new(),
        document_name: "Interview 1".into(),
        job_id: kalamu_core::JobId::new(),
        setup_id: kalamu_core::SetupId::new(),
        source_id: kalamu_core::SourceId::new(),
        field_key: "themes".into(),
        origin: ThemeOrigin::Guide,
        theme: "Trade".into(),
        description: Some("caravans".into()),
        words: "the caravans came".into(),
        speaker: Some("Speaker 1".into()),
        speakers,
        turn: 4,
        end_turn: None,
        start_ms: None,
        end_ms: None,
        anchor: kalamu_core::Anchor {
            part: 0,
            start: 0,
            end: 17,
        },
    };
    let row = ThemeRow {
        name: "Trade".into(),
        document_count: 1,
        quotation_count: 2,
        cells: [(
            kalamu_core::DocumentId::new(),
            ThemeCell {
                count: 2,
                origins: vec![ThemeOrigin::Guide],
                descriptions: Vec::new(),
                quotations: vec![
                    quotation(Vec::new()),
                    quotation(vec!["Awa".into(), "Moussa".into()]),
                ],
            },
        )]
        .into(),
    };
    let passages = kalamu_shell::themes::passages(&row);
    assert_eq!(passages.len(), 2);
    assert_eq!(passages[0].speaker.as_deref(), Some("Speaker 1"));
    assert_eq!(passages[1].speaker.as_deref(), Some("Awa, Moussa"));
    assert_eq!(passages[0].turn, Some(4));
    assert_eq!(passages[0].description.as_deref(), Some("caravans"));
}

/// The same choices make the same request from the command line as from the app, the language
/// included: with no `--language`, the interface's as Settings gives it, which the app sends;
/// so an answer asked in one is found in the cache by the other. The app's requests are those
/// its panels built in TypeScript before both shells built them in `crates/shell/src/themes.rs`.
#[test]
fn a_synthesis_and_a_brief_ask_what_the_app_asks_in_the_interfaces_language() {
    use kalamu_projects::ThemeMatrix;
    let f = Folder::new();
    std::fs::create_dir_all(f.data()).unwrap();
    std::fs::write(f.data().join("settings.json"), r#"{ "language": "fr" }"#).unwrap();
    let shell = f.shell();
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../crates/shell/src/fixtures/theme_requests.json"
    ))
    .unwrap();
    let matrix: ThemeMatrix = serde_json::from_value(fixture["matrix"].clone()).unwrap();
    let asked = &fixture["asked"];
    let text = |key: &str| asked[key].as_str().unwrap().to_string();
    // The app asked with Gemini's model of the fixture; the stand-in's catalogue names another.
    let app = |request: &str| {
        let mut request = fixture[request].clone();
        request["model"] = MODEL.into();
        request
    };
    let mut model = themes::ModelArgs {
        model: MODEL.into(),
        language: None,
        estimate: true,
        allow_send: false,
    };

    let synthesis = themes::synthesis_request(
        &shell,
        matrix.project_id,
        &matrix,
        &text("theme"),
        &model,
        true,
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&synthesis).unwrap(), app("synthesis"));
    // The leads typed one a line in the app, given one `--lead` each here.
    let brief = themes::brief_request(
        &shell,
        matrix.project_id,
        &matrix,
        &model,
        Some(text("research_question")),
        Some(text("guide")),
        vec!["les caravanes".into(), "  le sel  ".into()],
    )
    .unwrap();
    assert_eq!(serde_json::to_value(&brief).unwrap(), app("brief"));

    // A language asked wins.
    model.language = Some("Bambara".into());
    let synthesis = themes::synthesis_request(
        &shell,
        matrix.project_id,
        &matrix,
        &text("theme"),
        &model,
        true,
    )
    .unwrap();
    assert_eq!(synthesis.language.as_deref(), Some("Bambara"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_search_by_meaning_sends_only_what_was_agreed_for_the_run_and_records_no_consent() {
    let s = Set::new();
    s.f.agree_in_settings();
    let shell = s.shell();
    let p = s.letters(&shell).await;

    ok(&shell, &["meaning", "letters"]);
    // Nothing chosen: nothing to prepare.
    assert_eq!(
        code(&shell, &["meaning", "letters", "prepare"]),
        Code::Usage
    );
    ok(
        &shell,
        &[
            "meaning",
            "letters",
            "choose",
            "openai/text-embedding-3-small",
        ],
    );
    // A cloud model: refused without consent, the question too.
    assert_eq!(
        code(&shell, &["meaning", "letters", "prepare"]),
        Code::Consent
    );
    assert_eq!(
        code(&shell, &["meaning", "letters", "ask", "the market"]),
        Code::Consent
    );
    assert!(s.cloud.calls().is_empty());

    ok(&shell, &["meaning", "letters", "prepare", "--allow-send"]);
    let prepared = s.cloud.calls().len();
    assert!(prepared > 0);
    // Never recorded: the next run is asked again.
    let choice = shell.store.current_space(p).unwrap().unwrap();
    assert!(choice.consented_at.is_none());
    assert_eq!(
        code(&shell, &["meaning", "letters", "ask", "the market"]),
        Code::Consent
    );
    ok(
        &shell,
        &["meaning", "letters", "ask", "the market", "--allow-send"],
    );
    assert_eq!(s.cloud.calls().len(), prepared + 1, "the question embedded");
    ok(&shell, &["meaning", "letters", "neighbours", "letter.pdf"]);

    // An answer from the passages: its estimate sends nothing to the model writing it.
    let read = s.calls();
    ok(
        &shell,
        &[
            "meaning",
            "letters",
            "ask",
            "the market",
            "--allow-send",
            "--answer-with",
            MODEL,
            "--estimate",
        ],
    );
    assert_eq!(s.calls(), read);
    ok(
        &shell,
        &[
            "meaning",
            "letters",
            "ask",
            "the market",
            "--allow-send",
            "--answer-with",
            MODEL,
        ],
    );
    assert_eq!(s.calls(), read + 1);

    // Vectors removed only when asked to.
    assert_eq!(
        code(
            &shell,
            &["meaning", "letters", "remove", "text-embedding-3-small"]
        ),
        Code::Usage
    );
    ok(
        &shell,
        &[
            "meaning",
            "letters",
            "remove",
            "openai/text-embedding-3-small",
            "--yes",
        ],
    );

    // Kept on this computer: the cloud model is refused whatever the consent; the model on
    // this computer prepares and answers, nothing asked.
    ok(&shell, &["keep", "letters"]);
    let sent = s.cloud.calls().len();
    assert_eq!(
        code(&shell, &["meaning", "letters", "prepare", "--allow-send"]),
        Code::KeptHere
    );
    assert_eq!(
        code(
            &shell,
            &["meaning", "letters", "ask", "the market", "--allow-send"]
        ),
        Code::KeptHere
    );
    assert_eq!(s.cloud.calls().len(), sent);
    ok(
        &shell,
        &["meaning", "letters", "choose", "local-llm/embeddinggemma-2"],
    );
    ok(&shell, &["meaning", "letters", "prepare"]);
    ok(&shell, &["meaning", "letters", "ask", "the market"]);
    assert!(!s.local.calls().is_empty());
    assert_eq!(
        code(&shell, &["meaning", "letters", "choose", "nothing"]),
        Code::NotFound
    );
}
