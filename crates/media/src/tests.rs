use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbImage};
use kalamu_core::{
    PageHalf, PageRange, PageSample, PagesRead, PieceRef, SourceId, WarningKind, YOUTUBE_LINK,
};

use super::*;
use crate::sample_pdf;

const A4: (f32, f32) = (595.0, 842.0);
const SPREAD: (f32, f32) = (1190.0, 842.0);

fn png(w: u32, h: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = DynamicImage::ImageRgb8(RgbImage::new(w, h))
        .write_to(&mut Cursor::new(&mut out), ImageFormat::Png);
    out
}

#[test]
fn a_range_of_pages_becomes_one_pdf_in_order() -> Result<(), MediaError> {
    let pdf = PdfSource::from_bytes(&sample_pdf(&[A4, A4, A4, A4], true))?;
    let range = pdf.pages_pdf(2, 4)?;
    let reread = PdfSource::from_bytes(&range)?;
    assert_eq!(reread.page_count(), 3);
    let doc = lopdf::Document::load_mem(&range).map_err(|e| MediaError::Pdf(e.to_string()))?;
    for (n, label) in [(1, "Page 2"), (2, "Page 3"), (3, "Page 4")] {
        assert!(
            doc.extract_text(&[n]).is_ok_and(|t| t.contains(label)),
            "page {n} is {label}"
        );
    }
    assert!(pdf.pages_pdf(3, 5).is_err(), "no page 5");
    assert!(pdf.pages_pdf(3, 2).is_err());
    Ok(())
}

#[test]
fn chosen_pages_keep_their_order_and_halves() -> Result<(), MediaError> {
    let pdf = PdfSource::from_bytes(&sample_pdf(&[A4, SPREAD, A4, A4], true))?;
    let chosen = pdf.chosen_pages_pdf(&[
        (4, None),
        (2, Some(PageHalf::Right)),
        (2, Some(PageHalf::Left)),
    ])?;
    let reread = PdfSource::from_bytes(&chosen)?;
    assert_eq!(reread.page_count(), 3);
    let doc = lopdf::Document::load_mem(&chosen).map_err(|e| MediaError::Pdf(e.to_string()))?;
    assert!(doc.extract_text(&[1]).is_ok_and(|t| t.contains("Page 4")));
    for n in [2, 3] {
        let (w, h) = reread.display_size(n).unwrap_or_default();
        assert!(
            (w - 595.0).abs() < 1.0 && (h - 842.0).abs() < 1.0,
            "page {n} is a half"
        );
    }
    assert!(pdf.chosen_pages_pdf(&[]).is_err());
    assert!(pdf.chosen_pages_pdf(&[(5, None)]).is_err(), "no page 5");
    Ok(())
}

#[test]
fn pdf_pages_become_standalone_single_page_pdfs() -> Result<(), MediaError> {
    let pdf = PdfSource::from_bytes(&sample_pdf(&[A4, A4, A4], true))?;
    assert_eq!(pdf.page_count(), 3);
    let page = pdf.page_pdf(2, None)?;
    let reread = PdfSource::from_bytes(&page)?;
    assert_eq!(reread.page_count(), 1);
    // Resources were inherited from the page tree and must survive the cut.
    assert!(reread.page_text(1, None)?.starts_with("Page 2 of the"));
    Ok(())
}

#[test]
fn spreads_are_detected_and_split_in_two() -> Result<(), MediaError> {
    let bytes = sample_pdf(&[A4, SPREAD], false);
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&bytes)?));
    let warnings = open.warnings(SourceId::new());
    assert!(warnings.iter().any(|w| matches!(
        &w.kind,
        WarningKind::DoublePageSpread { pages } if pages == &vec![2]
    )));

    let pieces = open.pieces(true, PageSample::All, crate::DEFAULT_PIECE_MS);
    assert_eq!(
        pieces,
        vec![
            PieceRef::page(1),
            PieceRef::Page {
                number: 2,
                half: Some(PageHalf::Left)
            },
            PieceRef::Page {
                number: 2,
                half: Some(PageHalf::Right)
            },
        ]
    );
    let right = open.prepare(&pieces[2], &["application/pdf"], "issue")?;
    assert_eq!(right.file_name, "issue-p2-right.pdf");
    let half = PdfSource::from_bytes(&right.bytes)?;
    let (w, h) = half.display_size(1).unwrap_or_default();
    assert!((w - 595.0).abs() < 1.0 && (h - 842.0).abs() < 1.0);
    Ok(())
}

