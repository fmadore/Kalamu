//! `projects continue`: a saved pipeline run on the documents kept (#671), through the engine
//! and the project's own records, by a stand-in for Gemini that answers the question, reads the
//! pages and analyses the texts. The project holds a document of each sort: kept by the
//! thresholds or by hand, set aside, undecided, one the question could not be answered for, one
//! read twice, one nothing was read of, and a text file.

use std::sync::Mutex;

use kalamu_core::decision::{Decision, Probabilities};
use kalamu_core::{
    DocumentId, Handoff, HandoffDocument, InputFrom, Job, JobId, Outcome, ProjectId, TagDecision,
};
use kalamu_projects::Projects;
use serde_json::Value;

use super::*;
use crate::Command;

mod changed;
mod mixed;
mod named;
mod next;
mod refusals;
mod stopped;

const PROJECT: &str = "Box 1932";
const PIPELINE: &str = "Summaries";
const QUESTION: &str = "Does this page speak of a strike?";
const QUESTIONS: &str = r#"{
  "format": "kalamu-questions",
  "version": 1,
  "question_sets": [
    { "name": "Strikes",
      "questions": [
        { "key": "strike", "instructions": "Does this page speak of a strike?",
          "kind": { "type": "yes_no" } }
      ] }
  ]
}"#;

/// The documents, each with how likely the model finds that it speaks of a strike; none for one
/// Google's filters refuse.
const PAGES: [(&str, Option<f64>); 7] = [
    ("kept.png", Some(0.95)),
    ("hand.png", Some(0.05)),
    ("aside.png", Some(0.10)),
    ("waiting.png", Some(0.50)),
    ("refused.png", None),
    ("twice.png", Some(0.95)),
    ("unread.png", Some(0.95)),
];
/// A text file among them, kept too.
const NOTE: &str = "The strike of May 1932, noted by hand.";

/// Gemini's place taken by a model that does each task, what it is sent kept.
struct Reads {
    seen: Mutex<Vec<(Task, String, String)>>,
}

impl Reads {
    /// The texts sent to be analysed, sorted, without the heading each page starts with.
    fn analysed(&self) -> Vec<String> {
        let seen = self.seen.lock().unwrap();
        let mut texts: Vec<String> = seen
            .iter()
            .filter(|(task, _, _)| *task == Task::Analysis)
            .map(|(_, _, text)| text.replace("--- Page 1 ---\n\n", ""))
            .collect();
        texts.sort();
        texts
    }

    fn calls(&self) -> usize {
        self.seen.lock().unwrap().len()
    }
}

#[async_trait::async_trait]
impl Provider for Reads {
    fn id(&self) -> ProviderId {
        ProviderId::new("gemini")
    }

    fn accepted_inputs(&self, _task: Task) -> &'static [&'static str] {
        &["application/pdf", "image/png", "image/jpeg", "text/plain"]
    }

    async fn process(
        &self,
        _key: &ApiKey,
        request: ProcessRequest<'_>,
    ) -> Result<ProcessOutput, ProviderError> {
        // A picture is sent under a name of its page: `kept` is what they share.
        let sent_as = &request.input.file_name;
        let page = PAGES
            .iter()
            .find(|(name, _)| sent_as.starts_with(name.trim_end_matches(".png")));
        let file = page.map_or(sent_as.clone(), |(name, _)| name.to_string());
        let sent = String::from_utf8_lossy(&request.input.bytes).into_owned();
        let read = {
            let mut seen = self.seen.lock().unwrap();
            seen.push((request.task, file.clone(), sent.clone()));
            seen.iter()
                .filter(|(task, name, _)| *task == request.task && *name == file)
                .count()
        };
        let usage = Usage {
            input_tokens: 1_000,
            output_tokens: 100,
            ..Usage::default()
        };
        let mut out = ProcessOutput {
            usage,
            ..ProcessOutput::default()
        };
        match request.task {
            Task::QuickDecision => {
                let yes = page
                    .map_or(Some(0.95), |(_, yes)| *yes)
                    .ok_or_else(|| ProviderError::blocked("PROHIBITED_CONTENT"))?;
                out.decisions = vec![Decision {
                    key: "strike".into(),
                    answer: Probabilities::YesNo { yes },
                }];
            }
            Task::TextExtraction if file == "unread.png" => {
                return Err(ProviderError::blocked("PROHIBITED_CONTENT"));
            }
            Task::TextExtraction => out.text = format!("{file}, reading {read}"),
            _ => {
                out.text = serde_json::json!({ "summary": format!("About {sent}") }).to_string();
                return kalamu_core::structured::finish(
                    out,
                    request.analysis.expect("asked for fields"),
                );
            }
        }
        Ok(out)
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec![MODEL.into(), "gemini-decision-2".into()])
    }
}

