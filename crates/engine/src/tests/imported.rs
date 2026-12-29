//! A transcript imported from a subtitle file (#674): a finished job made without a model, read,
//! corrected, exported and sent on like any other, but never run; and the recording it was made
//! of, paired with it then or later.

use kalamu_core::timed::TimesLost;
use kalamu_core::{
    CaptionMatter, Correction, InputKind, JobSummary, LanguageChoice, LanguageCode, RecordingDoubt,
};

use super::subtitles::{Subtitles, subtitles};
use super::*;

/// Two languages, two people speaking at once, the same reply twice and a long silence.
const SRT: &str = "\
1
00:00:01,000 --> 00:00:04,200
Fatou: Où êtes-vous né ?
أين ولدت؟

2
00:00:04,200 --> 00:00:05,000
Oumar: À Gao.
في غاو.

3
00:00:05,000 --> 00:00:05,600
Fatou: Oui.

4
00:00:05,400 --> 00:00:06,000
Oumar: Oui.

5
00:21:10,500 --> 00:21:12,000
Fatou: Et ensuite ?

";

const NAMES: [&str; 2] = ["Fatou", "Oumar"];

fn file(path: &std::path::Path) -> CaptionsFile {
    CaptionsFile {
        path: path.display().to_string(),
        speakers: NAMES.map(String::from).to_vec(),
        recording: None,
    }
}

fn import(engine: &Engine, files: Vec<CaptionsFile>) -> Result<Job, EngineError> {
    engine.import_captions(CaptionsImport {
        name: String::new(),
        files,
        languages: None,
    })
}

trait Put {
    fn folder(&self) -> &std::path::Path;

    fn put(&self, name: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.folder().join(name);
        std::fs::write(&path, content).unwrap_or_else(|e| panic!("{e}"));
        path
    }
}

impl Put for Fixture {
    fn folder(&self) -> &std::path::Path {
        self.dir.path()
    }
}

impl Put for Subtitles {
    fn folder(&self) -> &std::path::Path {
        self.dir.path()
    }
}

/// The interview imported, its names read as speakers.
fn interview(f: &(impl Put + Imports)) -> Job {
    let path = f.put("entretien.srt", SRT);
    import(f.engine(), vec![file(&path)]).unwrap_or_else(|e| panic!("{e}"))
}

trait Imports {
    fn engine(&self) -> &Arc<Engine>;
}

impl Imports for Fixture {
    fn engine(&self) -> &Arc<Engine> {
        &self.engine
    }
}

impl Imports for Subtitles {
    fn engine(&self) -> &Arc<Engine> {
        &self.engine
    }
}

fn correct(engine: &Engine, job: &Job, index: u32, text: &str) -> PieceCorrected {
    engine
        .save_correction_shown(Correction {
            job_id: job.id,
            setup_id: job.setups[0].id,
            source_id: job.sources[0].id,
            index,
            text: Some(text.into()),
            fields: None,
            reviewed: false,
            updated_at: Timestamp::now(),
        })
        .unwrap_or_else(|e| panic!("{e}"))
}

/// What `format` holds once the job is exported into a folder of its own.
fn exported(engine: &Engine, job: &Job, format: ExportFormat) -> Result<String, Vec<String>> {
    let folder = tempfile::tempdir().unwrap_or_else(|_| panic!("tempdir"));
    let done = engine
        .export_to(job.id, format, folder.path(), None, false)
        .unwrap_or_else(|e| panic!("{e}"));
    match done.files.as_slice() {
        [one] => Ok(std::fs::read_to_string(one).unwrap_or_else(|e| panic!("{e}"))),
        _ => Err(done.problems),
    }
}