#[test]
fn samples_take_only_the_first_pages() -> Result<(), MediaError> {
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(
        &[A4; 5], false,
    ))?));
    assert_eq!(
        open.pieces(false, PageSample::First(2), crate::DEFAULT_PIECE_MS)
            .len(),
        2
    );
    assert_eq!(
        open.pieces(false, PageSample::First(50), crate::DEFAULT_PIECE_MS)
            .len(),
        5
    );
    Ok(())
}

#[test]
fn a_spread_sample_takes_pages_through_the_document() -> Result<(), MediaError> {
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(
        &[A4; 10], true,
    ))?));
    assert_eq!(
        open.pieces(false, PageSample::Spread(3), crate::DEFAULT_PIECE_MS),
        [PieceRef::page(3), PieceRef::page(6), PieceRef::page(9)]
    );
    // A correction reads the same pages of the text layer.
    assert_eq!(
        open.text_pieces(PageSample::Spread(3))?,
        [PieceRef::page(3), PieceRef::page(6), PieceRef::page(9)]
    );
    Ok(())
}

#[test]
fn pages_chosen_are_those_read_and_a_sample_is_taken_among_them() -> Result<(), MediaError> {
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(
        &[A4; 10], true,
    ))?));
    let chosen = |sample| PagesRead {
        chosen: vec![
            PageRange { first: 2, last: 4 },
            PageRange { first: 8, last: 8 },
        ],
        sample,
    };
    let pages = |numbers: &[u32]| -> Vec<PieceRef> {
        numbers
            .iter()
            .map(|number| PieceRef::page(*number))
            .collect()
    };
    let all = chosen(PageSample::All);
    assert_eq!(
        open.pieces(false, all.clone(), crate::DEFAULT_PIECE_MS),
        pages(&[2, 3, 4, 8])
    );
    assert_eq!(open.text_pieces(all)?, pages(&[2, 3, 4, 8]));
    assert_eq!(
        open.text_pieces(chosen(PageSample::First(2)))?,
        pages(&[2, 3])
    );
    Ok(())
}

/// What a bibliography is looked for in, and the pages known to say nothing before a model is
/// asked.
#[test]
fn a_text_gives_each_page_s_lines_and_says_which_are_blank() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Pdf(e.to_string()))?;
    let path = dir.path().join("notes.txt");
    let text = "--- Page 1 (left) ---\nBibliographie\n--- Page 1 (right) ---\nSow, F.\n\
                --- Page 2 ---\n * * *\n--- Page 3 ---\nIndex\n";
    std::fs::write(&path, text).map_err(|e| MediaError::Pdf(e.to_string()))?;
    let open = OpenSource::Text(crate::TextSource::open(&path)?);
    let lines = |number: u32, text: &str| (number, text.to_string());
    assert_eq!(
        open.page_texts()?,
        [
            lines(1, "Bibliographie\nSow, F."),
            lines(2, "* * *"),
            lines(3, "Index")
        ],
        "a page's two halves are one page"
    );
    assert_eq!(open.blank_pieces()?, [PieceRef::page(2)]);

    // A PDF's page without a text may be a scan: none is known to be blank.
    let scan = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(&[A4], false))?));
    assert_eq!(scan.page_texts()?, [lines(1, "")]);
    assert!(scan.blank_pieces()?.is_empty());
    Ok(())
}

