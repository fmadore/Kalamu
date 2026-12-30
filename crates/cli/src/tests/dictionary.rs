//! `kalamu-cli projects dictionary`, `pseudonyms`, `describe` and `references` on a data folder
//! of their own: a project whose letter (a text file) an analysis listed names from, sorted as
//! the *Dictionary* tab sorts them; a model's proposals asked through the engine, refused
//! without consent and for a project kept on this computer, with the estimate first and the
//! job's ceiling set; a pseudonymised copy made, left as written in part and written to a file,
//! its replacements never in a project file; descriptions written, filled from a bibliography
//! file and taken back. Never a live service.

use kalamu_core::{
    AnalysisSchema, DocumentId, DocumentLink, Field, FieldAnswer, FieldKind, FieldValue, Job,
    JobId, JobSettings, JobStore, OutputSettings, PieceRef, PieceState, PieceStatus, ProjectId,
    ProjectStore, PromptSnapshot, Reach, Setup, SetupId, SetupOptions, SourceFile, StoredResult,
};
use kalamu_dictionary::DictionaryView;

use super::*;

/// The letter's words: two spellings of one man, and a woman.
const LETTER: &str = "Amadou Diallo wrote to Fatou Sow from Kankan. Signed: A. Diallo.";

/// A company's service standing in for Gemini that answers a request for proposals with one
/// group, the first two rows, counting its calls.
struct Proposer {
    id: &'static str,
    calls: AtomicU32,
}

fn answer(key: &str, value: FieldValue) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value,
        reason: None,
        inferred: None,
        context: None,
    }
}

#[async_trait::async_trait]
impl Provider for Proposer {
    fn id(&self) -> ProviderId {
        ProviderId::new(self.id)
    }

