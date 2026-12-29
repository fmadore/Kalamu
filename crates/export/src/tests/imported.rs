//! A transcript imported from a subtitle file (#674): its subtitles written back as the file had
//! them, and every other format saying it was imported, not read by a model.

use kalamu_core::captions::{self, Captions, lines};
use kalamu_core::provenance::ProvenanceImported;
use kalamu_core::{ImportedTranscript, PieceRef};

use super::*;

/// An interview in two languages: accents and Arabic, a reply over two lines, two people
/// speaking at once, the same reply twice, a long silence, and a subtitle longer than any
/// Kalamu would write.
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

7
00:21:10,500 --> 00:21:32,040
Oumar: Mon père est venu s'installer là après la grande sécheresse, et toute la famille l'a \
suivi, mes oncles d'abord, puis ma mère avec les enfants et les bêtes qui restaient.

";

const VTT: &str = "\
WEBVTT

ouverture
00:00:01.000 --> 00:00:04.200
<v Fatou>Où êtes-vous né ?
Dites-le &amp; répétez-le.

00:00:04.200 --> 00:00:04.250
<v Oumar>À Gao.

";

/// The document an import of `text` makes, its names taken as speakers.
fn imported(name: &str, text: &str) -> ExportDocument {
    let read = captions::read(text.as_bytes()).unwrap_or_else(|e| panic!("{e}"));
    let names: Vec<String> = read.preview().names.into_iter().map(|n| n.name).collect();
    let read = read.with_speakers(&names);
    let mut file = source(name, InputKind::Captions);
    file.imported = Some(Box::new(ImportedTranscript {
        captions: read.imported(Timestamp(0), &names),
        recording: None,
    }));
    let parts = lines::parts(&read.cues).into_iter().map(|part| {
        let PieceRef::Segment { start_ms, .. } = part.piece else {
            panic!("{:?}", part.piece)
        };
        ExportPart {
            piece: part.piece,
            text: part.text,
            segments: part
                .lines
                .into_iter()
                .map(|line| Segment {
                    start_ms: line.start_ms + start_ms,
                    end_ms: line.end_ms + start_ms,
                    ..line
                })
                .collect(),
            ..letter().parts[0].clone()
        }
    });
    let parts: Vec<ExportPart> = parts.collect();
    let mut doc = document(Task::AudioTranscription, file, parts);
    let setup = Setup {
        id: doc.setup.id,
        ..Setup::imported()
    };
    doc.provenance.imported = doc.source.imported.as_deref().map(ProvenanceImported::of);
    doc.provenance.engine = "imported".into();
    doc.provenance.provider = setup.provider.clone();
    doc.provenance.model = setup.model.clone();
    doc.provenance.prompt = ProvenancePrompt::default();
    doc.provenance.request = Vec::new();
    doc.provenance.cost_usd = None;
    doc.provenance.corrected = Vec::new();
    doc.provenance.reviewed = Vec::new();
    doc.setup = setup;
    doc
}

fn paired(mut doc: ExportDocument) -> ExportDocument {
    let recording = SourceFile {
        duration_ms: Some(1_300_000),
        ..source("entretien.mp3", InputKind::Audio)
    };
    if let Some(imported) = &mut doc.source.imported {
        imported.recording = Some(Box::new(recording));
        doc.provenance.imported = Some(ProvenanceImported::of(imported));
    }
    doc
}

fn text(format: ExportFormat, doc: &ExportDocument) -> String {
    String::from_utf8(run(format, doc)).unwrap_or_default()
}

fn read(text: &str) -> Captions {
    captions::read(text.as_bytes()).unwrap_or_else(|e| panic!("{e}: {text}"))
}

#[test]
fn an_srt_file_is_written_back_as_it_was() {
    let doc = imported("entretien.srt", SRT);
    assert_eq!(doc.parts.len(), 2, "a long silence parts it");
    // Its numbers too, with the two its author took out.
    assert_eq!(text(ExportFormat::Srt, &doc), SRT);
}

#[test]
fn a_webvtt_file_keeps_its_voices_and_the_names_of_its_subtitles() {
    let doc = imported("entretien.vtt", VTT);
    assert_eq!(text(ExportFormat::Vtt, &doc), VTT);
}

#[test]
fn a_subtitle_goes_from_one_format_to_the_other_with_its_times_and_its_words() {
    let said = |captions: &Captions| -> Vec<(u64, u64, String)> {
        captions
            .cues
            .iter()
            .map(|c| (c.start_ms, c.end_ms, c.text.clone()))
            .collect()
    };
    let srt = imported("entretien.srt", SRT);
    let vtt = read(&text(ExportFormat::Vtt, &srt));
    let names = ["Fatou".to_string(), "Oumar".to_string()];
    assert_eq!(said(&vtt), said(&read(SRT).with_speakers(&names)));
    assert!(vtt.cues.iter().all(|c| c.speaker.is_some()));
    // A WebVTT file's subtitles have names, not all of them: an SRT file's are numbered.
    let back = text(ExportFormat::Srt, &imported("entretien.vtt", VTT));
    assert!(
        back.starts_with("1\n00:00:01,000 --> 00:00:04,200\nFatou: Où êtes-vous né ?\n"),
        "{back}"
    );
    assert!(back.contains("\n2\n00:00:04,200 --> 00:00:04,250\nOumar: À Gao.\n"));
}

#[test]
fn every_format_says_the_transcript_was_imported() {
    let doc = imported("entretien.srt", SRT);
    check("imported.txt", &run(ExportFormat::Txt, &doc));
    check("imported.csv", &run(ExportFormat::Csv, &doc));
    check("imported.json", &run(ExportFormat::Json, &doc));
    let paired = paired(doc.clone());
    check("imported.md", &run(ExportFormat::Markdown, &paired));
    check("imported.tei.xml", &run(ExportFormat::Tei, &paired));
    assert!(text(ExportFormat::Markdown, &doc).contains("*imported from SRT subtitles*"));
    let tei = text(ExportFormat::Tei, &doc);
    assert!(!tei.contains("recordingStmt"), "{tei}");
}

/// A correction that joined two subtitles has lost the times of its part: the subtitles are not
/// written without it, and no other file leaves its words out.
#[test]
fn a_part_whose_times_are_lost_is_in_every_file_but_the_subtitles() {
    let mut doc = imported("entretien.srt", SRT);
    let words = "Fatou: Où êtes-vous né ? À Gao.\n\nOui.";
    doc.parts[0] = ExportPart {
        text: words.into(),
        segments: Vec::new(),
        corrected: true,
        ..doc.parts[0].clone()
    };
    doc.provenance.lines_changed = vec![1];
    for format in [ExportFormat::Srt, ExportFormat::Vtt] {
        let refused = exporter(format)
            .and_then(|e| e.export(&doc).err())
            .map(|e| e.to_string())
            .unwrap_or_default();
        assert!(
            refused.contains(
                "the correction of part 1 no longer has one paragraph per subtitle, so the times \
                 of its subtitles are lost"
            ),
            "{refused}"
        );
    }
    let csv = text(ExportFormat::Csv, &doc);
    assert!(
        csv.contains("00:00:00,00:21:10,,\"Fatou: Où êtes-vous né ? À Gao.\n\nOui.\"\n"),
        "{csv}"
    );
    let tei = text(ExportFormat::Tei, &doc);
    assert!(
        tei.contains("<u start=\"#t0\" end=\"#t1\">Fatou: Où êtes-vous né ? À Gao. Oui.</u>"),
        "{tei}"
    );
}
