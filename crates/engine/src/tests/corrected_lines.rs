//! A transcript whose model gives its lines apart from its text, with their times and speakers
//! (Whisper, Voxtral, OpenAI's): once corrected, they are still in every file, in the
//! translation, the search and the review, with the researcher's words.

use kalamu_core::timed::TimesLost;
use kalamu_core::{Correction, PieceRef, PieceState, Segment, SpeakerNames, StoredResult};

use super::subtitles::{Subtitles, subtitle, subtitles};
use super::*;

pub(super) type Line<'a> = (u64, u64, &'a str, &'a str);

const FIRST: [Line<'_>; 3] = [
    (1_000, 3_400, "Speaker 1", "Bonjour, vous êtes né où"),
    (3_400, 4_600, "Speaker 1", "exactement ?"),
    (5_000, 9_000, "Speaker 2", "Je suis né à Gao."),
];
const SECOND: [Line<'_>; 2] = [
    (2_000, 5_000, "Speaker 1", "Et votre père ?"),
    (40_000, 44_000, "Speaker 2", "Il était tayeur au marché."),
];

/// An interview of two parts of ten minutes, as such a model gives it.
async fn interview(t: &Subtitles) -> Job {
    let job = t.transcript().await;
    for (index, lines) in [&FIRST[..], &SECOND[..]].into_iter().enumerate() {
        let text: Vec<&str> = lines.iter().map(|line| line.3).collect();
        let answer = ProcessOutput {
            text: text.join("\n"),
            segments: segments(lines),
            ..ProcessOutput::default()
        };
        part_read(t, &job, index as u32, answer);
    }
    job
}

pub(super) fn segments(lines: &[Line<'_>]) -> Vec<Segment> {
    lines
        .iter()
        .map(|&(start_ms, end_ms, speaker, text)| Segment {
            start_ms,
            end_ms,
            speaker: Some(speaker.into()),
            text: text.into(),
            cue: None,
        })
        .collect()
}

/// Ten minutes of the recording, the part `index` of it, read as `output`.
pub(super) fn part_read(t: &Subtitles, job: &Job, index: u32, output: ProcessOutput) {
    let key = format!("{}-{index}", job.id);
    let result = StoredResult {
        cache_key: key.clone(),
        provider: ProviderId::new("fake"),
        model: "fake-model".into(),
        read_on: None,
        output,
        cost_usd: None,
        created_at: Timestamp::now(),
        request: Vec::new(),
        duration_ms: 0,
    };
    let piece = PieceState {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index,
        piece: PieceRef::Segment {
            index,
            start_ms: u64::from(index) * 600_000,
            end_ms: u64::from(index + 1) * 600_000,
        },
        status: PieceStatus::Done,
        cache_key: Some(key),
        error: None,
        reason: None,
        attempts: 1,
        updated_at: Timestamp::now(),
        alone: false,
    };
    let store = &t.engine.store;
    store.put_result(&result).unwrap_or_else(|e| panic!("{e}"));
    store.upsert_piece(&piece).unwrap_or_else(|e| panic!("{e}"));
}

pub(super) fn correction(job: &Job, index: u32, text: &str) -> Correction {
    Correction {
        job_id: job.id,
        setup_id: job.setups[0].id,
        source_id: job.sources[0].id,
        index,
        text: Some(text.into()),
        fields: None,
        reviewed: true,
        updated_at: Timestamp::now(),
    }
}

#[tokio::test]
async fn a_corrected_word_leaves_its_part_its_times_and_its_speakers() {
    let t = subtitles();
    let job = interview(&t).await;
    let names = [("Speaker 1", "Fatou"), ("Speaker 2", "Oumar")];
    t.engine
        .save_speaker_names(
            job.id,
            SpeakerNames {
                setup_id: job.setups[0].id,
                source_id: job.sources[0].id,
                names: names.map(|(a, b)| (a.into(), b.into())).into(),
                roles: Default::default(),
            },
        )
        .unwrap_or_else(|e| panic!("{e}"));
    let shown = t
        .engine
        .save_correction_shown(correction(
            &job,
            1,
            "Et votre père ?\nIl était tailleur au marché.",
        ))
        .unwrap_or_else(|e| panic!("{e}"));

    // The review: the researcher's words where they are heard.
    assert_eq!(shown.times_lost, None);
    let lines = shown.segments.unwrap_or_default();
    assert_eq!(lines[1].text, "Il était tailleur au marché.");
    assert_eq!(lines[1].speaker.as_deref(), Some("Oumar"));
    assert_eq!((lines[1].start_ms, lines[1].end_ms), (40_000, 44_000));
    let views = t
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views[1].segments, lines);
    assert_eq!(views[0].segments.len(), FIRST.len());

    // Every file: each line said by who said it, when they did.
    let doc = t.document(&job);
    assert!(doc.provenance.lines_changed.is_empty());
    let file = |format| subtitle(format, &doc).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        file(ExportFormat::Srt)
            .contains("00:10:40,000 --> 00:10:44,000\nOumar: Il était tailleur au marché.\n"),
        "{}",
        file(ExportFormat::Srt)
    );
    assert!(
        file(ExportFormat::Txt).contains(
            "[00:10:02] Fatou: Et votre père ?\n\n[00:10:40] Oumar: Il était tailleur au marché."
        ),
        "{}",
        file(ExportFormat::Txt)
    );
    assert!(
        file(ExportFormat::Csv).contains("00:10:40,00:10:44,Oumar,Il était tailleur au marché."),
        "{}",
        file(ExportFormat::Csv)
    );

    // Its translation, line by line, with their times.
    let frozen = t
        .engine
        .snapshot(job.id, job.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(frozen[0].derived_from.as_ref().is_some_and(|d| d.timed));
    let translated = t.translation(frozen);
    assert_eq!(t.run(translated.id).await, JobStatus::Completed);
    let srt = subtitle(ExportFormat::Srt, &t.document(&translated));
    let srt = srt.unwrap_or_else(|e| panic!("{e}"));
    assert!(
        srt.contains("00:10:40,000 --> 00:10:44,000\nOumar: EN: Il était tailleur au marché.\n"),
        "{srt}"
    );
}

