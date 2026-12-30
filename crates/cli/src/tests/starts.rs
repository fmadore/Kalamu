//! `kalamu-cli interview`, `projects screen` and `projects pseudonyms analyse`, made by the
//! engine as the app's two starts make them: the set-up, the question and the themes, the
//! name, the project the job is tied to; each refused for a project kept on this computer and
//! without consent before any job is made or any text sent, priced alone with `--dry-run`, and
//! stopped at its ceiling. Never a live service.

use kalamu_core::{Job, ProgressEvent, ProjectId, Reach};

use super::*;
use crate::{Command, projects, starts};

/// A company's service standing in for Gemini, or the models of this computer, that reads a PDF's
/// pages and a text alike, and keeps all it was sent as text.
struct Reader {
    id: &'static str,
    calls: AtomicU32,
    sent: std::sync::Mutex<Vec<String>>,
    /// Whether it answers no call for now.
    waits: AtomicBool,
}

impl Reader {
    fn new(id: &'static str) -> Arc<Self> {
        Arc::new(Self {
            id,
            calls: AtomicU32::new(0),
            sent: Default::default(),
            waits: AtomicBool::new(false),
        })
    }
}

#[async_trait::async_trait]
impl Provider for Reader {
    fn id(&self) -> ProviderId {
        ProviderId::new(self.id)
    }

