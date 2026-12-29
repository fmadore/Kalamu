//! Which model reads a project best (#588): its rows are what was asked, its rates those of the
//! jobs' own pages, a page checked counts once whatever the jobs that read it, and two models
//! are told apart on the pages both read.

use kalamu_core::{
    Correction, DocumentId, DocumentLink, LineBreaks, PieceRef, PieceState, SetupId, SpeakerNames,
    StoredResult,
};

use super::*;
use crate::{ENOUGH_PAGES, ModelScore, ModelScores, TaskScores};

const MINUTE: u64 = 60_000;

/// A document's page, or minutes of a recording, and what was read there.
type Read<'a> = (PieceRef, &'a str);

fn page<'a>(number: u32, text: &'a str) -> Read<'a> {
    (PieceRef::page(number), text)
}

fn minutes<'a>(index: u32, from: u64, to: u64, text: &'a str) -> Read<'a> {
    let piece = PieceRef::Segment {
        index,
        start_ms: from * MINUTE,
        end_ms: to * MINUTE,
    };
    (piece, text)
}

/// A project's jobs, stored without running anything, a day apart in the order they are made.
struct Shelf {
    f: Fixture,
    days: i64,
    links: Vec<DocumentLink>,
}

impl Shelf {
    fn new() -> Self {
        let f = fixture();
        f.fake.takes_audio.store(true, Ordering::SeqCst);
        Self {
            f,
            days: 0,
            links: Vec::new(),
        }
    }

    fn recording(&self, minutes: u64) -> SourceFile {
        let path = self.f.dir.path().join("entretien.ogg");
        std::fs::write(&path, b"OggS-fake-audio-bytes").unwrap_or_else(|e| panic!("{e}"));
        let mut source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
        source.duration_ms = Some(minutes * MINUTE);
        source
    }

    /// A job over `documents`, tied to them, changed as `asked` says before it is stored.
    fn job(
        &mut self,
        task: Task,
        documents: &[(DocumentId, &SourceFile)],
        models: &[&str],
        asked: impl FnOnce(&mut Job),
    ) -> Job {
        let sources = documents.iter().map(|(_, s)| (*s).clone()).collect();
        let made = self.f.new_job_for(task, sources, models);
        let mut job = made.clone();
        job.id = JobId::new();
        for setup in &mut job.setups {
            setup.id = SetupId::new();
        }
        self.days += 1;
        job.created_at = Timestamp(self.days * 86_400_000);
        job.name = format!("Job of day {}", self.days);
        asked(&mut job);
        let stored = self
            .f
            .store
            .delete_job(made.id)
            .and_then(|()| self.f.store.create_job(&job));
        stored.unwrap_or_else(|e| panic!("{e}"));
        for ((document_id, _), source) in documents.iter().zip(&job.sources) {
            self.links.push(DocumentLink {
                document_id: *document_id,
                job_id: job.id,
                source_id: source.id,
                linked_at: job.created_at,
            });
        }
        job
    }

