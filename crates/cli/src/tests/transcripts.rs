//! Subtitle files as timed transcripts (#674), from the command line: looked at, a malformed one
//! named by its line; imported whole or not at all without a call; paired with a recording; sent
//! on as a text alone; and said to be what they are wherever files are named.

use kalamu_core::captions;
use serde_json::Value;

use super::*;

const SRT: &str = "\
1
00:00:01,000 --> 00:00:04,200
Fatou: Où êtes-vous né ?
أين ولدت؟

2
00:00:04,200 --> 00:00:05,000
Oumar: À Gao.

3
00:00:04,800 --> 00:00:05,600
Fatou: Oui.

4
00:00:06,000 --> 00:00:07,000
Oumar: Oui.

";

struct Desk {
    folder: Folder,
    shell: Shell,
}

impl Desk {
    fn new() -> Self {
        let folder = Folder::new();
        let shell = folder.shell();
        Self { folder, shell }
    }

    fn put(&self, name: &str, content: impl AsRef<[u8]>) -> String {
        let path = self.folder.dir.path().join(name);
        std::fs::write(&path, content).unwrap();
        path.display().to_string()
    }

    async fn run(&mut self, words: &[&str]) -> (Result<Code, CliError>, Vec<Value>) {
        let cli = command_line(words).unwrap();
        printed(crate::dispatch_with_shell(
            &mut self.shell,
            cli.command,
            false,
            OUT,
        ))
        .await
    }

    async fn done(&mut self, words: &[&str]) -> Vec<Value> {
        let (ended, lines) = self.run(words).await;
        assert_eq!(ended.unwrap(), Code::Done, "{words:?}");
        lines
    }
}

fn event<'a>(lines: &'a [Value], event: &str) -> &'a Value {
    let found = lines.iter().find(|line| line["event"] == event);
    found.unwrap_or_else(|| panic!("no {event}: {lines:?}"))
}

