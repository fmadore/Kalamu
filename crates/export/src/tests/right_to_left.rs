//! Arabic, alone and beside a number and a Latin name, in the files that set its words on a page
//! (#581): the PDF's text layer, ALTO's words and the Word file.

use super::*;
use crate::tests::labels::docx_document_xml;
use kalamu_core::TextRegion;

/// "In 12 May UNESCO arrived in Bamako", a line of a report.
const LINE: &str = "في 12 مايو وصلت UNESCO إلى باماكو";

/// `text` as the two-byte codes of a PDF's text layer.
fn codes(text: &str) -> String {
    text.chars().map(|c| format!("{:04X}", c as u32)).collect()
}

fn reversed(text: &str) -> String {
    text.chars().rev().collect()
}

#[test]
fn a_searchable_pdf_holds_an_arabic_line_as_it_is_seen() {
    let region = TextRegion::block(0.1, 0.1, 0.8, 0.02, LINE);
    let layer = crate::searchable_pdf::text_layer(&[region], 595.0, 842.0);
    // Chrome, Edge and the others read the codes from the left and put them back in order: the
    // last word comes first, its letters from the last, the number and the name as written.
    let seen = [
        reversed("باماكو"),
        reversed("إلى"),
        "UNESCO".into(),
        reversed("وصلت"),
        reversed("مايو"),
        "12".into(),
        reversed("في"),
    ]
    .join(" ");
    assert!(layer.contains(&codes(&seen)), "{layer}");
}

#[test]
fn a_line_an_engine_placed_goes_its_own_way() {
    let word = |x: f32, text: &str| super::word(x, 0.1, 0.1, text, None);
    let line = |y: f32, words| kalamu_core::TextLine {
        x: 0.1,
        y,
        width: 0.8,
        height: 0.02,
        words,
    };
    // A bilingual heading, each of its two lines in its own language.
    let region = TextRegion {
        lines: vec![
            line(0.1, vec![word(0.6, "جمهورية"), word(0.4, "مالي")]),
            line(0.13, vec![word(0.1, "Mali"), word(0.3, "(1957)")]),
        ],
        ..TextRegion::block(0.1, 0.1, 0.8, 0.05, "جمهورية مالي\nMali (1957)")
    };
    let layer = crate::searchable_pdf::text_layer(&[region], 595.0, 842.0);
    let arabic = format!("{} {}", reversed("مالي"), reversed("جمهورية"));
    assert!(layer.contains(&codes(&arabic)), "{layer}");
    assert!(layer.contains(&codes("Mali (1957)")), "{layer}");
}

/// ALTO's estimated words run from the right edge of their block, and are listed as they are
/// read.
#[test]
fn alto_places_an_arabic_block_s_words_from_the_right() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("rapport.pdf");
    a4_pdf(&path);
    let mut doc = letter();
    doc.task = Task::TextExtraction;
    doc.source = read_from(source("rapport.pdf", InputKind::Pdf), &path);
    doc.parts.truncate(1);
    doc.parts[0].piece = kalamu_core::PieceRef::page(1);
    doc.parts[0].text = LINE.into();
    doc.parts[0].regions = vec![TextRegion::block(0.1, 0.1, 0.8, 0.02, LINE)];
    let xml = String::from_utf8(run(ExportFormat::Alto, &doc)).unwrap_or_default();
    let places: Vec<(String, u32)> = xml
        .lines()
        .filter_map(|l| {
            let of = |name: &str| Some(l.split_once(&format!(" {name}=\""))?.1.split_once('"')?.0);
            Some((of("CONTENT")?.to_string(), of("HPOS")?.parse().ok()?))
        })
        .collect();
    let words: Vec<&str> = places.iter().map(|(w, _)| w.as_str()).collect();
    assert_eq!(words, LINE.split(' ').collect::<Vec<_>>());
    assert!(places.windows(2).all(|p| p[0].1 > p[1].1), "{places:?}");
}

/// Word is told which paragraphs and which of their runs go right to left; a French page is
/// written without any such mark.
#[test]
fn a_word_file_marks_what_reads_right_to_left() {
    let xml = |text: &str| {
        let mut doc = letter();
        doc.parts.truncate(1);
        doc.parts[0].text = text.into();
        docx_document_xml(&run(ExportFormat::Docx, &doc))
    };
    let arabic = xml(&format!("**تقرير**: {LINE}.\n\nLe rapport (تقرير) de 1957"));
    assert_eq!(arabic.matches("<w:bidi />").count(), 1, "{arabic}");
    assert!(
        arabic.contains("<w:rtl /></w:rPr><w:t xml:space=\"preserve\"> إلى باماكو.</w:t>"),
        "{arabic}"
    );
    // The bold word keeps its weight, the name and the number no mark of their own.
    let run_of = |text: &str| {
        let end = arabic.find(&format!(">{text}</w:t>")).unwrap_or(0);
        arabic[..end]
            .rsplit_once("<w:r>")
            .map_or("", |(_, run)| run)
    };
    assert!(run_of("تقرير").contains("<w:b />") && run_of("تقرير").contains("<w:rtl />"));
    assert!(arabic.contains(">UNESCO</w:t>") && !run_of("UNESCO").contains("<w:rtl />"));
    assert!(!arabic.contains("KalamuRightToLeft"));
    let french = xml("Le rapport de 1957.");
    assert!(!french.contains("w:rtl") && !french.contains("w:bidi"));

    // Windows CRLF paragraph breaks split into separate paragraphs with per-paragraph RTL.
    let crlf = xml(&format!("Le rapport de 1957.\r\n\r\n{LINE}."));
    assert_eq!(crlf.matches("<w:bidi />").count(), 1, "{crlf}");
}