    /// What a set-up read of a source, each answer billed `cost`.
    fn reads(&self, job: &Job, setup: usize, source: usize, read: &[Read<'_>], cost: Option<f64>) {
        let setup = &job.setups[setup];
        for (index, (piece, text)) in read.iter().enumerate() {
            let key = format!("{}-{}-{source}-{index}", job.id, setup.id);
            let stored = self
                .f
                .store
                .put_result(&StoredResult {
                    cache_key: key.clone(),
                    provider: setup.provider.clone(),
                    model: setup.model.clone(),
                    read_on: None,
                    output: ProcessOutput {
                        text: (*text).into(),
                        ..ProcessOutput::default()
                    },
                    cost_usd: cost,
                    created_at: Timestamp::now(),
                    request: Vec::new(),
                    duration_ms: 0,
                })
                .and_then(|()| {
                    self.f.store.upsert_piece(&PieceState {
                        job_id: job.id,
                        setup_id: setup.id,
                        source_id: job.sources[source].id,
                        index: index as u32,
                        piece: piece.clone(),
                        status: PieceStatus::Done,
                        cache_key: Some(key),
                        error: None,
                        reason: None,
                        attempts: 1,
                        updated_at: Timestamp::now(),
                        alone: false,
                    })
                });
            stored.unwrap_or_else(|e| panic!("{e}"));
        }
    }

    /// Corrects a piece to `text`, or marks it reviewed as it stands, on day `at`.
    fn checks(&self, job: &Job, setup: usize, source: usize, index: u32, text: Option<&str>) {
        self.checks_on(job, setup, source, index, text, 1_000);
    }

    fn checks_on(
        &self,
        job: &Job,
        setup: usize,
        source: usize,
        index: u32,
        text: Option<&str>,
        at: i64,
    ) {
        let correction = Correction {
            job_id: job.id,
            setup_id: job.setups[setup].id,
            source_id: job.sources[source].id,
            index,
            text: text.map(Into::into),
            fields: None,
            reviewed: true,
            updated_at: Timestamp(at * 86_400_000),
        };
        let stored = self.f.store.put_correction(&correction);
        stored.unwrap_or_else(|e| panic!("{e}"));
    }

    fn scores(&self) -> ModelScores {
        let scores = self.f.engine.model_scores(&self.links);
        scores.unwrap_or_else(|e| panic!("{e}"))
    }

    /// The table of the one task there is.
    fn only(&self) -> TaskScores {
        let mut scores = self.scores();
        assert_eq!(scores.tasks.len(), 1);
        scores.tasks.remove(0)
    }

    /// The rates are those of a job's own page, set-up by set-up.
    fn says_as(&self, job: &Job) {
        let table = self.only();
        let of_job = self.f.engine.job_scores(job.id);
        let of_job = of_job.unwrap_or_else(|e| panic!("{e}"));
        for (setup, score) in job.setups.iter().zip(&of_job.total) {
            let row = row(&table, &setup.model);
            assert_eq!(
                (row.cer, row.wer, row.checked),
                (score.cer, score.wer, score.scored_pages),
                "{}",
                setup.model
            );
        }
    }
}

fn row<'a>(table: &'a TaskScores, model: &str) -> &'a ModelScore {
    let mut rows = table.models.iter().filter(|m| m.model == model);
    let found = rows.next().unwrap_or_else(|| panic!("no row for {model}"));
    assert_eq!(rows.next(), None, "{model} has one row");
    found
}

/// A row's pages checked and its error rate over their characters, in thousandths.
fn read(table: &TaskScores, model: &str) -> (u32, Option<u32>) {
    let row = row(table, model);
    (row.checked, row.cer.map(thousandths))
}

fn thousandths(rate: f64) -> u32 {
    (rate * 1000.0).round() as u32
}

/// The models of each pair with the pages both read: the one with fewer errors first.
fn pairs(table: &TaskScores) -> Vec<(&str, &str, u32, u32, u32)> {
    let model = |id: &str| {
        let found = table.models.iter().find(|m| m.id == id);
        found.map_or("", |m| m.model.as_str())
    };
    let pairs = table.same_pages.iter().map(|p| {
        let rates = (thousandths(p.fewer.cer), thousandths(p.more.cer));
        (
            model(&p.fewer.id),
            model(&p.more.id),
            p.pages,
            rates.0,
            rates.1,
        )
    });
    pairs.collect()
}

fn plain(_: &mut Job) {}

const TEXT: Task = Task::TextExtraction;
const SPEECH: Task = Task::AudioTranscription;

#[test]
fn over_one_job_the_rates_are_those_of_its_own_page() {
    let mut s = Shelf::new();
    let (letter, register) = (s.f.pdf("lettre.pdf", 3), s.f.pdf("registre.pdf", 1));
    let documents = [(DocumentId::new(), &letter), (DocumentId::new(), &register)];
    let job = s.job(TEXT, &documents, &["flash", "pro"], plain);
    s.reads(
        &job,
        0,
        0,
        &[page(1, "Segou"), page(2, "Kayes"), page(3, "Mopt1")],
        None,
    );
    s.reads(&job, 1, 0, &[page(1, "Ségou"), page(2, "Kaye5")], None);
    s.reads(&job, 0, 1, &[page(1, "Bamako")], None);
    s.reads(&job, 1, 1, &[page(1, "Bamak0")], None);
    s.says_as(&job);
    // Nothing checked yet: the models are listed, with no rate.
    assert_eq!(read(&s.only(), "flash"), (0, None));
    assert!(s.only().same_pages.is_empty());

    s.checks(&job, 0, 0, 0, Some("Ségou"));
    s.checks(&job, 0, 0, 1, None);
    s.checks(&job, 0, 0, 2, Some("Mopti"));
    s.checks(&job, 1, 1, 0, Some("Bamako"));
    s.says_as(&job);
    // Page 3, which "pro" did not read, counts for "flash" alone.
    let table = s.only();
    assert_eq!(read(&table, "flash"), (4, Some(95)));
    assert_eq!(read(&table, "pro"), (3, Some(125)));
    assert_eq!(pairs(&table), [("flash", "pro", 3, 63, 125)]);
}

