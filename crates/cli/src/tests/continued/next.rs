//! The same pipeline run again later: what is new, what is read otherwise, what is no longer
//! kept, and what was already given; the earlier run and its corrections stay. And the record of
//! a run, exported for a colleague.

use super::*;

#[tokio::test(flavor = "multi_thread")]
async fn the_next_selection_gives_what_is_new_or_changed() {
    let mut d = Desk::new().await;
    let (first, record) = d.gone_on(&[]).await;
    assert_eq!(first.sources.len(), 3);
    // Its answers corrected in the review.
    let source = &first.sources[0];
    d.shell
        .engine
        .save_correction(kalamu_core::Correction {
            job_id: first.id,
            setup_id: first.setups[0].id,
            source_id: source.id,
            index: 0,
            text: Some("{\"summary\":\"As I read it.\"}".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap();
    let corrections =
        |d: &Desk| kalamu_core::JobStore::corrections(d.shell.store.as_ref(), first.id).unwrap();
    let corrected = corrections(&d);
    assert_eq!(corrected.len(), 1);

    // As it stands, there is nothing to give: all of it was given.
    let shown = d.shown(&[]).await;
    for file in ["kept.png", "hand.png", "note.txt"] {
        assert_eq!(becomes(&shown, file), "read_by_an_earlier_job", "{file}");
    }
    assert_eq!(shown["blockers"][0]["kind"], "nothing");
    let code = digest(&shown);
    let (ended, _) = d.go_on(&["--approve", &code, "--leave-behind"]).await;
    assert_eq!(ended.unwrap_err().code(), Code::Usage);

    // A month later: one more document kept, a text corrected, one set aside after all.
    d.done(&["projects", "decide", PROJECT, "keep", "later.txt"])
        .await;
    d.done(&["projects", "decide", PROJECT, "set-aside", "hand.png"])
        .await;
    d.correct("kept.png", "The strike of May 1932, corrected.");
    let shown = d.shown(&[]).await;
    let since = &shown["since"];
    let ids = |of: &Value| -> Vec<String> {
        let of = of.as_array().unwrap();
        of.iter().map(|v| v.as_str().unwrap().to_string()).collect()
    };
    assert_eq!(since["handoff_id"], record.id.to_string());
    assert_eq!(ids(&since["added"]), [d.document("later.txt").to_string()]);
    assert_eq!(ids(&since["changed"]), [d.document("kept.png").to_string()]);
    assert_eq!(
        ids(&since["unchanged"]),
        [d.document("note.txt").to_string()]
    );
    assert_eq!(since["removed"][0]["title"], "hand");
    assert_eq!(since["removed"][0]["why"], "set_aside");
    assert_eq!(since["pipeline_changed"], false);
    // It was judged by the text it had then.
    assert!(!row(&shown, "note.txt").changed);

    let before = d.model.analysed();
    let (second, now) = d.gone_on(&[]).await;
    assert_eq!(second.sources.len(), 2);
    assert_eq!(now.earlier, Some(record.id));
    assert_eq!(d.model.analysed().len(), before.len() + 2, "no text twice");
    // The earlier run is as it was.
    assert_eq!(d.shell.engine.job(first.id).unwrap().sources, first.sources);
    assert_eq!(corrections(&d), corrected);
    assert_eq!(d.projects().handoff(record.id).unwrap(), record);

    // All of them again, when it is asked: those unchanged too.
    let shown = d.shown(&["--again"]).await;
    for file in ["kept.png", "note.txt", "later.txt"] {
        assert_eq!(becomes(&shown, file), "read_by_the_job", "{file}");
    }
}

/// A pipeline that asks otherwise than it did is given every document again, and says so; one
/// that only writes another format is not.
#[tokio::test(flavor = "multi_thread")]
async fn a_pipeline_that_asks_otherwise_is_given_everything() {
    let mut d = Desk::new().await;
    d.gone_on(&[]).await;
    d.pipeline("json", &["--replace"]).await;
    let shown = d.shown(&[]).await;
    assert_eq!(shown["since"]["pipeline_changed"], false);
    assert_eq!(shown["counts"]["reads"], 0);

    std::fs::write(d.at("ask.md"), "Sum up the document in one line.").unwrap();
    let ask = d.path("ask.md");
    d.done(&["prompts", "edit", "Sum up", "--from", &ask]).await;
    let shown = d.shown(&[]).await;
    assert_eq!(shown["since"]["pipeline_changed"], true);
    assert_eq!(shown["counts"]["reads"], 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_selection_is_listed_shown_and_exported_for_a_colleague() {
    let mut d = Desk::new().await;
    let (job, record) = d.gone_on(&[]).await;
    let (ended, lines) = printed(d.cli(&["projects", "continued", PROJECT])).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0]["event"], "selection");
    assert_eq!(lines[0]["selection"]["id"], record.id.to_string());
    assert_eq!(lines[0]["selection"]["counts"]["reads"], 3);

    // Shown by its job's first characters, whole.
    let id = job.id.to_string();
    let (ended, lines) = printed(d.cli(&["projects", "continued", PROJECT, &id[..8]])).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let shown: Handoff = serde_json::from_value(lines[0]["record"].clone()).unwrap();
    assert_eq!(shown, record);

    // The job itself says what it was made of; one made otherwise says nothing of it.
    let (ended, lines) = printed(d.cli(&["status", &id[..8]])).await;
    assert_eq!(ended.unwrap(), Code::Done);
    assert_eq!(lines[0]["selection"]["id"], record.id.to_string());
    assert_eq!(lines[0]["selection"]["project_id"], d.project.to_string());
    let reading = d.readings[0].to_string();
    let (_, lines) = printed(d.cli(&["status", &reading[..8]])).await;
    assert_eq!(lines[0]["job"]["id"], reading);
    assert!(lines[0].get("selection").is_none());

    let file = d.path("strikes.json");
    d.done(&["projects", "export", "selection", PROJECT, &id[..8], &file])
        .await;
    let json = std::fs::read_to_string(d.at("strikes.json")).unwrap();
    let csv = std::fs::read_to_string(d.at("strikes.csv")).unwrap();
    let manifest: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(manifest["format"], "kalamu-selection-manifest");
    // Neither says where anything is on this computer.
    let here = d.f.dir.path().display().to_string();
    for text in [&json, &csv] {
        assert!(!text.contains(&here));
        assert!(!text.contains(&here.replace('\\', "\\\\")));
    }

    // Every source of the job is a row, by the names its provenance has for them.
    let rows: Vec<&str> = csv.lines().skip(1).collect();
    assert_eq!(rows.len(), 9);
    let read: Vec<&&str> = rows
        .iter()
        .filter(|r| r.contains("read_by_the_job"))
        .collect();
    assert_eq!(read.len(), job.sources.len());
    for source in &job.sources {
        let row = read.iter().find(|r| r.contains(&source.id.to_string()));
        let row = row.unwrap_or_else(|| panic!("{} has no row", source.file_name));
        assert!(row.contains(&job.id.to_string()));
        assert!(row.contains(&source.sha256));
    }
}

/// A person reads the same thing in words.
#[tokio::test(flavor = "multi_thread")]
async fn it_is_said_in_words_too() {
    let mut d = Desk::new().await;
    let words = ["projects", "continue", PROJECT, "--pipeline", PIPELINE];
    let parsed = command_line(words.map(OsString::from)).unwrap();
    let Command::Projects(args) = parsed.command else {
        panic!("not projects");
    };
    let plain = Out {
        json: false,
        said: false,
    };
    let (ended, lines) = written(async { crate::projects::dispatch(&d.shell, args, plain) }).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let said = lines.join("\n");
    for part in [
        "“Box 1932”: 9 document(s), 5 kept (1 by hand), 1 set aside (0 by hand), 3 undecided",
        "Does this page speak of a strike?",
        "To be read, 3:",
        "hand: the text of “Letters”",
        "decided by hand; the model answered no",
        "note: its own file; decided by the thresholds",
        "Kept, and read several times with no reading preferred",
        "unread: nothing was read of it into text yet",
        "waiting: the model answered yes (yes 0.50), waiting for your decision",
        "refused: the question could not be answered",
        "later: not asked",
        "Google Gemini",
        "--approve",
    ] {
        assert!(said.contains(part), "no “{part}” in:\n{said}");
    }
    // Its record too.
    d.gone_on(&[]).await;
    let parsed = command_line(["projects", "continued", PROJECT, PIPELINE].map(OsString::from));
    let Command::Projects(args) = parsed.unwrap().command else {
        panic!("not projects");
    };
    let (ended, lines) = written(async { crate::projects::dispatch(&d.shell, args, plain) }).await;
    assert_eq!(ended.unwrap(), Code::Done);
    let said = lines.join("\n");
    assert!(said.contains("Given to “Summaries”, 3:"), "{said}");
}
