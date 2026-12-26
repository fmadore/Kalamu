//! Which item of a table of contents a command means, for `kalamu-cli units` and `run --units`
//! alike: a number is a place in the list and nothing else (#645), an id is given by its start and a
//! title whole; and the command a refused `run --units` suggests is one that works (#646).

use clap::Parser;
use kalamu_core::{
    DocumentUnit, FieldAnswer, FieldValue, Job, JobId, JobSettings, JobStore, OutputSettings,
    PieceRef, PieceState, PieceStatus, PromptSnapshot, Setup, SetupId, SetupOptions, SourceFile,
    StoredResult,
};

use super::*;
use crate::commands::UnitsOf;

/// The start of each item's id: the first item's is the number after the last, the second's holds
/// a letter, the third's is all figures.
const IDS: [&str; 3] = [
    "4abc0000-0000-4000-8000-000000000001",
    "fdef0000-0000-4000-8000-000000000002",
    "19570000-0000-4000-8000-000000000003",
];

fn text(key: &str, value: &str) -> FieldAnswer {
    FieldAnswer {
        key: key.into(),
        value: FieldValue::Text(value.into()),
        reason: None,
        inferred: None,
        context: None,
    }
}

/// A finished table of contents of each of `sources` under each set-up of `labels`, two entries
/// combined from three pages.
fn contents(shell: &Shell, sources: &[SourceFile], labels: &[&str]) -> Job {
    let setup = |label: &&str| Setup {
        id: SetupId::new(),
        label: label.to_string(),
        provider: ProviderId::new("gemini"),
        model: MODEL.into(),
        prompt: PromptSnapshot {
            preset_id: None,
            preset_name: "Contents".into(),
            template: String::new(),
            text: String::new(),
            user_prompt: String::new(),
            schema: None,
        },
        options: SetupOptions::default(),
        merge: None,
        pages_cap: None,
        windows: None,
    };
    let job = Job {
        id: JobId::new(),
        name: "Issue".into(),
        task: Task::Contents,
        created_at: Timestamp::now(),
        sources: sources.to_vec(),
        setups: labels.iter().map(setup).collect(),
        settings: JobSettings::default(),
        output: OutputSettings::default(),
        status: JobStatus::Completed,
    };
    shell.store.create_job(&job).unwrap();
    let entries = vec![
        vec![text("title", "Editorial"), text("pages", "1")],
        vec![text("title", "Letters"), text("pages", "2-3")],
    ];
    let mut pieces: Vec<(PieceRef, Vec<FieldAnswer>)> =
        (1..=3).map(|n| (PieceRef::page(n), Vec::new())).collect();
    pieces.push((PieceRef::Whole, kalamu_core::contents::answers(entries)));
    for (setup, source) in job
        .setups
        .iter()
        .flat_map(|setup| job.sources.iter().map(move |source| (setup, source)))
    {
        for (index, (piece, fields)) in pieces.iter().enumerate() {
            let key = format!("{}-{}-{}-{index}", job.id, setup.id, source.id);
            shell
                .store
                .put_result(&StoredResult {
                    cache_key: key.clone(),
                    provider: ProviderId::new("gemini"),
                    model: MODEL.into(),
                    output: ProcessOutput {
                        fields: fields.clone(),
                        ..ProcessOutput::default()
                    },
                    request: Vec::new(),
                    cost_usd: None,
                    duration_ms: 1,
                    created_at: Timestamp::now(),
                    read_on: None,
                })
                .unwrap();
            shell
                .store
                .upsert_piece(&PieceState {
                    job_id: job.id,
                    setup_id: setup.id,
                    source_id: source.id,
                    index: index as u32,
                    piece: piece.clone(),
                    status: PieceStatus::Done,
                    cache_key: Some(key),
                    alone: false,
                    error: None,
                    reason: None,
                    attempts: 1,
                    updated_at: Timestamp::now(),
                })
                .unwrap();
        }
    }
    job
}

fn inspected(shell: &Shell, path: &Path) -> SourceFile {
    shell.engine.inspect(&[path]).pop().unwrap().unwrap().0
}

