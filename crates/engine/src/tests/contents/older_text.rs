//! Files an earlier Kalamu read with something missing (a text not saved as UTF-8 without its
//! accents, a Word file without its notes, a PDF without the spaces between its words): read
//! whole, which the provenance says, and never answered from what was read then; a job made then
//! goes on reading them as it did, since its quotations are places in that text.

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

/// A correction as an earlier Kalamu made it.
fn made_before(t: &Two, source: &SourceFile) -> Job {
    as_before(t, correction(t, source.clone()))
}

/// A job as an earlier Kalamu made it and kept its sources: nothing on how they are read.
fn as_before(t: &Two, mut job: Job) -> Job {
    for source in &mut job.sources {
        source.read_as = None;
    }
    t.engine
        .insert_job(
            "Before".into(),
            job.task,
            job.sources,
            job.setups,
            job.settings,
            job.output,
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

/// A passage is known by its number: cut at the paragraphs now, a long text written on Windows
/// must not be given the answers to the passages an earlier Kalamu cut it into.
#[tokio::test]
async fn a_long_text_from_windows_is_cut_at_its_paragraphs_and_never_given_the_earlier_answers() {
    let t = two();
    let paragraphs: Vec<String> = (1..=6)
        .map(|n| vec![format!("Paragraphe {n}. {}", "mot ".repeat(49)); 20].join("\r\n"))
        .collect();
    let source = t.file("entretien.txt", paragraphs.join("\r\n\r\n").as_bytes());
    let earlier = made_before(&t, &source);
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    let before = t.reader.inputs();

    let now = correction(&t, source);
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    let mut sent = t.reader.inputs()[before.len()..].to_vec();
    sent.sort();
    assert_eq!(
        sent.len(),
        3,
        "every passage is read, none taken from the earlier job"
    );
    for (i, passage) in sent.iter().enumerate() {
        let whole = |n: usize| paragraphs[n].trim_end().replace("\r\n", "\n");
        assert_eq!(
            passage,
            &format!("{}\n\n{}", whole(2 * i), whole(2 * i + 1))
        );
    }

    // Each job started again goes on with its own, and nothing is sent twice.
    let calls = t.reader.calls();
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), calls);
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

#[tokio::test]
async fn a_libreoffice_file_is_sent_with_its_notes_and_the_provenance_says_how_it_was_read() {
    let t = two();
    let bytes = kalamu_media::sample_odt("Le Hajj de 1957", "Triaud, p. 23.");
    let source = t.file("article.odt", &bytes);
    assert_eq!(source.read_as, Some(TextReading::OpenDocument));

    let job = correction(&t, source);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        t.reader.inputs(),
        ["Le Hajj de 1957[^1]\n\n[^1]: Triaud, p. 23."]
    );
    let provenance = t.read("article.corrected.provenance.json");
    let provenance: serde_json::Value = serde_json::from_str(&provenance).unwrap_or_default();
    assert_eq!(
        provenance["preprocessing"],
        serde_json::json!(["open_document"])
    );
}

#[tokio::test]
async fn rtf_html_and_epub_files_are_sent_and_record_how_they_were_read() {
    let t = two();

    let rtf = t.file(
        "note.rtf",
        &kalamu_media::sample_rtf("Le Hajj de 1957", "Triaud, p. 23."),
    );
    assert_eq!(rtf.read_as, Some(TextReading::Rtf));
    let job = correction(&t, rtf);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    assert_eq!(
        t.reader.inputs(),
        ["Le Hajj de 1957[^1]\n\n[^1]: Triaud, p. 23."]
    );
    let provenance: serde_json::Value =
        serde_json::from_str(&t.read("note.corrected.provenance.json")).unwrap_or_default();
    assert_eq!(provenance["preprocessing"], serde_json::json!(["rtf"]));

    let html = t.file(
        "chronique.html",
        &kalamu_media::sample_html("Chronique", &["Le convoi quitta Kankan en mars 1957."]),
    );
    assert_eq!(html.read_as, Some(TextReading::Html));
    let job = correction(&t, html);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    let provenance: serde_json::Value =
        serde_json::from_str(&t.read("chronique.corrected.provenance.json")).unwrap_or_default();
    assert_eq!(provenance["preprocessing"], serde_json::json!(["html"]));

    let epub = t.file(
        "ouvrage.epub",
        &kalamu_media::sample_epub(&[
            ("Introduction", "<p>Premier chapitre sur Kankan.</p>"),
            ("Le pèlerinage", "<p>Deuxième chapitre sur Khartoum.</p>"),
        ]),
    );
    assert_eq!(epub.read_as, Some(TextReading::Epub));
    let job = correction(&t, epub);
    assert_eq!(t.run(job.id).await, JobStatus::Completed);
    let corrected = t.read("ouvrage.corrected.txt");
    assert!(
        corrected.contains("--- Chapter 1: Introduction ---")
            && corrected.contains("--- Chapter 2: Le pèlerinage ---"),
        "{corrected}"
    );
    let provenance: serde_json::Value =
        serde_json::from_str(&t.read("ouvrage.corrected.provenance.json")).unwrap_or_default();
    assert_eq!(provenance["preprocessing"], serde_json::json!(["epub"]));
}