    fn reach(&self) -> Reach {
        if self.id == "gemini" {
            Reach::Cloud
        } else {
            Reach::ThisComputer
        }
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        _request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        let group = vec![
            answer("rows", FieldValue::List(vec!["R1".into(), "R2".into()])),
            answer("label", FieldValue::Text("Amadou Diallo".into())),
            answer("reason", FieldValue::Text("R1 and R2 are one man".into())),
            answer("certainty", FieldValue::Text("likely".into())),
        ];
        Ok(ProcessOutput {
            text: String::new(),
            fields: vec![answer("groups", FieldValue::Entries(vec![group]))],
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

struct Set {
    f: Folder,
    proposer: Arc<Proposer>,
    /// A model on this computer, as the catalogue lists it.
    here: Arc<Proposer>,
}

impl Set {
    fn new() -> Self {
        let f = Folder::new();
        std::fs::write(f.dir.path().join("letter.txt"), LETTER).unwrap();
        let proposer = |id| {
            Arc::new(Proposer {
                id,
                calls: AtomicU32::new(0),
            })
        };
        Self {
            f,
            proposer: proposer("gemini"),
            here: proposer("local-llm"),
        }
    }

    fn shell(&self) -> Shell {
        Shell::assemble(
            self.f.data(),
            None,
            Wiring {
                providers: Some(vec![self.proposer.clone(), self.here.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "k")])),
            },
        )
        .unwrap()
    }

    fn calls(&self) -> u32 {
        self.proposer.calls.load(Ordering::SeqCst)
    }

    fn path(&self, name: &str) -> String {
        self.f.dir.path().join(name).display().to_string()
    }

    /// A project *Letters* holding the letter, from which an analysis listed three names.
    fn letters(&self, shell: &Shell) -> (ProjectId, DocumentId) {
        ok(shell, &["new", "Letters"]);
        ok(shell, &["add", "letters", &self.path("letter.txt")]);
        let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
        let project = projects.list().unwrap()[0].project.id;
        let view = projects.view(project).unwrap();
        let document = &view.documents[0].document;
        analysis(
            shell,
            document.id,
            &document.source,
            &["Amadou Diallo", "A. Diallo", "Fatou Sow"],
        );
        (project, document.id)
    }
}

/// A finished analysis of `source` listing `people`, tied to `document`.
fn analysis(shell: &Shell, document: DocumentId, source: &SourceFile, people: &[&str]) {
    listed(shell, document, source, ("people", "People"), people);
}

/// A finished analysis of `source` whose one field, by its key and label, lists `names`, tied to
/// `document`.
fn listed(
    shell: &Shell,
    document: DocumentId,
    source: &SourceFile,
    (key, label): (&str, &str),
    names: &[&str],
) {
    let store = &shell.store;
    let schema = AnalysisSchema {
        fields: vec![Field {
            key: key.into(),
            label: label.into(),
            instructions: String::new(),
            kind: FieldKind::List { max: None },
            reason: false,
            no_dictionary: false,
            part: None,
        }],
    };
    let setup = Setup {
        id: SetupId::new(),
        label: MODEL.into(),
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
        prompt: PromptSnapshot {
            preset_id: None,
            preset_name: label.into(),
            template: String::new(),
            text: String::new(),
            user_prompt: String::new(),
            schema: Some(schema),
        },
        options: SetupOptions::default(),
        merge: None,
        pages_cap: None,
        windows: None,
    };
    let job = Job {
        id: JobId::new(),
        name: label.into(),
        task: Task::Analysis,
        created_at: Timestamp::now(),
        sources: vec![source.clone()],
        setups: vec![setup.clone()],
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Completed,
    };
    store.create_job(&job).unwrap();
    let result = format!("{}-{}-{}", job.id, setup.id, source.id);
    store
        .put_result(&StoredResult {
            cache_key: result.clone(),
            provider: ProviderId::new("gemini"),
            model: MODEL.into(),
            output: ProcessOutput {
                fields: vec![answer(
                    key,
                    FieldValue::List(names.iter().map(|n| n.to_string()).collect()),
                )],
                ..ProcessOutput::default()
            },
            request: Vec::new(),
            cost_usd: Some(0.01),
            duration_ms: 1,
            created_at: Timestamp::now(),
            read_on: None,
        })
        .unwrap();
    store
        .upsert_piece(&PieceState {
            job_id: job.id,
            setup_id: setup.id,
            source_id: source.id,
            index: 0,
            piece: PieceRef::page(1),
            status: PieceStatus::Done,
            cache_key: Some(result),
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp::now(),
            alone: false,
        })
        .unwrap();
    store
        .put_link(&DocumentLink {
            document_id: document,
            job_id: job.id,
            source_id: source.id,
            linked_at: Timestamp::now(),
        })
        .unwrap();
}

fn projects(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    let cli = command_line(["projects"].iter().chain(args)).unwrap();
    let crate::Command::Projects(asked) = cli.command else {
        panic!("not a projects command");
    };
    crate::projects::dispatch(shell, asked, OUT)
}

fn ok(shell: &Shell, args: &[&str]) {
    assert_eq!(projects(shell, args).unwrap(), Code::Done, "{args:?}");
}

fn code(shell: &Shell, args: &[&str]) -> Code {
    match projects(shell, args) {
        Ok(code) => code,
        Err(e) => e.code(),
    }
}

fn dict(shell: &Shell) -> kalamu_dictionary::Dictionary {
    let store = shell.store.clone();
    kalamu_dictionary::Dictionary::new(store.clone(), store.clone(), store)
}

fn view(shell: &Shell, project: ProjectId) -> DictionaryView {
    dict(shell).view(project, None).unwrap()
}

fn label_of(view: &DictionaryView, form: &str) -> Option<(String, bool)> {
    view.rows
        .iter()
        .find(|r| r.forms.iter().any(|f| f.form == form))
        .map(|r| (r.label.clone(), r.reviewed))
}

#[tokio::test(flavor = "multi_thread")]
async fn the_dictionarys_rows_are_merged_renamed_reviewed_kept_apart_split_and_exported() {
    let s = Set::new();
    let shell = s.shell();
    let (p, _) = s.letters(&shell);
    ok(&shell, &["dictionary", "letters"]);
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "list",
            "--field",
            "People",
            "--to-review",
        ],
    );
    assert_eq!(view(&shell, p).rows.len(), 3);
    // A row is named by its label in any case; one no row answers to is not found.
    assert_eq!(
        code(&shell, &["dictionary", "letters", "evidence", "fatou sow"]),
        Code::Done
    );
    assert_eq!(
        code(&shell, &["dictionary", "letters", "evidence", "Moussa"]),
        Code::NotFound
    );
    assert_eq!(
        code(
            &shell,
            &["dictionary", "letters", "list", "--field", "places"]
        ),
        Code::NotFound
    );

    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "merge",
            "Amadou Diallo",
            "a. diallo",
        ],
    );
    let after = view(&shell, p);
    assert_eq!(after.rows.len(), 2);
    assert_eq!(
        label_of(&after, "A. Diallo"),
        Some(("Amadou Diallo".into(), true))
    );
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "relabel",
            "a. diallo",
            "Amadou Diallo (trader)",
        ],
    );
    assert_eq!(
        label_of(&view(&shell, p), "A. Diallo").unwrap().0,
        "Amadou Diallo (trader)"
    );
    ok(&shell, &["dictionary", "letters", "reviewed", "Fatou Sow"]);
    assert!(label_of(&view(&shell, p), "Fatou Sow").unwrap().1);
    ok(
        &shell,
        &["dictionary", "letters", "reviewed", "Fatou Sow", "--undo"],
    );
    assert!(!label_of(&view(&shell, p), "Fatou Sow").unwrap().1);

    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "apart",
            "Fatou Sow",
            "Amadou Diallo (trader)",
        ],
    );
    assert_eq!(
        view(&shell, p)
            .rows
            .iter()
            .map(|r| r.apart.len())
            .sum::<usize>(),
        2
    );
    // Rows kept apart are not merged.
    assert_eq!(
        code(
            &shell,
            &["dictionary", "letters", "merge", "Fatou Sow", "A. Diallo"]
        ),
        Code::Usage
    );
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "apart",
            "Fatou Sow",
            "A. Diallo",
            "--undo",
        ],
    );
    assert!(view(&shell, p).rows.iter().all(|r| r.apart.is_empty()));

    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "split",
            "Amadou Diallo (trader)",
            "a. diallo",
        ],
    );
    assert_eq!(
        label_of(&view(&shell, p), "A. Diallo").unwrap().0,
        "A. Diallo"
    );

    let file = s.path("Letters dictionary.json");
    ok(&shell, &["dictionary", "letters", "export", &file]);
    let json = std::fs::read_to_string(&file).unwrap();
    assert!(json.contains("Fatou Sow"), "{json}");
    assert!(s.f.dir.path().join("Letters dictionary.xlsx").exists());
    assert!(s.f.dir.path().join("Letters dictionary.csv").exists());
}

