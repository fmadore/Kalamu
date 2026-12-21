//! A page's own label typed by the researcher (#52): written where a person reads a page's name
//! (the markers of the text, Markdown and Word files), beside the number in the tables and the
//! JSON, and beside the identifiers in ALTO and PAGE XML, which stay what programs read.

use kalamu_core::{PageFile, TextRegion};

use super::*;

/// A page file of the letter, with a label or none.
fn labelled(name: &str, sha: &str, label: Option<&str>) -> PageFile {
    PageFile {
        id: kalamu_core::ordered::page_id(&format!(r"C:\archive\Box 3\{name}"), sha),
        path: format!(r"C:\archive\Box 3\{name}"),
        file_name: name.into(),
        sha256: sha.repeat(32),
        size_bytes: 2048,
        modified_ms: None,
        frames: 1,
        label: label.map(str::to_string),
        origin: None,
    }
}

/// The photographed letter with the labels given to its three pages.
fn letter_labelled(labels: [Option<&str>; 3]) -> ExportDocument {
    let mut doc = photographed_letter();
    let pages = ["IMG_0002.jpg", "IMG_0010.jpg", "IMG_0011.jpg"]
        .into_iter()
        .zip(["a1", "b2", "c3"])
        .zip(labels)
        .map(|((name, sha), label)| labelled(name, sha, label))
        .collect();
    doc.source = SourceFile::image_document("Lettre au Gouverneur", pages);
    doc.provenance.source.pages = kalamu_core::provenance::ProvenancePage::of(&doc.source.pages);
    doc
}

/// Labelled pages are named by their labels where a person reads them; a page without one keeps
/// its number. The CSV and the JSON keep the number and add the label beside it.
#[test]
fn labelled_pages_match_golden_files() {
    let doc = letter_labelled([Some("f. 12v"), Some("f. 13r"), None]);
    check("photographed-labelled.txt", &run(ExportFormat::Txt, &doc));
    check(
        "photographed-labelled.md",
        &run(ExportFormat::Markdown, &doc),
    );
    check("photographed-labelled.csv", &run(ExportFormat::Csv, &doc));
    check("photographed-labelled.json", &run(ExportFormat::Json, &doc));
    let text = String::from_utf8(run(ExportFormat::Txt, &doc)).unwrap_or_default();
    assert!(text.starts_with("--- f. 12v ---"), "{text}");
    assert!(text.contains("--- f. 13r ---"), "{text}");
    assert!(text.contains("--- Page 3 ---"), "{text}");
}

/// Without labels, nothing changes: the same files as before labels could be typed, the same
/// text as a PDF's.
#[test]
fn pages_without_labels_are_written_as_before() {
    let doc = letter_labelled([None, None, None]);
    assert_eq!(
        run(ExportFormat::Txt, &doc),
        run(ExportFormat::Txt, &letter())
    );
    assert_eq!(
        run(ExportFormat::Csv, &doc),
        run(ExportFormat::Csv, &letter())
    );
    let json = String::from_utf8(run(ExportFormat::Json, &doc)).unwrap_or_default();
    assert!(!json.contains("page_label"), "{json}");
}

/// A label holds what the researcher typed: characters a file format gives a meaning to are
/// escaped, never dropped. In the Word file's XML, in the CSV's quoted cells (a label a
/// spreadsheet would compute shown as text), in the JSON's strings.
#[test]
fn a_label_with_awkward_characters_is_escaped_not_stripped() {
    let awkward = "<f. 1r> & \"2\", x";
    let doc = letter_labelled([Some(awkward), Some("=SUM(A1)"), Some("-3")]);

    let csv = String::from_utf8(run(ExportFormat::Csv, &doc)).unwrap_or_default();
    assert!(
        csv.contains("\n1,\"<f. 1r> & \"\"2\"\", x\","),
        "a quoted, escaped cell: {csv}"
    );
    // A label a spreadsheet would compute is shown as text; a negative number stays a number,
    // as in every guarded cell.
    assert!(csv.contains("\n2,'=SUM(A1),"), "{csv}");
    assert!(csv.contains("\n3,-3,"), "{csv}");

    let json = String::from_utf8(run(ExportFormat::Json, &doc)).unwrap_or_default();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    assert_eq!(value["parts"][0]["page_label"], awkward);

    let md = String::from_utf8(run(ExportFormat::Markdown, &doc)).unwrap_or_default();
    assert!(md.contains(&format!("## {awkward}")), "{md}");

    let docx = run(ExportFormat::Docx, &doc);
    let body = docx_document_xml(&docx);
    assert!(
        body.contains("&lt;f. 1r&gt; &amp; &quot;2&quot;, x")
            || body.contains("&lt;f. 1r&gt; &amp; \"2\", x"),
        "{body}"
    );
}

/// The Word file's main part.
pub(super) fn docx_document_xml(bytes: &[u8]) -> String {
    use std::io::Read as _;
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .unwrap_or_else(|e| panic!("not a zip: {e}"));
    let mut out = String::new();
    zip.by_name("word/document.xml")
        .unwrap_or_else(|e| panic!("{e}"))
        .read_to_string(&mut out)
        .unwrap_or_else(|e| panic!("{e}"));
    out
}