#[test]
fn a_pdf_page_is_drawn_for_a_model_that_reads_images_only() -> Result<(), MediaError> {
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(
        &[A4, (1190.0, 842.0)],
        true,
    ))?));
    let page = open.prepare(&PieceRef::page(1), &["image/png"], "x")?;
    assert_eq!(page.mime, "image/png");
    assert_eq!(page.file_name, "x-p1.png");
    let image =
        image::load_from_memory(&page.bytes).map_err(|e| MediaError::Image(e.to_string()))?;
    // A4 at 300 dpi, the width cut to a whole pixel.
    assert_eq!((image.width(), image.height()), (2479, 3508));
    // The left half of a spread is drawn as the half the other models read.
    let half = open.prepare(
        &PieceRef::Page {
            number: 2,
            half: Some(kalamu_core::PageHalf::Left),
        },
        &["image/png"],
        "x",
    )?;
    let image =
        image::load_from_memory(&half.bytes).map_err(|e| MediaError::Image(e.to_string()))?;
    assert_eq!((image.width(), image.height()), (2479, 3508));
    let refused = open.prepare(&PieceRef::page(1), &["audio/mpeg"], "x");
    assert!(matches!(refused, Err(MediaError::NeedsConversion(_))));
    Ok(())
}

#[test]
fn a_youtube_video_is_one_piece_sent_as_its_link() -> Result<(), MediaError> {
    let source = SourceFile::youtube("https://youtu.be/dQw4w9WgXcQ")
        .ok_or(MediaError::NeedsConversion(Unprepared::NoYouTube))?;
    let open = OpenSource::open(&source, None)?;
    assert_eq!(
        open.pieces(false, PageSample::All, DEFAULT_PIECE_MS),
        vec![PieceRef::Whole]
    );
    assert!(open.warnings(source.id).is_empty());
    let sent = open.prepare(&PieceRef::Whole, &["audio/mpeg", YOUTUBE_LINK], "video")?;
    assert_eq!(sent.mime, YOUTUBE_LINK);
    assert_eq!(*sent.bytes, *b"https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    let refused = open.prepare(&PieceRef::Whole, &["audio/mpeg"], "video");
    assert!(matches!(refused, Err(MediaError::NeedsConversion(_))));
    Ok(())
}

#[test]
fn accepted_images_pass_through_unchanged() -> Result<(), MediaError> {
    let bytes = png(2400, 3300);
    let img = ImageSource::from_bytes(bytes.clone(), "png")?;
    let (mime, out) = img.prepare(1, None, &["image/png", "image/jpeg"])?;
    assert_eq!(mime, "image/png");
    assert_eq!(out, bytes);
    Ok(())
}

/// `png` with an `eXIf` chunk giving EXIF orientation `orientation` (6: turn a quarter clockwise
/// to show it upright), as a phone writes it.
fn oriented_png(png: &[u8], orientation: u8) -> Vec<u8> {
    // A big-endian TIFF header and one IFD entry: tag 0x0112, SHORT, one value.
    let exif = [
        b'M',
        b'M',
        0,
        42,
        0,
        0,
        0,
        8,
        0,
        1,
        0x01,
        0x12,
        0,
        3,
        0,
        0,
        0,
        1,
        0,
        orientation,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let crc = |bytes: &[u8]| {
        let mut crc = 0xFFFF_FFFFu32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    };
    let after_header = 8 + 4 + 4 + 13 + 4;
    let mut out = png[..after_header].to_vec();
    out.extend_from_slice(&(exif.len() as u32).to_be_bytes());
    let mut typed = b"eXIf".to_vec();
    typed.extend_from_slice(&exif);
    out.extend_from_slice(&typed);
    out.extend_from_slice(&crc(&typed).to_be_bytes());
    out.extend_from_slice(&png[after_header..]);
    out
}

#[test]
fn an_image_turned_by_exif_is_previewed_upright_as_the_engines_read_it() -> Result<(), MediaError> {
    // Stored 4 × 2 pixels on its side, the top-right pixel marked; EXIF says to turn it a quarter
    // clockwise. Upright it is 2 × 4, the mark at the bottom right.
    let mut stored = RgbImage::from_pixel(4, 2, image::Rgb([255, 255, 255]));
    stored.put_pixel(3, 0, image::Rgb([255, 0, 0]));
    let mut plain = Vec::new();
    DynamicImage::ImageRgb8(stored)
        .write_to(&mut Cursor::new(&mut plain), ImageFormat::Png)
        .map_err(|e| MediaError::Image(e.to_string()))?;
    let img = ImageSource::from_bytes(oriented_png(&plain, 6), "png")?;
    // What the review shows and an engine reads is the same upright picture, never the file as
    // stored: a region's fractions, measured on it, fall on the same pixels in the preview.
    let (mime, out) = img.prepare(1, None, &["image/png", "image/jpeg"])?;
    assert_eq!(mime, "image/png");
    let shown = image::load_from_memory(&out)
        .map_err(|e| MediaError::Image(e.to_string()))?
        .to_rgb8();
    assert_eq!(shown.dimensions(), (2, 4));
    assert_eq!(shown.get_pixel(1, 3), &image::Rgb([255, 0, 0]));
    assert_eq!(shown.get_pixel(0, 0), &image::Rgb([255, 255, 255]));
    Ok(())
}

#[test]
fn a_photographed_page_is_analysed_as_one_image() -> Result<(), MediaError> {
    let bytes = png(2400, 3300);
    let photo = OpenSource::Image(ImageSource::from_bytes(bytes.clone(), "png")?);
    let whole = photo.prepare(&PieceRef::Whole, &["text/plain", "image/png"], "letter")?;
    assert_eq!(
        (whole.mime.as_str(), whole.file_name.as_str()),
        ("image/png", "letter.png")
    );
    assert_eq!(whole.bytes, bytes.into());
    Ok(())
}

#[test]
fn a_model_reading_texts_and_images_asks_for_a_pdf_s_text_first() -> Result<(), MediaError> {
    let pdf = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(&[A4], true))?));
    let accepted = ["text/plain", "image/png", "image/jpeg"];
    let Err(err) = pdf.prepare(&PieceRef::Whole, &accepted, "bulletin") else {
        panic!("a whole PDF is not sent as one image");
    };
    assert!(err.to_string().contains("Extract the text first"), "{err}");
    // Its pages, for a table of contents, are drawn as images.
    let page = pdf.prepare(&PieceRef::page(1), &accepted, "bulletin")?;
    assert_eq!(page.mime, "image/png");
    Ok(())
}

