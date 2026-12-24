//! Files an earlier Kalamu read with something missing (a text not saved as UTF-8 without its
//! accents, a Word file without its notes): read whole, which the provenance says, and never
//! answered from what was read then; a job made then goes on reading them as it did, since its
//! quotations are places in that text.

use kalamu_core::{TextReading, WarningKind};

use super::*;

/// A letter as Notepad saved it on a French Windows (*ANSI*).
const LETTER: &[u8] = b"N\xe9 \xe0 S\xe9gou, le Hajj de 1957\r\n";

fn correction(t: &Two, source: SourceFile) -> Job {
    t.job(
        Task::TextCorrection,
        vec![source],
        "text_correction.general",
        None,
    )
}

/// A job as an earlier Kalamu made it and kept its source: nothing on how it is read.
fn made_before(t: &Two, source: &SourceFile) -> Job {
    let source = SourceFile {
        read_as: None,
        ..source.clone()
    };
    let model = correction(t, source.clone());
    t.engine
        .insert_job(
            "Before".into(),
            model.task,
            vec![source],
            model.setups,
            model.settings,
            model.output,
        )
        .unwrap_or_else(|e| panic!("{e}"))
}

#[tokio::test]
async fn a_text_from_an_older_program_is_sent_with_its_accents_and_says_so() {
    let t = two();
    let path = PathBuf::from(t.file("lettre.txt", LETTER).path);
    let (source, warnings) = t
        .engine
        .inspect(&[path])
        .pop()
        .unwrap_or_else(|| panic!("not inspected"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(source.read_as, Some(TextReading::Windows1252));
    let kinds: Vec<_> = warnings.into_iter().map(|w| w.kind).collect();
    assert_eq!(kinds, [WarningKind::NotUtf8]);

    let job = correction(&t, source);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(t.reader.inputs(), ["Né à Ségou, le Hajj de 1957"]);
    let provenance = t.read("lettre.corrected.provenance.json");
    let provenance: serde_json::Value = serde_json::from_str(&provenance).unwrap_or_default();
    assert_eq!(
        provenance["preprocessing"],
        serde_json::json!(["read_as_windows_1252"])
    );
}

#[tokio::test]
async fn a_job_made_before_goes_on_as_it_read_and_a_new_one_reads_the_accents() {
    let t = two();
    let source = t.file("lettre.txt", LETTER);
    let earlier = made_before(&t, &source);
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    assert_eq!(t.reader.inputs(), ["N� � S�gou, le Hajj de 1957"]);
    let shown = t.engine.source_text(earlier.id, earlier.sources[0].id);
    assert_eq!(
        shown.unwrap_or_else(|e| panic!("{e}")),
        "N� � S�gou, le Hajj de 1957\r\n",
        "the review shows what the model read"
    );
    // Started again, as when another of its files is retried: nothing is sent, nor paid, twice.
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), 1);

    // A new job of the same document, added to its project then, reads it rather than being given
    // the earlier answer.
    let source = SourceFile {
        read_as: None,
        ..source
    };
    let now = correction(&t, source);
    assert_eq!(now.sources[0].read_as, Some(TextReading::Windows1252));
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    assert_eq!(t.reader.inputs()[1..], ["Né à Ségou, le Hajj de 1957"]);
}

#[tokio::test]
async fn a_word_file_is_sent_with_its_notes_and_a_job_made_before_goes_on_without() {
    let t = two();
    let bytes = kalamu_media::sample_docx("Le Hajj de 1957", "Triaud, p. 23.");
    let source = t.file("article.docx", &bytes);
    assert_eq!(source.read_as, Some(TextReading::WordInFull));

    let now = correction(&t, source.clone());
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    let provenance = t.read("article.corrected.provenance.json");
    let provenance: serde_json::Value = serde_json::from_str(&provenance).unwrap_or_default();
    assert_eq!(
        provenance["preprocessing"],
        serde_json::json!(["word_in_full"])
    );

    let earlier = made_before(&t, &source);
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    assert_eq!(
        t.reader.inputs(),
        [
            "Le Hajj de 1957[^1]\n\n[^1]: Triaud, p. 23.",
            "Le Hajj de 1957"
        ]
    );
}
