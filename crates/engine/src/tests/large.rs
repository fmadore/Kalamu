//! A large job timed (#143): 5,000 one-page sources read by two set-ups, every page stored with
//! the size of a real page's answer, a few corrections and refused answers, and each source a
//! document in two projects. Ignored by default; run it with
//! `cargo test -p kalamu-engine --release large_job -- --ignored --nocapture`, and with
//! `KALAMU_LARGE_SOURCES=2000` before it for the smaller job the earlier rounds measured.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use kalamu_core::{
    Charge, Document, DocumentId, DocumentLink, ExportError, PieceRef, PieceState, Project,
    ProjectId, ProjectStore, Setup, StoredResult, TextRegion,
};

use super::*;

/// The issue's 5,000 sources, unless `KALAMU_LARGE_SOURCES` says otherwise.
fn sources_count() -> usize {
    std::env::var("KALAMU_LARGE_SOURCES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5_000)
}

/// Time spent in each step of writing files, with how often and how many bytes.
#[derive(Default)]
struct Steps(BTreeMap<String, (f64, usize, usize)>);

impl Steps {
    fn add(&mut self, step: impl Into<String>, start: Instant, bytes: usize) {
        let entry = self.0.entry(step.into()).or_default();
        entry.0 += ms(start);
        entry.1 += 1;
        entry.2 += bytes;
    }

    fn print(&self, per: usize) {
        let total: f64 = self.0.values().map(|v| v.0).sum();
        for (step, (time, count, bytes)) in &self.0 {
            eprintln!(
                "  {step:<28} {:>8.3} ms a source  {:>5.1} %  ({count} times, {} bytes each)",
                time / per as f64,
                100.0 * time / total,
                bytes / (*count).max(1)
            );
        }
        eprintln!("  {:<28} {:>8.3} ms a source", "all", total / per as f64);
    }
}

/// What `write_files` does for one source under one set-up, step by step, each timed.
fn write_split(
    f: &Fixture,
    job: &Job,
    names: &dyn Fn(&SourceFile, &str) -> (PathBuf, String),
    source: &SourceFile,
    setup: &Setup,
    steps: &mut Steps,
) {
    let start = Instant::now();
    let pieces = f.store.source_pieces(job.id, setup.id, source.id);
    let marks = f.store.outdated_files(Some(job.id));
    assert!(pieces.is_ok() && marks.is_ok());
    steps.add("store: pieces and marks", start, 0);

    let start = Instant::now();
    let document = f
        .engine
        .export_document(job, setup.id, source.id)
        .unwrap_or_else(|e| panic!("{e}"));
    steps.add("read: export_document", start, 0);

    let start = Instant::now();
    let (dir, base) = names(&document.source, &setup.label);
    steps.add("names: output base", start, 0);

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for format in &job.output.formats {
        let Some(exporter) = kalamu_export::exporter(*format) else {
            continue;
        };
        if !exporter.supports(job.task) {
            continue;
        }
        let start = Instant::now();
        let rendered = match exporter.export_files(&document) {
            Ok(files) => files,
            Err(ExportError::Unsupported(_)) => continue,
            Err(e) => panic!("{e}"),
        };
        steps.add(
            format!("render: {}", format.extension()),
            start,
            rendered.iter().map(|f| f.bytes.len()).sum(),
        );
        files.extend(rendered.into_iter().map(|f| (f.suffix, f.bytes)));
    }
    let start = Instant::now();
    let provenance = serde_json::to_vec_pretty(&document.provenance).unwrap_or_default();
    steps.add("render: provenance.json", start, provenance.len());
    files.push(("provenance.json".into(), provenance));

    for (ext, bytes) in files {
        let path = dir.join(format!("{base}.{ext}"));
        let tmp = path.with_file_name(".kalamu.pending");
        let start = Instant::now();
        std::fs::write(&tmp, &bytes).unwrap_or_else(|e| panic!("{e}"));
        steps.add(format!("disk: write {ext}, pending"), start, bytes.len());
        let start = Instant::now();
        std::fs::rename(&tmp, &path).unwrap_or_else(|e| panic!("{e}"));
        steps.add(format!("disk: rename {ext}"), start, 0);
    }
}

/// What writing a file costs on this disk, apart from what is in it: small files and larger
/// ones, written new or over themselves, straight or through a temporary file renamed.
fn disk_probe(root: &Path) {
    let dir = root.join("probe");
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
    let n = 500;
    let probe = |label: &str, size: usize, atomic: bool, prefix: &str| {
        let bytes = vec![b'x'; size];
        let start = Instant::now();
        for i in 0..n {
            let path = dir.join(format!("{prefix}-{i}.txt"));
            if atomic {
                crate::output::write_atomic(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
            } else {
                std::fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
            }
        }
        eprintln!("  {label:<44} {:.3} ms a file", ms(start) / n as f64);
    };
    probe("1 KB, new, written straight", 1_000, false, "a");
    probe("1 KB, over itself, written straight", 1_000, false, "a");
    probe("1 KB, new, temporary file renamed", 1_000, true, "b");
    probe(
        "1 KB, over itself, temporary file renamed",
        1_000,
        true,
        "b",
    );
    probe("100 KB, new, written straight", 100_000, false, "c");
    probe("100 KB, new, temporary file renamed", 100_000, true, "d");
    let start = Instant::now();
    for i in 0..n {
        let _ = dir.join(format!("a-{i}.txt")).is_file();
    }
    eprintln!(
        "  {:<44} {:.3} ms a file",
        "is_file on an existing file",
        ms(start) / n as f64
    );
}

/// The engine over a database file, as the app opens it, in a temporary folder.
fn on_disk() -> Fixture {
    let dir = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let store = Arc::new(
        SqliteStore::open(&dir.path().join("kalamu.db")).unwrap_or_else(|e| panic!("store: {e}")),
    );
    let fake = Fake::new();
    let engine = test_engine(
        store.clone(),
        vec![fake.clone()],
        kalamu_catalog::Catalog::bundled(),
        EngineConfig {
            app_version: "test".into(),
            listening_cache: dir.path().join("listening"),
            snapshots: dir.path().join("snapshots"),
            ..EngineConfig::default()
        },
    );
    Fixture {
        engine,
        fake,
        store,
        dir,
    }
}

/// A page's answer of about 9 KB, as an OCR model's with its blocks placed.
fn answer(model: &str, source: usize) -> ProcessOutput {
    let line = format!("{model} reads line of source {source}, with the words a page holds. ");
    let regions = (0..40)
        .map(|i| TextRegion::block(0.05, 0.02 * i as f32, 0.9, 0.02, line.repeat(2)))
        .collect();
    ProcessOutput {
        text: line.repeat(40),
        usage: Usage {
            input_tokens: 1500,
            output_tokens: 900,
            ..Usage::default()
        },
        model_version: Some(format!("{model}-001")),
        regions,
        truncated: source.is_multiple_of(97),
        ..ProcessOutput::default()
    }
}

/// Milliseconds since `start`.
fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// A job of `count` one-page documents, all read by two set-ups, each answer the size of a real
/// page's.
fn read_by_two(f: &Fixture, count: usize) -> Job {
    let template = f.pdf("template.pdf", 1);
    let bytes = std::fs::read(&template.path).unwrap_or_default();
    let sources: Vec<SourceFile> = (0..count)
        .map(|i| {
            let name = format!("page-{i:04}.pdf");
            let path = f.dir.path().join(&name);
            std::fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
            SourceFile {
                id: SourceId::new(),
                path: path.display().to_string(),
                file_name: name,
                sha256: format!("{i:064x}"),
                ..template.clone()
            }
        })
        .collect();
    let mut job = f.new_job(sources, &["flash", "pro"]);
    // The fake model places no text in the catalogue, so the searchable copy is asked for here,
    // as a model that places it would have it.
    job.output.formats.push(ExportFormat::SearchablePdf);
    f.store.delete_job(job.id).unwrap_or_else(|e| panic!("{e}"));
    f.store.create_job(&job).unwrap_or_else(|e| panic!("{e}"));

    let mut pieces = Vec::new();
    for (i, source) in job.sources.iter().enumerate() {
        for setup in &job.setups {
            let key = format!("{}-{i}", setup.model);
            f.store
                .put_result(&StoredResult {
                    cache_key: key.clone(),
                    provider: ProviderId::new("fake"),
                    model: setup.model.clone(),
                    output: answer(&setup.model, i),
                    request: Vec::new(),
                    cost_usd: Some(0.001),
                    duration_ms: 1200,
                    created_at: Timestamp::now(),
                    read_on: None,
                })
                .unwrap_or_else(|e| panic!("{e}"));
            pieces.push(PieceState {
                job_id: job.id,
                setup_id: setup.id,
                source_id: source.id,
                index: 0,
                piece: PieceRef::Page {
                    number: 1,
                    half: None,
                },
                status: kalamu_core::PieceStatus::Done,
                cache_key: Some(key),
                error: None,
                reason: None,
                attempts: 1,
                updated_at: Timestamp::now(),
                alone: false,
            });
        }
    }
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));
    job
}