#[test]
fn a_subtitle_file_is_looked_at_with_the_recording_that_lies_beside_it() {
    let f = fixture();
    let subtitles = f.put("entretien.fr.srt", SRT);
    f.put("Entretien.wav", tone_wav());
    let broken = f.put(
        "coupé.srt",
        "1\n00:00:01,000 --> 00:00:02,000\nOui.\n\n2\n00:00:03,000 -> 4\nNon.\n",
    );
    let notes = f.put("notes.srt", "Rien de minuté ici.\n");
    let gone = f.dir.path().join("absent.srt");
    let looks = f
        .engine
        .look_at_captions(&[&subtitles, &broken, &notes, &gone]);
    let [good, cut, none, absent] = looks.as_slice() else {
        panic!("{looks:?}")
    };
    let CaptionsFound::Subtitles { preview } = &good.found else {
        panic!("{:?}", good.found)
    };
    assert_eq!((preview.cues, preview.end_ms), (5, 1_272_000));
    assert_eq!(good.file_name, "entretien.fr.srt");
    // One second of sound beside twenty-one minutes of subtitles.
    let beside = good.recording.as_ref().unwrap_or_else(|| panic!("none"));
    assert_eq!(beside.file_name, "Entretien.wav");
    assert_eq!(
        beside.doubt,
        Some(RecordingDoubt::EndsBefore {
            recording_ms: 1_000,
            subtitles_ms: 1_272_000
        })
    );
    let CaptionsFound::Refused(refused) = &cut.found else {
        panic!("{:?}", cut.found)
    };
    assert_eq!(refused.at(), Some((2, 5)));
    let CaptionsFound::Refused(refused) = &none.found else {
        panic!("{:?}", none.found)
    };
    assert_eq!(refused.at(), None);
    let CaptionsFound::Unreadable { reason } = &absent.found else {
        panic!("{:?}", absent.found)
    };
    assert_eq!(reason.id, "media.read");
    assert!(cut.recording.is_none() && absent.recording.is_none());
}

#[tokio::test]
async fn an_imported_transcript_is_a_finished_job_that_asked_no_model() {
    let f = fixture();
    let path = f.put("entretien.srt", SRT);
    let before = std::fs::read_dir(f.dir.path()).map(Iterator::count).ok();
    let job = import(&f.engine, vec![file(&path)]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(f.fake.calls(), 0);
    // Nothing is written beside the researcher's file, which is as it was.
    let after = std::fs::read_dir(f.dir.path()).map(Iterator::count).ok();
    assert_eq!(before, after);
    assert_eq!(std::fs::read_to_string(&path).ok().as_deref(), Some(SRT));

    let kept = f.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(kept.name, "entretien");
    assert_eq!(kept.status, JobStatus::Completed);
    assert_eq!(kept.task, Task::AudioTranscription);
    assert!(kept.is_imported() && kept.models().is_empty());
    assert_eq!(kept.sources[0].kind, InputKind::Captions);
    let imported = kept.sources[0]
        .imported
        .as_ref()
        .unwrap_or_else(|| panic!("lost"));
    assert_eq!(imported.captions.cues, 5);
    assert_eq!(imported.captions.names_read_as_speakers, NAMES);
    assert_eq!(imported.captions.notes.len(), 1);
    assert_eq!(imported.captions.notes[0].about, CaptionMatter::Overlap);

    let listed: Vec<JobSummary> = f.store.list_jobs().unwrap_or_else(|e| panic!("{e}"));
    let listed = listed
        .iter()
        .find(|j| j.id == job.id)
        .unwrap_or_else(|| panic!("unlisted"));
    assert!(listed.imported && listed.models.is_empty());
    assert_eq!((listed.pieces_total, listed.pieces_finished), (2, 2));
    assert_eq!(listed.cost_usd, None);

    // Its lines as the file has them, each part's from its own start.
    let views = f
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views.len(), 2);
    let said = |view: &PieceView| -> Vec<(u64, Option<String>, String)> {
        let lines = view.segments.iter();
        lines
            .map(|l| (l.start_ms, l.speaker.clone(), l.text.clone()))
            .collect()
    };
    assert_eq!(
        said(&views[0])[0],
        (
            1_000,
            Some("Fatou".into()),
            "Où êtes-vous né ?\nأين ولدت؟".into()
        )
    );
    assert_eq!(
        said(&views[1]),
        [(0, Some("Fatou".into()), "Et ensuite ?".into())]
    );
    assert!(views.iter().all(|v| v.cost_usd.is_none() && !v.truncated));

    // The file it came from, written back.
    assert_eq!(
        exported(&f.engine, &job, ExportFormat::Srt).as_deref(),
        Ok(SRT)
    );
    let doc = f
        .engine
        .export_document(&kept, kept.setups[0].id, kept.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.provenance.engine, "imported");
    assert!(doc.provenance.imported.is_some());
    let written = serde_json::to_value(&doc.provenance).unwrap_or_default();
    for asked in ["provider", "model", "prompt"] {
        assert!(written.get(asked).is_none(), "{asked}: {written}");
    }
}