#[test]
fn images_are_converted_split_and_checked() -> Result<(), MediaError> {
    let img = ImageSource::from_bytes(png(3000, 2000), "png")?;
    assert!(img.is_spread(1));
    let (mime, left) = img.prepare(1, Some(PageHalf::Left), &["image/jpeg"])?;
    assert_eq!(mime, "image/jpeg");
    let decoded = image::load_from_memory(&left).map_err(|e| MediaError::Image(e.to_string()))?;
    assert_eq!((decoded.width(), decoded.height()), (1500, 2000));

    let small = OpenSource::Image(ImageSource::from_bytes(png(800, 1100), "png")?);
    let warnings = small.warnings(SourceId::new());
    assert!(
        warnings
            .iter()
            .any(|w| matches!(w.kind, WarningKind::LowResolution { dpi, .. } if dpi < 200))
    );
    Ok(())
}

#[test]
fn files_are_inspected_and_hashed() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Image(e.to_string()))?;
    let path = dir.path().join("issue.pdf");
    std::fs::write(&path, sample_pdf(&[A4, A4], false))
        .map_err(|e| MediaError::Image(e.to_string()))?;
    let source = inspect(&path, None)?;
    assert_eq!(source.kind, InputKind::Pdf);
    assert_eq!(source.page_count, Some(2));
    assert_eq!(source.sha256.len(), 64);
    assert_eq!(source.file_name, "issue.pdf");
    Ok(())
}

/// Cuts every page of a real PDF and checks each one opens: `KALAMU_SAMPLE_PDF=path cargo
/// test -p kalamu-media real_pdf -- --ignored --nocapture`.
#[test]
#[ignore = "needs a PDF on disk"]
fn real_pdf_pages_open() -> Result<(), MediaError> {
    let Ok(path) = std::env::var("KALAMU_SAMPLE_PDF") else {
        return Ok(());
    };
    let started = std::time::Instant::now();
    let pdf = PdfSource::open(std::path::Path::new(&path))?;
    let mut total = 0usize;
    for n in 1..=pdf.page_count() {
        let page = pdf.page_pdf(n, None)?;
        total += page.len();
        assert_eq!(PdfSource::from_bytes(&page)?.page_count(), 1, "page {n}");
    }
    let open = OpenSource::Pdf(Box::new(pdf));
    println!(
        "{} pages, {} KB of single-page PDFs in {:?}; warnings: {:?}",
        match &open {
            OpenSource::Pdf(p) => p.page_count(),
            _ => 0,
        },
        total / 1024,
        started.elapsed(),
        open.warnings(SourceId::new())
            .iter()
            .map(|w| &w.kind)
            .collect::<Vec<_>>()
    );
    Ok(())
}