#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to exports"]
async fn large_job() {
    let count = sources_count();
    let f = on_disk();
    let built = Instant::now();
    let job = read_by_two(&f, count);
    for (i, source) in job.sources.iter().enumerate().step_by(100) {
        f.store
            .put_correction(&Correction {
                job_id: job.id,
                setup_id: job.setups[0].id,
                source_id: source.id,
                index: 0,
                text: Some(format!("corrected page of source {i}")),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
        f.store
            .add_charge(&Charge {
                job_id: job.id,
                setup_id: job.setups[1].id,
                source_id: source.id,
                index: 0,
                usage: Usage::default(),
                cost_usd: Some(0.002),
                created_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }
    // Every source a document in two projects, as a researcher who sorts a fonds twice.
    for p in 0..2 {
        let project = Project {
            id: ProjectId::new(),
            name: format!("Project {p}"),
            description: String::new(),
            archived: false,
            source_defaults: Default::default(),
            kept_here: None,
            created_at: Timestamp::now(),
            updated_at: Timestamp::now(),
        };
        f.store
            .put_project(&project)
            .unwrap_or_else(|e| panic!("{e}"));
        for source in &job.sources {
            let document = Document {
                id: DocumentId::new(),
                project_id: project.id,
                title: source.file_name.clone(),
                source: source.clone(),
                created_at: Timestamp::now(),
                tags: Vec::new(),
                source_description: Default::default(),
                reference: None,
            };
            f.store
                .put_document(&document)
                .unwrap_or_else(|e| panic!("{e}"));
            f.store
                .put_link(&DocumentLink {
                    document_id: document.id,
                    job_id: job.id,
                    source_id: source.id,
                    linked_at: Timestamp::now(),
                })
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
    f.engine
        .set_source_documents(Arc::new(kalamu_projects::Projects::new(
            f.store.clone(),
            f.store.clone(),
        )));
    eprintln!(
        "large job: {count} sources x {} set-ups built in {:.0} ms",
        job.setups.len(),
        ms(built)
    );

    let middle = &job.sources[count / 2];
    let setup = job.setups[0].id;
    let start = Instant::now();
    let runs = 20;
    for _ in 0..runs {
        f.engine
            .export_document(&job, setup, middle.id)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!(
        "export_document of one source (read, not written): {:.2} ms",
        ms(start) / runs as f64
    );

    let start = Instant::now();
    for _ in 0..runs {
        f.engine
            .export(job.id, setup, middle.id)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!("export of one source: {:.2} ms", ms(start) / runs as f64);
    // Of which reading the job's record, which `export` does first and a run does once.
    let start = Instant::now();
    for _ in 0..runs {
        f.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!(
        "  of which the job's record read: {:.2} ms",
        ms(start) / runs as f64
    );

    let setups: Vec<&Setup> = job.setups.iter().collect();
    let start = Instant::now();
    // Worked out once, as a run does.
    let names = crate::output::OutputNames::of(&job);
    for source in &job.sources {
        let failed = f
            .engine
            .export_finished(&job, &names, &Default::default(), source.id, &setups)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!failed);
    }
    eprintln!(
        "export_finished over the job ({count} sources): {:.0} ms",
        ms(start)
    );

    // The names alone, for every source under every set-up, as the job's writes ask for them.
    let start = Instant::now();
    let names = crate::output::OutputNames::of(&job);
    for source in &job.sources {
        for setup in &job.setups {
            std::hint::black_box(names.base(&job, source, &setup.label));
        }
    }
    eprintln!("  of which the output names: {:.1} ms", ms(start));

    // The same files written again: each replaced, as a resumed job or a new export replaces
    // it, where the pass above made new ones.
    let start = Instant::now();
    for source in &job.sources {
        f.engine
            .export_finished(&job, &names, &Default::default(), source.id, &setups)
            .unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!(
        "export_finished again, every file replaced: {:.0} ms",
        ms(start)
    );

    // Listing the job's files, as its page does to open them.
    let start = Instant::now();
    let listed = f.engine.outputs(job.id).unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "outputs (the job's files listed): {:.0} ms, {} files",
        ms(start),
        listed.len()
    );

    // Writing a source's files, step by step, for one source in ten (over the files the pass
    // above wrote: each is replaced, as a later export or a resumed job replaces it).
    let mut steps = Steps::default();
    let names = |source: &SourceFile, label: &str| names.base(&job, source, label);
    let sampled: Vec<&SourceFile> = job.sources.iter().step_by(10).collect();
    for source in &sampled {
        for setup in &job.setups {
            write_split(&f, &job, &names, source, setup, &mut steps);
        }
    }
    eprintln!(
        "a source's files written, step by step (one source in ten, {} set-ups):",
        job.setups.len()
    );
    steps.print(sampled.len());
    eprintln!("writing a file on this disk:");
    disk_probe(f.dir.path());

    let start = Instant::now();
    let runs = 10;
    for _ in 0..runs {
        let jobs = f.store.list_jobs().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(jobs[0].pieces_total as usize, count * 2);
    }
    eprintln!("list_jobs: {:.2} ms", ms(start) / runs as f64);

    let start = Instant::now();
    for _ in 0..runs {
        f.store.spent(job.id).unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!("spent: {:.2} ms", ms(start) / runs as f64);

    // What a running job's page reads twice a second: every piece (as it did until the
    // fourth round, and as counting them in the engine did until the third round of large
    // jobs), or the counts of the files it shows (the first two hundred), made by the store.
    let start = Instant::now();
    let mut sent = 0;
    for _ in 0..runs {
        let pieces = f.store.pieces(job.id).unwrap_or_else(|e| panic!("{e}"));
        sent = serde_json::to_vec(&pieces).map(|v| v.len()).unwrap_or(0);
    }
    eprintln!(
        "job page, every piece: {:.2} ms, {sent} bytes of JSON",
        ms(start) / runs as f64
    );
    let shown: Vec<SourceId> = job.sources.iter().take(200).map(|s| s.id).collect();
    let start = Instant::now();
    for _ in 0..runs {
        let progress = f
            .engine
            .job_progress(job.id, &shown)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(progress.files.len(), 400);
        sent = serde_json::to_vec(&progress).map(|v| v.len()).unwrap_or(0);
    }
    eprintln!(
        "job page, counts of 200 files: {:.2} ms, {sent} bytes of JSON",
        ms(start) / runs as f64
    );

    let start = Instant::now();
    for i in 0..runs {
        f.engine
            .save_correction(Correction {
                job_id: job.id,
                setup_id: setup,
                source_id: middle.id,
                index: 0,
                text: Some(format!("corrected again, {i}")),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!("save_correction: {:.2} ms", ms(start) / runs as f64);

    f.store.delete_job(job.id).unwrap_or_else(|e| panic!("{e}"));
    let start = Instant::now();
    let pruned = f.engine.prune_results().unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "prune_results after deleting the job: {:.0} ms, {} results, {} bytes",
        ms(start),
        pruned.results,
        pruned.bytes
    );
}

/// The same job started again and compared with another model, as a researcher asks of a
/// finished job: whom starting it would send to, what a comparison would cost, and the
/// comparison made; then a job half read, whom starting it again would send to.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to starts and comparisons"]
async fn large_job_started_again_and_compared() {
    let count = sources_count();
    let f = on_disk();
    f.priced();
    let job = read_by_two(&f, count);
    let timed = |what: &str, work: &mut dyn FnMut()| {
        let start = Instant::now();
        work();
        eprintln!("{count} documents x 2 set-ups, {what}: {:.0} ms", ms(start));
    };
    timed("whom a start sends to", &mut || {
        let ahead = f.engine.providers_ahead(job.id);
        assert!(ahead.unwrap_or_else(|e| panic!("{e}")).is_empty());
    });
    let ask = super::compare_with::asked(&job, "priced-model", None);
    timed("a comparison's estimate", &mut || {
        let estimate = f.engine.compare_estimate(&ask);
        let estimate = estimate.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(estimate.cached_pieces as usize, count * 2);
    });
    let half: Vec<SourceId> = job.sources.iter().step_by(2).map(|s| s.id).collect();
    let on_half = super::compare_with::asked(&job, "priced-model", Some(half));
    timed("the estimate on half of the documents", &mut || {
        let estimate = f.engine.compare_estimate(&on_half);
        let estimate = estimate.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(estimate.cached_pieces as usize, count.div_ceil(2) * 2);
    });
    timed("the comparison made", &mut || {
        let made = f.engine.compare_job(ask.clone());
        let made = made.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(made.setups.len(), 3);
    });

    // Its last document failed under the second set-up.
    let last = job.sources.last().map(|s| s.id);
    let mut pieces = f.store.pieces(job.id).unwrap_or_else(|e| panic!("{e}"));
    pieces.retain(|p| Some(p.source_id) == last && p.setup_id == job.setups[1].id);
    for piece in &mut pieces {
        piece.status = kalamu_core::PieceStatus::Failed;
        piece.cache_key = None;
    }
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));
    timed("whom a start sends to, one page failed", &mut || {
        let ahead = f.engine.providers_ahead(job.id);
        assert_eq!(ahead.unwrap_or_else(|e| panic!("{e}")).len(), 1);
    });
}

/// Corrections in a long document: each save only stores and marks, and every output of the
/// source is written again once afterwards, the searchable copy from the whole original.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to exports"]
async fn long_document_correction() {
    const PAGES: u32 = 300;
    let f = on_disk();
    let source = f.pdf("register.pdf", PAGES as usize);
    let mut job = f.new_job(vec![source], &["flash"]);
    job.output.formats.push(ExportFormat::SearchablePdf);
    f.store.delete_job(job.id).unwrap_or_else(|e| panic!("{e}"));
    f.store.create_job(&job).unwrap_or_else(|e| panic!("{e}"));
    let (setup, source) = (job.setups[0].id, job.sources[0].id);
    let mut pieces = Vec::new();
    for index in 0..PAGES {
        let key = format!("register-{index}");
        f.store
            .put_result(&StoredResult {
                cache_key: key.clone(),
                provider: ProviderId::new("fake"),
                model: "flash".into(),
                output: answer("flash", index as usize),
                request: Vec::new(),
                cost_usd: Some(0.001),
                duration_ms: 1200,
                created_at: Timestamp::now(),
                read_on: None,
            })
            .unwrap_or_else(|e| panic!("{e}"));
        pieces.push(PieceState {
            job_id: job.id,
            setup_id: setup,
            source_id: source,
            index,
            piece: PieceRef::page(index + 1),
            status: kalamu_core::PieceStatus::Done,
            cache_key: Some(key),
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp::now(),
            alone: false,
        });
    }
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));
    let runs = 5;
    let start = Instant::now();
    for i in 0..runs {
        f.engine
            .save_correction(Correction {
                job_id: job.id,
                setup_id: setup,
                source_id: source,
                index: i,
                text: Some(format!("corrected page {i}")),
                fields: None,
                reviewed: true,
                updated_at: Timestamp::now(),
            })
            .unwrap_or_else(|e| panic!("{e}"));
    }
    eprintln!(
        "save_correction in a {PAGES}-page document: {:.2} ms",
        ms(start) / f64::from(runs)
    );
    let start = Instant::now();
    assert_eq!(f.engine.write_outdated().ok(), Some(0));
    eprintln!("its files written afterwards, once: {:.1} ms", ms(start));
}

/// One page that failed, read again in a job of many documents, all the others finished: 1,000
/// of them unless `KALAMU_LARGE_SOURCES` says otherwise.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to retries"]
async fn one_page_retried() {
    let f = on_disk();
    let documents = std::env::var("KALAMU_LARGE_SOURCES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(1_000);
    let mut sources: Vec<SourceFile> = (1..documents)
        .map(|n| f.pdf(&format!("letter-{n:05}.pdf"), 1))
        .collect();
    // The only document of two pages.
    sources.push(f.pdf("report.pdf", 2));
    f.fake.fail(2, vec![ProviderError::blocked("refused")]);
    let job = f.new_job(sources, &["fake-model"]);
    let start = Instant::now();
    assert_eq!(f.run(job.id).await, JobStatus::CompletedWithErrors);
    eprintln!("{documents} documents read: {:.0} ms", ms(start));

    let mut events = f.engine.subscribe();
    let start = Instant::now();
    f.engine
        .retry_failed(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let mut written = 0;
    loop {
        match events.recv().await {
            Ok(ProgressEvent::SourceExported { files, .. }) => written += files.len(),
            Ok(ProgressEvent::JobFinished { status, .. }) => {
                assert_eq!(status, JobStatus::Completed);
                break;
            }
            Err(tokio::sync::broadcast::error::RecvError::Closed) => panic!("the engine is gone"),
            _ => {}
        }
    }
    eprintln!(
        "one page of one of them read again: {:.0} ms, {written} files written",
        ms(start)
    );
}

/// Pruning the cache keeps every answer a job still refers to: a job read again after another
/// with the same files was deleted reuses the answers, and a job that keeps them never pays
/// again.
#[tokio::test]
async fn pruning_keeps_what_a_job_still_reads() {
    let f = fixture();
    let source = f.pdf("bulletin.pdf", 2);
    let first = f.new_job(vec![source.clone()], &["fake-model"]);
    assert_eq!(f.run(first.id).await, JobStatus::Completed);
    let second = f.new_job(vec![source], &["fake-model"]);
    assert_eq!(f.run(second.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 2, "the second job read the first's answers");

    f.engine
        .delete_job(first.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let pruned = f.engine.prune_results().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pruned.results, 0, "the second job still reads them");
    f.engine
        .export(second.id, second.setups[0].id, second.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let txt = std::fs::read_to_string(f.dir.path().join("bulletin.txt")).unwrap_or_default();
    assert!(txt.contains("fake-model page 2"), "{txt}");

    f.engine
        .delete_job(second.id)
        .unwrap_or_else(|e| panic!("{e}"));
    let pruned = f.engine.prune_results().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(pruned.results, 2);
    let third = f.new_job(vec![f.pdf("bulletin.pdf", 2)], &["fake-model"]);
    assert_eq!(f.run(third.id).await, JobStatus::Completed);
    assert_eq!(f.fake.calls(), 4, "answers pruned are asked for again");
}

/// What a search asks of each analysis it lists: whether the interviews it read, each of an
/// hour, were corrected since, for 200 of them unless `KALAMU_LARGE_SOURCES` says otherwise.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to frozen texts"]
async fn interviews_read_by_an_analysis() {
    let f = on_disk();
    let interviews = std::env::var("KALAMU_LARGE_SOURCES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(200);
    let links: Vec<String> = (0..interviews)
        .map(|n| format!("https://youtu.be/{n:011}"))
        .collect();
    let job = |task: Task, sources: Vec<SourceFile>, preset: Option<&str>| {
        let folder = f.dir.path().display().to_string();
        f.engine
            .create_job(NewJob {
                name: "Entretiens".into(),
                task,
                sources,
                setups: vec![SetupRequest {
                    question_set: None,
                    provider: ProviderId::new("fake"),
                    model: "fake-model".into(),
                    preset_id: preset.map(str::to_string),
                    label: None,
                    options: Default::default(),
                    merge: None,
                }],
                settings: Default::default(),
                output: OutputSettings {
                    formats: vec![ExportFormat::Json],
                    destination: kalamu_core::OutputDestination::Folder(folder),
                    ..Default::default()
                },
            })
            .unwrap_or_else(|e| panic!("{e}"))
    };
    let sources = f.engine.inspect_links(&links).into_iter().flatten();
    let transcribed = job(Task::AudioTranscription, sources.collect(), None);
    assert_eq!(transcribed.sources.len(), interviews);
    let setup = transcribed.setups[0].id;
    let mut pieces = Vec::new();
    for (n, source) in transcribed.sources.iter().enumerate() {
        let key = format!("interview-{n}");
        let line = "J'ai commencé au port de Dakar, et l'on y déchargeait tout à la main.";
        let segments: Vec<kalamu_core::Segment> = (0..720)
            .map(|i| kalamu_core::Segment {
                start_ms: i * 5_000,
                end_ms: (i + 1) * 5_000,
                speaker: Some(if i % 2 == 0 { "Speaker 1" } else { "Speaker 2" }.into()),
                text: format!("{line} {n}.{i}"),
                cue: None,
            })
            .collect();
        let text = segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>();
        let result = StoredResult {
            cache_key: key.clone(),
            provider: ProviderId::new("fake"),
            model: "fake-model".into(),
            output: ProcessOutput {
                text: text.join("\n"),
                segments,
                ..ProcessOutput::default()
            },
            request: Vec::new(),
            cost_usd: None,
            duration_ms: 1200,
            created_at: Timestamp::now(),
            read_on: None,
        };
        f.store
            .put_result(&result)
            .unwrap_or_else(|e| panic!("{e}"));
        pieces.push(PieceState {
            job_id: transcribed.id,
            setup_id: setup,
            source_id: source.id,
            index: 0,
            piece: PieceRef::Whole,
            status: PieceStatus::Done,
            cache_key: Some(key),
            error: None,
            reason: None,
            attempts: 1,
            updated_at: Timestamp::now(),
            alone: false,
        });
    }
    f.store
        .upsert_pieces(&pieces)
        .unwrap_or_else(|e| panic!("{e}"));
    let start = Instant::now();
    let frozen = f
        .engine
        .snapshot(transcribed.id, setup)
        .unwrap_or_else(|e| panic!("{e}"));
    eprintln!(
        "{interviews} interviews of an hour frozen: {:.0} ms",
        ms(start)
    );
    let analysis = job(Task::Analysis, frozen, Some("analysis.entities"));

    let states = |label: &str, changed: usize| {
        let start = Instant::now();
        let states = f
            .engine
            .derived_states(analysis.id)
            .unwrap_or_else(|e| panic!("{e}"));
        eprintln!("  {label}: {:.1} ms", ms(start));
        let found = states
            .iter()
            .filter(|s| s.freshness == crate::Freshness::Changed);
        assert_eq!((states.len(), found.count()), (interviews, changed));
    };
    eprintln!("whether each was corrected since it was analysed:");
    states("asked first", 0);
    states("asked again", 0);
    f.engine
        .save_correction(Correction {
            job_id: transcribed.id,
            setup_id: setup,
            source_id: transcribed.sources[7].id,
            index: 0,
            text: Some("Speaker 1: corrigé.".into()),
            fields: None,
            reviewed: true,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    states("after one correction", 1);
}

/// *To check* on a comparison: 3,000 documents of one page read by two models, unless
/// `KALAMU_LARGE_SOURCES` says otherwise, then one document of as many pages.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to the review queue"]
async fn what_there_is_to_check_in_a_comparison() {
    let f = on_disk();
    let pages = std::env::var("KALAMU_LARGE_SOURCES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(3_000);
    // A page of a letter, a word of each read otherwise by the second model.
    let page = |setup: usize, n: usize| {
        let line = format!("Ligne {n} de la lettre : l’élève présent à l'école, et d’autres. ");
        let read = match setup {
            0 => "Bien à toi.",
            _ => "Bien à vous.",
        };
        line.repeat(30) + read
    };
    for (documents, each) in [(pages, 1), (1, pages)] {
        let sources: Vec<SourceFile> = (0..documents)
            .map(|n| f.pdf(&format!("lettre-{each}-{n:05}.pdf"), 1))
            .collect();
        let job = f.new_job(sources, &["flash", "pro"]);
        let mut pieces = Vec::new();
        for (at, setup) in job.setups.iter().enumerate() {
            for (n, source) in job.sources.iter().enumerate() {
                for index in 0..each {
                    let key = format!("{}-{n}-{index}", setup.id);
                    let result = StoredResult {
                        cache_key: key.clone(),
                        provider: ProviderId::new("fake"),
                        model: setup.model.clone(),
                        output: ProcessOutput {
                            text: page(at, n + index),
                            ..ProcessOutput::default()
                        },
                        request: Vec::new(),
                        cost_usd: None,
                        duration_ms: 1200,
                        created_at: Timestamp::now(),
                        read_on: None,
                    };
                    f.store
                        .put_result(&result)
                        .unwrap_or_else(|e| panic!("{e}"));
                    pieces.push(PieceState {
                        job_id: job.id,
                        setup_id: setup.id,
                        source_id: source.id,
                        index: index as u32,
                        piece: PieceRef::page(index as u32 + 1),
                        status: PieceStatus::Done,
                        cache_key: Some(key),
                        error: None,
                        reason: None,
                        attempts: 1,
                        updated_at: Timestamp::now(),
                        alone: false,
                    });
                }
            }
        }
        f.store
            .upsert_pieces(&pieces)
            .unwrap_or_else(|e| panic!("{e}"));
        let targets = job.sources.iter().flat_map(|source| {
            let document_id = DocumentId::new();
            job.setups
                .iter()
                .map(move |setup| kalamu_core::ReviewTarget {
                    document_id,
                    document: source.file_name.clone(),
                    job_id: job.id,
                    source_id: source.id,
                    setup_id: setup.id,
                    preferred: false,
                })
        });
        let scope = kalamu_core::ReviewScope {
            documents: documents as u32,
            targets: targets.collect(),
            ..Default::default()
        };
        let start = Instant::now();
        let queue = f
            .engine
            .review_queue(&scope)
            .unwrap_or_else(|e| panic!("{e}"));
        eprintln!(
            "to check, {documents} documents of {each} pages read by two models: {:.0} ms",
            ms(start)
        );
        assert_eq!(queue.items.len(), 2 * pages);
        let disagree = |item: &&kalamu_core::QueueItem| {
            let of = |s: &kalamu_core::Signal| matches!(s, kalamu_core::Signal::Disagrees { .. });
            item.signals.iter().any(of)
        };
        assert_eq!(queue.items.iter().filter(disagree).count(), 2 * pages);
    }
}

/// *To check* on a translation: 3,000 texts of one page, unless `KALAMU_LARGE_SOURCES` says
/// otherwise, then one text of as many pages; the first time, when each page is set beside its
/// original, and again. Then the review of the last document, and a correction in it.
#[tokio::test]
#[ignore = "a timing, not a check: run by hand before and after a change to what is told of a translation"]
async fn what_there_is_to_check_in_a_translation() {
    let f = on_disk();
    let pages = std::env::var("KALAMU_LARGE_SOURCES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(3_000);
    // About 2,000 characters in six paragraphs, in French and in English.
    let page = |n: usize, words: &str, year: usize| {
        let paragraph = |p: usize| format!("{} {}. {}", n * 7 + p, year, words.repeat(4));
        (0..6).map(paragraph).collect::<Vec<_>>().join("\n\n")
    };
    let french = "Le commandant de cercle fit savoir au marabout qu'il l'attendait à Bobo. ";
    let english = "The district officer let the marabout know that he was waiting in Bobo. ";
    for (documents, each) in [(pages, 1), (1, pages)] {
        let sources = (0..documents).map(|n| {
            let path = f.dir.path().join(format!("lettre-{each}-{n:05}.txt"));
            let numbered = (0..each).map(|i| {
                let page = page(n + i, french, 1957);
                format!("--- Page {} ---\n\n{page}\n\n", i + 1)
            });
            std::fs::write(&path, numbered.collect::<String>()).unwrap_or_else(|e| panic!("{e}"));
            kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
        });
        let mut job = f.new_job(vec![f.pdf("lettre.pdf", 1)], &["flash"]);
        (job.id, job.task, job.sources) = (JobId::new(), Task::Translation, sources.collect());
        f.store.create_job(&job).unwrap_or_else(|e| panic!("{e}"));
        let setup = job.setups[0].id;
        let mut pieces = Vec::new();
        for (n, source) in job.sources.iter().enumerate() {
            for index in 0..each {
                let key = format!("{setup}-{n}-{index}");
                // One year in fifty is another.
                let year = if (n + index) % 50 == 0 { 1975 } else { 1957 };
                f.store
                    .put_result(&StoredResult {
                        cache_key: key.clone(),
                        provider: ProviderId::new("fake"),
                        model: "flash".into(),
                        output: ProcessOutput {
                            text: page(n + index, english, year),
                            ..ProcessOutput::default()
                        },
                        request: Vec::new(),
                        cost_usd: None,
                        duration_ms: 1200,
                        created_at: Timestamp::now(),
                        read_on: None,
                    })
                    .unwrap_or_else(|e| panic!("{e}"));
                pieces.push(PieceState {
                    job_id: job.id,
                    setup_id: setup,
                    source_id: source.id,
                    index: index as u32,
                    piece: PieceRef::page(index as u32 + 1),
                    status: PieceStatus::Done,
                    cache_key: Some(key),
                    error: None,
                    reason: None,
                    attempts: 1,
                    updated_at: Timestamp::now(),
                    alone: false,
                });
            }
        }
        f.store
            .upsert_pieces(&pieces)
            .unwrap_or_else(|e| panic!("{e}"));
        let targets = job.sources.iter().map(|source| kalamu_core::ReviewTarget {
            document_id: DocumentId::new(),
            document: source.file_name.clone(),
            job_id: job.id,
            source_id: source.id,
            setup_id: setup,
            preferred: false,
        });
        let scope = kalamu_core::ReviewScope {
            documents: documents as u32,
            targets: targets.collect(),
            ..Default::default()
        };
        eprintln!("{documents} translated texts of {each} pages:");
        for time in ["first", "again"] {
            let start = Instant::now();
            let queue = f.engine.review_queue(&scope);
            let queue = queue.unwrap_or_else(|e| panic!("{e}"));
            eprintln!("  to check, {time}: {:.0} ms", ms(start));
            assert_eq!(
                queue.counts.reasons.translation as usize,
                pages.div_ceil(50)
            );
        }
        let last = job.sources.last().unwrap_or_else(|| panic!("a source"));
        let start = Instant::now();
        let views = f.engine.source_pieces(job.id, last.id);
        let views = views.unwrap_or_else(|e| panic!("{e}"));
        eprintln!("  the last one reviewed: {:.0} ms", ms(start));
        assert_eq!(views.len(), each);
        let start = Instant::now();
        let kept = f.engine.save_correction_shown(Correction {
            job_id: job.id,
            setup_id: setup,
            source_id: last.id,
            index: 0,
            text: Some(page(0, english, 1958)),
            fields: None,
            reviewed: false,
            updated_at: Timestamp::now(),
        });
        let kept = kept.unwrap_or_else(|e| panic!("{e}"));
        eprintln!("  a correction in it: {:.0} ms", ms(start));
        assert!(!kept.translation_doubts.is_empty());
    }
}