#[tokio::test]
async fn a_part_written_anew_has_no_times_until_it_says_them() {
    let t = subtitles();
    let job = interview(&t).await;
    let anew = "Nous parlons ici de la grande mosquée, que mon oncle a construite.";
    let shown = t
        .engine
        .save_correction_shown(correction(&job, 1, anew))
        .unwrap_or_else(|e| panic!("{e}"));
    // The review still plays the recording where the model heard someone.
    assert_eq!(shown.times_lost, Some(TimesLost::Rewritten));
    let heard: Vec<String> = shown
        .segments
        .iter()
        .flatten()
        .map(|l| l.text.clone())
        .collect();
    assert_eq!(heard, SECOND.map(|line| line.3));

    // No subtitles with ten minutes of silence in them: the reason instead. The other files have
    // the words as they were written.
    let doc = t.document(&job);
    assert_eq!(doc.provenance.lines_changed, [2]);
    let refused = subtitle(ExportFormat::Srt, &doc).err().unwrap_or_default();
    assert!(
        refused.contains("the text of part 2 was written anew"),
        "{refused}"
    );
    let txt = subtitle(ExportFormat::Txt, &doc).unwrap_or_else(|e| panic!("{e}"));
    assert!(txt.contains(&format!("\n\n{anew}")), "{txt}");

    // The researcher says when, from the second paragraph on: the first begins with the part.
    let told = "Nous parlons ici de la grande mosquée,\n\n[00:00:41] Oumar : que mon oncle a \
                construite.";
    t.correct(&job, 1, told);
    let doc = t.document(&job);
    assert!(doc.provenance.lines_changed.is_empty());
    let srt = subtitle(ExportFormat::Srt, &doc).unwrap_or_else(|e| panic!("{e}"));
    assert!(
        srt.contains("00:10:00,000 --> ") && srt.contains("Nous parlons ici de la grande mosquée,"),
        "{srt}"
    );
    assert!(
        srt.contains("00:10:41,000 --> 00:10:45,000\nOumar: que mon oncle a construite.\n"),
        "{srt}"
    );
}
