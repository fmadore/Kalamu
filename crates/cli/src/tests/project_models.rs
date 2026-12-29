//! `kalamu-cli projects models`: the models that read a project's letter, by their errors over
//! the page corrected, for a person, in `--json` and as a table; nothing is sent.

use serde_json::Value;

use super::*;
use crate::Command;

/// Another model of the catalogue, set beside [`MODEL`].
const OTHER: &str = "gemini-3.8-flash";

async fn models(shell: &Shell, asked: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
    let args = ["projects", "models", "letters"].iter().chain(asked);
    let Command::Projects(asked) = command_line(args).unwrap().command else {
        panic!("not a projects command");
    };
    printed(async { crate::projects::dispatch(shell, asked, OUT) }).await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_models_that_read_a_project_are_set_side_by_side() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let setup = |model: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("gemini"),
        model: model.into(),
        preset_id: None,
        label: None,
        options: Default::default(),
        merge: None,
    };
    let mut pipelines = PipelineLibrary::open(&f.data().join("pipelines")).unwrap();
    pipelines
        .save(Pipeline {
            id: String::new(),
            name: "Two models".into(),
            task: Task::TextExtraction,
            setups: vec![setup(MODEL), setup(OTHER)],
            settings: Default::default(),
            formats: vec![ExportFormat::Txt],
            destination: OutputDestination::BesideSources,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let shell = {
        drop(shell);
        f.shell()
    };
    let asked = RunAsked {
        pipeline: "two models".into(),
        ..f.run(true, None)
    };
    assert_eq!(commands::run(&shell, asked, OUT).await.unwrap(), Code::Done);
    let job = shell.engine.jobs().unwrap()[0].id;
    let job = shell.engine.job(job).unwrap();
    let projects = kalamu_projects::Projects::new(shell.store.clone(), shell.store.clone());
    let project = projects.create("Letters", "").unwrap().id;
    let (ended, lines) = models(&shell, &[]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert!(
        lines.iter().all(|line| line["event"] != "model_scores"),
        "nothing read yet"
    );

    projects.link_job(project, job.id, None).unwrap();
    // The letter's page is what the other model read.
    shell
        .engine
        .save_correction(kalamu_core::Correction {
            job_id: job.id,
            setup_id: job.setups[1].id,
            source_id: job.sources[0].id,
            index: 0,
            text: None,
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let sent = f.calls();
    let table = f.data().parent().unwrap().join("models.xlsx");
    let (ended, lines) = models(&shell, &["--export", &table.display().to_string()]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let scores = lines
        .iter()
        .find(|line| line["event"] == "model_scores")
        .unwrap();
    assert_eq!(scores["task"], "text_extraction");
    let rows = scores["models"].as_array().unwrap();
    let of = |model: &str| rows.iter().find(|row| row["model"] == model).unwrap();
    assert_eq!(
        (&of(OTHER)["checked"], &of(OTHER)["cer"]),
        (&1.into(), &0.0.into())
    );
    assert!(of(MODEL)["cer"].as_f64().unwrap() > 0.0);
    assert!(of(MODEL)["cost_usd"].as_f64().unwrap() > 0.0);
    assert_eq!(of(MODEL)["last_job_name"], job.name.as_str());
    let pair = &scores["same_pages"][0];
    assert_eq!(
        (&pair["pages"], &pair["fewer"]["id"]),
        (&1.into(), &of(OTHER)["id"])
    );
    let csv = std::fs::read_to_string(table.with_extension("csv")).unwrap();
    assert!(csv.contains(MODEL) && csv.contains(OTHER), "{csv}");

    // For a person, and narrowed.
    let Command::Projects(plain) = command_line(["projects", "models", "letters"])
        .unwrap()
        .command
    else {
        panic!("not a projects command");
    };
    let out = Out { json: false, ..OUT };
    let (ended, said) = written(async { crate::projects::dispatch(&shell, plain, out) }).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let said = said.join("\n");
    assert!(
        said.contains("1 page(s) checked  CER 0.0%  WER 0.0% (few pages)"),
        "{said}"
    );
    assert!(said.contains("On the pages both read:"), "{said}");
    let (ended, lines) = models(&shell, &["--task", "text_correction"]).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert!(lines.iter().all(|line| line["event"] != "model_scores"));
    let (ended, _) = models(&shell, &["--tag", "nobody"]).await;
    assert_eq!(ended.unwrap_err().code(), Code::NotFound);
    assert_eq!(f.calls(), sent, "nothing is sent");
}