#[test]
fn over_one_recording_cut_otherwise_the_rates_are_those_of_its_own_page() {
    let mut s = Shelf::new();
    let recording = s.recording(24);
    let document = [(DocumentId::new(), &recording)];
    let job = s.job(SPEECH, &document, &["one", "two"], plain);
    s.reads(
        &job,
        0,
        0,
        &[minutes(0, 0, 24, "[00:01] Speaker 1: alpha beta")],
        None,
    );
    s.reads(
        &job,
        1,
        0,
        &[minutes(0, 0, 12, "alpha"), minutes(1, 12, 24, "betta")],
        None,
    );
    // Half of it checked as the second cut it: the first cannot be compared.
    s.checks(&job, 1, 0, 0, None);
    s.says_as(&job);
    assert_eq!(row(&s.only(), "one").unscored, 1);
    assert!(s.only().same_pages.is_empty());
    // All of it: the first is scored on the whole, and so are the two together.
    s.checks(&job, 1, 0, 1, Some("beta"));
    s.says_as(&job);
    assert_eq!(pairs(&s.only()), [("one", "two", 2, 0, 111)]);
}

#[test]
fn a_page_checked_in_one_job_counts_once_for_each_model_that_read_it() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 3);
    let document = [(DocumentId::new(), &letter)];
    let first = s.job(TEXT, &document, &["flash"], plain);
    s.reads(
        &first,
        0,
        0,
        &[page(1, "Segou"), page(2, "Kaye5"), page(3, "?")],
        Some(0.002),
    );
    s.checks(&first, 0, 0, 0, Some("Ségou"));
    s.checks(&first, 0, 0, 1, Some("Kayes"));
    let other = s.job(TEXT, &document, &["pro"], plain);
    s.reads(
        &other,
        0,
        0,
        &[page(1, "Ségou"), page(2, "Kaye5"), page(3, "Mopti")],
        Some(0.01),
    );
    // The same model again, another day: what it reads now is what counts, once; the page it did
    // not read again is the first job's.
    let again = s.job(TEXT, &document, &["flash"], plain);
    s.reads(&again, 0, 0, &[page(1, "Ségou")], Some(0.004));

    let table = s.only();
    assert_eq!(read(&table, "flash"), (2, Some(100)));
    assert_eq!(read(&table, "pro"), (2, Some(100)));
    let pair = &table.same_pages[0];
    assert_eq!((pair.pages, pair.even), (2, true));
    let flash = row(&table, "flash");
    assert_eq!(flash.last_job, again.id);
    assert_eq!(flash.last_job_name, "Job of day 3");
    assert_eq!(flash.last_used, again.created_at);
    // Every page read was billed, checked or not.
    assert!(flash.cost_usd.is_some_and(|c| (c - 0.0025).abs() < 1e-12));
    assert!(
        row(&table, "pro")
            .cost_usd
            .is_some_and(|c| (c - 0.01).abs() < 1e-12)
    );
}

#[test]
fn the_newest_correction_is_the_right_text() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 1);
    let document = [(DocumentId::new(), &letter)];
    let first = s.job(TEXT, &document, &["flash"], plain);
    s.reads(&first, 0, 0, &[page(1, "Segou")], None);
    let second = s.job(TEXT, &document, &["pro"], plain);
    s.reads(&second, 0, 0, &[page(1, "Ségou")], None);
    s.checks_on(&first, 0, 0, 0, Some("Sikasso"), 20);
    s.checks_on(&second, 0, 0, 0, Some("Ségou"), 10);
    assert_eq!(read(&s.only(), "pro"), (1, Some(857)));
    s.checks_on(&second, 0, 0, 0, Some("Ségou"), 30);
    let table = s.only();
    assert_eq!(read(&table, "pro"), (1, Some(0)));
    assert_eq!(read(&table, "flash"), (1, Some(200)));
    // A text marked reviewed as it stood says less than a correction, however new.
    s.checks_on(&first, 0, 0, 0, None, 40);
    assert_eq!(read(&s.only(), "pro"), (1, Some(0)));
}