fn wav() -> Vec<u8> {
    let mut wav = Vec::new();
    wav.extend(b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00");
    wav.extend(8_000u32.to_le_bytes());
    wav.extend(16_000u32.to_le_bytes());
    wav.extend(b"\x02\x00\x10\x00data");
    wav.extend(16_000u32.to_le_bytes());
    wav.extend(vec![0; 16_000]);
    wav
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subtitle_file_is_looked_at_and_a_malformed_one_named_by_its_line() {
    let mut d = Desk::new();
    let good = d.put("entretien.srt", SRT);
    d.put("entretien.wav", wav());
    let broken = d.put(
        "coupé.srt",
        "1\n00:00:01,000 --> 00:00:02,000\nOui.\n\n2\n00:00:03,000 -> 4\nNon.\n",
    );
    let (ended, lines) = d.run(&["transcripts", "check", &good, &broken]).await;
    assert_eq!(ended.unwrap(), Code::Unfinished);
    let found = event(&lines, "subtitles");
    assert_eq!(found["preview"]["cues"], 4);
    assert_eq!(found["preview"]["names"][0]["name"], "Fatou");
    assert_eq!(found["preview"]["notes"][0]["about"], "overlap");
    assert_eq!(found["recording"]["file_name"], "entretien.wav");
    assert_eq!(found["recording"]["doubt"]["kind"], "ends_before");
    let refused = event(&lines, "not_read");
    assert_eq!(refused["faults"][0]["number"], 2);
    assert_eq!(refused["faults"][0]["line"], 5);
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("subtitle 2, line 5:")
    );
    assert!(d.shell.engine.jobs().unwrap().is_empty());

    // For a person: what it holds, one thing a line.
    let cli = command_line(["transcripts", "check", &good]).unwrap();
    let person = Out::default();
    let run = crate::dispatch_with_shell(&mut d.shell, cli.command, false, person);
    let (_, said) = written(run).await;
    let said = said.join("\n");
    for line in [
        "entretien.srt: 4 subtitle(s) in SRT, 00:00:01 to 00:00:07",
        "  first     00:00:01  Fatou: Où êtes-vous né ? / أين ولدت؟",
        "  names     Fatou (2), Oumar (2): read as speakers",
        "  note      1 begins before another has ended: both keep their times (subtitle 3, line 11)",
        "  recording entretien.wav, 00:00:01: it may be another one's, as it ends before",
    ] {
        assert!(said.contains(line), "{line}\n{said}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_import_is_a_finished_job_tied_to_its_project_and_sent_on_as_text_alone() {
    let mut d = Desk::new();
    d.done(&["projects", "new", "Entretiens"]).await;
    let file = d.put("entretien.srt", SRT);
    let recording = d.put("entretien.wav", wav());
    let import = [
        "transcripts",
        "import",
        &file,
        "--recordings-beside",
        "--language",
        "fr,ar",
        "--project",
        "entretiens",
    ];
    let lines = d.done(&import).await;
    assert_eq!(d.folder.calls(), 0);
    let made = event(&lines, "imported");
    assert_eq!(
        (&made["name"], &made["files"]),
        (&"entretien".into(), &1.into())
    );
    let transcript = event(&lines, "transcript");
    assert_eq!(transcript["recording"]["path"], recording.as_str());
    let names = &transcript["imported"]["names_read_as_speakers"];
    assert_eq!(names, &serde_json::json!(["Fatou", "Oumar"]));
    let tied = event(&lines, "tied");
    assert_eq!(tied["documents"].as_array().unwrap().len(), 1);
    let job = made["job"].as_str().unwrap().to_string();

    // What it says of itself, and the file written back.
    let cli = command_line(["status", &job]).unwrap();
    let run = crate::dispatch_with_shell(&mut d.shell, cli.command, false, Out::default());
    let said = written(run).await.1.join("\n");
    assert!(said.contains("imported from SRT subtitles on "), "{said}");
    assert!(said.contains("recording entretien.wav, 00:00:01"), "{said}");
    assert!(!said.contains("  model "), "{said}");
    let results = d.folder.results();
    std::fs::create_dir_all(&results).unwrap();
    let to = results.display().to_string();
    let lines = d.done(&["export", &job, "srt", "--to", &to]).await;
    let written = event(&lines, "written")["file"].as_str().unwrap();
    assert_eq!(std::fs::read_to_string(written).unwrap(), SRT);

    // It is never run; its text is, once agreed to, and the recording is no part of it.
    let (ended, _) = d.run(&["resume", &job, "--allow-send"]).await;
    let refused = ended.unwrap_err();
    assert!(refused.to_string().contains("imported"), "{refused}");
    let text_of = [
        "run",
        "--task",
        "translation",
        "--language",
        "en",
        "--text-of",
        &job,
    ];
    let (ended, _) = d.run(&text_of).await;
    assert_eq!(ended.unwrap_err().code(), Code::Consent);
    assert_eq!(d.folder.calls(), 0);

    // The project's document is no file to read: its transcript is.
    let from_project = [
        "run",
        "--task",
        "translation",
        "--language",
        "en",
        "--project",
        "entretiens",
        "--dry-run",
    ];
    let (ended, lines) = d.run(&from_project).await;
    assert_eq!(ended.unwrap_err().code(), Code::Usage);
    assert_eq!(event(&lines, "left_out")["why"], "subtitles");
}

#[tokio::test(flavor = "multi_thread")]
async fn files_are_imported_as_their_researcher_says_or_not_at_all() {
    let mut d = Desk::new();
    let one = d.put("un.srt", SRT);
    let two = d.put("deux.srt", SRT.replace("Fatou", "Note"));
    let broken = d.put("trois.srt", "1\n00:00:09,000 --> 00:00:02,000\nNon.\n");
    let (ended, _) = d.run(&["transcripts", "import", &one, &broken]).await;
    let refused = ended.unwrap_err();
    assert!(
        refused
            .to_string()
            .contains("trois.srt: subtitle 1, line 2:"),
        "{refused}"
    );
    assert!(d.shell.engine.jobs().unwrap().is_empty());
    let (ended, _) = d
        .run(&["transcripts", "import", &one, &two, "--recording", &one])
        .await;
    assert_eq!(ended.unwrap_err().code(), Code::Usage);
    let wrong = ["transcripts", "import", &one, "--project", "nowhere"];
    assert_eq!(d.run(&wrong).await.0.unwrap_err().code(), Code::NotFound);
    assert!(d.shell.engine.jobs().unwrap().is_empty());

    let speakers = |lines: &[Value]| -> Vec<Value> {
        let said = lines.iter().filter(|l| l["event"] == "transcript");
        said.map(|l| l["imported"]["names_read_as_speakers"].clone())
            .collect()
    };
    let named = [
        "transcripts",
        "import",
        &one,
        &two,
        "--name",
        "Deux",
        "--speaker",
        "Oumar",
    ];
    let lines = d.done(&named).await;
    let only = serde_json::json!(["Oumar"]);
    assert_eq!(speakers(&lines), [only.clone(), only]);
    assert_eq!(event(&lines, "imported")["name"], "Deux");
    let lines = d
        .done(&["transcripts", "import", &one, "--no-speakers"])
        .await;
    assert_eq!(speakers(&lines), [Value::Null]);
    let job = event(&lines, "imported")["job"]
        .as_str()
        .unwrap()
        .to_string();
    let text = d.done(&["text", &job]).await;
    assert!(
        text[0]["text"]
            .as_str()
            .unwrap()
            .contains("Fatou: Où êtes-vous né ?")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_recording_is_paired_later_and_taken_away() {
    let mut d = Desk::new();
    let (one, two) = (d.put("un.srt", SRT), d.put("deux.srt", SRT));
    let recording = d.put("cassette.wav", wav());
    let lines = d.done(&["transcripts", "import", &one, &two]).await;
    let job = event(&lines, "imported")["job"]
        .as_str()
        .unwrap()
        .to_string();
    let which = d.run(&["transcripts", "pair", &job, &recording]).await.0;
    assert_eq!(which.unwrap_err().code(), Code::Usage);
    let pair = [
        "transcripts",
        "pair",
        &job,
        &recording,
        "--source",
        "deux.srt",
    ];
    let lines = d.done(&pair).await;
    let paired = event(&lines, "paired");
    assert_eq!(paired["file"], "deux.srt");
    assert_eq!(paired["recording"]["duration_ms"], 1_000);
    assert_eq!(paired["recording"]["doubt"]["kind"], "ends_before");
    let kept = d
        .shell
        .engine
        .job(jobs::find_job(&d.shell.engine, &job).unwrap())
        .unwrap();
    let recordings: Vec<bool> = kept
        .sources
        .iter()
        .map(|s| s.recording().is_some())
        .collect();
    assert_eq!(recordings, [false, true]);
    let none = [
        "transcripts",
        "pair",
        &job,
        "--none",
        "--source",
        "deux.srt",
    ];
    assert_eq!(
        event(&d.done(&none).await, "paired")["recording"],
        Value::Null
    );
    let not_one = ["transcripts", "pair", &job, &one, "--source", "deux.srt"];
    let refused = d.run(&not_one).await.0.unwrap_err();
    assert!(refused.to_string().contains("un.srt"), "{refused}");
}

/// Named where files to read are, a subtitle file is said to be one; met in a folder of
/// recordings, it is what their transcription wrote.
#[tokio::test(flavor = "multi_thread")]
async fn a_subtitle_file_among_files_to_read_is_set_aside() {
    let mut d = Desk::new();
    let subtitles = d.put("entretien.srt", SRT);
    let run = [
        "run",
        "--task",
        "translation",
        "--language",
        "en",
        &subtitles,
    ];
    let (ended, lines) = d.run(&run).await;
    assert_eq!(ended.unwrap_err().code(), Code::Usage);
    assert_eq!(event(&lines, "set_aside")["kind"], "captions");
    let folder = d.folder.dir.path().join("cassettes");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("a.srt"), SRT).unwrap();
    std::fs::write(folder.join("a.txt"), "Bonjour.").unwrap();
    let folder = folder.display().to_string();
    d.done(&["projects", "new", "Cassettes"]).await;
    let lines = d.done(&["projects", "add", "cassettes", &folder]).await;
    assert_eq!(event(&lines, "document")["file"], "a.txt");
    assert!(lines.iter().all(|line| line["event"] != "set_aside"));
    let (ended, lines) = d.run(&["projects", "add", "cassettes", &subtitles]).await;
    assert_eq!(ended.unwrap_err().code(), Code::NotFound);
    assert_eq!(event(&lines, "set_aside")["file"], "entretien.srt");
    assert!(captions::read(SRT.as_bytes()).is_ok());
}