/// A table of contents whose three items have the ids and the titles these tests choose between.
fn three_items(f: &Folder, shell: &Shell) -> Job {
    let job = contents(shell, &[inspected(shell, &f.letter())], &["gemini"]);
    let titles = ["Editorial", "Letters", "1957"];
    for (n, (id, title)) in (0u32..).zip(IDS.iter().zip(titles)) {
        let mut unit = DocumentUnit::new(job.id, job.setups[0].id, job.sources[0].id, n);
        unit.id = id.parse().unwrap();
        unit.title = title.into();
        unit.pages = vec![PieceRef::page(n + 1)];
        shell.store.put_unit(&unit).unwrap();
    }
    job
}

/// Runs `kalamu-cli units <args>`, read by the parser a terminal goes through.
fn units(shell: &Shell, args: &[&str]) -> Result<Code, CliError> {
    let all = ["kalamu-cli", "units"].iter().chain(args);
    let cli = crate::Cli::try_parse_from(all).unwrap_or_else(|e| panic!("{e}"));
    let crate::Command::Units(asked) = cli.command else {
        panic!("not `units`");
    };
    crate::units::dispatch(shell, asked, OUT)
}

/// Runs *Letters* on the items `chosen` of `job`: how it ended, and the files the new job reads.
async fn run_on(shell: &Shell, f: &Folder, job: &Job, chosen: &[&str]) -> Result<Code, CliError> {
    let asked = RunAsked {
        files: Vec::new(),
        units_of: Some(UnitsOf {
            job: job.id.to_string(),
            setup: None,
            source: None,
            units: chosen.iter().map(|u| u.to_string()).collect(),
        }),
        ..f.run(false, None)
    };
    commands::run(shell, asked, OUT).await
}

fn titles(shell: &Shell, job: &Job) -> Vec<String> {
    let view = shell
        .engine
        .units_view(job.id, job.setups[0].id, job.sources[0].id);
    let units = view.unwrap().units;
    units.into_iter().map(|v| v.unit.title).collect()
}

/// A list of three items has no item 4, though the first one's id starts with 4, no item 0, and
/// none whose number does not fit: every command refuses it and leaves the list as it was. A
/// script's `delete 4` removed the first item once the list was shorter (#645).
#[tokio::test(flavor = "multi_thread")]
async fn a_number_the_list_does_not_reach_names_no_item() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let job = three_items(&f, &shell);
    let id = job.id.to_string();
    let before = shell.store.units(job.id).unwrap();
    let folder = f.dir.path().join("items").display().to_string();
    for number in ["4", " 4 ", "0", "004", "99999999999999999999999999"] {
        for action in [
            vec!["delete", number],
            vec!["edit", number, "--title", "Changed"],
            vec!["split", number, "--at", "1"],
            vec!["join", number],
            vec!["export", &folder, "--unit", "1", "--unit", number],
        ] {
            let args = [&[id.as_str()], action.as_slice()].concat();
            let refused = units(&shell, &args).unwrap_err();
            assert_eq!(refused.code(), Code::NotFound, "{args:?}: {refused}");
            assert!(refused.to_string().contains("has 3"), "{refused}");
        }
        let refused = run_on(&shell, &f, &job, &["1", number]).await.unwrap_err();
        assert_eq!(refused.code(), Code::NotFound, "{number}: {refused}");
    }
    assert_eq!(shell.store.units(job.id).unwrap(), before);
    assert!(!Path::new(&folder).exists());
    assert_eq!(shell.engine.jobs().unwrap().len(), 1, "no job made");
    assert_eq!(f.calls(), 0);
}