#[test]
fn a_right_text_serves_only_what_was_asked_for_alike() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 1);
    let document = [(DocumentId::new(), &letter)];
    let lines = |job: &mut Job| job.settings.line_breaks = Some(LineBreaks::AsOnPage);
    let running = |job: &mut Job| job.settings.line_breaks = Some(LineBreaks::RunningText);
    let first = s.job(TEXT, &document, &["flash"], running);
    s.reads(&first, 0, 0, &[page(1, "transhumance")], None);
    s.checks(&first, 0, 0, 0, None);
    let by_line = s.job(TEXT, &document, &["pro"], lines);
    s.reads(&by_line, 0, 0, &[page(1, "trans-\nhumance")], None);
    // Another scan of the same letter: its pages may be others.
    let rescanned = s.f.pdf("lettre-2.pdf", 2);
    let other_file = [(document[0].0, &rescanned)];
    let other = s.job(TEXT, &other_file, &["mini"], running);
    s.reads(&other, 0, 0, &[page(1, "Transhumance")], None);
    // The words left to the prompt are running text too.
    let left_to_prompt = s.job(TEXT, &document, &["large"], plain);
    s.reads(&left_to_prompt, 0, 0, &[page(1, "transhumence")], None);

    let table = s.only();
    assert_eq!(read(&table, "flash"), (1, Some(0)));
    assert_eq!(read(&table, "large"), (1, Some(83)));
    assert_eq!(
        read(&table, "pro"),
        (0, None),
        "a correction by lines is its own"
    );
    assert_eq!(read(&table, "mini"), (0, None));
    assert_eq!(row(&table, "pro").unscored, 0);
}

#[test]
fn two_models_are_told_apart_on_the_pages_both_read() {
    let mut s = Shelf::new();
    let (hard, easy) = (s.f.pdf("lettre.pdf", 12), s.f.pdf("tapuscrit.pdf", 40));
    let (hard, easy) = ((DocumentId::new(), &hard), (DocumentId::new(), &easy));
    let pages = |count: u32, text: &'static str| -> Vec<Read<'static>> {
        (1..=count).map(|number| page(number, text)).collect()
    };
    let both = s.job(TEXT, &[hard], &["flash", "pro"], plain);
    s.reads(&both, 0, 0, &pages(ENOUGH_PAGES - 1, "Segu"), None);
    s.reads(&both, 1, 0, &pages(12, "Segou"), None);
    for index in 0..12 {
        s.checks(&both, 1, 0, index, Some("Ségou"));
    }
    // Forty clean pages that "flash" alone read, without a fault: its rate is the lower.
    let alone = s.job(TEXT, &[easy], &["flash"], plain);
    s.reads(&alone, 0, 0, &pages(40, "Ségou"), None);
    for index in 0..40 {
        s.checks(&alone, 0, 0, index, None);
    }
    let table = s.only();
    assert_eq!(read(&table, "flash"), (49, Some(73)));
    assert_eq!(read(&table, "pro"), (12, Some(200)));
    assert_eq!(
        table.models[0].model, "flash",
        "the most pages checked first"
    );
    // On the same pages it is the other that made fewer errors, but on too few of them.
    assert_eq!(
        pairs(&table),
        [("pro", "flash", ENOUGH_PAGES - 1, 200, 400)]
    );
    assert!(table.models.iter().all(|m| !m.reads_best));
    // One more page both read is enough to say so.
    let more = s.job(TEXT, &[hard], &["flash"], plain);
    s.reads(&more, 0, 0, &pages(ENOUGH_PAGES, "Segu"), None);
    let table = s.only();
    assert_eq!(pairs(&table), [("pro", "flash", ENOUGH_PAGES, 200, 400)]);
    assert!(row(&table, "pro").reads_best);
    assert!(!row(&table, "flash").reads_best);
    // A third, as good on the same pages: neither is beaten.
    let third = s.job(TEXT, &[hard], &["mini"], plain);
    s.reads(&third, 0, 0, &pages(12, "Segou"), None);
    let table = s.only();
    let best: Vec<&str> = table
        .models
        .iter()
        .filter(|m| m.reads_best)
        .map(|m| m.model.as_str())
        .collect();
    assert_eq!(best, ["mini", "pro"]);
    // On as many pages, the best stands beside the next best before the worst.
    let worst = s.job(TEXT, &[hard], &["nano"], plain);
    s.reads(&worst, 0, 0, &pages(12, "Dakar"), None);
    assert_eq!(
        pairs(&s.only()),
        [
            ("mini", "pro", 12, 200, 200),
            ("mini", "nano", 12, 200, 1000),
            ("pro", "nano", 12, 200, 1000),
            ("mini", "flash", ENOUGH_PAGES, 200, 400),
            ("pro", "flash", ENOUGH_PAGES, 200, 400),
            ("flash", "nano", ENOUGH_PAGES, 400, 1000),
        ]
    );
}

