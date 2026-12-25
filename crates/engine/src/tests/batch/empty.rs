//! An analysis whose answer has nothing in any field is refused for a long text and kept for a
//! short one, in economy mode as in a call of its own: the text measured, not its file.

use super::*;

/// A letter in Word, all of whose files are longer than their text, was taken for a long text and
/// failed for having nothing to find in it, once it had been paid for.
#[tokio::test]
async fn a_word_file_is_long_by_its_text_not_by_its_file() {
    let e = economy();
    // A text has no page number for the service to refuse or block.
    e.batchy.refused.store(u32::MAX, Ordering::SeqCst);
    e.batchy.blocked.store(u32::MAX, Ordering::SeqCst);
    let word = |name: &str, text: &str, picture: usize| {
        let path = e.f.dir.path().join(name);
        let docx = kalamu_media::with_picture(kalamu_media::sample_docx(text, "n"), picture);
        std::fs::write(&path, docx).unwrap_or_else(|e| panic!("{e}"));
        kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
    };
    let short = word("letter.docx", "Reçu votre lettre du 3 mai.", 100_000);
    let long = word("memoir.docx", &"Je suis né à Ségou.\n".repeat(800), 0);
    assert!(short.size_bytes > long.size_bytes);
    let mut new = e.new_job(vec![short.clone(), long.clone()], Pace::Economy);
    new.task = Task::Analysis;
    new.setups[0].preset_id = Some("analysis.entities".into());
    let job = e.f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);
    assert_eq!(e.batchy.submitted(), 1, "both in one batch");
    let pieces = e.f.store.pieces(job.id).unwrap_or_default();
    let of = |source: &SourceFile| {
        let piece = pieces.iter().find(|p| p.source_id == source.id);
        piece.unwrap_or_else(|| panic!("no piece"))
    };
    assert_eq!(of(&short).status, PieceStatus::Done);
    assert_eq!(of(&long).status, PieceStatus::Failed);
    let why = of(&long).error.clone().unwrap_or_default();
    assert!(why.contains("left every field empty"), "{why}");
}