/// The project as the researcher left it, every decision made.
struct Desk {
    f: Folder,
    model: Arc<Reads>,
    shell: Shell,
    project: ProjectId,
    /// The job that read the pages into text, and the one that read `twice.png` again.
    readings: [JobId; 2],
}

/// The fields of the analysis the pipeline makes.
const FIELDS: &str = r#"[{ "label": "Summary", "kind": { "type": "text" } }]"#;

impl Desk {
    async fn new() -> Self {
        let f = Folder::new();
        let at = |name: &str| f.dir.path().join(name);
        // Each a picture of its own: the same one twice would be answered from the cache.
        for (width, (name, _)) in (800..).step_by(20).zip(PAGES) {
            let mut png = Vec::new();
            image::DynamicImage::ImageRgb8(image::RgbImage::new(width, 1100))
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .unwrap();
            std::fs::write(at(name), png).unwrap();
        }
        std::fs::write(at("note.txt"), NOTE).unwrap();
        std::fs::write(at("questions.json"), QUESTIONS).unwrap();
        std::fs::write(at("fields.json"), FIELDS).unwrap();
        std::fs::write(at("ask.md"), "Sum up the document.").unwrap();
        let model = Arc::new(Reads {
            seen: Mutex::new(Vec::new()),
        });
        let shell = Self::shell_of(&f, &model);
        let project = Projects::new(shell.store.clone(), shell.store.clone())
            .create(PROJECT, "")
            .unwrap()
            .id;
        let mut desk = Self {
            f,
            model,
            shell,
            project,
            readings: [JobId::new(), JobId::new()],
        };
        let ask = desk.path("ask.md");
        let fields = desk.path("fields.json");
        desk.done(&[
            "prompts", "new", "--name", "Sum up", "--task", "analysis", "--from", &ask, "--fields",
            &fields,
        ])
        .await;
        desk.pipeline("txt", &[]).await;

        let everything: Vec<PathBuf> = PAGES
            .iter()
            .map(|(name, _)| desk.at(name))
            .chain([desk.at("note.txt")])
            .collect();
        let mut asked = RunAsked {
            files: everything,
            ..desk.reading()
        };
        asked.pipeline = String::new();
        asked.choices.task = Some("quick-decision".into());
        asked.choices.questions_file = Some(desk.at("questions.json"));
        let sorted = desk.read(asked).await;
        // Kept by hand first: the thresholds leave it as it is.
        desk.done(&["projects", "decide", PROJECT, "keep", "hand.png"])
            .await;
        desk.done(&[
            "decide",
            &sorted.to_string()[..8],
            "--question",
            "strike",
            "--keep-at",
            "0.8",
            "--set-aside-below",
            "0.3",
        ])
        .await;

        let pages = PAGES.iter().map(|(name, _)| desk.at(name)).collect();
        let first = desk
            .read(RunAsked {
                files: pages,
                ..desk.reading()
            })
            .await;
        // Read again with another line of vocabulary, or the cache would answer.
        let mut again = RunAsked {
            files: vec![desk.at("twice.png")],
            ..desk.reading()
        };
        again.pipeline = String::new();
        again.choices.task = Some("text-extraction".into());
        again.choices.models = vec![MODEL.into()];
        again.choices.reasoning = vec!["high".into()];
        let second = desk.read(again).await;
        desk.readings = [first, second];
        // Added since, and asked nothing.
        std::fs::write(desk.at("later.txt"), "A letter found later.").unwrap();
        let later = desk.path("later.txt");
        desk.done(&["projects", "add", PROJECT, &later]).await;
        desk
    }

    /// *Summaries*, saved: *Sum up* asked of each text, its answers written as `format`.
    async fn pipeline(&mut self, format: &str, more: &[&str]) {
        let mut words = vec!["pipelines", "new", "--name", PIPELINE, "--task", "analysis"];
        words.extend(["--model", MODEL, "--prompt", "Sum up", "--format", format]);
        words.extend_from_slice(more);
        self.done(&words).await;
    }