#[test]
fn a_comparison_s_frozen_reference_stands_once_the_earlier_job_is_gone() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 2);
    let document = [(DocumentId::new(), &letter)];
    let later = s.job(TEXT, &document, &["flash"], plain);
    s.reads(&later, 0, 0, &[page(1, "Segou"), page(2, "Kayes")], None);
    let pieces = [PieceRef::page(1), PieceRef::page(2)];
    let texts = ["Ségou", "Kayes"].iter().zip(&pieces);
    let parts: Vec<kalamu_core::snapshot::PartText<'_>> = texts
        .map(|(text, piece)| kalamu_core::snapshot::PartText {
            piece,
            text,
            reviewed: true,
            corrected: true,
            failed: false,
        })
        .collect();
    let (text, spans) = kalamu_core::snapshot::build(&parts);
    let frozen = kalamu_core::FrozenReference {
        job_id: later.id,
        source_id: later.sources[0].id,
        snapshot: kalamu_core::Snapshot {
            id: kalamu_core::Snapshot::new_id(),
            job_id: JobId::new(),
            setup_id: SetupId::new(),
            source_id: later.sources[0].id,
            task: TEXT,
            original_path: later.sources[0].path.clone(),
            sha256: kalamu_core::fingerprint::sha256_hex(text.as_bytes()),
            parts: spans,
            missing: Vec::new(),
            created_at: Timestamp(5 * 86_400_000),
            lines: Vec::new(),
            turns: Vec::new(),
            speaker_roles: Default::default(),
            page_regions: Vec::new(),
            original_source: None,
        },
        text,
    };
    let stored = s.f.store.put_reference(&frozen);
    stored.unwrap_or_else(|e| panic!("{e}"));
    s.says_as(&later);
    assert_eq!(read(&s.only(), "flash"), (2, Some(100)));
    // Another job's reading of the same page is measured against it too.
    let other = s.job(TEXT, &document, &["pro"], plain);
    s.reads(&other, 0, 0, &[page(1, "Ségou")], None);
    assert_eq!(read(&s.only(), "pro"), (1, Some(0)));
}

#[test]
fn rows_are_what_was_asked() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 1);
    let document = [(DocumentId::new(), &letter)];
    let asked: [&dyn Fn(&mut Job); 6] = [
        &plain,
        // The languages fill the prompt in: they are not another wording of it.
        &|job| job.setups[0].prompt.text = "Read this French letter.".into(),
        &|job| job.setups[0].prompt.template = "Read the letter.".into(),
        &|job| job.setups[0].options.reasoning = Some("high".into()),
        // Names were given, whichever they are.
        &|job| job.setups[0].options.vocabulary = Some("Awa".into()),
        &|job| job.setups[0].options.vocabulary = Some("Issa\nMoussa".into()),
    ];
    for change in asked {
        let job = s.job(TEXT, &document, &["flash"], change);
        s.reads(&job, 0, 0, &[page(1, "Ségou")], None);
    }
    let table = s.only();
    let of_day = |at: &Timestamp| at.0 / 86_400_000;
    let mut rows: Vec<(i64, Option<i64>, String)> = table
        .models
        .iter()
        .map(|m| {
            (
                of_day(&m.last_used),
                m.prompt_since.as_ref().map(of_day),
                m.asked_with.said(),
            )
        })
        .collect();
    rows.sort();
    assert_eq!(
        rows,
        [
            (2, Some(1), String::new()),
            (3, Some(3), String::new()),
            (4, Some(4), "reasoning high".into()),
            (6, Some(5), "names given".into()),
        ]
    );
    let ids: std::collections::HashSet<&str> = table.models.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(ids.len(), 4);
    assert_eq!(s.only(), table, "a row keeps its id");
}

