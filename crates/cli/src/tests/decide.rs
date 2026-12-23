//! `decide`: a finished quick decision's files kept, set aside or left to check at two
//! thresholds, for each kind of question, by a stand-in that answers each file differently; a
//! file every page of which was refused left to check; thresholds refused; the tags given found
//! by the project's tag filter; a decision given by hand kept; a job outside a project.

use std::path::PathBuf;

use clap::Parser;
use std::sync::Arc;

use kalamu_core::decision::{Decision, Group, Probabilities, QuestionKind, SortAsked};
use kalamu_core::{
    ApiKey, JobId, PieceRef, ProcessOutput, ProcessRequest, Provider, ProviderError, ProviderId,
    Task, Usage,
};
use kalamu_projects::{Decide, Projects, TagDecision, decision_of};

use super::decisions::QUESTIONS;
use super::{Folder, OUT};
use crate::commands::{self, RunAsked};
use crate::decide::{self, DecideArgs};
use crate::exit::{CliError, Code};
use crate::keys::CliKeys;
use crate::shell::{Shell, Wiring};
use kalamu_shell::decided;

/// Google's Decisions API, standing in, each file answered as its name says: `high.png` yes and
/// a letter, readable; `middle.png` in between; the PDF's pages no, a register, barely legible;
/// `refused.png` refused by Google's filters.
struct Varied;

/// (yes, letter, level 1 to 3) for a file and page.
fn answer_of(file: &str, piece: &PieceRef) -> Option<(f64, f64, usize)> {
    if file.contains("refused") {
        return None;
    }
    Some(if file.contains("high") {
        (0.95, 0.9, 3)
    } else if file.contains("middle") {
        (0.5, 0.5, 2)
    } else {
        let page = match piece {
            PieceRef::Page { number, .. } => *number,
            _ => 1,
        };
        (0.05 * f64::from(page), 0.1, 1)
    })
}

#[async_trait::async_trait]
impl Provider for Varied {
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
        let (yes, letter, level) = answer_of(&request.input.file_name, &request.input.piece)
            .ok_or_else(|| ProviderError::blocked("PROHIBITED_CONTENT"))?;
        let questions = request
            .questions
            .map(|q| q.questions.clone())
            .unwrap_or_default();
        let decisions = questions
            .iter()
            .map(|q| Decision {
                key: q.key.clone(),
                answer: match &q.kind {
                    QuestionKind::YesNo { .. } => Probabilities::YesNo { yes },
                    QuestionKind::Choice { options } => Probabilities::Choice {
                        options: options
                            .iter()
                            .enumerate()
                            .map(|(i, o)| {
                                let rest = (1.0 - letter) / (options.len() - 1) as f64;
                                (o.id.clone(), if i == 0 { letter } else { rest })
                            })
                            .collect(),
                    },
                    QuestionKind::Scale { levels } => Probabilities::Scale {
                        levels: (1..=levels.len())
                            .map(|l| if l == level { 1.0 } else { 0.0 })
                            .collect(),
                    },
                },
            })
            .collect();
        Ok(ProcessOutput {
            decisions,
            usage: Usage {
                input_tokens: 600,
                ..Usage::default()
            },
            ..ProcessOutput::default()
        })
    }

    async fn list_models(&self, _key: &ApiKey) -> Result<Vec<String>, ProviderError> {
        Ok(vec!["gemini-decision-2".into()])
    }
}

/// Three pictures and the harness's PDF, the questions, and a finished job over them.
struct Sorted {
    _f: Folder,
    shell: Shell,
    job: JobId,
}

impl Sorted {
    async fn new() -> Self {
        let f = Folder::new();
        for (name, width) in [("high.png", 800), ("middle.png", 820), ("refused.png", 840)] {
            let mut png = Vec::new();
            image::DynamicImage::ImageRgb8(image::RgbImage::new(width, 1100))
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .unwrap();
            std::fs::write(f.dir.path().join(name), png).unwrap();
        }
        std::fs::write(f.dir.path().join("questions.json"), QUESTIONS).unwrap();
        let shell = Shell::assemble(
            f.data(),
            None,
            Wiring {
                providers: Some(vec![Arc::new(Varied)]),
                keys: Arc::new(CliKeys::given(&[("gemini", "test-key")])),
            },
        )
        .unwrap();
        let files: Vec<PathBuf> = ["high.png", "middle.png", "refused.png"]
            .iter()
            .map(|n| f.dir.path().join(n))
            .chain([f.letter()])
            .collect();
        let mut asked = RunAsked {
            files,
            out: Some(f.results()),
            allow_send: true,
            ..RunAsked::default()
        };
        asked.choices.task = Some("quick-decision".into());
        asked.choices.questions_file = Some(f.dir.path().join("questions.json"));
        // The refused picture leaves the job unfinished.
        let code = commands::run(&shell, asked, OUT).await.unwrap();
        assert_eq!(code, Code::Unfinished);
        let job = shell.engine.jobs().unwrap().remove(0).id;
        Self { _f: f, shell, job }
    }