/// The same names listed in two fields are proposed in each, and each proposal answers to a
/// reference of its own (#648).
#[tokio::test(flavor = "multi_thread")]
async fn the_same_names_in_two_fields_are_two_proposals_with_a_reference_each() {
    let s = Set::new();
    let shell = s.shell();
    let (p, document) = s.letters(&shell);
    let projects_of = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let source = projects_of.view(p).unwrap().documents[0]
        .document
        .source
        .clone();
    let names = ["Amadou Diallo", "A. Diallo", "Fatou Sow"];
    listed(&shell, document, &source, ("authors", "Authors"), &names);
    for field in ["people", "authors"] {
        let ask = ["dictionary", "letters", "propose", "--field", field];
        let how = ["--model", MODEL, "--allow-send"];
        ok(&shell, &[&ask[..], &how].concat());
    }

    let cli = command_line(["projects", "dictionary", "letters", "proposals"]).unwrap();
    let crate::Command::Projects(asked) = cli.command else {
        panic!("not a projects command");
    };
    let (_, lines) = printed(async { crate::projects::dispatch(&shell, asked, OUT) }).await;
    let reference = |field: &str| -> String {
        let own = lines
            .iter()
            .find(|l| l["event"] == "proposal" && l["proposal"]["namespace"] == field)
            .unwrap_or_else(|| panic!("none in {field}: {lines:?}"));
        own["reference"].as_str().unwrap().to_owned()
    };
    assert_ne!(reference("people"), reference("authors"));
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "proposals",
            "dismiss",
            &reference("authors"),
        ],
    );
    let proposals = dict(&shell).proposals(p).unwrap().proposals;
    let dismissed: Vec<_> = proposals
        .iter()
        .filter(|x| x.dismissed)
        .map(|x| x.namespace.as_str())
        .collect();
    assert_eq!((proposals.len(), dismissed), (2, vec!["authors"]));
}