#[test]
fn an_hour_of_a_recording_is_what_a_transcription_costs() {
    let mut s = Shelf::new();
    let recording = s.recording(30);
    let document = [(DocumentId::new(), &recording)];
    let job = s.job(SPEECH, &document, &["one", "local"], plain);
    let read = [minutes(0, 0, 20, "alpha"), minutes(1, 20, 30, "beta")];
    s.reads(&job, 0, 0, &read, Some(0.05));
    s.reads(&job, 1, 0, &read, None);
    let table = s.only();
    assert!(
        row(&table, "one")
            .cost_usd
            .is_some_and(|c| (c - 0.2).abs() < 1e-12)
    );
    assert_eq!(row(&table, "local").cost_usd, None);
}

#[test]
fn a_transcript_s_speakers_and_times_are_no_errors() {
    let mut s = Shelf::new();
    let recording = s.recording(10);
    let document = [(DocumentId::new(), &recording)];
    let named = s.job(SPEECH, &document, &["one"], plain);
    s.reads(
        &named,
        0,
        0,
        &[minutes(0, 0, 10, "[00:01] Speaker 1: Bonjour.")],
        None,
    );
    let names = SpeakerNames {
        setup_id: named.setups[0].id,
        source_id: named.sources[0].id,
        names: [("Speaker 1".to_string(), "Awa".to_string())].into(),
        roles: Default::default(),
    };
    let stored = s.f.store.put_speaker_names(named.id, &names);
    stored.unwrap_or_else(|e| panic!("{e}"));
    s.checks(&named, 0, 0, 0, None);
    let without = s.job(SPEECH, &document, &["two"], plain);
    s.reads(&without, 0, 0, &[minutes(0, 0, 10, "Bonjour.")], None);
    // As good as each other: in the table's order, the last used first.
    assert_eq!(pairs(&s.only()), [("two", "one", 1, 0, 0)]);
}

#[test]
fn what_has_no_one_right_text_is_left_out() {
    let mut s = Shelf::new();
    let recording = s.recording(10);
    let document = [(DocumentId::new(), &recording)];
    let changes: [&dyn Fn(&mut Job); 3] = [
        &|job| job.setups[0].options.translate = true,
        &|job| {
            let id = "audio_transcription.translate_french";
            job.setups[0].prompt.preset_id = Some(id.into());
        },
        &|job| job.task = Task::Translation,
    ];
    for change in changes {
        let job = s.job(SPEECH, &document, &["one"], change);
        s.reads(&job, 0, 0, &[minutes(0, 0, 10, "Hello.")], None);
        s.checks(&job, 0, 0, 0, Some("Good morning."));
    }
    assert!(s.scores().tasks.is_empty());
    // A job no longer there, or a document it does not hold, is passed over.
    s.links[0].job_id = JobId::new();
    s.links[1].source_id = SourceId::new();
    assert!(s.scores().tasks.is_empty());
}

#[test]
fn the_table_is_written_a_line_for_each_model() {
    let mut s = Shelf::new();
    let letter = s.f.pdf("lettre.pdf", 1);
    let document = [(DocumentId::new(), &letter)];
    let job = s.job(TEXT, &document, &["flash", "pro"], |job| {
        job.settings.line_breaks = Some(LineBreaks::RunningText);
        job.setups[1].options.reasoning = Some("low".into());
    });
    s.reads(&job, 0, 0, &[page(1, "Segou")], Some(0.0021));
    s.reads(&job, 1, 0, &[page(1, "Ségou")], None);
    s.checks(&job, 1, 0, 0, None);
    let table = s.scores().table();
    let line = |model: &str| {
        let row = table.rows.iter().find(|row| row[2] == model);
        let row = row.unwrap_or_else(|| panic!("no line for {model}"));
        table.headings.iter().zip(row).skip(5).fold(
            std::collections::BTreeMap::new(),
            |mut cells, (heading, cell)| {
                cells.insert(heading.as_str(), cell.clone());
                cells
            },
        )
    };
    let flash = line("flash");
    for (heading, expected) in [
        ("asked with", "running text"),
        ("pages checked", "1"),
        ("characters wrong", "0.2000"),
        ("words wrong", "1.0000"),
        ("cost (USD)", "0.002100"),
        ("cost of", "a page"),
        ("last used", "1970-01-02"),
        ("last job", "Job of day 1"),
        ("reads best", ""),
    ] {
        assert_eq!(flash[heading], expected, "{heading}");
    }
    let beside = &flash["on the same pages"];
    let expected = "1 pages: 0.2000 beside 0.0000 for pro (reasoning low, running text), ";
    assert!(beside.starts_with(expected), "{beside}");
    assert_eq!(line("pro")["cost (USD)"], "");
}
