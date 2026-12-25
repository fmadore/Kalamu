//! `run --task quick_decision`: the questions of a file of question sets asked of pictures and a
//! PDF's pages by a stand-in for Google's Decisions API, each file's answer said and written,
//! the estimate, a kept project, the ceiling and a file that holds no questions.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use kalamu_core::decision::{Decision, Probabilities, QuestionKind};
use kalamu_core::{
    ApiKey, JobStatus, PieceRef, ProcessOutput, ProcessRequest, Provider, ProviderError,
    ProviderId, Task, Usage,
};

use super::{Folder, OUT, into, read_all};
use crate::commands::{self, RunAsked};
use crate::exit::{CliError, Code};
use crate::jobs;
use crate::keys::CliKeys;
use crate::pipelines::{self, NewPipeline};
use crate::shell::{Shell, Wiring};

/// Google's Decisions API, standing in: each piece is counted, a page 1 or a picture is likely
/// handwritten and every other page not, a letter is the likeliest kind, and the scale leans to
/// its last level.
pub(super) struct Decides {
    calls: AtomicU32,
    /// The input tokens each call reports.
    tokens: AtomicU32,
}

#[async_trait::async_trait]
impl Provider for Decides {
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
        self.calls.fetch_add(1, Ordering::SeqCst);
        let first = !matches!(request.input.piece, PieceRef::Page { number, .. } if number > 1);
        let questions = request
            .questions
            .map(|q| q.questions.clone())
            .unwrap_or_default();
        let decisions = questions
            .iter()
            .map(|q| Decision {
                key: q.key.clone(),
                answer: match &q.kind {
                    QuestionKind::YesNo { .. } => Probabilities::YesNo {
                        yes: if first { 0.9 } else { 0.2 },
                    },
                    QuestionKind::Choice { options } => Probabilities::Choice {
                        options: options
                            .iter()
                            .enumerate()
                            .map(|(i, o)| {
                                (
                                    o.id.clone(),
                                    if i == 0 {
                                        0.7
                                    } else {
                                        0.3 / (options.len() - 1) as f64
                                    },
                                )
                            })
                            .collect(),
                    },
                    QuestionKind::Scale { levels } => {
                        let n = levels.len();
                        Probabilities::Scale {
                            levels: (0..n)
                                .map(|i| {
                                    if i + 1 == n {
                                        0.7
                                    } else {
                                        0.3 / (n - 1) as f64
                                    }
                                })
                                .collect(),
                        }
                    }
                },
            })
            .collect();
        Ok(ProcessOutput {
            decisions,
            usage: Usage {
                input_tokens: u64::from(self.tokens.load(Ordering::SeqCst)),
                output_tokens: 0,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["gemini-decision-2".into()])
    }
}

/// Two pictures and the harness's PDF of three pages, a questions file of two sets, and the
/// stand-in.
pub(super) struct Desk {
    pub(super) f: Folder,
    pub(super) decides: Arc<Decides>,
}

pub(super) const QUESTIONS: &str = r#"{
  "format": "kalamu-questions",
  "version": 1,
  "question_sets": [
    {
      "name": "Archive pages",
      "questions": [
        { "key": "handwritten", "instructions": "Is this page handwritten?",
          "kind": { "type": "yes_no", "yes": "Written by hand." } },
        { "key": "kind", "instructions": "What kind of document is it?",
          "kind": { "type": "choice", "options": [ { "id": "letter" }, { "id": "register" }, { "id": "report" } ] } },
        { "key": "legible", "instructions": "How legible is it?",
          "kind": { "type": "scale", "levels": ["Barely", "In part", "Fully"] } }
      ]
    },
    {
      "name": "Stamps",
      "questions": [
        { "key": "stamped", "instructions": "Does the page bear a stamp?", "kind": { "type": "yes_no" } }
      ]
    }
  ]
}"#;

impl Desk {
    pub(super) fn new() -> Self {
        let f = Folder::new();
        // Two different pictures: the same one twice would be answered once, from the cache.
        for (name, width) in [("one.png", 800), ("two.png", 820)] {
            let mut png = Vec::new();
            image::DynamicImage::ImageRgb8(image::RgbImage::new(width, 1100))
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .unwrap();
            std::fs::write(f.dir.path().join(name), png).unwrap();
        }
        std::fs::write(f.dir.path().join("questions.json"), QUESTIONS).unwrap();
        Self {
            f,
            decides: Arc::new(Decides {
                calls: AtomicU32::new(0),
                tokens: AtomicU32::new(600),
            }),
        }
    }