    fn shell_of(f: &Folder, model: &Arc<Reads>) -> Shell {
        f.agree_in_settings();
        Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![model.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap()
    }

    fn at(&self, name: &str) -> PathBuf {
        self.f.dir.path().join(name)
    }

    fn path(&self, name: &str) -> String {
        self.at(name).display().to_string()
    }

    /// The pages read into text by the saved pipeline *Letters*.
    fn reading(&self) -> RunAsked {
        RunAsked {
            pipeline: "letters".into(),
            out: Some(self.f.results()),
            ..RunAsked::default()
        }
    }

    /// Runs `asked` and ties its job to the project.
    async fn read(&self, asked: RunAsked) -> JobId {
        let before: Vec<JobId> = self.jobs();
        commands::run(&self.shell, asked, OUT).await.unwrap();
        let job = self
            .jobs()
            .into_iter()
            .find(|j| !before.contains(j))
            .unwrap();
        self.projects().link_job(self.project, job, None).unwrap();
        job
    }

    fn jobs(&self) -> Vec<JobId> {
        let jobs = self.shell.engine.jobs().unwrap();
        jobs.into_iter().map(|j| j.id).collect()
    }

    fn projects(&self) -> Projects {
        Projects::new(self.shell.store.clone(), self.shell.store.clone())
    }

    /// Runs the command line's words, as a script types them.
    async fn cli(&mut self, words: &[&str]) -> Result<Code, CliError> {
        let shell = &mut self.shell;
        let parsed = command_line(words.iter().map(OsString::from));
        let parsed = parsed.unwrap_or_else(|e| panic!("{words:?} not understood: {e}"));
        match parsed.command {
            Command::Projects(args) => crate::projects::dispatch(shell, args, OUT),
            Command::Decide(args) => crate::decide::decide(shell, *args, OUT),
            Command::Resume(args) => commands::resume(shell, args.asked()?, OUT).await,
            Command::Pipelines { action } => pipelines::dispatch(shell, action, OUT),
            Command::Status { job } => crate::jobs::status(shell, &job, OUT),
            Command::Prompts { action, task } => {
                prompts::dispatch(shell, action, task.as_deref(), OUT)
            }
            _ => panic!("not a command these tests run"),
        }
    }

    async fn done(&mut self, words: &[&str]) {
        let code = self.cli(words).await.unwrap_or_else(|e| {
            panic!("{words:?}: {e}");
        });
        assert_eq!(code, Code::Done, "{words:?}");
    }

    /// `projects continue` with what `more` adds, and the lines it wrote.
    async fn go_on(&mut self, more: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let mut words = vec!["projects", "continue", PROJECT, "--pipeline", PIPELINE];
        words.extend_from_slice(more);
        printed(self.cli(&words)).await
    }

    /// The selection as it is shown, with what `more` adds.
    async fn shown(&mut self, more: &[&str]) -> Value {
        let (code, lines) = self.go_on(more).await;
        assert_eq!(code.unwrap(), Code::Done);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(lines[0]["event"], "selection_preview");
        lines[0]["preview"].clone()
    }

    /// The job made by going on with the selection as it stands, and what was recorded of it.
    async fn gone_on(&mut self, more: &[&str]) -> (Job, Handoff) {
        let shown = self.shown(more).await;
        let code = digest(&shown);
        let out = self.path("results");
        let mut words = vec!["--approve", &code, "--leave-behind", "--out", &out];
        words.extend_from_slice(more);
        let (ended, lines) = self.go_on(&words).await;
        assert_eq!(ended.unwrap(), Code::Done, "{lines:?}");
        self.last()
    }

    /// The last selection recorded, and its job.
    fn last(&self) -> (Job, Handoff) {
        let projects = self.projects();
        let last = projects.handoffs(self.project).unwrap().remove(0);
        let record = projects.handoff(last.id).unwrap();
        (self.shell.engine.job(record.job_id).unwrap(), record)
    }

    /// The document a file was added as.
    fn document(&self, file: &str) -> DocumentId {
        let view = self.projects().view(self.project).unwrap();
        let mut all = view.documents.iter();
        let found = all.find(|d| d.document.source.file_name == file);
        found.unwrap().document.id
    }

    /// The text of `file` in the first reading, corrected.
    fn correct(&self, file: &str, text: &str) {
        let job = self.shell.engine.job(self.readings[0]).unwrap();
        let source = job.sources.iter().find(|s| s.file_name == file).unwrap();
        self.shell
            .engine
            .save_correction(kalamu_core::Correction {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id: source.id,
                index: 0,
                text: Some(text.into()),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap();
    }
}

/// The code that approves what is shown.
fn digest(shown: &Value) -> String {
    shown["digest"].as_str().unwrap()[..12].to_string()
}

/// The row of `file`'s document in a preview.
fn row(shown: &Value, file: &str) -> HandoffDocument {
    let rows = shown["documents"].as_array().unwrap();
    let found = rows.iter().find(|r| r["file_name"] == file);
    serde_json::from_value(found.unwrap_or_else(|| panic!("no {file}")).clone()).unwrap()
}

/// What becomes of `file`'s document, in a word.
fn becomes(shown: &Value, file: &str) -> String {
    row(shown, file).outcome.as_str().to_string()
}
