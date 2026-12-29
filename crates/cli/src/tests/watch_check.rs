//! What `watch` makes sure of before it waits for files: the pipeline can read, no answer of its
//! takes a day, and the researcher agrees to where every file to come is sent (#589).

use serde_json::Value;

use super::*;

/// `watch --check -p PIPELINE` and `words`: how it ended, and what it found.
async fn checked(shell: &mut Shell, words: &[&str]) -> (Result<Code, CliError>, Option<Value>) {
    let folder = shell.data.parent().unwrap().display().to_string();
    let line = [&["watch", "--check", &folder], words].concat();
    let cli = command_line(line).unwrap_or_else(|e| panic!("{e}"));
    let out = cli.out();
    let (ended, mut lines) =
        printed(crate::dispatch_with_shell(shell, cli.command, false, out)).await;
    assert!(lines.len() <= 1, "{lines:?}");
    (ended, lines.pop())
}

/// What the watch is told: which pipeline, by its id, where files and results go, and what may
/// be spent; nothing made or sent yet.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_learns_of_its_pipeline_before_it_waits() {
    let f = Folder::new();
    let mut shell = f.shell();
    let (ended, plan) = checked(&mut shell, &["-p", "LETTERS", "--allow-send"]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let plan = plan.unwrap();
    assert_eq!(plan["asks"], Value::Null);
    let letters = pipelines::find(&shell, "Letters").unwrap();
    assert_eq!(plan["pipeline"], letters.id);
    assert_eq!(plan["name"], "Letters");
    assert_eq!(plan["models"].as_array().unwrap().len(), 1);
    assert_eq!(plan["sends_to"].as_array().unwrap().len(), 1);
    assert_eq!(plan["free"], false);
    // Agreed to for this watch only: said again to each of its readings.
    assert_eq!(plan["agreed"], serde_json::json!(["gemini"]));
    assert_eq!(
        (&plan["results"], &plan["ceiling_usd"]),
        (&Value::Null, &Value::Null)
    );

    let results = f.results().display().to_string();
    let words = ["-p", "Letters", "-y", "--ceiling", "2.5", "--out", &results];
    let (_, plan) = checked(&mut shell, &words).await;
    let plan = plan.unwrap();
    assert_eq!(plan["ceiling_usd"], 2.5);
    assert_eq!(plan["results"], results);
    assert!(shell.engine.jobs().unwrap().is_empty());
    assert_eq!(f.calls(), 0);
}

/// Whom the watch has to ask about at its terminal, before any file lands, and why it ends when
/// nobody is there to agree.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_asks_once_for_every_file_to_come() {
    let f = Folder::new();
    let mut shell = f.shell();
    let (refused, plan) = checked(&mut shell, &["-p", "Letters"]).await;
    let plan = plan.unwrap();
    assert_eq!(plan["asks"]["names"], "Google Gemini");
    assert_eq!(plan["asks"]["providers"], serde_json::json!(["gemini"]));
    assert_eq!(plan["agreed"], serde_json::json!([]));
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Consent);
    let said = refused.to_string();
    assert!(said.contains("each new file"), "{said}");
    assert!(said.contains("--allow-send"), "{said}");
    // What the watch was agreed to is not asked about again when it checks once more.
    let (ended, plan) = checked(&mut shell, &["-p", "Letters", "--agreed", "gemini"]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(plan.unwrap()["agreed"], serde_json::json!(["gemini"]));

    // Agreed to in the app: nothing to agree to here, nor to pass on, so that taking the
    // consent back in Settings stops the watch's next reading.
    f.agree_in_settings();
    let mut shell = f.shell();
    let (ended, plan) = checked(&mut shell, &["-p", "Letters"]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(plan.unwrap()["agreed"], serde_json::json!([]));
}

/// Settings' default ceiling is what a watch may spend unless it is given its own.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_keeps_to_the_default_ceiling() {
    let f = Folder::new();
    std::fs::write(
        f.data().join("settings.json"),
        r#"{ "ai_consent": ["gemini"], "default_ceiling_usd": 1.5 }"#,
    )
    .unwrap();
    let mut shell = f.shell();
    let (_, plan) = checked(&mut shell, &["-p", "Letters"]).await;
    assert_eq!(plan.unwrap()["ceiling_usd"], 1.5);
    let (_, plan) = checked(&mut shell, &["-p", "Letters", "--ceiling", "0.5"]).await;
    assert_eq!(plan.unwrap()["ceiling_usd"], 0.5);
}