/// A long field of a project kept on this computer can be asked of a model on it, in as many
/// requests as that model needs to read it: the job was refused, as a text too long. It waits
/// here for its model, which this folder does not hold.
#[tokio::test(flavor = "multi_thread")]
async fn a_long_field_is_asked_of_a_model_on_this_computer_in_several_requests() {
    let s = Set::new();
    let shell = s.shell();
    let (p, letter) = s.letters(&shell);
    let names: Vec<String> = (0..900)
        .map(|n| format!("Moussa Ouédraogo of quarter {n} in the town of Ouahigouya"))
        .collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let source = projects.view(p).unwrap().documents[0]
        .document
        .source
        .clone();
    analysis(&shell, letter, &source, &names);
    ok(&shell, &["keep", "letters"]);
    let propose = ["dictionary", "letters", "propose", "--model", "gemma-4-e4b"];
    assert_eq!(code(&shell, &propose), Code::Error);
    let requests = dict(&shell).proposals(p).unwrap().requests;
    assert_eq!((requests[0].groups, requests[0].answered), (6, 0));
    assert_eq!(s.calls() + s.here.calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn proposals_are_asked_through_the_engine_only_once_agreed_and_never_from_a_kept_project() {
    let s = Set::new();
    let shell = s.shell();
    let (p, _) = s.letters(&shell);
    let propose = |extra: &[&str]| {
        let mut args = vec!["dictionary", "letters", "propose", "--model", MODEL];
        args.extend_from_slice(extra);
        code(&shell, &args)
    };

    // The estimate sends nothing and makes no job.
    assert_eq!(propose(&["--estimate"]), Code::Done);
    assert_eq!(s.calls(), 0);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1, "only the analysis");
    // Without consent nothing is made or sent, and consent given for a run is never recorded.
    assert_eq!(propose(&[]), Code::Consent);
    assert_eq!(shell.engine.jobs().unwrap().len(), 1);
    assert_eq!(s.calls(), 0);

    assert_eq!(propose(&["--allow-send", "--ceiling", "0.5"]), Code::Done);
    assert_eq!(s.calls(), 1);
    assert!(!s.f.data().join("settings.json").exists());
    let job = shell
        .engine
        .jobs()
        .unwrap()
        .into_iter()
        .find(|j| j.name == "Dictionary: merges in People")
        .expect("the request's job");
    assert_eq!(shell.engine.job_ceiling(job.id).unwrap(), Some(0.5));

    // Its proposal listed, then accepted through the same merge as by hand.
    let proposals = dict(&shell).proposals(p).unwrap();
    assert_eq!(proposals.requests.len(), 1);
    let [proposal] = proposals.proposals.as_slice() else {
        panic!("not one proposal: {proposals:?}");
    };
    ok(&shell, &["dictionary", "letters", "proposals"]);
    let named = format!("people\u{1f}{}", proposal.key);
    let reference: String = kalamu_core::fingerprint::sha256_hex(named.as_bytes())
        .chars()
        .take(6)
        .collect();
    ok(
        &shell,
        &["dictionary", "letters", "proposals", "dismiss", &reference],
    );
    assert!(dict(&shell).proposals(p).unwrap().proposals[0].dismissed);
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "proposals",
            "dismiss",
            &reference,
            "--undo",
        ],
    );
    ok(
        &shell,
        &["dictionary", "letters", "proposals", "accept", &reference],
    );
    assert_eq!(view(&shell, p).rows.len(), 2);
    let request = &proposals.requests[0].id;
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "proposals",
            "forget",
            &request[..8],
        ],
    );
    assert!(dict(&shell).proposals(p).unwrap().requests.is_empty());

    // Kept on this computer: refused whatever was agreed, before anything is made or sent.
    ok(&shell, &["keep", "letters"]);
    let jobs = shell.engine.jobs().unwrap().len();
    assert_eq!(propose(&["--allow-send"]), Code::KeptHere);
    assert_eq!(propose(&["--estimate"]), Code::KeptHere);
    assert_eq!(shell.engine.jobs().unwrap().len(), jobs);
    assert_eq!(s.calls(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pseudonymised_copy_is_made_left_in_part_and_written_and_its_table_stays_out_of_a_project_file()
 {
    let s = Set::new();
    let shell = s.shell();
    let (p, _) = s.letters(&shell);
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "merge",
            "Amadou Diallo",
            "A. Diallo",
        ],
    );
    ok(
        &shell,
        &["pseudonyms", "letters", "set", "Amadou Diallo", "Person 1"],
    );
    // A replacement that is one of the names it replaces is refused.
    assert_eq!(
        code(
            &shell,
            &["pseudonyms", "letters", "set", "Fatou Sow", "fatou sow"]
        ),
        Code::Usage
    );
    ok(&shell, &["pseudonyms", "letters", "suggest", "Person"]);
    assert_eq!(
        dict(&shell).suggest_replacement(p, "Person").unwrap(),
        "Person 2"
    );
    ok(&shell, &["pseudonyms", "letters"]);
    ok(
        &shell,
        &["pseudonyms", "letters", "copy", "letter", "--names"],
    );

    let copy = s.path("letter-pseudonymised.txt");
    ok(
        &shell,
        &["pseudonyms", "letters", "export", "letter", &copy],
    );
    assert_eq!(
        std::fs::read_to_string(&copy).unwrap(),
        "Person 1 wrote to Fatou Sow from Kankan. Signed: Person 1."
    );
    // The second name left as written, then the copy is written with it.
    ok(&shell, &["pseudonyms", "letters", "leave", "letter", "1"]);
    ok(
        &shell,
        &["pseudonyms", "letters", "export", "letter", &copy],
    );
    assert_eq!(
        std::fs::read_to_string(&copy).unwrap(),
        "Person 1 wrote to Fatou Sow from Kankan. Signed: A. Diallo."
    );
    // A copy that is no longer the one shown is refused.
    assert_eq!(
        code(
            &shell,
            &[
                "pseudonyms",
                "letters",
                "export",
                "letter",
                &copy,
                "--made-with",
                "0000"
            ]
        ),
        Code::Usage
    );
    assert_eq!(
        code(&shell, &["pseudonyms", "letters", "leave", "letter", "7"]),
        Code::NotFound
    );
    ok(
        &shell,
        &["pseudonyms", "letters", "leave", "letter", "1", "--undo"],
    );

    let table = s.path("replacements.xlsx");
    ok(&shell, &["pseudonyms", "letters", "table", &table]);
    assert!(std::fs::metadata(&table).unwrap().len() > 0);
    let csv = std::fs::read_to_string(s.f.dir.path().join("replacements.csv")).unwrap();
    assert!(csv.contains("Person 1"), "{csv}");

    // A project file carries the dictionary's entries, never their replacements.
    let file = s.path("Letters.kalamu");
    ok(&shell, &["save", "letters", &file]);
    ok(&shell, &["open", &file]);
    let opened = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
        .list()
        .unwrap()
        .into_iter()
        .find(|x| x.project.id != p)
        .unwrap()
        .project
        .id;
    assert_eq!(dict(&shell).replacement_count(opened).unwrap(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_surname_still_in_a_copy_is_replaced_too() {
    let s = Set::new();
    let shell = s.shell();
    s.letters(&shell);
    ok(
        &shell,
        &["pseudonyms", "letters", "set", "Amadou Diallo", "Person 1"],
    );
    let copy = s.path("letter-pseudonymised.txt");
    let written = |shell: &Shell| {
        ok(shell, &["pseudonyms", "letters", "export", "letter", &copy]);
        std::fs::read_to_string(&copy).unwrap()
    };
    ok(&shell, &["pseudonyms", "letters", "copy", "letter"]);
    assert!(written(&shell).ends_with("Signed: A. Diallo."));

    ok(
        &shell,
        &["pseudonyms", "letters", "also", "Amadou Diallo", "Diallo"],
    );
    assert!(written(&shell).ends_with("Signed: A. Person 1."));
    // Taken out again as any spelling is.
    ok(
        &shell,
        &["dictionary", "letters", "split", "Amadou Diallo", "Diallo"],
    );
    assert!(written(&shell).ends_with("Signed: A. Diallo."));
    // Only beside a name that is replaced.
    assert_eq!(
        code(
            &shell,
            &["pseudonyms", "letters", "also", "Fatou Sow", "Sow"]
        ),
        Code::Usage
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn descriptions_are_written_and_filled_from_a_bibliography_then_taken_back() {
    let s = Set::new();
    let shell = s.shell();
    let (p, d) = s.letters(&shell);
    let description = |shell: &Shell| {
        kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone())
            .view(p)
            .unwrap()
            .documents
            .into_iter()
            .find(|r| r.document.id == d)
            .unwrap()
            .document
    };
    ok(
        &shell,
        &[
            "describe",
            "letters",
            "letter",
            "--set",
            "site=Kankan",
            "--set",
            "Interview-Number=1",
        ],
    );
    let written = description(&shell).source_description;
    assert_eq!(
        written
            .get(&kalamu_core::DescriptionField::Site)
            .map(String::as_str),
        Some("Kankan")
    );
    assert_eq!(written.len(), 2);
    ok(
        &shell,
        &[
            "describe",
            "letters",
            "letter",
            "--clear",
            "interview_number",
        ],
    );
    assert_eq!(description(&shell).source_description.len(), 1);
    assert_eq!(
        code(
            &shell,
            &["describe", "letters", "letter", "--set", "colour=red"]
        ),
        Code::Usage
    );
    ok(
        &shell,
        &[
            "describe",
            "letters",
            "--shared",
            "--set",
            "repository=Archives nationales",
        ],
    );
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    assert_eq!(projects.view(p).unwrap().project.source_defaults.len(), 1);
    ok(&shell, &["describe", "letters", "letter"]);

    let bib = s.path("letters.bib");
    std::fs::write(
        &bib,
        "@letter{diallo1950,\n  title = {Letter to Fatou Sow},\n  author = {Diallo, Amadou},\n  \
         year = {1950},\n  file = {letter.txt:files/1/letter.txt:text/plain}\n}\n",
    )
    .unwrap();
    ok(&shell, &["references", "letters", "read", &bib]);
    // Read only: nothing written.
    assert_eq!(description(&shell).title, "letter");
    let undo = s.path("filled.json");
    ok(
        &shell,
        &["references", "letters", "fill", &bib, "--undo-file", &undo],
    );
    let filled = description(&shell);
    assert_eq!(filled.title, "Letter to Fatou Sow");
    assert_eq!(
        filled
            .source_description
            .get(&kalamu_core::DescriptionField::Creator)
            .map(String::as_str),
        Some("Diallo, Amadou")
    );
    let kept = filled.reference.clone().unwrap();
    assert_eq!(kept.key.as_deref(), Some("diallo1950"));
    assert_eq!(kept.csl["type"], "personal_communication");
    // The part already written is kept.
    assert_eq!(
        filled
            .source_description
            .get(&kalamu_core::DescriptionField::Site)
            .map(String::as_str),
        Some("Kankan")
    );
    ok(&shell, &["references", "letters", "unfill", &undo]);
    let back = description(&shell);
    assert_eq!(back.title, "letter");
    assert_eq!(back.source_description.len(), 1);
    assert_eq!(back.reference, None);
    ok(
        &shell,
        &["references", "letters", "fill", &bib, "--undo-file", &undo],
    );
    ok(
        &shell,
        &["references", "letters", "forget", "Letter to Fatou Sow"],
    );
    assert_eq!(description(&shell).reference, None);
    assert_eq!(
        code(&shell, &["references", "letters", "unfill", &bib]),
        Code::Usage
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_row_is_given_a_translation_and_the_glossary_is_written_as_run_reads_it() {
    let s = Set::new();
    let shell = s.shell();
    let (p, _) = s.letters(&shell);
    let file = s.path("glossary.txt");
    let translate = |rest: &[&str]| {
        let args: Vec<&str> = ["dictionary", "letters", "translate"]
            .iter()
            .chain(rest)
            .copied()
            .collect();
        code(&shell, &args)
    };
    assert_eq!(
        translate(&["Amadou Diallo", "Amadu Jallow", "--into", "en"]),
        Code::Done
    );
    assert_eq!(
        translate(&["Amadou Diallo", "x", "--into", "no-such"]),
        Code::Usage
    );
    ok(
        &shell,
        &[
            "dictionary",
            "letters",
            "glossary",
            "--into",
            "en",
            "--out",
            &file,
        ],
    );
    let written = std::fs::read_to_string(&file).unwrap_or_default();
    assert_eq!(written, "Amadou Diallo = Amadu Jallow\n");
    ok(&shell, &["dictionary", "letters", "list"]);
    assert_eq!(
        translate(&["Amadou Diallo", "--none", "--into", "en"]),
        Code::Done
    );
    assert_eq!(dict(&shell).glossary(p, "en").unwrap_or_default(), "");
    ok(
        &shell,
        &["dictionary", "letters", "glossary", "--into", "en"],
    );
}
