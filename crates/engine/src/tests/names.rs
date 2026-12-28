//! The names a job's files take, fixed: sources of the same name told apart in the job's order
//! (case ignored), items cut from a document (#50) written beside it, videos named by their
//! title, comparisons by set-up and translations by language. Names worked out for the whole job
//! at once must be those worked out for one source, and a job resumed half-way names its files
//! as one run through does.

use std::path::Path;

use kalamu_core::{DerivedFrom, LanguageChoice, LanguageCode};

use super::*;

/// Each source's files under each set-up, as `folder/base` from the temporary folder.
fn names(f: &Fixture, job: &Job) -> Vec<String> {
    let all = crate::output::OutputNames::of(job);
    let mut out = Vec::new();
    for source in &job.sources {
        for setup in &job.setups {
            let (dir, base) = all.base(job, source, &setup.label);
            // One source's names, worked out alone, are the same.
            let alone = crate::output::OutputNames::of_source(job, source.id);
            assert_eq!(
                alone.base(job, source, &setup.label),
                (dir.clone(), base.clone())
            );
            let folder = dir
                .strip_prefix(f.dir.path())
                .map(|d| d.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| dir.display().to_string());
            out.push(format!("{folder}/{base}"));
        }
    }
    out
}

/// A source at `folder/name` in the temporary folder, as the template with another name.
fn at(f: &Fixture, template: &SourceFile, folder: &str, name: &str) -> SourceFile {
    SourceFile {
        id: SourceId::new(),
        path: f.dir.path().join(folder).join(name).display().to_string(),
        file_name: name.into(),
        ..template.clone()
    }
}

/// Sources whose names meet: the same stem in one folder, another folder, another case; an item
/// cut from the first `Scan.pdf`; and two videos of nearly the same title.
fn meeting(f: &Fixture) -> Vec<SourceFile> {
    let template = f.pdf("template.pdf", 1);
    let first = at(f, &template, "janvier", "Scan.pdf");
    let item = SourceFile {
        derived_from: Some(DerivedFrom {
            snapshot_id: "snapshot".into(),
            job_id: JobId::new(),
            setup_id: SetupId::new(),
            source_id: first.id,
            original_path: first.path.clone(),
            unit: None,
            timed: false,
            pseudonymised: false,
            made_with: None,
            upstream_sha256: None,
            made_from: None,
            placed: false,
            has_pages: false,
        }),
        ..at(f, &template, "snapshots", "Scan.pdf")
    };
    let video = |title: &str| SourceFile {
        id: SourceId::new(),
        path: "https://www.youtube.com/watch?v=abc".into(),
        file_name: title.into(),
        kind: InputKind::YouTube,
        ..template.clone()
    };
    vec![
        first,
        at(f, &template, "février", "scan.pdf"),
        at(f, &template, "janvier", "Scan.tif"),
        at(f, &template, "janvier", "lettre.v2.pdf"),
        item,
        at(f, &template, "mars", "SCAN.PDF"),
        video("Conférence v1.2"),
        video("conférence V1.2"),
    ]
}

/// A job of these sources and models, set up in memory: names are worked out from the job alone,
/// so it need not be one the engine would start (videos beside their sources, a recording's
/// task over PDFs).
fn job_of(
    f: &Fixture,
    task: Task,
    models: &[&str],
    sources: Vec<SourceFile>,
    into: Option<&str>,
) -> Job {
    let mut job = f.new_job(sources[..1].to_vec(), models);
    // Each job made here is on the same first source: none takes another's names into account.
    job.output.labelled = false;
    job.output.numbered = None;
    job.task = task;
    job.sources = sources;
    if let Some(folder) = into {
        job.output.destination =
            OutputDestination::Folder(f.dir.path().join(folder).display().to_string());
    }
    job
}

/// The first sources of [`meeting`].
fn first(f: &Fixture, n: usize) -> Vec<SourceFile> {
    let mut sources = meeting(f);
    sources.truncate(n);
    sources
}