#[test]
fn files_are_imported_together_or_not_at_all() {
    let f = fixture();
    let first = f.put("un.srt", SRT);
    let second = f.put(
        "deux.vtt",
        "WEBVTT\nLanguage: ar\n\n00:01.000 --> 00:02.000\nنعم.\n",
    );
    let broken = f.put("trois.srt", "1\n00:00:09,000 --> 00:00:02,000\nNon.\n");
    let err = import(&f.engine, vec![file(&first), file(&broken)]);
    let Err(e @ EngineError::Captions { .. }) = err else {
        panic!("{err:?}")
    };
    assert_eq!(e.code(), "media.captions");
    assert!(
        e.to_string().starts_with("trois.srt: subtitle 1, line 2:"),
        "{e}"
    );
    assert!(f.store.list_jobs().is_ok_and(|jobs| jobs.is_empty()));

    let job =
        import(&f.engine, vec![file(&first), file(&second)]).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(job.sources.len(), 2);
    // The language the second says it is in; the first says none.
    assert_eq!(
        job.settings.languages,
        LanguageChoice::Explicit(vec![LanguageCode::new("ar")])
    );
    // The same file twice is two sources, each with its own transcript.
    let twice =
        import(&f.engine, vec![file(&first), file(&first)]).unwrap_or_else(|e| panic!("{e}"));
    let pieces = f.store.pieces(twice.id).unwrap_or_default();
    assert_eq!(pieces.len(), 4);
    assert!(pieces.iter().all(|p| p.status == PieceStatus::Done));
    assert!(matches!(
        import(&f.engine, Vec::new()),
        Err(EngineError::EmptyJob)
    ));
}

/// What only a model's reading has is refused, and leaves the job as it was.
#[tokio::test]
async fn an_imported_transcript_is_never_run() {
    let f = fixture();
    let job = interview(&f);
    let refused = |result: Result<(), EngineError>| {
        let Err(e @ EngineError::Imported(_)) = result else {
            panic!("{result:?}")
        };
        assert_eq!(e.code(), "job.imported");
    };
    refused(f.engine.start(job.id));
    refused(f.engine.retry_failed(job.id));
    refused(f.engine.pipeline_of(job.id).map(drop));
    let compared = CompareRequest {
        job: job.id,
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        preset_id: None,
        options: None,
        sources: None,
        name: "Comparaison".into(),
    };
    refused(f.engine.compare_estimate(&compared).map(drop));
    refused(f.engine.compare_job(compared).map(drop));
    refused(f.engine.rest_estimate(job.id, job.setups[0].id).map(drop));
    let kept = f.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(kept.status, JobStatus::Completed);
    assert_eq!(f.store.list_jobs().map(|jobs| jobs.len()).ok(), Some(1));
    // Nor is it one of the models that read a project best.
    let scores = f
        .engine
        .model_scores(&[kalamu_core::DocumentLink {
            document_id: kalamu_core::DocumentId::new(),
            job_id: job.id,
            source_id: job.sources[0].id,
            linked_at: Timestamp(0),
        }])
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(scores.tasks.is_empty(), "{scores:?}");
    // Nor is what the researcher changed of it a model's errors.
    correct(&f.engine, &job, 1, "Fatou: Et après ?");
    let own = f
        .engine
        .job_scores(job.id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(own.total.is_empty() && own.sources.is_empty(), "{own:?}");
}

#[test]
fn a_correction_keeps_the_subtitles_times_while_it_keeps_their_paragraphs() {
    let f = fixture();
    let job = interview(&f);
    let left = "Fatou: Où êtes-vous née ?\n\nOumar: À Gao, au bord du fleuve.\n\nFatou: Oui.\n\n\
                Oumar: Oui.";
    let shown = correct(&f.engine, &job, 0, left);
    assert_eq!(shown.times_lost, None);
    let lines = shown.segments.unwrap_or_default();
    assert_eq!(lines[1].text, "À Gao, au bord du fleuve.");
    assert_eq!((lines[1].start_ms, lines[1].end_ms), (4_200, 5_000));
    let views = f
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views[0].segments, lines);
    assert_eq!(
        views[0].ai_text.as_deref().map(|t| t.contains("née")),
        Some(false)
    );
    let srt = exported(&f.engine, &job, ExportFormat::Srt).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(
        srt.contains("2\n00:00:04,200 --> 00:00:05,000\nOumar: À Gao, au bord du fleuve.\n\n3\n"),
        "{srt}"
    );
    assert!(
        srt.ends_with("5\n00:21:10,500 --> 00:21:12,000\nFatou: Et ensuite ?\n\n"),
        "{srt}"
    );

    // Two paragraphs made one: the review says so, and no subtitles are written with a hole.
    let shown = correct(
        &f.engine,
        &job,
        0,
        "Fatou: Où êtes-vous née ? À Gao.\n\nOui.\n\nOui.",
    );
    let lost = TimesLost::Paragraphs {
        paragraphs: 3,
        lines: 4,
    };
    assert_eq!(shown.times_lost, Some(lost));
    assert_eq!(shown.segments.map(|lines| lines.len()), Some(4));
    let views = f
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (views[0].times_lost, views[1].times_lost),
        (Some(lost), None)
    );
    let problems = exported(&f.engine, &job, ExportFormat::Vtt)
        .err()
        .unwrap_or_default();
    assert!(
        problems.iter().any(|p| p.contains("part 1 no longer has")),
        "{problems:?}"
    );
    let txt = exported(&f.engine, &job, ExportFormat::Txt).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(txt.contains("Fatou: Où êtes-vous née ? À Gao.") && txt.contains("Et ensuite ?"));
}