    fn reach(&self) -> Reach {
        match self.id {
            "gemini" => Reach::Cloud,
            _ => Reach::ThisComputer,
        }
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
        let mut sent = vec![request.prompt, request.user_prompt];
        let document = kalamu_core::structured::tagged_document(request.input);
        if request.input.mime == "text/plain" {
            sent.push(&document);
        }
        self.sent.lock().unwrap().push(sent.join("\n"));
        until(|| !self.waits.load(Ordering::SeqCst)).await;
        Ok(ProcessOutput {
            text: "Moussa Traoré and the market women lent each other money.".into(),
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

/// A data folder whose letter was read by *Letters* and tied to the project *Entretiens*.
struct Set {
    /// Holds the data folder for as long as the shell uses it.
    f: Folder,
    reader: Arc<Reader>,
    shell: Shell,
    first: Job,
    project: ProjectId,
}

impl Set {
    async fn new() -> Self {
        let f = Folder::new();
        let reader = Reader::new("gemini");
        let shell = Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![reader.clone(), Reader::new("local-llm")]),
                keys: Arc::new(CliKeys::given(&[("gemini", "k")])),
            },
        )
        .unwrap();
        commands::run(&shell, f.run(true, None), OUT).await.unwrap();
        let first = shell
            .engine
            .job(shell.engine.jobs().unwrap()[0].id)
            .unwrap();
        let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
        let project = projects.create("Entretiens", "").unwrap().id;
        projects.link_job(project, first.id, None).unwrap();
        Self {
            f,
            reader,
            shell,
            first,
            project,
        }
    }

    fn calls(&self) -> u32 {
        self.reader.calls.load(Ordering::SeqCst)
    }

    fn projects(&self) -> kalamu_projects::Projects {
        kalamu_projects::Projects::new(self.shell.store.clone(), self.shell.store.clone())
    }

    fn keep_here(&self) {
        self.projects().set_kept_here(self.project, true).unwrap();
    }

    /// The jobs made after the first, newest first.
    fn made(&self) -> Vec<Job> {
        self.shell
            .engine
            .jobs()
            .unwrap()
            .into_iter()
            .filter(|j| j.id != self.first.id)
            .map(|j| self.shell.engine.job(j.id).unwrap())
            .collect()
    }

    /// Whether the job is tied to the project, as the app's Start ties it.
    fn tied(&self, job: &Job) -> bool {
        self.tied_to(self.project, job)
    }

    fn tied_to(&self, project: ProjectId, job: &Job) -> bool {
        self.projects()
            .view(project)
            .unwrap()
            .jobs
            .contains(&job.id)
    }

    /// Runs the command line's words, as a script types them.
    async fn cli(&self, words: &[&str]) -> Result<Code, CliError> {
        let parsed =
            command_line(words).unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
        match parsed.command {
            Command::Interview(asked) => starts::interview_of_job(&self.shell, *asked, OUT).await,
            Command::Projects(asked) => projects::dispatch(&self.shell, asked, OUT),
            _ => panic!("not a command these tests run"),
        }
    }
}

fn first_eight(job: &Job) -> String {
    job.id.to_string()[..8].to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_interview_is_analysed_as_the_app_makes_it_and_tied_to_its_project() {
    let s = Set::new().await;
    let job = first_eight(&s.first);
    let before = s.calls();
    let words = [
        "interview",
        &job,
        "--project",
        "Entretiens",
        "--question",
        "  Market women and credit. ",
        "--theme",
        "Savings groups",
        "--theme",
        "Family",
        "--counter-reading",
        "--ceiling",
        "5",
    ];
    // Without consent, nothing is made or sent.
    let refused = s.cli(&words).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert!(s.made().is_empty() && s.calls() == before);
    // The estimate alone makes nothing.
    let mut dry = words.to_vec();
    dry.push("--dry-run");
    assert_eq!(s.cli(&dry).await.unwrap(), Code::Done);
    assert!(s.made().is_empty() && s.calls() == before);

    let mut sent = words.to_vec();
    sent.push("--allow-send");
    s.cli(&sent).await.unwrap();
    let made = s.made();
    let [analysis] = made.as_slice() else {
        panic!("one analysis made: {made:?}");
    };
    assert_eq!(analysis.task, Task::Analysis);
    assert_eq!(analysis.name, "Interview analysis: letter");
    let setup = &analysis.setups[0];
    assert_eq!(
        setup.prompt.preset_id.as_deref(),
        Some(kalamu_core::INTERVIEW_PRESET)
    );
    assert_eq!(
        setup.options.question.as_deref(),
        Some("Market women and credit.")
    );
    assert_eq!(
        setup.options.themes.as_deref(),
        Some("Savings groups\nFamily")
    );
    assert!(setup.options.counter_reading);
    assert_eq!(s.shell.engine.job_ceiling(analysis.id).unwrap(), Some(5.0));
    assert!(s.tied(analysis), "tied to the project it was made for");
    assert!(s.calls() > before, "the transcript was sent");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_interview_of_a_project_kept_here_is_refused_whatever_the_consent() {
    let s = Set::new().await;
    s.keep_here();
    let before = s.calls();
    let job = first_eight(&s.first);
    let refused = s.cli(&["interview", &job, "--allow-send"]).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(s.made().is_empty());
    assert_eq!(s.calls(), before);
}

/// Analysed on this computer for a project kept there, an interview becomes its document: what was
/// already sending its text to a company stops.
#[tokio::test(flavor = "multi_thread")]
async fn an_interview_made_a_kept_projects_document_stops_what_was_sending_it() {
    let s = Set::new().await;
    let kept = s.projects().create("Kept", "").unwrap().id;
    s.projects().set_kept_here(kept, true).unwrap();
    let job = first_eight(&s.first);
    let (cloud, before) = (["interview", &job, "--allow-send"], s.calls());
    let here = "gemma-4-e4b";
    let here = ["interview", &job, "--project", "Kept", "--model", here];
    s.reader.waits.store(true, Ordering::SeqCst);
    let after = async {
        until(|| s.calls() > before).await;
        let mut events = s.shell.engine.subscribe();
        let analysed = s.cli(&here).await;
        s.reader.waits.store(false, Ordering::SeqCst);
        let said = std::iter::from_fn(|| events.try_recv().ok());
        let stopping = said.filter_map(|event| match event {
            ProgressEvent::JobPausing { job_id } => Some(job_id),
            _ => None,
        });
        (analysed, stopping.collect::<Vec<_>>())
    };
    let (_, (analysed, stopped)) = tokio::join!(s.cli(&cloud), after);
    analysed.unwrap();
    let made = s.made();
    let sending = made.iter().find(|job| !s.tied_to(kept, job)).unwrap();
    assert_eq!((made.len(), stopped), (2, vec![sending.id]));
}

#[tokio::test(flavor = "multi_thread")]
async fn only_an_interview_prompt_or_a_kept_description_analyses_an_interview() {
    let s = Set::new().await;
    let job = first_eight(&s.first);
    let refused = s
        .cli(&["interview", &job, "--prompt", "screening", "--allow-send"])
        .await;
    assert!(
        matches!(
            &refused,
            Err(CliError::Usage(_)) | Err(CliError::NotFound(_))
        ),
        "a ready-made prompt that is not an interview's is refused: {refused:?}"
    );
    assert!(s.made().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_project_is_screened_for_a_question_and_the_job_tied_to_it() {
    let s = Set::new().await;
    let before = s.calls();
    let words = [
        "projects",
        "screen",
        "Entretiens",
        "--question",
        "  Market women  ",
    ];
    let refused = s.cli(&words).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert!(s.made().is_empty() && s.calls() == before);
    let mut sent = words.to_vec();
    sent.extend(["--allow-send", "--ceiling", "2"]);
    s.cli(&sent).await.unwrap();
    let made = s.made();
    let [screening] = made.as_slice() else {
        panic!("one screening made: {made:?}");
    };
    let setup = &screening.setups[0];
    assert_eq!(
        setup.prompt.preset_id.as_deref(),
        Some(kalamu_core::SCREENING_PRESET)
    );
    assert_eq!(setup.options.question.as_deref(), Some("Market women"));
    assert_eq!(screening.name, "Market women");
    assert_eq!(s.shell.engine.job_ceiling(screening.id).unwrap(), Some(2.0));
    assert!(s.tied(screening));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_screening_of_a_project_kept_here_is_refused_and_sends_nothing() {
    let s = Set::new().await;
    s.keep_here();
    let before = s.calls();
    let refused = s
        .cli(&[
            "projects",
            "screen",
            "Entretiens",
            "--question",
            "Credit",
            "--allow-send",
        ])
        .await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(s.made().is_empty());
    assert_eq!(s.calls(), before);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pseudonymised_copy_is_analysed_as_a_text_of_its_own() {
    let s = Set::new().await;
    let before = s.calls();
    let words = [
        "projects",
        "pseudonyms",
        "Entretiens",
        "analyse",
        "letter.pdf",
        "--check-identifiers",
    ];
    let refused = s.cli(&words).await;
    assert!(matches!(refused, Err(CliError::Consent(_))), "{refused:?}");
    assert_eq!(s.calls(), before);
    let mut sent = words.to_vec();
    sent.push("--allow-send");
    s.cli(&sent).await.unwrap();
    let made = s.made();
    let [check] = made.as_slice() else {
        panic!("one check made: {made:?}");
    };
    assert_eq!(
        check.setups[0].prompt.preset_id.as_deref(),
        Some(kalamu_core::QUASI_IDENTIFIERS_PRESET)
    );
    // The copy is a text of its own, named as the app names it.
    assert!(
        check.sources[0].file_name.contains("pseudonymised"),
        "{:?}",
        check.sources[0].file_name
    );
    assert!(s.tied(check));
    // Kept on this computer, the copy is refused before anything is sent.
    s.keep_here();
    let again = s.calls();
    let refused = s.cli(&sent).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert_eq!(s.calls(), again);
}

/// Every file under `folder`, each as its name and what it holds.
fn files_of(folder: &Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let holds = std::fs::read(entry.path()).unwrap_or_default();
        out.push((name, String::from_utf8_lossy(&holds).into_owned()));
    }
    out
}

/// A document named after the person who speaks in it, its file too: what a model is sent of its
/// pseudonymised copy, and all that is written about it, names the person nowhere.
#[tokio::test(flavor = "multi_thread")]
async fn a_pseudonymised_copy_goes_out_and_is_written_about_without_the_persons_name() {
    let s = Set::new().await;
    let named = |text: &str| {
        let text = text.to_lowercase();
        ["moussa", "traor"].iter().any(|n| text.contains(n))
    };
    let store = s.shell.store.clone();
    kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store)
        .set_replacement(
            s.project,
            "people",
            &kalamu_dictionary::Item::Form {
                form: "Moussa Traoré".into(),
            },
            Some("Person 1"),
        )
        .unwrap();

    // One document read by a model, one a text file nothing has read.
    let folder = s.f.dir.path().join("Entretiens");
    std::fs::create_dir(&folder).unwrap();
    let scan = folder.join("Moussa Traoré, 3 mars.pdf");
    std::fs::copy(s.f.letter(), &scan).unwrap();
    let transcript = folder.join("mtraore_1998.txt");
    std::fs::write(
        &transcript,
        "Moussa Traoré: I kept the savings group's book.",
    )
    .unwrap();
    let mut read = s.f.run(true, None);
    (read.files, read.out) = (vec![scan.clone()], Some(folder.join("read")));
    commands::run(&s.shell, read, OUT).await.unwrap();
    let by_pages = s.made()[0].id;
    s.projects().link_job(s.project, by_pages, None).unwrap();
    let transcript = transcript.display().to_string();
    s.cli(&["projects", "add", "Entretiens", &transcript])
        .await
        .unwrap();
    let documents = |s: &Set| s.projects().view(s.project).unwrap().documents.len();
    assert_eq!(documents(&s), 3);

    for (document, called) in [
        ("Moussa Traoré, 3 mars", "Person 1, 3 mars-pseudonymised"),
        ("mtraore_1998", "Person 1-pseudonymised"),
    ] {
        let (sent, before) = (s.reader.sent.lock().unwrap().len(), files_of(&folder).len());
        let words = ["projects", "pseudonyms", "Entretiens", "analyse", document];
        s.cli(&[&words[..], &["--check-identifiers", "--allow-send"]].concat())
            .await
            .unwrap();
        let analysis = s.made().remove(0);
        assert_eq!(analysis.sources[0].file_name, format!("{called}.txt"));
        assert!(!named(&analysis.name), "{}", analysis.name);
        for sent in &s.reader.sent.lock().unwrap()[sent..] {
            assert!(
                sent.contains(&format!("<document name=\"{called}")),
                "{sent}"
            );
            assert!(!named(sent), "{sent}");
        }
        // The results lie beside the original, as any result does.
        let written: Vec<_> = files_of(&folder)
            .into_iter()
            .filter(|(name, _)| name.starts_with("Person 1"))
            .collect();
        assert!(files_of(&folder).len() > before && !written.is_empty());
        for (name, holds) in &written {
            assert!(!named(holds), "{name}: {holds}");
        }
        let provenance = written
            .iter()
            .find(|(name, _)| name.ends_with(".provenance.json"))
            .map(|(_, holds)| serde_json::from_str::<serde_json::Value>(holds).unwrap())
            .unwrap();
        assert_eq!(provenance["source"]["pseudonymised"], true);
        assert_eq!(
            provenance["documents"][0]["project_id"],
            s.project.to_string()
        );
        // It is the document's analysis, not a document of its own.
        assert!(s.tied(&analysis));
        assert_eq!(documents(&s), 3);
        for (name, _) in written {
            std::fs::remove_file(folder.join(name)).unwrap();
        }
    }
}