/// Two photographs on disk, the first labelled, read as one document with a block on each page.
fn on_disk(dir: &tempfile::TempDir, label: &str) -> ExportDocument {
    let mut pages = Vec::new();
    for (name, label) in [("p1.png", Some(label)), ("p2.png", None)] {
        let path = dir.path().join(name);
        image::DynamicImage::ImageRgb8(image::RgbImage::new(1000, 1500))
            .save(&path)
            .unwrap_or_else(|e| panic!("{e}"));
        pages.push(PageFile {
            id: name.into(),
            path: path.display().to_string(),
            file_name: name.into(),
            sha256: "00".repeat(32),
            size_bytes: 1,
            modified_ms: None,
            frames: 1,
            label: label.map(str::to_string),
            origin: None,
        });
    }
    let source = SourceFile::image_document("Pages", pages);
    let part = |n: u32| ExportPart {
        decisions: Vec::new(),
        piece: kalamu_core::PieceRef::page(n),
        text: "Mot".into(),
        segments: vec![],
        corrected: false,
        reviewed: false,
        rows_corrected: Vec::new(),
        fields: vec![],
        regions: vec![TextRegion::block(0.5, 0.1, 0.2, 0.02, "Mot")],
        failed: None,
        drawn_dpi: None,
        read_at: Some(Timestamp(1_793_096_727_000)),
        corrected_at: None,
        researcher: Default::default(),
    };
    document(Task::TextExtraction, source, vec![part(1), part(2)])
}

/// ALTO names a labelled page in `PRINTED_IMG_NR`, its place for the number printed on a page;
/// its `ID` and `PHYSICAL_IMG_NR` stay its place in the document, escaped label or none.
#[test]
fn alto_writes_the_label_as_the_printed_number_beside_the_page_s_id() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = on_disk(&dir, "f. <1r> & \"2\"");
    let xml = String::from_utf8(run(ExportFormat::Alto, &doc)).unwrap_or_default();
    assert!(
        xml.contains(
            "<Page ID=\"page_1\" PHYSICAL_IMG_NR=\"1\" \
             PRINTED_IMG_NR=\"f. &lt;1r&gt; &amp; &quot;2&quot;\" WIDTH=\"1000\""
        ),
        "{xml}"
    );
    assert!(
        xml.contains("<Page ID=\"page_2\" PHYSICAL_IMG_NR=\"2\" WIDTH=\"1000\""),
        "{xml}"
    );
}

/// PAGE XML has no attribute for a page's own name: the label is an item of the page's
/// metadata, and the file's name, the image's and every id stay as they were.
#[test]
fn page_xml_writes_the_label_as_an_item_of_the_page_s_metadata() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = on_disk(&dir, "f. 12v");
    let files = exporter(ExportFormat::PageXml)
        .unwrap_or_else(|| panic!("no PAGE XML exporter"))
        .export_files(&doc)
        .unwrap_or_else(|e| panic!("{e}"));
    check("pages-labelled.p0001.page.xml", &files[0].bytes);
    let first = String::from_utf8_lossy(&files[0].bytes).into_owned();
    let second = String::from_utf8_lossy(&files[1].bytes).into_owned();
    super::page_xml::valid(&first);
    super::page_xml::valid(&second);
    assert!(
        first.contains("<MetadataItem type=\"other\" name=\"page label\" value=\"f. 12v\"/>"),
        "{first}"
    );
    assert!(!second.contains("page label"), "{second}");
    assert_eq!(files[0].suffix, "p0001.page.xml");
}

/// The words a model wrote between emphasis marks are italic or bold in the Word file, their
/// marks left out; a mark that is part of the page stays, and so does every line break.
#[test]
fn word_sets_the_emphasis_a_model_wrote() {
    let runs = |text: &str| {
        let mut doc = letter();
        doc.parts.truncate(1);
        doc.parts[0].text = text.into();
        let body = docx_document_xml(&run(ExportFormat::Docx, &doc));
        (
            body.matches("<w:i ").count() + body.matches("<w:i/>").count(),
            body.matches("<w:b ").count() + body.matches("<w:b/>").count(),
            body,
        )
    };
    let (plain_italic, plain_bold, _) = runs("Dakar, le 3 mai 1957\nLa réunion s’est tenue.");
    let (italic, bold, body) =
        runs("*Dakar, le 3 mai 1957*\nLa **réunion** s’est tenue.\n\nVoir la note* et 2 * 3.");
    assert_eq!((italic, bold), (plain_italic + 1, plain_bold + 1), "{body}");
    assert!(body.contains(">Dakar, le 3 mai 1957<"), "{body}");
    assert!(body.contains(">réunion<"), "{body}");
    assert!(!body.contains("*Dakar") && !body.contains("**"), "{body}");
    assert!(body.contains("Voir la note* et 2 * 3."), "{body}");
    assert_eq!(body.matches("<w:br").count(), 1, "{body}");
    // An empty line between two others keeps its break.
    let (_, _, body) = runs("a\n \nb");
    assert_eq!(body.matches("<w:br").count(), 2, "{body}");
}