#[test]
fn recordings_go_whole_when_the_model_takes_their_format() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Image(e.to_string()))?;
    let path = dir.path().join("entretien.m4a");
    std::fs::write(&path, b"fake m4a").map_err(|e| MediaError::Image(e.to_string()))?;
    let source = inspect(&path, None)?;
    let open = OpenSource::open(&source, None)?;
    let pieces = open.pieces(false, PageSample::All, crate::DEFAULT_PIECE_MS);
    assert_eq!(pieces.len(), 1);
    let input = open.prepare(&pieces[0], &["audio/mpeg", "audio/mp4"], "entretien")?;
    assert_eq!(input.mime, "audio/mp4");
    assert_eq!(input.file_name, "entretien.m4a");
    assert!(matches!(
        open.prepare(&pieces[0], &["audio/mpeg"], "entretien"),
        Err(MediaError::NeedsConversion(_))
    ));
    // Within the model's request limit it goes as it is; heavier, it must be converted, which
    // needs FFmpeg (none here), never sent to be refused.
    let within = open.prepare_within(&pieces[0], &["audio/mp4"], "entretien", Some(8))?;
    assert_eq!(within.file_name, "entretien.m4a");
    assert!(matches!(
        open.prepare_within(&pieces[0], &["audio/mp4"], "entretien", Some(7)),
        Err(MediaError::NeedsConversion(_))
    ));
    Ok(())
}

#[test]
fn a_text_model_reads_a_pdf_page_from_its_text_layer() -> Result<(), MediaError> {
    let with_text = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(
        &[A4, A4],
        true,
    ))?));
    let page = with_text.prepare(&PieceRef::page(2), &["text/plain"], "bulletin")?;
    assert_eq!(page.mime, "text/plain");
    assert!(String::from_utf8_lossy(&page.bytes).contains("Page 2 of the Bulletin"));
    assert_eq!(
        with_text.text_pieces(PageSample::First(1))?,
        vec![PieceRef::page(1)]
    );
    // A model that reads PDFs still gets the page itself.
    let pdf = with_text.prepare(&PieceRef::page(1), &["text/plain", "application/pdf"], "b")?;
    assert_eq!(pdf.mime, "application/pdf");

    let scan = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&sample_pdf(&[A4], false))?));
    let Err(err) = scan.prepare(&PieceRef::page(1), &["text/plain"], "scan") else {
        panic!("a scan has no text to send");
    };
    assert!(err.to_string().contains("without a text layer"), "{err}");
    Ok(())
}

#[test]
fn several_pieces_are_read_at_once_as_each_is_alone() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Pdf(e.to_string()))?;
    let path = dir.path().join("notes.txt");
    let text = "--- Page 1 ---\nBibliographie\n--- Page 2 ---\n * * *\n--- Page 3 ---\nSow, F.\n";
    std::fs::write(&path, text).map_err(|e| MediaError::Pdf(e.to_string()))?;
    let words = crate::sample_pdf_of_words(&["Page de titre", "", "Dakar en 1957"]);
    let pdf = || PdfSource::from_bytes(&words);
    let half = |half| PieceRef::Page {
        number: 1,
        half: Some(half),
    };
    let asked = [
        PieceRef::page(3),
        PieceRef::page(2),
        half(PageHalf::Left),
        half(PageHalf::Right),
        PieceRef::page(3),
        PieceRef::Whole,
    ];
    for (source, says) in [
        (OpenSource::Text(crate::TextSource::open(&path)?), "Sow, F."),
        (OpenSource::Pdf(Box::new(pdf()?)), "Dakar en 1957"),
        // As a job made before the text's letters were read by their places goes on reading it.
        (
            OpenSource::Pdf(Box::new(pdf()?.read_as(None))),
            "Dakaren1957",
        ),
    ] {
        let alone = |piece: &PieceRef| source.text_of(piece).ok();
        // The last is no page: a PDF asked for pages alone goes through its file once.
        for asked in [&asked[..], &asked[..5]] {
            let asked: Vec<&PieceRef> = asked.iter().collect();
            let expected: Vec<_> = asked.iter().map(|piece| alone(piece)).collect();
            assert_eq!(source.texts_of(&asked), expected);
            assert_eq!(expected[0].as_deref(), Some(says));
            assert_eq!(expected[1], None);
        }
    }
    Ok(())
}