#[test]
fn output_names_are_fixed() {
    let f = fixture();
    let extraction = Task::TextExtraction;

    // Beside each source: only those in one folder meet, the item beside its original.
    let job = job_of(&f, extraction, &["fake-model"], first(&f, 6), None);
    assert_eq!(
        names(&f, &job),
        [
            "janvier/Scan",
            "février/scan",
            "janvier/Scan (2)",
            "janvier/lettre.v2",
            "janvier/Scan (3)",
            "mars/SCAN",
        ]
    );

    // Into one folder: every `scan` meets, whatever its case or folder; a video keeps its dots.
    let job = job_of(&f, extraction, &["fake-model"], meeting(&f), Some("out"));
    assert_eq!(
        names(&f, &job),
        [
            "out/Scan",
            "out/scan (2)",
            "out/Scan (3)",
            "out/lettre.v2",
            "out/Scan (4)",
            "out/SCAN (5)",
            "out/Conférence v1.2",
            "out/conférence V1.2 (2)",
        ]
    );

    // A comparison translated: the number, then the set-up, then the language.
    let mut job = job_of(
        &f,
        Task::Translation,
        &["flash", "pro"],
        first(&f, 3),
        Some("out"),
    );
    job.settings.languages = LanguageChoice::Explicit(vec![LanguageCode::new("zh-Hans")]);
    assert_eq!(
        names(&f, &job),
        [
            "out/Scan.flash.translated.zh-hans",
            "out/Scan.pro.translated.zh-hans",
            "out/scan (2).flash.translated.zh-hans",
            "out/scan (2).pro.translated.zh-hans",
            "out/Scan (3).flash.translated.zh-hans",
            "out/Scan (3).pro.translated.zh-hans",
        ]
    );

    // A source whose own name is another's number is numbered again (#238), whichever comes
    // first.
    let template = f.pdf("template.pdf", 1);
    let job = job_of(
        &f,
        extraction,
        &["fake-model"],
        vec![
            at(&f, &template, "janvier", "scan.pdf"),
            at(&f, &template, "janvier", "scan.tif"),
            at(&f, &template, "janvier", "scan (2).pdf"),
            at(&f, &template, "février", "Scan (3).pdf"),
            at(&f, &template, "février", "scan.pdf"),
            at(&f, &template, "février", "scan.tif"),
        ],
        Some("out"),
    );
    assert_eq!(
        names(&f, &job),
        [
            "out/scan",
            "out/scan (2)",
            "out/scan (2) (2)",
            "out/Scan (3)",
            "out/scan (4)",
            "out/scan (5)",
        ]
    );

    // Each task's own ending, after the number.
    for (task, ending) in [
        (Task::Analysis, ".analysis"),
        (Task::Contents, ".contents"),
        (Task::TextCorrection, ".corrected"),
        (Task::Translation, ".translated"),
        (Task::AudioTranscription, ""),
    ] {
        let job = job_of(&f, task, &["fake-model"], first(&f, 2), Some("out"));
        assert_eq!(
            names(&f, &job),
            [format!("out/Scan{ending}"), format!("out/scan (2){ending}")],
            "{task:?}"
        );
    }
}