    pub(super) fn shell(&self) -> Shell {
        Shell::assemble(
            self.f.data(),
            None,
            Wiring {
                providers: Some(vec![self.decides.clone()]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap()
    }

    pub(super) fn files(&self) -> Vec<PathBuf> {
        vec![
            self.f.dir.path().join("one.png"),
            self.f.dir.path().join("two.png"),
            self.f.letter(),
        ]
    }

    pub(super) fn questions(&self) -> PathBuf {
        self.f.dir.path().join("questions.json")
    }

    /// `run --task quick-decision --questions-file questions.json` on the three files.
    pub(super) fn run(&self) -> RunAsked {
        let mut asked = RunAsked {
            files: self.files(),
            out: Some(self.f.results()),
            allow_send: true,
            ..RunAsked::default()
        };
        asked.choices.task = Some("quick-decision".into());
        asked.choices.questions_file = Some(self.questions());
        asked
    }

    pub(super) fn calls(&self) -> u32 {
        self.decides.calls.load(Ordering::SeqCst)
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn two_pictures_and_a_pdf_are_asked_their_questions_and_each_file_answered() {
    let d = Desk::new();
    let shell = d.shell();
    let code = commands::run(&shell, d.run(), OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    // A call per picture and per page.
    assert_eq!(d.calls(), 5);
    let id = shell.engine.jobs().unwrap().remove(0).id;
    let job = shell.engine.job(id).unwrap();
    assert_eq!(job.status, JobStatus::Completed);
    assert_eq!(job.task, Task::QuickDecision);
    // The model Kalamu starts with, the file's first set, the model's default resolution.
    let setup = &job.setups[0];
    assert_eq!(setup.model, "gemini-decision-2");
    let keys: Vec<String> = setup
        .options
        .questions
        .as_ref()
        .unwrap()
        .questions
        .iter()
        .map(|q| q.key.clone())
        .collect();
    assert_eq!(keys, ["handwritten", "kind", "legible"]);
    assert_eq!(setup.options.resolution.as_deref(), Some("medium"));

    // One line per file: the PDF is handwritten because its first page is, said with the page.
    let lines = commands::decision_lines(&shell, job.id).unwrap();
    let words: Vec<&str> = lines.iter().map(|(h, _)| h.as_str()).collect();
    assert_eq!(words.len(), 3);
    assert_eq!(
        words[2],
        "letter.pdf: handwritten: yes (yes 0.90, page 1); kind: letter (0.70); legible: Fully \
         (0.70; mean level 2.55 of 3)"
    );
    // With --json, every piece's probabilities and the file's combined answer.
    let pdf = &lines[2].1;
    assert_eq!(pdf["event"], "decision");
    assert_eq!(pdf["pieces"].as_array().unwrap().len(), 3);
    assert_eq!(pdf["pieces"][1]["decisions"][0]["answer"]["yes"], 0.2);
    assert_eq!(pdf["answers"][0]["answer"], true);
    assert_eq!(pdf["answers"][0]["probabilities"]["yes"], 0.9);
    assert_eq!(pdf["answers"][1]["answer"], "letter");
    assert_eq!(pdf["answers"][2]["answer"]["level"], 3);

    // Written where --out said: the table, the workbook and the probabilities, and exported
    // again without a call.
    let mut names: Vec<String> = std::fs::read_dir(d.f.results())
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(
        names.contains(&"letter.decision.csv".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"letter.decision.xlsx".to_string()),
        "{names:?}"
    );
    assert!(
        names.contains(&"letter.decision.json".to_string()),
        "{names:?}"
    );
    let exported = d.f.dir.path().join("exported");
    let id = job.id.to_string();
    for format in ["csv", "xlsx", "json"] {
        jobs::export(&shell, &id[..8], format, &into(&exported), None, OUT).unwrap();
    }
    let table = std::fs::read_to_string(exported.join("letter.decision.csv")).unwrap();
    // After the byte-order mark Excel reads UTF-8 by.
    assert!(
        table
            .trim_start_matches('\u{feff}')
            .starts_with("file,handwritten,handwritten.yes,handwritten.piece"),
        "{table}"
    );
    assert!(
        table.contains("letter.pdf,yes,0.9000,1,letter,0.7000"),
        "{table}"
    );
    assert!(exported.join("one.decision.xlsx").exists());
    assert!(read_all(&exported).contains("\"handwritten\""));
    assert_eq!(d.calls(), 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_dry_run_counts_pages_at_the_resolution_and_sends_nothing() {
    let d = Desk::new();
    let shell = d.shell();
    let mut asked = d.run();
    asked.dry_run = true;
    asked.choices.resolution = Some("HIGH".into());
    asked.choices.question_set = Some("stamps".into());
    let code = commands::run(&shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), 0);
    assert!(shell.engine.jobs().unwrap().is_empty());

    // The estimate itself: five pages at high resolution's 1,120 tokens, plus the questions
    // each call sends, at $0.10 a million input tokens and nothing for output.
    let mut asked = d.run();
    asked.choices.resolution = Some("high".into());
    let catalog = shell.engine.catalog();
    let needs = kalamu_catalog::needs_of(Task::QuickDecision, &[]);
    let pipeline = pipelines::made(&shell, &asked.choices, &needs).unwrap();
    assert_eq!(
        pipeline.setups[0].options.resolution.as_deref(),
        Some("high")
    );
    let task = Task::QuickDecision;
    let mut pages = asked.pages.of(&shell.engine, task);
    let sources = commands::inspect(&shell.engine, &d.files(), task, &mut pages, OUT).unwrap();
    let new = kalamu_engine::NewJob::from_pipeline(&pipeline, sources);
    let estimate = commands::estimate(&shell, &new);
    let row = &estimate.rows[0];
    assert_eq!(row.pages, 5);
    let usd = row.estimate.usd.unwrap();
    let pages_only = 5.0 * 1_120.0 * 0.1 / 1e6;
    assert!(usd > pages_only && usd < pages_only * 1.5, "{usd}");
    drop(catalog);

    // A resolution the model does not offer is refused.
    let mut asked = d.run();
    asked.choices.resolution = Some("ultra".into());
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("low, medium, high")),
        "{refused:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_pipeline_keeps_its_questions_and_runs_by_name() {
    let d = Desk::new();
    let mut shell = d.shell();
    let mut choices = pipelines::Choices {
        task: Some("quick_decision".into()),
        questions_file: Some(d.questions()),
        question_set: Some("Stamps".into()),
        resolution: Some("low".into()),
        ..pipelines::Choices::default()
    };
    choices.formats = vec!["csv".into()];
    pipelines::new(
        &mut shell,
        NewPipeline {
            name: "Stamps".into(),
            choices,
            ..NewPipeline::default()
        },
        OUT,
    )
    .unwrap();
    let asked = RunAsked {
        pipeline: "stamps".into(),
        files: vec![d.f.letter()],
        out: Some(d.f.results()),
        allow_send: true,
        ..RunAsked::default()
    };
    let code = commands::run(&shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(d.calls(), 3);
    let id = shell.engine.jobs().unwrap().remove(0).id;
    let job = shell.engine.job(id).unwrap();
    let setup = &job.setups[0];
    assert_eq!(
        setup.options.questions.as_ref().unwrap().questions[0].key,
        "stamped"
    );
    assert_eq!(setup.options.resolution.as_deref(), Some("low"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_kept_project_is_refused_and_the_ceiling_pauses() {
    let d = Desk::new();
    let shell = d.shell();
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Archives", "").unwrap().id;
    let (source, _) = shell
        .engine
        .inspect(&[d.f.letter()])
        .pop()
        .unwrap()
        .unwrap();
    projects.add_documents(project, vec![source], None).unwrap();
    projects.set_kept_here(project, true).unwrap();
    let refused = commands::run(&shell, d.run(), OUT).await;
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::KeptHere, "{e}");
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);

    // Another folder, no project: each call reads a million tokens, ten cents, past a ceiling
    // of fifteen cents after the second.
    let d = Desk::new();
    d.decides.tokens.store(1_000_000, Ordering::SeqCst);
    let shell = d.shell();
    let mut asked = d.run();
    asked.ceiling = Some(0.15);
    let code = commands::run(&shell, asked, OUT).await.unwrap();
    assert_eq!(code, Code::Paused);
    let job = shell.engine.jobs().unwrap().remove(0);
    assert!(
        matches!(
            job.hold,
            Some(kalamu_core::JobHold::Ceiling { .. } | kalamu_core::JobHold::PastEstimate { .. })
        ),
        "{:?}",
        job.hold
    );
    assert!(d.calls() < 5, "{} pieces read past the ceiling", d.calls());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_that_holds_no_questions_is_refused_before_anything_is_made() {
    let d = Desk::new();
    let shell = d.shell();
    // No questions at all.
    let mut asked = d.run();
    asked.choices.questions_file = None;
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("--questions-file")),
        "{refused:?}"
    );
    // A file of prompts.
    let prompts = d.f.dir.path().join("prompts.json");
    std::fs::write(
        &prompts,
        r#"{ "format": "kalamu-prompts", "version": 1, "presets": [] }"#,
    )
    .unwrap();
    let mut asked = d.run();
    asked.choices.questions_file = Some(prompts);
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("not a file of question sets")),
        "{refused:?}"
    );
    // A set the file does not hold.
    let mut asked = d.run();
    asked.choices.question_set = Some("Seals".into());
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::NotFound(m)) if m.contains("“Archive pages”, “Stamps”")),
        "{refused:?}"
    );
    // Questions for another task.
    let mut asked = d.run();
    asked.choices.task = Some("text_extraction".into());
    let refused = commands::run(&shell, asked, OUT).await;
    assert!(
        matches!(&refused, Err(CliError::Usage(m)) if m.contains("are for quick_decision")),
        "{refused:?}"
    );
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(d.calls(), 0);
}