#[test]
fn a_file_changed_since_it_was_added_is_refused() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Tool(e.to_string()))?;
    let path = dir.path().join("lettre.pdf");
    let write =
        |bytes: &[u8]| std::fs::write(&path, bytes).map_err(|e| MediaError::Tool(e.to_string()));
    write(&sample_pdf(&[A4], true))?;
    let mut source = inspect(&path, None)?;
    assert!(source.modified_ms.is_some());
    check_unchanged(&source)?;

    // Touched but not changed: hashed again, and still read.
    source.modified_ms = Some(0);
    check_unchanged(&source)?;

    // The same size, other bytes, under a modification time that no longer matches.
    let mut other = std::fs::read(&path).map_err(|e| MediaError::Tool(e.to_string()))?;
    if let Some(last) = other.last_mut() {
        *last ^= 1;
    }
    write(&other)?;
    assert!(matches!(check_unchanged(&source), Err(MediaError::Changed)));

    // Another size is settled without hashing.
    write(b"%PDF-1.5 shorter")?;
    assert!(matches!(check_unchanged(&source), Err(MediaError::Changed)));
    Ok(())
}

#[test]
fn a_thumbnail_is_a_small_picture_of_the_page() -> Result<(), MediaError> {
    let read =
        |bytes: &[u8]| image::load_from_memory(bytes).map_err(|e| MediaError::Image(e.to_string()));
    // A PDF page is drawn as wide as asked, keeping its proportions.
    let page = PdfSource::from_bytes(&sample_pdf(&[A4], true))?.page_pdf(1, None)?;
    let (mime, bytes) = thumbnail(&page, "application/pdf", 80)?;
    assert_eq!(mime, "image/png");
    let drawn = read(&bytes)?;
    assert_eq!(drawn.width(), 80);
    assert!((112..=114).contains(&drawn.height()), "{}", drawn.height());
    // An image is made smaller, and never larger than the limit.
    let (mime, bytes) = thumbnail(&png(2000, 3000), "image/png", 10_000)?;
    assert_eq!(mime, "image/jpeg");
    let small = read(&bytes)?;
    assert_eq!(small.width(), THUMBNAIL_MAX_WIDTH);
    assert_eq!(small.height(), 600);
    assert!(thumbnail(b"not an image", "image/png", 80).is_err());
    Ok(())
}

/// A PDF whose pages carry a text layer of these many words each (none for 0).
fn pdf_of_words(words: &[usize]) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{Document, Object, Stream, dictionary};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });
    let mut kids = Vec::new();
    for &n in words {
        let mut operations = Vec::new();
        if n > 0 {
            operations = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 6.into()]),
                Operation::new("Td", vec![36.into(), 800.into()]),
                Operation::new("Tj", vec![Object::string_literal("news ".repeat(n))]),
                Operation::new("ET", vec![]),
            ];
        }
        let content = Content { operations };
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            content.encode().unwrap_or_default(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(f64::from(A4.0)), Object::Real(f64::from(A4.1))],
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => words.len() as i64,
            "Resources" => resources_id,
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    let mut out = Vec::new();
    let _ = doc.save_to(&mut out);
    out
}