#[tokio::test]
async fn a_pdf_s_text_is_sent_with_its_words_apart_and_a_job_made_before_goes_on_without() {
    let t = two();
    let bytes = kalamu_media::sample_pdf_of_words(&["Le Hajj de 1957"]);
    let source = t.file("bulletin.pdf", &bytes);
    assert_eq!(source.read_as, Some(TextReading::PdfByPlace));

    let now = correction(&t, source.clone());
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    let provenance = t.read("bulletin.corrected.provenance.json");
    let provenance: serde_json::Value = serde_json::from_str(&provenance).unwrap_or_default();
    assert_eq!(
        provenance["preprocessing"],
        serde_json::json!(["pdf_text_by_place"])
    );

    let earlier = made_before(&t, &source);
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    let sent = ["Le Hajj de 1957", "LeHajjde1957"];
    assert_eq!(t.reader.inputs(), sent);
    // Each started again goes on with its own, and nothing is sent twice.
    for job in [earlier.id, now.id] {
        assert_eq!(t.run(job).await, JobStatus::Completed);
    }
    assert_eq!(t.reader.inputs(), sent);

    // Written again once the provider is gone, as a researcher's server may be, the records say
    // the same of each.
    t.engine.set_providers(Vec::new());
    for (job, steps) in [
        (&now, serde_json::json!(["pdf_text_by_place"])),
        (&earlier, serde_json::Value::Null),
    ] {
        let document = t
            .engine
            .export_document(job, job.setups[0].id, job.sources[0].id)
            .unwrap_or_else(|e| panic!("{e}"));
        let provenance = serde_json::to_value(&document.provenance).unwrap_or_default();
        assert_eq!(provenance["preprocessing"], steps);
    }
}

/// A correction paused or cut short, then taken up by a Kalamu that reads the PDF better: the
/// pages done stay done, the others are read as those were, and each is still shown beside the
/// text it was made from.
#[tokio::test]
async fn a_correction_of_a_pdf_begun_before_ends_in_the_text_it_began_with() {
    let t = two();
    let pages = [
        "Le Hajj de 1957",
        "La fatwa de Dakar",
        "Les imams de Kayes",
        "Une medersa",
    ];
    let glued = pages.map(|page| page.replace(' ', ""));
    let source = t.file("bulletin.pdf", &kalamu_media::sample_pdf_of_words(&pages));
    let earlier = made_before(&t, &source);
    *t.reader.interrupt.lock().unwrap_or_else(|p| p.into_inner()) = Some("Lesimams");
    assert_eq!(t.run(earlier.id).await, JobStatus::Paused);
    let done = t.engine.store.pieces(earlier.id).unwrap_or_default();
    assert!((1..4).contains(&count(&done, PieceStatus::Done)));

    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    // Each page once, but for the one that was stopped.
    let mut sent = t.reader.inputs();
    sent.sort();
    let mut once = [&glued[..], &glued[2..3]].concat();
    once.sort();
    assert_eq!(sent, once);

    let shown = |job: &Job| -> Vec<(Option<String>, Option<String>)> {
        t.engine
            .source_pieces(job.id, job.sources[0].id)
            .unwrap_or_else(|e| panic!("{e}"))
            .into_iter()
            .map(|page| (page.source_text, page.ai_text))
            .collect()
    };
    let beside = |read: &[String]| -> Vec<(Option<String>, Option<String>)> {
        read.iter()
            .map(|text| (Some(text.clone()), Some(format!("Corrigé: {text}"))))
            .collect()
    };
    assert_eq!(shown(&earlier), beside(&glued));

    // A new correction of the same file reads all of it anew, and the earlier one stays as it was.
    let now = correction(&t, source);
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), sent.len() + pages.len());
    assert_eq!(shown(&now), beside(&pages.map(String::from)));
    assert_eq!(shown(&earlier), beside(&glued));
}

/// How the text of a PDF is read says nothing of its pages: what a model answered from them is
/// not paid again.
#[tokio::test]
async fn an_answer_from_a_pdf_s_pages_is_kept_whatever_its_text() {
    let t = two();
    let bytes = kalamu_media::sample_pdf_of_words(&["Le Hajj de 1957", "Fatwa"]);
    let source = t.file("bulletin.pdf", &bytes);
    let contents = || {
        let source = source.clone();
        t.job(Task::Contents, vec![source], "contents.periodical", None)
    };
    let earlier = as_before(&t, contents());
    assert_eq!(t.run(earlier.id).await, JobStatus::Completed);
    let calls = t.reader.calls();

    let now = contents();
    assert_eq!(now.sources[0].read_as, Some(TextReading::PdfByPlace));
    assert_eq!(t.run(now.id).await, JobStatus::Completed);
    assert_eq!(t.reader.calls(), calls, "nothing is read twice");
    let provenance = t.read("bulletin.big (2).contents.provenance.json");
    let provenance: serde_json::Value = serde_json::from_str(&provenance).unwrap_or_default();
    assert_eq!(provenance["model"], "big");
    assert!(provenance["preprocessing"].is_null());
}