/// An item answers to its number, the start of its id and its whole title, in any case; one of
/// the last two made of figures alone is asked for as what it is.
#[tokio::test(flavor = "multi_thread")]
async fn an_item_is_named_by_its_number_its_id_or_its_title() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let job = three_items(&f, &shell);
    let id = job.id.to_string();
    for (asked, title) in [
        ("2", "Letters"),
        (" 02 ", "Letters"),
        ("fdef", "Letters"),
        ("FDEF0000", "Letters"),
        ("letters", "Letters"),
        ("id:fdef", "Letters"),
        ("title: LETTERS", "Letters"),
        ("id:4", "Editorial"),
        ("id:1957", "1957"),
        ("title:1957", "1957"),
        (IDS[2], "1957"),
    ] {
        // Renamed, then given its title back.
        let one = |title: &str| units(&shell, &[&id, "edit", asked, "--title", title]);
        let place = titles(&shell, &job).iter().position(|t| t == title);
        assert_eq!(one("Found").unwrap(), Code::Done, "{asked}");
        assert_eq!(titles(&shell, &job)[place.unwrap()], "Found", "{asked}");
        let number = (place.unwrap() + 1).to_string();
        units(&shell, &[&id, "edit", &number, "--title", title]).unwrap();
    }
    // Two that answer are asked about, never chosen between.
    units(&shell, &[&id, "edit", "1", "--title", "Letters"]).unwrap();
    let refused = units(&shell, &[&id, "delete", "letters"]).unwrap_err();
    assert_eq!(refused.code(), Code::Usage);
    for nothing in ["", " ", "id:", "title:", "Notice", "id:fdee"] {
        let refused = units(&shell, &[&id, "delete", nothing]).unwrap_err();
        assert_eq!(refused.code(), Code::NotFound, "“{nothing}”: {refused}");
    }
    assert_eq!(titles(&shell, &job), ["Letters", "Letters", "1957"]);

    // `run --units` names them alike, reads each once however often it is named, in the list's
    // order.
    let chosen = ["title:1957", "3", "fdef"];
    let code = run_on(&shell, &f, &job, &chosen).await.unwrap();
    assert_eq!(code, Code::Done);
    let jobs = shell.engine.jobs().unwrap();
    let made = jobs.iter().find(|j| j.id != job.id).unwrap().id;
    let read = shell.engine.job(made).unwrap().sources;
    let read: Vec<&str> = read.iter().map(|s| s.file_name.as_str()).collect();
    assert_eq!(read.len(), 2, "{read:?}");
    assert!(read[0].contains("Letters") && read[1].contains("1957"));
}

/// The command a message suggests, as a shell splits it.
fn suggested(message: &str) -> Vec<String> {
    let from = message.find("`kalamu-cli").expect("a command") + 1;
    let line = message[from..].split('`').next().unwrap();
    line.split(' ').map(String::from).collect()
}

/// A table of contents with no items yet says how to make them: the command, typed as it stands,
/// makes them, for the file and the set-up asked for when the job has several (#646).
#[tokio::test(flavor = "multi_thread")]
async fn the_command_that_makes_the_items_works_as_it_is_suggested() {
    let f = Folder::new();
    f.agree_in_settings();
    let shell = f.shell();
    let second = f.dir.path().join("the second issue.pdf");
    std::fs::copy(f.letter(), &second).unwrap();
    let sources = [f.letter(), second].map(|path| inspected(&shell, &path));

    let one = contents(&shell, &sources[..1], &["gemini"]);
    let several = contents(&shell, &sources, &["Gemini, first", "Gemini, “second”"]);
    for (job, setup, source) in [
        (&one, None, None),
        (&several, Some(1), Some("the second issue.pdf")),
    ] {
        let label = setup.map(|n: usize| job.setups[n].label.clone());
        let asked = || RunAsked {
            files: Vec::new(),
            units_of: Some(UnitsOf {
                job: job.id.to_string(),
                setup: label.clone(),
                source: source.map(String::from),
                units: Vec::new(),
            }),
            ..f.run(false, None)
        };
        let refused = commands::run(&shell, asked(), OUT).await.unwrap_err();
        assert_eq!(refused.code(), Code::Usage);
        let command = suggested(&refused.to_string());
        assert_eq!(command[..2], ["kalamu-cli", "units"], "{refused}");
        let args: Vec<&str> = command[2..].iter().map(String::as_str).collect();
        assert_eq!(units(&shell, &args).unwrap(), Code::Done, "{refused}");

        // For what was asked, and nothing else.
        let made = shell.store.units(job.id).unwrap();
        assert_eq!(made.len(), 2);
        let wanted = (
            job.setups[setup.unwrap_or(0)].id,
            job.sources[usize::from(source.is_some())].id,
        );
        assert!(made.iter().all(|u| (u.setup_id, u.source_id) == wanted));
        let code = commands::run(&shell, asked(), OUT).await.unwrap();
        assert_eq!(code, Code::Done);
    }
}