/// A newspaper's page of small print (the Daily Nebraskan of 1911 holds about 1,900 words) is
/// counted as dense when the PDF is added, from its text layer, so the estimate prices it so
/// whatever the prompt; a book's page, a scan without text and a born-digital letter are not.
#[test]
fn pages_of_small_print_are_counted_from_the_text_layer() -> Result<(), MediaError> {
    let dir = tempfile::tempdir().map_err(|e| MediaError::Pdf(e.to_string()))?;
    let issue = dir.path().join("issue.pdf");
    std::fs::write(&issue, pdf_of_words(&[1_900, 1_500, 400, 0]))
        .map_err(|e| MediaError::Pdf(e.to_string()))?;
    let source = inspect(&issue, None)?;
    assert_eq!(source.page_count, Some(4));
    assert_eq!(source.dense_pages, Some(2));
    // The first ten pages are counted, and the rest taken to be like them.
    let long = PdfSource::from_bytes(&pdf_of_words(&[1_200; 20]))?;
    assert_eq!(long.dense_pages(), 20);
    let scan = PdfSource::from_bytes(&sample_pdf(&[A4, A4], false))?;
    assert_eq!(scan.dense_pages(), 0);
    let letter = PdfSource::from_bytes(&sample_pdf(&[A4], true))?;
    assert_eq!(letter.dense_pages(), 0);
    // An image is not counted.
    let photo = dir.path().join("page.png");
    std::fs::write(&photo, png(40, 60)).map_err(|e| MediaError::Pdf(e.to_string()))?;
    assert_eq!(inspect(&photo, None)?.dense_pages, None);
    Ok(())
}

/// Builds a PDF whose pages carry arbitrary Unicode text layers (via an Identity-H Type0 font
/// with a 1-to-1 `/ToUnicode` CMap) or vector path shapes, for testing `#480` end to end through
/// `PdfSource` and `OpenSource::warnings`.
enum TestPage<'a> {
    Text(&'a str),
    DrawnShapes(usize),
}

fn pdf_of_pages(pages: &[TestPage<'_>]) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{Document, Object, Stream, StringFormat, dictionary};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let cmap = b"/CIDInit /ProcSet findresource begin\n\
                 12 dict begin\n\
                 begincmap\n\
                 /CMapName /Identity-Test def\n\
                 /CMapType 2 def\n\
                 1 begincodespacerange\n\
                 <0000> <FFFF>\n\
                 endcodespacerange\n\
                 1 beginbfrange\n\
                 <0000> <FFFF> <0000>\n\
                 endbfrange\n\
                 endcmap\n\
                 CMapName currentdict /CMap defineresource pop\n\
                 end\n\
                 end\n";
    let to_unicode_id = doc.add_object(Stream::new(dictionary! {}, cmap.to_vec()));
    let cid_font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "CIDFontType2",
        "BaseFont" => "TestUnicode",
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
    });
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type0",
        "BaseFont" => "TestUnicode",
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![Object::Reference(cid_font_id)],
        "ToUnicode" => to_unicode_id,
    });
    let resources_id = doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font_id } });

    let mut kids = Vec::new();
    for spec in pages {
        let operations = match spec {
            TestPage::Text(text) => {
                let mut utf16 = Vec::with_capacity(text.len() * 2);
                for unit in text.encode_utf16() {
                    utf16.extend_from_slice(&unit.to_be_bytes());
                }
                vec![
                    Operation::new("BT", vec![]),
                    Operation::new("Tf", vec!["F1".into(), 12.into()]),
                    Operation::new("Td", vec![72.into(), 720.into()]),
                    Operation::new("Tj", vec![Object::String(utf16, StringFormat::Hexadecimal)]),
                    Operation::new("ET", vec![]),
                ]
            }
            TestPage::DrawnShapes(glyphs) => {
                let mut ops = Vec::new();
                for i in 0..*glyphs {
                    let x = 72 + (i as i64 % 20) * 18;
                    let y = 720 - (i as i64 / 20) * 18;
                    ops.push(Operation::new("m", vec![x.into(), y.into()]));
                    ops.push(Operation::new("l", vec![(x + 8).into(), y.into()]));
                    ops.push(Operation::new(
                        "c",
                        vec![
                            (x + 10).into(),
                            (y + 4).into(),
                            (x + 8).into(),
                            (y + 10).into(),
                            (x + 4).into(),
                            (y + 12).into(),
                        ],
                    ));
                    ops.push(Operation::new("l", vec![x.into(), (y + 10).into()]));
                    ops.push(Operation::new("f", vec![]));
                }
                ops
            }
        };
        let content = Content { operations };
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            content.encode().unwrap_or_default(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(f64::from(A4.0)), Object::Real(f64::from(A4.1))],
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => kids,
            "Count" => pages.len() as i64,
            "Resources" => resources_id,
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    let mut out = Vec::new();
    let _ = doc.save_to(&mut out);
    out
}

