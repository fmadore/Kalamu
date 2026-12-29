//! Small PDFs, for tests here and in other crates.

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, Stream, dictionary};

/// One with the given page sizes, a line of text on each or nothing.
pub fn sample_pdf(pages: &[(f32, f32)], text: bool) -> Vec<u8> {
    let line = |number: usize| {
        let line =
            format!("Page {number} of the Bulletin de l'Afrique occidentale francaise, Dakar.");
        vec![line]
    };
    let pages: Vec<_> = (1..)
        .zip(pages)
        .map(|(number, size)| (*size, if text { line(number) } else { Vec::new() }))
        .collect();
    in_helvetica(&pages)
}

/// One of A4 pages that place the words of their line and write no space between them, as the
/// text of a digitised newspaper may.
pub fn sample_pdf_of_words(pages: &[&str]) -> Vec<u8> {
    let words = |line: &&str| {
        let words = line.split_whitespace().map(str::to_string);
        ((595.0, 842.0), words.collect())
    };
    in_helvetica(&pages.iter().map(words).collect::<Vec<_>>())
}

/// Pages of these sizes, each with its texts on one line, 60 points from one to the next.
fn in_helvetica(pages: &[((f32, f32), Vec<String>)]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    // On the tree node, inherited by every page.
    let resources = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font } });
    let pages: Vec<Dictionary> = pages
        .iter()
        .map(|((w, h), texts)| {
            let mut operations = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("Td", vec![12.into(), 720.into()]),
            ];
            for text in texts {
                operations.push(Operation::new("Td", vec![60.into(), 0.into()]));
                let text = Object::string_literal(text.clone());
                operations.push(Operation::new("Tj", vec![text]));
            }
            operations.push(Operation::new("ET", vec![]));
            page(&mut doc, (f64::from(*w), f64::from(*h)), operations)
        })
        .collect();
    whole(doc, pages, dictionary! { "Resources" => resources })
}

/// One of scanned pages: each a picture filling its page, a tenth of an inch to 15 pixels, with
/// the `/Rotate` given.
pub fn scanned_pdf(pages: &[(image::GrayImage, i64)]) -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let pages: Vec<Dictionary> = pages
        .iter()
        .map(|(picture, rotate)| {
            let (w, h) = picture.dimensions();
            let mut jpeg = Vec::new();
            let _ = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85)
                .encode_image(picture);
            let picture = doc.add_object(Stream::new(
                dictionary! {
                    "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(w),
                    "Height" => i64::from(h), "ColorSpace" => "DeviceGray",
                    "BitsPerComponent" => 8, "Filter" => "DCTDecode",
                },
                jpeg,
            ));
            let (w, h) = (f64::from(w) * 0.48, f64::from(h) * 0.48);
            let drawn = vec![
                Operation::new("cm", [w, 0.0, 0.0, h, 0.0, 0.0].map(Object::Real).to_vec()),
                Operation::new("Do", vec!["Scan".into()]),
            ];
            let mut page = page(&mut doc, (w, h), drawn);
            page.set("Rotate", *rotate);
            page.set(
                "Resources",
                dictionary! { "XObject" => dictionary! { "Scan" => picture } },
            );
            page
        })
        .collect();
    whole(doc, pages, Dictionary::new())
}

/// A page of this size that does `operations`.
fn page(doc: &mut Document, (w, h): (f64, f64), operations: Vec<Operation>) -> Dictionary {
    let content = Content { operations }.encode().unwrap_or_default();
    let content = doc.add_object(Stream::new(dictionary! {}, content));
    dictionary! {
        "Type" => "Page",
        "MediaBox" => vec![0.into(), 0.into(), Object::Real(w), Object::Real(h)],
        "Contents" => content,
    }
}

/// The file of these pages, which inherit `inherited`.
fn whole(mut doc: Document, pages: Vec<Dictionary>, inherited: Dictionary) -> Vec<u8> {
    let tree = doc.new_object_id();
    let count = pages.len() as i64;
    let mut kids = Vec::new();
    for mut page in pages {
        page.set("Parent", Object::Reference(tree));
        kids.push(Object::Reference(doc.add_object(page)));
    }
    let mut node = inherited;
    node.set("Type", "Pages");
    node.set("Kids", kids);
    node.set("Count", count);
    doc.objects.insert(tree, Object::Dictionary(node));
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => tree });
    doc.trailer.set("Root", catalog);
    let mut out = Vec::new();
    let _ = doc.save_to(&mut out);
    out
}
