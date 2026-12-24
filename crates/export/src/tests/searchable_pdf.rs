//! The searchable PDF made of the PDF that was read, whatever became of the file since (#581).

use super::*;
use kalamu_core::TextRegion;
use lopdf::{Document, Object};

/// A document of one page, "Dakar" at its top, read from the PDF at `path`.
fn read(path: &std::path::Path) -> ExportDocument {
    let mut doc = letter();
    doc.task = Task::TextExtraction;
    doc.source = read_from(source("lettre.pdf", InputKind::Pdf), path);
    doc.parts.truncate(1);
    doc.parts[0].piece = kalamu_core::PieceRef::page(1);
    doc.parts[0].regions = vec![TextRegion::block(0.1, 0.1, 0.6, 0.04, "Dakar")];
    doc
}

fn searchable(doc: &ExportDocument) -> Result<Vec<u8>, kalamu_core::ExportError> {
    exporter(ExportFormat::SearchablePdf)
        .unwrap_or_else(|| panic!("no exporter"))
        .export(doc)
}

/// What page 1 draws, its streams one after the other.
fn drawn(bytes: &[u8]) -> String {
    let pdf = Document::load_mem(bytes).unwrap_or_else(|e| panic!("{e}"));
    let page = pdf.get_pages()[&1];
    String::from_utf8_lossy(&pdf.get_page_content(page)).into_owned()
}

/// A page may keep the list of its streams behind a reference. A list cannot hold another, and
/// the page came out white.
#[test]
fn a_page_whose_contents_are_behind_a_reference_to_a_list_keeps_its_scan() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("lettre.pdf");
    a4_pdf(&path);
    let mut pdf = Document::load(&path).unwrap_or_else(|e| panic!("{e}"));
    let page = pdf.get_pages()[&1];
    let stream = pdf
        .get_dictionary(page)
        .and_then(|p| p.get(b"Contents"))
        .cloned()
        .unwrap_or(Object::Null);
    let list = pdf.add_object(vec![stream]);
    if let Ok(page) = pdf.get_object_mut(page).and_then(Object::as_dict_mut) {
        page.set("Contents", list);
    }
    pdf.save(&path).unwrap_or_else(|e| panic!("{e}"));

    let bytes = searchable(&read(&path)).unwrap_or_else(|e| panic!("{e}"));
    let drawn = drawn(&bytes);
    assert!(drawn.contains("10 10 l"), "the scan: {drawn}");
    assert!(drawn.contains("KalamuText"), "its text: {drawn}");
}

/// A note saved in the PDF after it was read leaves its pages as they were; another PDF in its
/// place does not, and its pages are not given a text that was read elsewhere.
#[test]
fn the_text_is_laid_on_the_pdf_it_was_read_from() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("lettre.pdf");
    a4_pdf(&path);
    let doc = read(&path);
    let before = searchable(&doc).unwrap_or_else(|e| panic!("{e}"));

    let mut annotated = std::fs::read(&path).unwrap_or_default();
    annotated.extend_from_slice(b"\n9 0 obj\n<< /Type /Annot >>\nendobj\n");
    std::fs::write(&path, &annotated).unwrap_or_else(|e| panic!("{e}"));
    let after = searchable(&doc).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(drawn(&before), drawn(&after));

    pdf_of_pages(&path, &[(300, 400), (595, 842)]);
    let refused = searchable(&doc).map_or_else(|e| e.to_string(), |_| String::new());
    assert!(refused.contains("has changed since"), "{refused}");
}

/// Each page of a TIFF is measured as it is, not as the first (ALTO's boxes are in its pixels).
#[test]
fn alto_measures_each_page_of_a_tiff() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("registre.tif");
    let mut bytes = std::io::Cursor::new(Vec::new());
    {
        use tiff::encoder::{TiffEncoder, colortype::Gray8};
        let mut file = TiffEncoder::new(&mut bytes).unwrap_or_else(|e| panic!("{e}"));
        for (w, h) in [(120u32, 170u32), (90, 120)] {
            file.write_image::<Gray8>(w, h, &vec![255; (w * h) as usize])
                .unwrap_or_else(|e| panic!("{e}"));
        }
    }
    std::fs::write(&path, bytes.into_inner()).unwrap_or_else(|e| panic!("{e}"));

    let mut doc = read(&path);
    doc.source.file_name = "registre.tif".into();
    doc.source.kind = InputKind::Image;
    doc.source.page_count = Some(2);
    let mut second = doc.parts[0].clone();
    second.piece = kalamu_core::PieceRef::page(2);
    doc.parts.push(second);
    let xml = String::from_utf8(run(ExportFormat::Alto, &doc)).unwrap_or_default();
    let sizes: Vec<&str> = xml.lines().filter(|l| l.contains("<Page ")).collect();
    assert_eq!(sizes.len(), 2, "{xml}");
    assert!(
        sizes[0].contains("HEIGHT=\"170\"") && sizes[0].contains("WIDTH=\"120\""),
        "{sizes:?}"
    );
    assert!(
        sizes[1].contains("HEIGHT=\"120\"") && sizes[1].contains("WIDTH=\"90\""),
        "{sizes:?}"
    );
}