/// Acceptance fixtures for #480: a clean layer, a garbled one, an Arabic one, a Fraktur one,
/// a page of tables and numbers, and letters drawn as vector shapes; only the garbled and
/// drawn-shapes pages warn.
#[test]
fn unreadable_text_layer_warns_only_on_garbled_or_drawn_shape_pages() -> Result<(), MediaError> {
    let clean = "Le Gouverneur général de l'Afrique occidentale française informe les \
                 commandants de cercle que les rapports annuels seront déposés avant le 15 mai.";
    let garbled = "r3p0rt5 m4n#sc w@rd$ b#d_1 x^y&z q!w@e t0k3n5 l1k3_0 a$b%c \
                   d#e@f g^h&i j!k*l m@n#o p$q%r \u{FFFD}\u{FFFD}\u{FFFD}";
    let arabic = "بِسْمِ اللَّهِ الرَّحْمَٰنِ الرَّحِيمِ — كَتَبَ الإِمَامُ مُحَمَّدُ فِي سَنَةِ ١٣٧٦ هـ، \
                  رِسَالَةً إِلَى أَهْلِ تِمْبُكْتُو وَسِيغُو؛ وَذَكَرَ فِيهَا شُؤُونَ المَدْرَسَةِ وَالقَضَاءِ.";
    let fraktur = "Die Geſchichte der deutſchen Verwaltung umfaſst zahlreiche Berichte und \
                   amtliche Bekanntmachungen. „Es iſt erforderlich“, heißt es 1908, „daß die \
                   Straßen und öffentlichen Wege ordentlich unterhalten werden.“";
    let table = "Cercle | Population | Impôt (fr.) | Date | Part (%)\n\
                 Bamako | 124,580 | 1,450,200.50 | 12/05/1948 | 14.2%\n\
                 Ségou  |  98,310 |   980,450.00 | 18/05/1948 | 11.8%\n\
                 Total  | 222,890 | 2,430,650.50 | N°12 / 19G | 26.0%";

    // Each readable fixture on its own: HasTextLayer, never UnreadableTextLayer.
    for (label, text) in [
        ("clean", clean),
        ("arabic", arabic),
        ("fraktur", fraktur),
        ("table", table),
    ] {
        let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&pdf_of_pages(&[
            TestPage::Text(text),
        ]))?));
        let warnings = open.warnings(SourceId::new());
        assert!(
            !warnings
                .iter()
                .any(|w| matches!(w.kind, WarningKind::UnreadableTextLayer { .. })),
            "{label} should not warn: {warnings:?}"
        );
        assert!(
            warnings
                .iter()
                .any(|w| matches!(w.kind, WarningKind::HasTextLayer { pages_with_text: 1 })),
            "{label} should still report HasTextLayer: {warnings:?}"
        );
    }

    // Mixed PDF: pages 1, 3, 4, 5 are readable; page 2 is garbled and page 6 is drawn shapes.
    let mixed = pdf_of_pages(&[
        TestPage::Text(clean),
        TestPage::Text(garbled),
        TestPage::Text(arabic),
        TestPage::Text(fraktur),
        TestPage::Text(table),
        TestPage::DrawnShapes(40),
    ]);
    let open = OpenSource::Pdf(Box::new(PdfSource::from_bytes(&mixed)?));
    let warnings = open.warnings(SourceId::new());
    assert!(
        warnings.iter().any(|w| matches!(
            &w.kind,
            WarningKind::UnreadableTextLayer { pages } if pages == &vec![2, 6]
        )),
        "expected UnreadableTextLayer on pages 2 and 6: {warnings:?}"
    );
    assert!(
        warnings
            .iter()
            .any(|w| matches!(w.kind, WarningKind::HasTextLayer { pages_with_text: 4 })),
        "expected 4 readable text pages: {warnings:?}"
    );
    Ok(())
}

mod prepared;
mod region;