/// Translated line by line, each subtitle stays the one it was; and a later analysis or
/// translation reads the transcript's text alone.
#[tokio::test]
async fn a_translation_of_an_imported_transcript_keeps_each_subtitle() {
    let t = subtitles();
    let job = interview(&t);
    let recording = t.put("entretien.wav", tone_wav());
    t.engine
        .pair_recording(job.id, job.sources[0].id, Some(&recording))
        .unwrap_or_else(|e| panic!("{e}"));
    let frozen = t
        .engine
        .snapshot(job.id, job.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(frozen[0].kind, InputKind::Text);
    assert!(frozen[0].imported.is_none());
    let translated = t.translation(frozen);
    assert_eq!(t.run(translated.id).await, JobStatus::Completed);
    let sent = t.translator.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(
        sent[0].0,
        "[1] Où êtes-vous né ? أين ولدت؟\n\n[2] À Gao. في غاو.\n\n[3] Oui.\n\n[4] Oui.\n\n[5] Et ensuite ?"
    );
    let srt =
        exported(&t.engine, &translated, ExportFormat::Srt).unwrap_or_else(|e| panic!("{e:?}"));
    let times = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| l.contains(" --> "))
            .map(String::from)
            .collect()
    };
    assert_eq!(times(&srt), times(SRT));
    assert!(
        srt.contains("4\n00:00:05,400 --> 00:00:06,000\nOumar: EN: Oui.\n"),
        "{srt}"
    );
}

