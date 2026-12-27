//! A translation's glossary (#167): each page sent with the terms it holds and no other, only the
//! pages that hold a changed term translated again, a timed transcript's lines given theirs
//! beside their own request, and what was sent kept with each answer.

use super::subtitles::{Subtitles, subtitles};
use super::*;

const TEXT: &str = "--- Page 1 ---\n\nLa médersa de Bobo et la zakat\n\n\
                    --- Page 2 ---\n\nL'imam et la Medersa\n\n--- Page 3 ---\n\nRien de cela\n";

fn text(t: &Subtitles) -> SourceFile {
    let path = t.dir.path().join("lettre.txt");
    std::fs::write(&path, TEXT).unwrap_or_else(|e| panic!("{e}"));
    kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"))
}

/// What was asked beside the page that holds `word`, last.
fn asked(t: &Subtitles, word: &str) -> String {
    t.translator
        .sent()
        .into_iter()
        .rev()
        .find(|(read, _)| read.contains(word))
        .map(|(_, asked)| asked)
        .unwrap_or_else(|| panic!("no page with {word} was sent"))
}

#[tokio::test]
async fn each_page_is_sent_the_terms_it_holds_and_only_a_changed_term_s_pages_again() {
    let t = subtitles();
    let source = text(&t);
    let job = t.translation_with(
        vec![source.clone()],
        Some("  medersa =madrasa\n\nzakat = zakāt\nimam = imam\nhajj = pilgrimage"),
    );
    assert_eq!(
        job.setups[0].options.glossary.as_deref(),
        Some("medersa = madrasa\nzakat = zakāt\nimam = imam\nhajj = pilgrimage"),
        "kept tidied"
    );
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.translator.calls(), 3);
    let first = asked(&t, "zakat");
    assert!(
        first.contains("<glossary>\nmédersa = madrasa\nzakat = zakāt\n</glossary>"),
        "{first}"
    );
    let second = asked(&t, "imam");
    assert!(
        second.contains("<glossary>\nMedersa = madrasa\nimam = imam\n</glossary>"),
        "{second}"
    );
    assert!(!asked(&t, "Rien").contains("glossary"));

    // Kept with each answer that was sent terms, and with no other.
    let kept = |piece: &kalamu_core::PieceState| {
        let key = kalamu_core::CacheKey(piece.cache_key.clone().unwrap_or_default());
        let result = t.engine.store.cached_result(&key).ok().flatten()?;
        result
            .request
            .iter()
            .find(|s| s.name == "glossary")
            .map(|s| s.value.clone())
    };
    let pieces = t.engine.store.pieces(job.id).unwrap_or_default();
    assert_eq!(
        pieces.iter().map(kept).collect::<Vec<_>>(),
        vec![
            Some("médersa = madrasa; zakat = zakāt".to_string()),
            Some("Medersa = madrasa; imam = imam".to_string()),
            None
        ]
    );

    // A term changed that one page holds: that page alone is asked again. A term no page holds
    // changes nothing.
    let job = t.translation_with(
        vec![source.clone()],
        Some("medersa = madrasa\nzakat = alms\nimam = imam\ntalibé = pupil"),
    );
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.translator.calls(), 4);
    assert!(asked(&t, "zakat").contains("zakat = alms"));

    // Without a glossary the pages that held terms are read anew, the last one is not.
    let job = t.translation(vec![source]);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.translator.calls(), 6);
}

#[tokio::test]
async fn a_transcript_s_lines_keep_their_request_and_their_times_with_a_glossary() {
    let t = subtitles();
    let transcript = t.transcript().await;
    let frozen = t
        .engine
        .snapshot(transcript.id, transcript.setups[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    let job = t.translation_with(frozen, Some("merci = thank you\nzakat = zakāt"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    let request = asked(&t, "Merci");
    assert!(request.contains(kalamu_core::aligned::REQUEST), "{request}");
    assert!(request.contains("Merci = thank you"), "{request}");
    assert!(!request.contains("zakat"), "{request}");
    let views = t
        .engine
        .source_pieces(job.id, job.sources[0].id)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(views[0].segments.len(), 2, "times kept");
}

#[tokio::test]
async fn terms_that_are_words_of_one_character_neither_stop_the_job_nor_are_sent() {
    // `ﷺ` is one character and four words, two of them terms here.
    let t = subtitles();
    let path = t.dir.path().join("hadith.txt");
    let pages = "--- Page 1 ---\n\nقال النبي ﷺ لأصحابه\n\n--- Page 2 ---\n\nوالحمد الله\n";
    std::fs::write(&path, pages).unwrap_or_else(|e| panic!("{e}"));
    let source = kalamu_media::inspect(&path, None).unwrap_or_else(|e| panic!("{e}"));
    let job = t.translation_with(vec![source], Some("الله = God\nعليه = upon him"));
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert!(!asked(&t, "ﷺ").contains("glossary"));
    assert!(asked(&t, "والحمد").contains("<glossary>\nالله = God\n</glossary>"));
}
