//! TEI P5 (#37): golden files, each checked against the TEI Consortium's `tei_all` schema when
//! it was written; the marks and the emphasis read as elements; lines placed on the page only
//! where the text still reads as the engine placed it.

use kalamu_core::provenance::{ProvenanceDescribed, ProvenanceDocument};
use kalamu_core::{DescribedBy, DescriptionField, PieceRef, TextLine, TextRegion};

use super::*;

fn tei(doc: &ExportDocument) -> String {
    String::from_utf8(run(ExportFormat::Tei, doc)).unwrap_or_else(|e| panic!("{e}"))
}

fn described(doc: &mut ExportDocument) {
    use DescriptionField as F;
    doc.provenance.documents = vec![ProvenanceDocument {
        project_id: kalamu_core::ProjectId(uuid_nil()),
        project_name: Some("Archives".into()),
        document_id: kalamu_core::DocumentId(uuid_nil()),
        title: Some("Letter to the Governor & his cabinet".into()),
        kept_here: None,
        citation_key: Some("diallo1957".into()),
        description: [
            (F::Repository, "Archives nationales du Mali"),
            (F::Fonds, "Fonds récents"),
            (F::Shelfmark, "1E 25"),
            (F::Creator, "Diallo, Amadou"),
            (F::Date, "3 mai 1957"),
            (F::Url, "https://example.org/1e25?a=1&b=2"),
            (F::Rights, "Free to consult"),
            (F::Interlocutor, "A name given in confidence"),
        ]
        .into_iter()
        .map(|(field, value)| {
            (
                field,
                ProvenanceDescribed {
                    value: value.into(),
                    from: DescribedBy::Document,
                },
            )
        })
        .collect(),
    }];
}

/// Pages, paragraphs and lines, the source as described, a page that could not be read.
#[test]
fn a_letter_matches_its_golden_file() {
    let mut doc = letter();
    described(&mut doc);
    doc.provenance.detected_languages = vec![kalamu_core::LanguageCode::new("fr")];
    check("letter.tei.xml", &run(ExportFormat::Tei, &doc));
    let xml = tei(&doc);
    assert!(xml.contains("<gap reason=\"illegible\"/>"), "{xml}");
    assert!(xml.contains("#page=3"), "{xml}");
    assert!(
        !xml.contains("in confidence"),
        "who speaks stays out: {xml}"
    );
}

/// A transcript's turns on a timeline, each with its speaker.
#[test]
fn an_interview_matches_its_golden_file() {
    check("interview.tei.xml", &run(ExportFormat::Tei, &interview()));
    let xml = tei(&interview());
    assert_eq!(xml.matches("<u who=\"#speaker_1\"").count(), 2, "{xml}");
    assert!(xml.contains("interval=\"1202.000\""), "{xml}");
}

/// Two lines the engine placed word by word, on an image of its own size.
pub(super) fn placed(dir: &tempfile::TempDir) -> ExportDocument {
    let path = dir.path().join("scan é.png");
    image::GrayImage::new(1000, 2000)
        .save(&path)
        .unwrap_or_else(|e| panic!("{e}"));
    let line = |y: f32, words: [&str; 2]| TextLine {
        x: 0.1,
        y,
        width: 0.5,
        height: 0.02,
        words: vec![
            word(0.1, y, 0.2, words[0], None),
            word(0.4, y, 0.2, words[1], None),
        ],
    };
    let mut doc = letter();
    doc.source = source("scan é.png", InputKind::Image);
    doc.source.path = path.display().to_string();
    doc.parts.truncate(1);
    doc.parts[0].text = "Bamako, 1957\n\nMonsieur Diallo".into();
    doc.parts[0].regions = vec![TextRegion {
        lines: vec![
            line(0.1, ["Bamako,", "1957"]),
            line(0.2, ["Monsieur", "Diallo"]),
        ],
        ..TextRegion::block(0.1, 0.1, 0.5, 0.12, "Bamako, 1957\nMonsieur Diallo")
    }];
    doc.provenance.reviewed = vec![];
    doc.provenance.corrected = vec![];
    doc
}

#[test]
fn a_line_has_a_place_only_where_the_text_reads_as_it_was_placed() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let mut doc = placed(&dir);
    check("placed.tei.xml", &run(ExportFormat::Tei, &doc));
    let xml = tei(&doc);
    assert_eq!(xml.matches("<zone ").count(), 2, "{xml}");
    assert!(
        xml.contains("<p><lb facs=\"#page_1_b1_l2\"/>Monsieur Diallo</p>"),
        "{xml}"
    );
    assert!(xml.contains("Not reviewed by a person."), "{xml}");
    // A line joined to the one before no longer says where each was: no place is given.
    doc.parts[0].text = "Bamako, 1957 Monsieur Diallo".into();
    let xml = tei(&doc);
    assert!(!xml.contains("<zone") && !xml.contains("_b1_l"), "{xml}");
    assert!(xml.contains("<p>Bamako, 1957 Monsieur Diallo</p>"), "{xml}");
    // The scan moved since: the text is still written.
    doc.source.path = dir.path().join("moved.png").display().to_string();
    assert!(tei(&doc).contains("Monsieur Diallo</p>"));
}

#[test]
fn marks_and_emphasis_are_elements_and_other_brackets_are_the_text_s() {
    let mut doc = letter();
    doc.source = source("notes.txt", InputKind::Text);
    doc.parts.truncate(1);
    doc.parts[0].piece = PieceRef::Whole;
    doc.parts[0].text = "**Art. 3.** — A & B < C [Kpémé?] [sic] [?] [inaudible 00:12:04]\n\
                         _Journal_ [1] [Illegible] [open"
        .into();
    let xml = tei(&doc);
    assert!(
        xml.contains(
            "<p><hi rend=\"bold\">Art. 3.</hi> — A &amp; B &lt; C <unclear>Kpémé</unclear> [sic] \
             [?] <gap reason=\"inaudible\"><desc>00:12:04</desc></gap>\n<lb/>\
             <hi rend=\"italic\">Journal</hi> [1] <gap reason=\"illegible\"/> [open</p>"
        ),
        "{xml}"
    );
    assert!(
        !xml.contains("<facsimile>") && !xml.contains("<pb"),
        "{xml}"
    );
    // A text with nothing in it is still a TEI document.
    doc.parts[0].text = String::new();
    assert!(tei(&doc).contains("<p/>"));
}