    fn projects(&self) -> Projects {
        Projects::new(self.shell.store.clone(), self.shell.store.clone())
    }

    /// The files, by name, in each group, sorting `question` (`option`) at the thresholds.
    fn groups(
        &self,
        question: &str,
        option: Option<&str>,
        set_aside_below: f64,
        keep_at: f64,
    ) -> Vec<(String, Group)> {
        let sort = SortAsked {
            question: question.into(),
            option: option.map(str::to_string),
            keep_at,
            set_aside_below,
        };
        let view = decided::view(
            &self.shell.engine,
            &self.projects(),
            self.job,
            None,
            &sort,
            &decided::words("en"),
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        view.sort
            .files
            .iter()
            .map(|f| (f.file_name.clone(), f.placed.group))
            .collect()
    }

    fn asked(&self, question: &str, set_aside_below: f64, keep_at: f64) -> DecideArgs {
        DecideArgs {
            job: self.job.to_string()[..8].to_string(),
            question: question.into(),
            keep_at,
            set_aside_below,
            ..DecideArgs::default()
        }
    }

    /// Ties the job to a new project, its files each a document.
    fn in_project(&self) -> kalamu_core::ProjectId {
        let projects = self.projects();
        let project = projects.create("Box 1932", "").unwrap().id;
        projects.link_job(project, self.job, None).unwrap();
        project
    }

    /// Each document's decision, by its file's name.
    fn decisions(&self, project: kalamu_core::ProjectId) -> Vec<(String, Option<TagDecision>)> {
        let view = self.projects().view(project).unwrap();
        let mut out: Vec<(String, Option<TagDecision>)> = view
            .documents
            .iter()
            .map(|d| {
                (
                    d.document.source.file_name.clone(),
                    decision_of(&d.document.tags, &decided::words("en")),
                )
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

fn named(groups: &[(String, Group)], name: &str) -> Group {
    groups
        .iter()
        .find(|(n, _)| n == name)
        .map(|(_, g)| *g)
        .unwrap_or_else(|| panic!("{name} not in {groups:?}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn each_kind_of_question_sorts_its_files_in_three_groups() {
    let s = Sorted::new().await;
    // Yes or no: the PDF's page most likely to say yes (page 3, 0.15) is still set aside.
    let g = s.groups("handwritten", None, 0.3, 0.8);
    assert_eq!(named(&g, "high.png"), Group::Kept);
    assert_eq!(named(&g, "middle.png"), Group::Check);
    assert_eq!(named(&g, "letter.pdf"), Group::SetAside);
    // A file with no answer is always to check, and comes last.
    assert_eq!(named(&g, "refused.png"), Group::Check);
    assert_eq!(g.last().map(|(n, _)| n.as_str()), Some("refused.png"));
    assert_eq!(g[0].0, "high.png");
    // A choice, by the option chosen.
    let g = s.groups("kind", Some("letter"), 0.3, 0.8);
    assert_eq!(named(&g, "high.png"), Group::Kept);
    assert_eq!(named(&g, "middle.png"), Group::Check);
    assert_eq!(named(&g, "letter.pdf"), Group::SetAside);
    // A scale, by its mean level, in levels.
    let g = s.groups("legible", None, 1.5, 2.5);
    assert_eq!(named(&g, "high.png"), Group::Kept);
    assert_eq!(named(&g, "middle.png"), Group::Check);
    assert_eq!(named(&g, "letter.pdf"), Group::SetAside);
    // The dry run counts them and tags nothing.
    let mut asked = s.asked("handwritten", 0.3, 0.8);
    asked.dry_run = true;
    assert_eq!(decide::decide(&s.shell, asked, OUT).unwrap(), Code::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn bad_thresholds_and_questions_are_refused_with_their_codes() {
    let s = Sorted::new().await;
    let code = |asked: DecideArgs| match decide::decide(&s.shell, asked, OUT) {
        Err(e) => (e.code(), e.to_string()),
        Ok(c) => (c, String::new()),
    };
    let (c, said) = code(s.asked("handwritten", 0.8, 0.3));
    assert_eq!(c, Code::Usage);
    assert!(said.contains("at or below"), "{said}");
    let (c, _) = code(s.asked("handwritten", 0.3, 1.2));
    assert_eq!(c, Code::Usage);
    let (c, said) = code(s.asked("legible", 0.2, 0.8));
    assert_eq!(c, Code::Usage);
    assert!(said.contains("between 1 and 3"), "{said}");
    let (c, _) = code(s.asked("stamped", 0.3, 0.8));
    assert_eq!(c, Code::NotFound);
    let (c, said) = code(s.asked("kind", 0.3, 0.8));
    assert_eq!(c, Code::Usage);
    assert!(said.contains("option"), "{said}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_job_outside_a_project_has_nothing_to_tag_but_lists_its_groups() {
    let s = Sorted::new().await;
    let refused = decide::decide(&s.shell, s.asked("handwritten", 0.3, 0.8), OUT);
    let Err(e) = refused else {
        panic!("not refused");
    };
    assert_eq!(e.code(), Code::Usage);
    assert!(e.to_string().contains("projects attach"), "{e}");
    // --list still prints a group's files, and --dry-run counts them.
    let mut asked = s.asked("handwritten", 0.3, 0.8);
    asked.list = Some(decide::Listed::Kept);
    assert_eq!(decide::decide(&s.shell, asked, OUT).unwrap(), Code::Done);
    let mut asked = s.asked("handwritten", 0.3, 0.8);
    asked.dry_run = true;
    assert_eq!(decide::decide(&s.shell, asked, OUT).unwrap(), Code::Done);
    // As a researcher types it.
    let job = s.job.to_string();
    let typed = typed(
        &s.shell,
        &[
            "decide",
            &job[..8],
            "--question",
            "kind",
            "--option",
            "letter",
            "--keep-at",
            "0.8",
            "--set-aside-below",
            "0.3",
            "--list",
            "set-aside",
        ],
    );
    assert_eq!(typed.unwrap(), Code::Done);
}

/// `kalamu-cli …args` on `shell`, as the program parses it, for `decide` and `projects`.
fn typed(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    let cli = crate::Cli::try_parse_from(std::iter::once("kalamu-cli").chain(args.iter().copied()))
        .unwrap_or_else(|e| panic!("{args:?}: {e}"));
    match cli.command {
        crate::Command::Decide(asked) => decide::decide(shell, *asked, OUT),
        crate::Command::Calibrate(asked) => crate::calibrate::calibrate(shell, *asked, OUT),
        crate::Command::Projects(asked) => crate::projects::dispatch(shell, asked, OUT),
        _ => panic!("not decide nor projects"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn applying_tags_the_documents_keeps_a_hand_decision_and_records_how() {
    let s = Sorted::new().await;
    let project = s.in_project();
    let projects = s.projects();
    // The PDF was kept by hand, from the command line, before.
    let view = projects.view(project).unwrap();
    let letter = view
        .documents
        .iter()
        .find(|d| d.document.source.file_name == "letter.pdf")
        .unwrap()
        .document
        .id;
    projects
        .decide(project, &[letter], Decide::Keep, &decided::words("fr"))
        .unwrap();

    let code = decide::decide(&s.shell, s.asked("handwritten", 0.3, 0.8), OUT).unwrap();
    assert_eq!(code, Code::Done);
    assert_eq!(
        s.decisions(project),
        [
            ("high.png".to_string(), Some(TagDecision::Keep)),
            ("letter.pdf".into(), Some(TagDecision::Keep)),
            ("middle.png".into(), None),
            ("refused.png".into(), None),
        ]
    );
    // Found by the project's tag filter, as after a screening: the tag in the project's tags.
    // In the words of the interface language the command line gives decisions in (this
    // computer's): the PDF's hand decision, in French, then counts in its own spelling.
    let keep = decided::words_for_setting(&s.shell.settings.language).keep;
    let tags = projects.view(project).unwrap().tags;
    let kept: u32 = tags
        .iter()
        .filter(|t| t.name == keep || t.name == "Gardé")
        .map(|t| t.documents)
        .sum();
    assert_eq!(kept, 2, "{tags:?}");
    // The record, on the job.
    let memos = projects.memos(project, None).unwrap();
    assert_eq!(memos.len(), 1);
    assert!(memos[0].body.contains("Kept at or above: 0.80"));
    assert!(memos[0].body.contains("Answers from: gemini-decision-2"));
    assert!(
        memos[0]
            .body
            .contains("1 decisions given by hand left as they were")
    );

    // Overwriting, asked: the PDF is set aside.
    let mut asked = s.asked("handwritten", 0.3, 0.8);
    asked.overwrite_by_hand = true;
    decide::decide(&s.shell, asked, OUT).unwrap();
    assert_eq!(s.decisions(project)[1].1, Some(TagDecision::SetAside));

    // A hand decision from `projects decide`, by the document's title; then one at a
    // threshold leaves it, even typed.
    let typed_here = |args: &[&str]| typed(&s.shell, args).unwrap();
    assert_eq!(
        typed_here(&["projects", "decide", "box 1932", "clear", "letter"]),
        Code::Done
    );
    assert_eq!(s.decisions(project)[1].1, None);
    assert_eq!(
        typed_here(&["projects", "decide", "box 1932", "keep", "middle"]),
        Code::Done
    );
    let job = s.job.to_string();
    assert_eq!(
        typed_here(&[
            "decide",
            &job[..8],
            "--question",
            "handwritten",
            "--keep-at",
            "0.5",
            "--set-aside-below",
            "0.5",
            "--clear-to-check",
        ]),
        Code::Done
    );
    let decided = s.decisions(project);
    assert_eq!(
        decided[2],
        ("middle.png".to_string(), Some(TagDecision::Keep))
    );
    assert_eq!(decided[1].1, Some(TagDecision::SetAside));
    assert_eq!(projects.memos(project, None).unwrap().len(), 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sample_decided_by_hand_checks_the_thresholds_and_is_recorded() {
    let s = Sorted::new().await;
    let job = s.job.to_string();
    let calibrate = |more: &[&str]| {
        let mut args = vec!["calibrate", &job[..8], "--question", "handwritten"];
        args.extend(more);
        typed(&s.shell, &args)
    };
    // Outside a project no file can be decided.
    assert_eq!(calibrate(&[]).unwrap_err().code(), Code::Usage);
    let project = s.in_project();
    let found = |size: u32| {
        let sort = SortAsked {
            question: "handwritten".into(),
            option: None,
            keep_at: 0.8,
            set_aside_below: 0.3,
        };
        let view = decided::view(
            &s.shell.engine,
            &s.projects(),
            s.job,
            None,
            &sort,
            &decided::words("en"),
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        let asked = kalamu_core::decision::CalibrationAsked {
            size,
            ..Default::default()
        };
        decided::calibration(&view, &asked)
    };
    // The file no page of which was read is not in the sample: it is always to check.
    let c = found(50);
    assert_eq!((c.drawn_from, c.files.len(), c.measured.decided), (3, 3, 0));
    assert_eq!(c.suggested, None);
    assert_eq!(calibrate(&["--to-decide"]).unwrap(), Code::Done);
    assert_eq!(found(1).files.len(), 1);

    typed(
        &s.shell,
        &["projects", "decide", "box 1932", "keep", "high", "middle"],
    )
    .unwrap();
    typed(
        &s.shell,
        &["projects", "decide", "box 1932", "set-aside", "letter"],
    )
    .unwrap();
    let c = found(50);
    assert_eq!(c.measured.decided, 3);
    assert_eq!((c.measured.kept.right, c.measured.kept.wrong), (1, 0));
    assert_eq!((c.measured.set_aside.right, c.measured.check), (1, 1));
    let suggested = c.suggested.unwrap();
    assert_eq!(suggested.measured.check, 0);
    assert!(suggested.keep_at > 0.15 && suggested.keep_at <= 0.5);
    let checked = calibrate(&["--keep-at", "0.8", "--set-aside-below", "0.3"]);
    assert_eq!(checked.unwrap(), Code::Done);

    // Applied with its sample, the record says what the sample showed.
    let mut asked = s.asked("handwritten", 0.3, 0.8);
    asked.sample = Some(50);
    decide::decide(&s.shell, asked, OUT).unwrap();
    let memos = s.projects().memos(project, None).unwrap();
    assert!(
        memos[0].body.contains(
            "Thresholds checked on 3 files decided by hand, of a sample of 3 drawn evenly"
        ),
        "{}",
        memos[0].body
    );
    // The decisions given by hand are still there, and count again.
    assert_eq!(found(50).measured.decided, 3);
}