/// Two sources whose names differ, and one of whose files would be another's by its whole name:
/// the later one is numbered, whichever that is, and only when the job writes such files.
#[test]
fn a_source_is_numbered_when_one_of_its_files_would_be_another_s() {
    use ExportFormat::{Csv, Docx, Json, Txt};
    let f = fixture();
    let template = f.pdf("template.pdf", 1);
    let named = |sources: [&str; 2], formats: &[ExportFormat], page_before: bool| {
        let sources = sources.map(|name| at(&f, &template, "in", name)).to_vec();
        let mut job = job_of(
            &f,
            Task::TextExtraction,
            &["fake-model"],
            sources,
            Some("out"),
        );
        job.output.formats = formats.to_vec();
        job.setups[0].options.page_before = page_before;
        names(&f, &job)
    };
    // The record of `scan` and the `.json` of `scan.provenance`.
    let (scan, other) = ("scan.pdf", "Scan.Provenance.pdf");
    assert_eq!(
        named([scan, other], &[Txt, Json], false),
        ["out/scan", "out/Scan.Provenance (2)"]
    );
    assert_eq!(
        named([other, scan], &[Txt, Json], false),
        ["out/Scan.Provenance", "out/scan (2)"]
    );
    assert_eq!(
        named([scan, other], &[Txt, Docx], false),
        ["out/scan", "out/Scan.Provenance"],
        "no file of one is the other's"
    );
    // A register's entries joined over its pages, beside its table.
    let joined = "scan.joined.pdf";
    assert_eq!(
        named([joined, scan], &[Csv], true),
        ["out/scan.joined", "out/scan (2)"]
    );
    assert_eq!(
        named([joined, scan], &[Csv], false),
        ["out/scan.joined", "out/scan"]
    );
}

/// Every file of a job is its own source's, whatever the sources are called: the records and the
/// `.json` results of `scan.pdf` and `scan.provenance.pdf` say which they are of, and each record
/// lists the files written with it as they are on the disk.
#[tokio::test]
async fn each_file_of_a_job_is_its_own_source_s() {
    for order in [
        ["scan.pdf", "scan.provenance.pdf"],
        ["scan.provenance.pdf", "scan.pdf"],
    ] {
        let f = fixture();
        let out = f.dir.path().join("out");
        let sources = [f.pdf(order[0], 1), f.pdf(order[1], 2)];
        let job = job_into(&f, &sources, &out);
        assert_eq!(f.run(job.id).await, JobStatus::Completed);
        let mut written = f.engine.outputs(job.id).unwrap_or_default();
        assert_eq!(written.len(), 6, "{order:?}: {written:?}");
        written.sort();
        written.dedup();
        assert_eq!(written.len(), 6, "{order:?}: {written:?}");
        assert_eq!(listed(&out).len(), 6, "{order:?}");
        let read = |path: &Path| -> serde_json::Value {
            serde_json::from_slice(&std::fs::read(path).unwrap_or_default()).unwrap_or_default()
        };
        let names = crate::output::OutputNames::of(&job);
        for source in &job.sources {
            let (dir, base) = names.base(&job, source, "");
            let result = read(&dir.join(format!("{base}.json")));
            assert_eq!(result["schema"], "kalamu-result", "{order:?} {base}");
            assert_eq!(result["source"]["sha256"], source.sha256.as_str());
            assert!(result["provenance"].get("files").is_none());
            let record = read(&dir.join(format!("{base}.provenance.json")));
            assert_eq!(record["source"]["sha256"], source.sha256.as_str());
            for (file, name) in [(0, "txt"), (1, "json")] {
                let file = &record["files"][file];
                let name = format!("{base}.{name}");
                let bytes = std::fs::read(dir.join(&name)).unwrap_or_default();
                assert_eq!(file["file_name"], name.as_str());
                assert_eq!(file["size_bytes"], bytes.len());
                assert_eq!(
                    file["sha256"],
                    kalamu_core::fingerprint::sha256_hex(&bytes).as_str()
                );
            }
        }
        // A copy in one format takes the names the job's own files have.
        let copies = f.dir.path().join("copies");
        let exported = f
            .engine
            .export_to(job.id, ExportFormat::Txt, &copies, None, false)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(exported.files.len(), 2);
        assert!(listed(&copies).iter().all(|name| out.join(name).is_file()));
    }
}

