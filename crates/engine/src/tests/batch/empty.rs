//! An analysis whose answer has nothing in any field is refused for a long text and kept for a
//! short one, in economy mode as in a call of its own: the text measured, not its file. A
//! correction or a translation that holds nothing is refused for any page that has a text.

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

/// A page translated or corrected into nothing was kept, empty, as done, its file written with
/// nothing in it and not a word said. It fails now, asked once; a page of scanner noise, which a
/// correction may drop, still comes back empty.
#[tokio::test]
async fn a_page_with_a_text_that_comes_back_with_nothing_fails() {
    for task in [Task::TextCorrection, Task::Translation] {
        for pace in [Pace::default(), Pace::Economy] {
            let e = economy();
            // A text has no page number for the service to refuse or block.
            e.batchy.refused.store(u32::MAX, Ordering::SeqCst);
            e.batchy.blocked.store(u32::MAX, Ordering::SeqCst);
            e.batchy.says_nothing.store(true, Ordering::SeqCst);
            let file = |name: &str, text: String| {
                let path = e.f.dir.path().join(name);
                std::fs::write(&path, text).unwrap_or_else(|e| panic!("{e}"));
                kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
            };
            let read = file("letter.txt", "Reçu votre lettre du 3 mai. ".repeat(10));
            let noise = file("stains.txt", "| . — l ~ ' i ; * ".repeat(40));
            let mut new = e.new_job(vec![read.clone(), noise.clone()], pace);
            new.task = task;
            new.settings.languages =
                kalamu_core::LanguageChoice::Explicit(vec![kalamu_core::LanguageCode::new("en")]);
            let job = e.f.engine.create_job(new).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(e.f.run(job.id).await, JobStatus::CompletedWithErrors);

            let pieces = e.f.store.pieces(job.id).unwrap_or_default();
            let of = |source: &SourceFile| {
                let piece = pieces.iter().find(|p| p.source_id == source.id);
                piece.unwrap_or_else(|| panic!("no piece"))
            };
            assert_eq!(of(&noise).status, PieceStatus::Done, "{task:?} {pace:?}");
            let refused = of(&read);
            assert_eq!(refused.status, PieceStatus::Failed, "{task:?} {pace:?}");
            let why = refused.reason.as_ref().map(|r| r.id.as_str());
            assert_eq!(why, Some("provider.unusable"));
            let said = refused.error.clone().unwrap_or_default();
            assert!(said.contains("the model returned no text"), "{said}");
            // Each asked once: the same request would only be billed again.
            let (alone, batches) = match pace {
                Pace::Economy => (0, 1),
                _ => (2, 0),
            };
            assert_eq!(e.batchy.calls.load(Ordering::SeqCst), alone);
            assert_eq!(e.batchy.submitted(), batches);
        }
    }
}