#[test]
fn a_recording_is_paired_later_and_heard_at_the_subtitles_times() {
    let f = fixture();
    let job = interview(&f);
    let source = job.sources[0].id;
    let heard = |piece| {
        f.engine
            .piece_audio(job.id, job.setups[0].id, source, piece, false)
    };
    let err = heard(1);
    assert!(
        matches!(&err, Err(e) if e.code() == "job.no_recording"),
        "{err:?}"
    );

    let recording = f.put("cassette 4.mp3", "ID3");
    let paired = f
        .engine
        .pair_recording(job.id, source, Some(&recording))
        .unwrap_or_else(|e| panic!("{e}"))
        .unwrap_or_else(|| panic!("no look"));
    // Its length is not told without FFmpeg: said, not guessed.
    assert_eq!(paired.doubt, Some(RecordingDoubt::Unmeasured));
    assert_eq!(
        heard(1).unwrap_or_else(|e| panic!("{e}")),
        PieceAudio {
            path: recording.display().to_string(),
            start_ms: 1_270_500,
            end_ms: 1_272_000,
            original: true,
        }
    );
    let kept = f.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    let doc = f
        .engine
        .export_document(&kept, kept.setups[0].id, source)
        .unwrap_or_else(|e| panic!("{e}"));
    let provenance = doc.provenance.imported.and_then(|i| i.recording);
    assert_eq!(
        provenance.map(|r| r.file_name).as_deref(),
        Some("cassette 4.mp3")
    );

    // Another in its place, much shorter than the subtitles; a file that is no recording is not.
    let other = f.put("autre.wav", tone_wav());
    let paired = f.engine.pair_recording(job.id, source, Some(&other));
    let doubt = paired
        .unwrap_or_else(|e| panic!("{e}"))
        .and_then(|look| look.doubt);
    assert!(
        matches!(doubt, Some(RecordingDoubt::EndsBefore { .. })),
        "{doubt:?}"
    );
    let letter = f.put("lettre.txt", "Bonjour.");
    let err = f.engine.pair_recording(job.id, source, Some(&letter));
    assert!(
        matches!(&err, Err(e) if e.code() == "source.not_a_recording"),
        "{err:?}"
    );
    f.engine
        .pair_recording(job.id, source, None)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(matches!(heard(1), Err(EngineError::NoRecording(_))));

    // Nor is a recording paired with what is no imported transcript.
    let read = f.new_job(vec![f.pdf("lettre.pdf", 1)], &["fake-model"]);
    let err = f
        .engine
        .pair_recording(read.id, read.sources[0].id, Some(&other));
    assert!(
        matches!(&err, Err(e) if e.code() == "job.not_imported"),
        "{err:?}"
    );
}

/// Exported in its own format into its own folder, a transcript never takes its file's place.
#[test]
fn the_subtitle_file_is_never_replaced_by_its_own_export() {
    let t = subtitles();
    let job = interview(&t);
    let own = t.folder().join("entretien.kalamu.srt");
    // A second time it asks, as for any file already there, and its own is what it replaces.
    for (replace, files, there) in [
        (false, vec![own.clone()], vec![]),
        (false, vec![], vec![own.clone()]),
        (true, vec![own.clone()], vec![]),
    ] {
        let done = t
            .engine
            .export_to(job.id, ExportFormat::Srt, t.folder(), None, replace)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((done.files, done.there), (files, there));
    }
    let read = |name: &str| std::fs::read_to_string(t.folder().join(name)).unwrap_or_default();
    assert_eq!(read("entretien.srt"), SRT);
    assert!(read("entretien.kalamu.srt").contains("Fatou: Et ensuite ?"));
}

/// The transcript, its correction and its recording go to a colleague in a project file, and
/// open there as they were left.
#[test]
fn a_paired_and_corrected_transcript_opens_on_another_computer() {
    let (here, there) = (fixture(), fixture());
    let job = interview(&here);
    let recording = here.put("entretien.wav", tone_wav());
    let source = job.sources[0].id;
    here.engine
        .pair_recording(job.id, source, Some(&recording))
        .unwrap_or_else(|e| panic!("{e}"));
    correct(&here.engine, &job, 1, "Fatou: Et après ?");
    let job = here.store.job(job.id).unwrap_or_else(|e| panic!("{e}"));
    let opened = opened_elsewhere(
        (&here.store, here.dir.path()),
        &[&job],
        (&there.store, there.dir.path()),
    );
    let [opened] = opened.as_slice() else {
        panic!("{opened:?}")
    };
    assert!(opened.is_imported());
    let source = &opened.sources[0];
    assert_eq!(source.kind, InputKind::Captions);
    let audio = there
        .engine
        .piece_audio(opened.id, opened.setups[0].id, source.id, 1, false)
        .unwrap_or_else(|e| panic!("{e}"));
    let recording = std::path::Path::new(&audio.path);
    assert!(recording.starts_with(there.dir.path()), "{audio:?}");
    assert_eq!(std::fs::read(recording).unwrap_or_default(), tone_wav());
    assert_eq!((audio.start_ms, audio.end_ms), (1_270_500, 1_272_000));
    let srt =
        exported(&there.engine, opened, ExportFormat::Srt).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(srt, SRT.replace("Et ensuite ?", "Et après ?"));
}
