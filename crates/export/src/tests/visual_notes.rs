//! A video's transcript with visual notes (`[Visual: …]`, #476): the text, Markdown, Word,
//! JSON and table files keep the notes where the model wrote them, each on its own timed line;
//! subtitles leave them out, the viewer seeing the picture, and the line before runs on to the
//! next words rather than stopping where the note was.

use super::*;

/// A YouTube video read with *Transcript with visual notes*: two lines spoken around a slide.
fn video() -> ExportDocument {
    let mut source = source("youtube-dQw4w9WgXcQ", InputKind::YouTube);
    source.path = "https://www.youtube.com/watch?v=dQw4w9WgXcQ".into();
    source.title = Some("Conférence sur les écoles".into());
    document(
        Task::AudioTranscription,
        source,
        vec![ExportPart {
            decisions: Vec::new(),
            piece: kalamu_core::PieceRef::Whole,
            text: "[00:00:02] Speaker 1: Bienvenue à cette conférence.\n\n\
                   [00:00:06] [Visual: a slide titled \"Les écoles coloniales, 1945\"]\n\n\
                   [00:00:11] Speaker 1: Commençons par les écoles de Kankan."
                .into(),
            segments: vec![],
            corrected: false,
            reviewed: false,
            rows_corrected: Vec::new(),
            fields: vec![],
            regions: vec![],
            failed: None,
            drawn_dpi: None,
            read_at: None,
            corrected_at: None,
            researcher: Default::default(),
        }],
    )
}

#[test]
fn subtitles_leave_visual_notes_out_and_the_text_keeps_them() {
    let doc = video();
    check("video-notes.srt", &run(ExportFormat::Srt, &doc));
    check("video-notes.vtt", &run(ExportFormat::Vtt, &doc));
    check("video-notes.txt", &run(ExportFormat::Txt, &doc));
    check("video-notes.csv", &run(ExportFormat::Csv, &doc));
    let srt = String::from_utf8_lossy(&run(ExportFormat::Srt, &doc)).into_owned();
    assert!(!srt.contains("Visual"), "{srt}");
    // The first line runs on to the next words, over the slide.
    assert!(srt.contains("00:00:02,000 --> 00:00:"), "{srt}");
    assert!(!srt.contains("--> 00:00:06,000"), "{srt}");
    let txt = String::from_utf8_lossy(&run(ExportFormat::Txt, &doc)).into_owned();
    assert!(txt.contains("[Visual: a slide titled"), "{txt}");
}