/// A pipeline that cannot read is refused when the watch starts, not at the first file.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_is_refused_a_pipeline_that_cannot_read_as_files_land() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    let (refused, _) = checked(&mut shell, &["-p", "Nothing of the kind"]).await;
    assert_eq!(refused.unwrap_err().code(), Code::NotFound);

    // Pages are looked for only by a job that reads page by page.
    let mut interviews = pipelines::find(&shell, "Letters").unwrap();
    interviews.id = String::new();
    interviews.name = "Interviews".into();
    interviews.task = Task::AudioTranscription;
    PipelineLibrary::open(&f.data().join("pipelines"))
        .unwrap()
        .save(interviews)
        .unwrap();
    let mut shell = f.shell();
    let words = ["-p", "Interviews", "--bibliography-pages"];
    let (refused, _) = checked(&mut shell, &words).await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(refused.to_string().contains("page by page"), "{refused}");
    let words = ["-p", "Letters", "--bibliography-pages"];
    assert_eq!(checked(&mut shell, &words).await.0.unwrap(), Code::Done);

    // The economy pace waits for its answers only where the provider has a batch service.
    let letters = pipelines::find(&shell, "Letters").unwrap();
    let mut slow = letters.clone();
    slow.settings.pace = kalamu_core::Pace::Economy;
    PipelineLibrary::open(&f.data().join("pipelines"))
        .unwrap()
        .save(slow)
        .unwrap();
    let mut shell = f.shell();
    assert_eq!(
        checked(&mut shell, &["-p", "Letters"]).await.0.unwrap(),
        Code::Done
    );
    f.stand_in.batching.store(true, Ordering::SeqCst);
    let (refused, _) = checked(&mut shell, &["-p", "Letters"]).await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    assert!(refused.to_string().contains("economy"), "{refused}");

    let mut shell = Shell::assemble(
        f.data(),
        None,
        Wiring {
            providers: Some(vec![f.stand_in.clone()]),
            keys: Arc::new(CliKeys::given(&[])),
        },
    )
    .unwrap();
    let (refused, _) = checked(&mut shell, &["-p", "Letters"]).await;
    let refused = refused.unwrap_err();
    assert_eq!(refused.code(), Code::Error);
    assert!(refused.to_string().contains("key"), "{refused}");
}

/// Double pages split for a job that reads its files whole: refused when the watch starts.
#[tokio::test(flavor = "multi_thread")]
async fn a_watch_is_refused_what_its_job_has_no_use_for() {
    let f = Folder::new();
    f.agree_in_settings();
    let mut shell = f.shell();
    let words = ["-p", "Letters", "--turn", "90", "--split-double-pages"];
    let (ended, plan) = checked(&mut shell, &words).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert!(plan.is_some());

    let mut analysis = pipelines::find(&shell, "Letters").unwrap();
    analysis.name = "People and places".into();
    analysis.id = String::new();
    analysis.task = Task::Analysis;
    analysis.setups[0].preset_id = Some("analysis.entities".into());
    analysis.formats = vec![ExportFormat::Json];
    PipelineLibrary::open(&f.data().join("pipelines"))
        .unwrap()
        .save(analysis)
        .unwrap();
    let mut shell = f.shell();
    let words = ["-p", "People and places", "--split-double-pages"];
    let (refused, plan) = checked(&mut shell, &words).await;
    let refused = refused.unwrap_err();
    assert_eq!((refused.code(), plan), (Code::Usage, None));
    assert!(refused.to_string().contains("page by page"), "{refused}");
}