/// The files in a folder, by name.
fn listed(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// Three PDFs whose names meet once numbered, as Windows names copies (#238): `scan.pdf` and
/// another `scan.pdf` from another folder, which becomes `scan (2)`, and `scan (2).pdf`, whose
/// own name that is. Each has its own number of pages, so its text and fingerprint are its own.
fn clashing(f: &Fixture) -> Vec<SourceFile> {
    [
        ("a", "scan.pdf", 1),
        ("b", "scan.pdf", 2),
        ("a", "scan (2).pdf", 3),
    ]
    .into_iter()
    .map(|(folder, name, pages)| {
        let dir = f.dir.path().join(folder);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let path = dir.join(name);
        let bytes = kalamu_media::sample_pdf(&vec![(595.0, 842.0); pages], false);
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
    })
    .collect()
}

/// A job reading `sources` into `out`, as text and JSON.
fn job_into(f: &Fixture, sources: &[SourceFile], out: &Path) -> Job {
    f.engine
        .create_job(NewJob {
            name: "Scans".into(),
            task: Task::TextExtraction,
            sources: sources.to_vec(),
            setups: vec![SetupRequest {
                question_set: None,
                provider: ProviderId::new("fake"),
                model: "fake-model".into(),
                preset_id: None,
                label: None,
                options: Default::default(),
                merge: None,
            }],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt, ExportFormat::Json],
                destination: OutputDestination::Folder(out.display().to_string()),
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Whatever a job's record gives as a video's title or a set-up's label, its files are in the
/// folder of its results; a title that is a name stays as it was.
#[test]
fn a_record_never_names_a_file_outside_the_results_folder() {
    let f = fixture();
    let out = f.dir.path().join("results");
    let mut job = job_into(&f, &[f.pdf("scan.pdf", 1)], &out);
    job.output.labelled = true;
    job.sources[0].kind = InputKind::YouTube;
    let mut base = |title: &str, label: &str| {
        job.sources[0].file_name = title.into();
        let (dir, base) = crate::output::OutputNames::of(&job).base(&job, &job.sources[0], label);
        assert_eq!(dir, out);
        base
    };
    for (title, label) in [
        ("/etc/motd", "fake"),
        ("../../motd", "fake"),
        ("A talk", "../../fake"),
        ("A talk", "x/../../../fake"),
        ("..", ".."),
    ] {
        let file = out.join(format!("{}.txt", base(title, label)));
        assert_eq!(file.parent(), Some(out.as_path()), "{title} {label}");
        assert!(file.file_name().is_some(), "{title} {label}");
    }
    assert_eq!(
        base("A talk. Part 2 [v1]", "gemini-3.8-flash"),
        "A talk. Part 2 [v1].gemini-3.8-flash"
    );
}

/// The bases [`clashing`]'s sources write under, in their order.
const CLASHING: [&str; 3] = ["scan", "scan (2)", "scan (2) (2)"];

/// What `out` must hold for [`clashing`]'s sources: under each base, a text, a JSON and a
/// `provenance.json` of that source's own results, its text running to its last page and no
/// further, its provenance naming its fingerprint and its pages.
fn holds_each_its_own(out: &Path, sources: &[SourceFile]) {
    let mut expected: Vec<String> = CLASHING
        .iter()
        .flat_map(|base| ["json", "provenance.json", "txt"].map(|ext| format!("{base}.{ext}")))
        .collect();
    expected.sort();
    assert_eq!(listed(out), expected);
    let read = |name: String| {
        std::fs::read_to_string(out.join(&name)).unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    for (base, source) in CLASHING.iter().zip(sources) {
        let pages = source.page_count.unwrap_or_default();
        let last = format!("fake-model page {pages}");
        let beyond = format!("fake-model page {}", pages + 1);
        for ext in ["txt", "json"] {
            let text = read(format!("{base}.{ext}"));
            assert!(
                text.contains(&last) && !text.contains(&beyond),
                "{base}.{ext} holds another source's text: {text}"
            );
        }
        let provenance: serde_json::Value =
            serde_json::from_str(&read(format!("{base}.provenance.json")))
                .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            provenance["source"]["sha256"].as_str(),
            Some(source.sha256.as_str()),
            "{base}.provenance.json describes another source"
        );
        assert_eq!(provenance["pieces"].as_u64(), Some(u64::from(pages)));
    }
}

#[tokio::test]
async fn sources_whose_names_meet_once_numbered_each_write_their_own_files() {
    let f = fixture();
    let sources = clashing(&f);
    let out = f.dir.path().join("out");
    let job = job_into(&f, &sources, &out);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    holds_each_its_own(&out, &sources);

    // Written again, as after a correction, each source's files keep their names and content.
    for source in &job.sources {
        f.engine
            .write_outputs(&job, job.setups[0].id, source.id)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    holds_each_its_own(&out, &sources);
    // The list of the job's files names each once.
    let outputs = f.engine.outputs(job.id).unwrap_or_default();
    assert_eq!(outputs.len(), 9);
}

#[tokio::test]
async fn a_job_with_names_that_meet_resumed_half_way_names_its_files_as_one_run_through() {
    let f = fixture();
    let sources = clashing(&f);
    // Stopped after its first source, as by a crash: its files written, the two others' pages
    // in flight. Its files go, and the resumed run writes them all under the same names.
    let out = f.dir.path().join("resumed");
    let job = job_into(&f, &sources, &out);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    holds_each_its_own(&out, &sources);
    std::fs::remove_dir_all(&out).unwrap_or_else(|e| panic!("{e}"));
    for mut piece in f.store.pieces(job.id).unwrap_or_default() {
        if piece.source_id != job.sources[0].id {
            piece.status = PieceStatus::Running;
            f.store
                .upsert_piece(&piece)
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
    f.store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.engine.recover().unwrap_or_default(), vec![job.id]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    holds_each_its_own(&out, &sources);
}

#[tokio::test]
async fn a_job_resumed_half_way_names_its_files_as_one_run_through() {
    let f = fixture();
    let mut sources = Vec::new();
    for (folder, name) in [
        ("janvier", "Scan.pdf"),
        ("février", "scan.pdf"),
        ("mars", "SCAN.pdf"),
        ("avril", "lettre.pdf"),
    ] {
        let dir = f.dir.path().join(folder);
        std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let path = dir.join(name);
        let bytes = kalamu_media::sample_pdf(&[(595.0, 842.0)], false);
        std::fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
        sources.push(kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}")));
    }
    let job_into = |out: &Path| {
        f.engine
            .create_job(NewJob {
                name: "Scans".into(),
                task: Task::TextExtraction,
                sources: sources.clone(),
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("fake"),
                    model: "fake-model".into(),
                    preset_id: None,
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Txt, ExportFormat::Json],
                    destination: OutputDestination::Folder(out.display().to_string()),
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("{e}"))
    };

    let once = f.dir.path().join("once");
    let job = job_into(&once);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let expected: Vec<String> = ["SCAN (3)", "Scan", "lettre", "scan (2)"]
        .iter()
        .flat_map(|base| ["json", "provenance.json", "txt"].map(|ext| format!("{base}.{ext}")))
        .collect();
    let mut sorted = expected.clone();
    sorted.sort();
    assert_eq!(listed(&once), sorted);

    // A second job stopped after its first two sources, as by a crash: their files written,
    // the later sources' pages in flight. Its files go, and the resumed run writes them all.
    let resumed = f.dir.path().join("resumed");
    let job = job_into(&resumed);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    std::fs::remove_dir_all(&resumed).unwrap_or_else(|e| panic!("{e}"));
    for mut piece in f.store.pieces(job.id).unwrap_or_default() {
        if piece.source_id == job.sources[2].id || piece.source_id == job.sources[3].id {
            piece.status = PieceStatus::Running;
            f.store
                .upsert_piece(&piece)
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
    f.store
        .set_job_status(job.id, JobStatus::Running)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.engine.recover().unwrap_or_default(), vec![job.id]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    assert_eq!(listed(&resumed), sorted);
}

#[tokio::test]
async fn a_comparison_of_the_same_models_as_an_earlier_one_never_writes_over_its_files() {
    // #396: the second comparison wrote over the first one's files, and a job cancelled before
    // writing listed the earlier job's files as its own.
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 1);
    let models = ["fake-model", "priced-model"];
    let first = f.new_job(vec![source.clone()], &models);
    assert_eq!(first.output.numbered, None);
    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    let written = f.engine.outputs(first.id).unwrap_or_default();
    assert!(!written.is_empty());

    let second = f.new_job(vec![source.clone()], &models);
    assert_eq!(second.output.numbered, Some(2));
    // Not yet run: none of the first job's files is listed as its own.
    assert_eq!(
        f.engine.outputs(second.id).unwrap_or_default(),
        Vec::<String>::new()
    );
    assert_eq!(f.run(second.id).await, JobStatus::Completed);
    let theirs = f.engine.outputs(second.id).unwrap_or_default();
    let label = &second.setups[0].label;
    assert!(
        theirs
            .iter()
            .any(|p| p.ends_with(&format!("bulletin.{label} (2).txt"))),
        "{theirs:?}"
    );
    // The first job's files are still its own, and still there.
    assert_eq!(f.engine.outputs(first.id).unwrap_or_default(), written);
    assert!(written.iter().all(|p| !theirs.contains(p)));

    // A third takes the next number; a job of one model takes the plain names while they are
    // free, and the next number once its label is taken too.
    assert_eq!(
        f.new_job(vec![source.clone()], &models).output.numbered,
        Some(3)
    );
    let plain = f.new_job(vec![source.clone()], &["fake-model"]);
    assert!(!plain.output.labelled);
    assert_eq!(plain.output.numbered, None);
    let after = f.new_job(vec![source], &["fake-model"]);
    assert!(after.output.labelled);
    assert_eq!(after.output.numbered, Some(4));
}

#[tokio::test]
async fn a_job_exported_into_a_chosen_folder_is_named_there_as_its_own_files_are() {
    // `kalamu-cli export`: one format copied into another folder, named by the job's rule.
    let f = fixture();
    let sources = clashing(&f);
    let setup = |model: &str, label: &str| SetupRequest {
        question_set: None,
        provider: ProviderId::new("fake"),
        model: model.into(),
        preset_id: None,
        label: Some(label.into()),
        options: Default::default(),
        merge: None,
    };
    // Beside its sources, so `a/scan.pdf` and `b/scan.pdf` meet only in the chosen folder; a
    // comparison whose labels hold what neither system takes in a name.
    let job = f
        .engine
        .create_job(NewJob {
            name: "Scans".into(),
            task: Task::TextExtraction,
            sources: sources.clone(),
            setups: vec![
                setup("fake-model", "gemma3:12b"),
                setup("priced-model", "pro?"),
            ],
            settings: Default::default(),
            output: OutputSettings {
                formats: vec![ExportFormat::Txt],
                destination: OutputDestination::BesideSources,
                ..Default::default()
            },
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let (a, b) = (f.dir.path().join("a"), f.dir.path().join("b"));
    let before = (
        listed(&a),
        listed(&b),
        f.engine.outputs(job.id).unwrap_or_default(),
    );

    let chosen = f.dir.path().join("chosen");
    let exported = f
        .engine
        .export_to(job.id, ExportFormat::Markdown, &chosen, None, false)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(exported.problems.is_empty(), "{:?}", exported.problems);
    let expected: Vec<String> = CLASHING
        .iter()
        .flat_map(|base| ["gemma3-12b", "pro"].map(|label| format!("{base}.{label}.md")))
        .collect();
    let given: Vec<String> = exported
        .files
        .iter()
        .map(|p| {
            assert_eq!(p.parent(), Some(chosen.as_path()));
            p.file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(given, expected);
    // Only the copies: no `provenance.json`, nothing left half-written.
    let mut sorted = expected.clone();
    sorted.sort();
    assert_eq!(listed(&chosen), sorted);
    // Each copy holds its own source's text.
    for (base, source) in CLASHING.iter().zip(&sources) {
        let pages = source.page_count.unwrap_or_default();
        let text = std::fs::read_to_string(chosen.join(format!("{base}.gemma3-12b.md")))
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(text.contains(&format!("fake-model page {pages}")), "{text}");
        assert!(
            !text.contains(&format!("fake-model page {}", pages + 1)),
            "{text}"
        );
    }
    // The job's own files and marks are left as they were.
    assert_eq!(
        (
            listed(&a),
            listed(&b),
            f.engine.outputs(job.id).unwrap_or_default()
        ),
        before
    );
    assert!(
        f.store
            .outdated_files(Some(job.id))
            .unwrap_or_default()
            .is_empty()
    );

    // Never over the source itself: a name that is the source's takes `.kalamu`.
    let mut document = f
        .engine
        .export_document(&job, job.setups[0].id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let source = chosen.join("letter.txt");
    std::fs::write(&source, "the researcher's own text").unwrap_or_else(|e| panic!("{e}"));
    document.source.path = source.display().to_string();
    let written = crate::output::write_format(
        ExportFormat::Txt,
        Task::TextExtraction,
        false,
        &document,
        &chosen,
        "letter",
    )
    .unwrap_or_else(|e| panic!("{e}"))
    .unwrap_or_else(|e| panic!("{e}"));
    let written: Vec<PathBuf> = written.into_iter().map(|w| w.path).collect();
    assert_eq!(written, [chosen.join("letter.kalamu.txt")]);
    assert_eq!(
        std::fs::read_to_string(&source).unwrap_or_default(),
        "the researcher's own text"
    );
}

#[tokio::test]
async fn a_copy_takes_the_place_of_a_file_already_there_only_when_told_to() {
    // #583: `export --to`, and the app's export of a decision's answers, wrote over whatever
    // had the name in the folder chosen.
    let f = fixture();
    let sources = vec![
        f.pdf("letter.pdf", 1),
        f.pdf("letter.searchable.pdf", 2),
        f.pdf("diary.pdf", 1),
    ];
    let job = f.new_job(sources.clone(), &["fake-model"]);
    assert_eq!(f.run(job.id).await, JobStatus::Completed);
    let chosen = f.dir.path().join("chosen");
    std::fs::create_dir_all(&chosen).unwrap_or_else(|e| panic!("{e}"));
    let mine = chosen.join("letter.txt");
    std::fs::write(&mine, "my own transcription").unwrap_or_else(|e| panic!("{e}"));
    let export =
        |format, folder: &Path, replace| f.engine.export_to(job.id, format, folder, None, replace);

    // Asked first, with nothing written: neither over it nor beside it.
    let asked = export(ExportFormat::Txt, &chosen, false).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(asked.there, std::slice::from_ref(&mine));
    assert!(asked.files.is_empty());
    assert_eq!(listed(&chosen), ["letter.txt"]);
    let kept = std::fs::read_to_string(&mine).unwrap_or_default();
    assert_eq!(kept, "my own transcription");

    // Told to, it is replaced, and the others written with it.
    let written = export(ExportFormat::Txt, &chosen, true).unwrap_or_else(|e| panic!("{e}"));
    assert!(written.there.is_empty());
    assert_eq!(
        listed(&chosen),
        ["diary.txt", "letter.searchable.txt", "letter.txt"]
    );
    let text = std::fs::read_to_string(&mine).unwrap_or_default();
    assert!(text.contains("fake-model page 1"), "{text}");

    // Another file the job read keeps its place whatever is said.
    let folder = f.dir.path();
    let before = std::fs::read(&sources[1].path).unwrap_or_default();
    for replace in [false, true] {
        let refused = export(ExportFormat::SearchablePdf, folder, replace);
        assert!(
            matches!(&refused, Err(EngineError::Output(why)) if why.contains("letter.searchable.pdf")),
            "{refused:?}"
        );
    }
    assert_eq!(std::fs::read(&sources[1].path).unwrap_or_default(), before);
    assert!(!folder.join("diary.searchable.pdf").exists());
}
