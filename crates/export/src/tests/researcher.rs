//! The researcher's regions in ALTO, PAGE XML and the searchable PDF's text layer (#84): a block,
//! a line and a word of the model's given another box, regions of their own with and without
//! text, a split spread, a corrected page and the lines of a block placed whole, as golden
//! files. The parts are made as the engine makes them, with core's `lay_for_export` and
//! `contain`.

use kalamu_core::export::{BoxKind, ResearcherGeometry};
use kalamu_core::regions::{contain, lay_for_export};
use kalamu_core::{
    AdjustedRegion, DrawnRegion, JobId, PageHalf, PieceRef, TextLine, TextRegion, TextWord,
};

use super::*;

/// When the pages were read, and when the researcher placed their boxes, a day later.
const READ: Timestamp = Timestamp(1_793_096_727_000);
const PLACED: Timestamp = Timestamp(1_793_183_127_000);

/// A line of words as Tesseract places them, each 0.07 wide, from `x`.
fn line(x: f32, y: f32, words: &[&str]) -> TextLine {
    let words: Vec<TextWord> = words
        .iter()
        .enumerate()
        .map(|(i, text)| word(x + i as f32 * 0.08, y, 0.07, text, Some(0.9)))
        .collect();
    TextLine {
        x,
        y,
        width: words.len() as f32 * 0.08 - 0.01,
        height: 0.02,
        words,
    }
}

/// A block of Tesseract's lines.
fn placed(lines: Vec<TextLine>) -> TextRegion {
    let (x, y) = (lines[0].x, lines[0].y);
    let right = lines.iter().map(|l| l.x + l.width).fold(0.0, f32::max);
    let bottom = lines.iter().map(|l| l.y + l.height).fold(0.0, f32::max);
    let text = lines
        .iter()
        .map(TextLine::text)
        .collect::<Vec<_>>()
        .join("\n");
    TextRegion {
        lines,
        ..TextRegion::block(x, y, right - x, bottom - y, text)
    }
}

/// A region of the researcher's: drawn (`adjusts` none) or giving a box to region `adjusts` of
/// reading `k1`.
fn theirs(
    n: u32,
    half: Option<PageHalf>,
    adjusts: Option<&str>,
    b: [f32; 4],
    text: &str,
) -> DrawnRegion {
    DrawnRegion {
        id: format!("6f1c2a3b-0000-4000-8000-00000000000{n}"),
        job_id: JobId(uuid_nil()),
        source_id: SourceId(uuid_nil()),
        page: 1,
        half,
        x: b[0],
        y: b[1],
        width: b[2],
        height: b[3],
        text: text.into(),
        adjusts: adjusts.map(|region| AdjustedRegion {
            result: "k1".into(),
            region: region.into(),
        }),
        source_hash: "0f".repeat(32),
        created_at: PLACED,
        updated_at: PLACED,
    }
}

/// A part of page `piece` read as `model`, with the researcher's regions laid on it as the
/// engine lays them; `aspect` the piece's proportions as the review shows it.
fn part(
    piece: PieceRef,
    model: &[TextRegion],
    drawn: &[DrawnRegion],
    aspect: Option<f32>,
) -> ExportPart {
    let laid = lay_for_export(model, Some("k1"), drawn, aspect);
    let mut regions = laid.regions;
    let researcher = contain(&mut regions, &laid.boxes, laid.estimated, &laid.own);
    let text = regions
        .iter()
        .map(|r| r.text.clone())
        .collect::<Vec<_>>()
        .join("\n\n");
    ExportPart {
        decisions: Vec::new(),
        piece,
        text,
        segments: vec![],
        corrected: false,
        reviewed: false,
        rows_corrected: Vec::new(),
        fields: vec![],
        regions,
        failed: None,
        drawn_dpi: None,
        read_at: Some(READ),
        corrected_at: None,
        researcher,
    }
}

/// A notebook of three A4 pages:
///
/// 1. Tesseract's two blocks: the first given a box of the researcher's that holds its line,
///    the second's line moved and its second word given a box; a note in the margin with text,
///    and a stamp marked without any.
/// 2. A spread read in halves: on the left, Mistral OCR's paragraph given a wider box; on the
///    right, Tesseract's line, and a note of the researcher's on that half.
/// 3. A corrected page (the words already laid on Tesseract's boxes), one corrected word given a
///    box; then Mistral OCR's block whose second estimated line was given one.
fn notebook(dir: &tempfile::TempDir) -> ExportDocument {
    let path = dir.path().join("carnet.pdf");
    pdf_of_pages(&path, &[(595, 842), (595, 842), (595, 842)]);
    let mut src = read_from(source("carnet.pdf", InputKind::Pdf), &path);
    src.split_spreads = true;

    let first = [
        placed(vec![line(0.1, 0.1, &["Dakar,", "le", "3", "mai"])]),
        placed(vec![line(0.1, 0.2, &["Le", "Gouverneur"])]),
    ];
    let page_1 = part(
        PieceRef::page(1),
        &first,
        &[
            theirs(1, None, Some("r1"), [0.08, 0.09, 0.36, 0.04], ""),
            theirs(2, None, Some("r2_l1"), [0.1, 0.205, 0.2, 0.025], ""),
            theirs(3, None, Some("r2_l1_w2"), [0.18, 0.205, 0.12, 0.025], ""),
            theirs(
                4,
                None,
                None,
                [0.7, 0.1, 0.2, 0.05],
                "Reçu le 4 mai & classé",
            ),
            theirs(5, None, None, [0.7, 0.8, 0.15, 0.1], ""),
        ],
        None,
    );

    let half = |side| PieceRef::Page {
        number: 2,
        half: Some(side),
    };
    // A half of an A4 page alone, as the review shows it: twice as tall as wide, near enough.
    let half_aspect = 842.0 / (595.0 / 2.0);
    let left = part(
        half(PageHalf::Left),
        &[TextRegion::block(
            0.1,
            0.1,
            0.8,
            0.2,
            "Le cercle de Kita a reçu les notables",
        )],
        &[DrawnRegion {
            page: 2,
            half: Some(PageHalf::Left),
            ..theirs(
                6,
                Some(PageHalf::Left),
                Some("r1"),
                [0.05, 0.08, 0.9, 0.25],
                "",
            )
        }],
        Some(half_aspect),
    );
    let right = part(
        half(PageHalf::Right),
        &[placed(vec![line(0.1, 0.1, &["Bamako"])])],
        &[DrawnRegion {
            page: 2,
            ..theirs(
                7,
                Some(PageHalf::Right),
                None,
                [0.5, 0.5, 0.4, 0.1],
                "Tampon du cercle",
            )
        }],
        Some(half_aspect),
    );

    let corrected = [
        placed(vec![line(0.1, 0.1, &["Le", "cercle", "de", "Kita"])]),
        TextRegion::block(
            0.1,
            0.3,
            0.5,
            0.1,
            "Le commandant a réuni\nles notables du quartier",
        ),
    ];
    let mut page_3 = part(
        PieceRef::page(3),
        &corrected,
        &[
            DrawnRegion {
                page: 3,
                ..theirs(8, None, Some("r1_l1_w4"), [0.34, 0.1, 0.09, 0.02], "")
            },
            DrawnRegion {
                page: 3,
                ..theirs(9, None, Some("r2_l2"), [0.1, 0.36, 0.45, 0.03], "")
            },
        ],
        Some(842.0 / 595.0),
    );
    page_3.corrected = true;
    page_3.corrected_at = Some(PLACED);
    document(Task::TextExtraction, src, vec![page_1, left, right, page_3])
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap_or_default()
}

#[test]
fn the_researcher_s_geometry_is_what_core_lays() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = notebook(&dir);
    let kinds =
        |g: &ResearcherGeometry| -> Vec<BoxKind> { g.adjusted.iter().map(|a| a.kind).collect() };
    let first = &doc.parts[0].researcher;
    // r1 theirs, its line and words carried into it; r2 widened for its line; r2_l1 theirs, its
    // words carried along; r2_l1_w2 theirs, within it.
    assert_eq!(
        kinds(first),
        [
            BoxKind::Researcher,
            BoxKind::ModelWidened,
            BoxKind::Researcher,
            BoxKind::Researcher,
        ]
    );
    assert_eq!(first.drawn.len(), 2);
    assert_eq!(doc.parts[3].researcher.estimated, [1]);
}

#[test]
fn page_xml_says_which_positions_the_researcher_set_as_golden_files() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = notebook(&dir);
    let files = exporter(ExportFormat::PageXml)
        .unwrap_or_else(|| panic!("no PAGE XML exporter"))
        .export_files(&doc)
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(files.len(), 3);
    for file in &files {
        check(&format!("researcher.{}", file.suffix), &file.bytes);
        page_xml::valid(&text(&file.bytes));
    }
    let first = text(&files[0].bytes);
    // The model's ids stay; the researcher's own come after, as valid XML ids.
    assert!(first.contains("<TextRegion id=\"r1\" custom=\"readingOrder {index:0;}\" comments=\"position set by the researcher (region 6f1c2a3b-0000-4000-8000-000000000001)\">"), "{first}");
    assert!(first.contains("regionRef=\"researcher_6f1c2a3b-0000-4000-8000-000000000004\""));
    // A region without text is its box alone.
    assert!(first.contains(
        "<TextRegion id=\"researcher_6f1c2a3b-0000-4000-8000-000000000005\" custom=\"readingOrder {index:3;}\" comments=\"region placed by the researcher (region 6f1c2a3b-0000-4000-8000-000000000005)\">\n      <Coords points=\"1735,2806 2107,2806 2107,3157 1735,3157\"/>\n    </TextRegion>"
    ), "{first}");
    assert!(first.contains("<MetadataItem type=\"processingStep\" name=\"review\""));
    assert!(first.contains("<LastChange>2026-10-28T"), "{first}");
    // Page 3: a corrected word given a box says so, in its line placed by the model.
    let third = text(&files[2].bytes);
    assert!(third.contains("text corrected by the researcher"));
    assert!(third.contains("<Word id=\"r1_l1_w4\" comments=\"position set by the researcher"));
}

#[test]
fn alto_refers_the_researcher_s_positions_to_a_processing_step_as_a_golden_file() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = notebook(&dir);
    let xml = run(ExportFormat::Alto, &doc);
    check("researcher.alto.xml", &xml);
    let xml = text(&xml);
    assert_eq!(xml.matches("<Processing ID=").count(), 2);
    assert!(xml.contains("<processingCategory>contentModification</processingCategory>"));
    assert!(xml.contains("<TextBlock ID=\"p1_b1\" PROCESSINGREFS=\"processing_2\""));
    assert!(xml.contains(
        "<String ID=\"p1_b2_l1_w2\" CONTENT=\"Gouverneur\" PROCESSINGREFS=\"processing_2\""
    ));
    // Text of the researcher's own, findable; a region without text is not ALTO's.
    assert!(xml.contains("<TextBlock ID=\"researcher_6f1c2a3b-0000-4000-8000-000000000004\" PROCESSINGREFS=\"processing_2\""));
    assert!(xml.contains("CONTENT=\"&amp;\""));
    assert!(!xml.contains("000000000005"));
    // The note on the right half lands on the right of the whole page: 0.5 + 0.5 / 2 of 2479.
    assert!(xml.contains("researcher_6f1c2a3b-0000-4000-8000-000000000007\" PROCESSINGREFS=\"processing_2\" HPOS=\"1859\""), "{xml}");
}

#[test]
fn the_text_layer_sets_the_researcher_s_text_over_its_box_as_golden_files() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = notebook(&dir);
    let pages = crate::searchable_pdf::texts_by_page(&doc);
    for (number, regions) in &pages {
        let layer = crate::searchable_pdf::text_layer(regions, 595.0, 842.0);
        check(
            &format!("researcher.p{number:04}.layer.txt"),
            layer.as_bytes(),
        );
    }
    // Page 1: the model's two lines, then the note; the stamp without text sets nothing.
    let first = crate::searchable_pdf::text_layer(&pages[&1], 595.0, 842.0);
    assert_eq!(first.matches(" Tf\n").count(), 3, "{first}");
    // The PDF itself holds the note, findable.
    let bytes = run(ExportFormat::SearchablePdf, &doc);
    let out = lopdf::Document::load_mem(&bytes).unwrap_or_else(|e| panic!("{e}"));
    let found = out.extract_text(&[1, 2]).unwrap_or_default();
    assert!(
        found.contains("classé") && found.contains("Tampon"),
        "{found:?}"
    );
}

#[test]
fn a_document_without_the_researcher_s_regions_is_written_as_before() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let mut doc = notebook(&dir);
    for part in &mut doc.parts {
        part.researcher = ResearcherGeometry::default();
    }
    let xml = text(&run(ExportFormat::Alto, &doc));
    assert!(!xml.contains("processing_2") && !xml.contains("researcher_"));
    let files = exporter(ExportFormat::PageXml)
        .unwrap_or_else(|| panic!("no PAGE XML exporter"))
        .export_files(&doc)
        .unwrap_or_else(|e| panic!("{e}"));
    let first = text(&files[0].bytes);
    assert!(
        !first.contains("MetadataItem") && !first.contains("researcher"),
        "{first}"
    );
}

/// A page the model read without positions, where the researcher wrote a note: ALTO and PAGE XML
/// hold the note; nothing at all, and there are none.
#[test]
fn a_note_of_the_researcher_s_alone_is_written_and_nothing_at_all_is_refused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let mut doc = notebook(&dir);
    doc.parts = vec![part(
        PieceRef::page(1),
        &[],
        &[theirs(
            4,
            None,
            None,
            [0.7, 0.1, 0.2, 0.05],
            "Reçu le 4 mai",
        )],
        None,
    )];
    let xml = text(&run(ExportFormat::Alto, &doc));
    assert!(xml.contains("CONTENT=\"Reçu\""), "{xml}");
    doc.parts[0].researcher = ResearcherGeometry::default();
    assert!(exporter(ExportFormat::Alto).is_some_and(|e| e.export(&doc).is_err()));
}

/// A block moved by the researcher is written where they put it, its words with it: "Dakar,"
/// starts at the box's left edge, 0.08 of the page, not where the model measured it (0.1).
#[test]
fn a_moved_block_is_exported_at_its_new_place_with_its_words() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = notebook(&dir);
    let xml = text(&run(ExportFormat::Alto, &doc));
    let dakar = xml
        .lines()
        .find(|l| l.contains("CONTENT=\"Dakar,\""))
        .unwrap_or_else(|| panic!("{xml}"));
    // 0.08 of an A4 page measured at 300 dpi, 2479 pixels wide.
    assert!(dakar.contains("HPOS=\"198\""), "{dakar}");
    assert_eq!(doc.parts[0].regions[0].lines[0].words[0].x, 0.08);
}

/// A page whose line the model read in full, with a region the researcher drew over part of it
/// and wrote the text in: the words beneath it are left out of every format that places text,
/// so the region's text is read once and nothing is set twice in the text layer.
fn written_over(dir: &tempfile::TempDir) -> ExportDocument {
    let path = dir.path().join("lettre.pdf");
    pdf_of_pages(&path, &[(595, 842)]);
    let src = read_from(source("lettre.pdf", InputKind::Pdf), &path);
    let model = [
        placed(vec![line(0.1, 0.1, &["Dakar,", "le", "3", "mal", "1908"])]),
        placed(vec![line(0.1, 0.2, &["Le", "Gouverneur"])]),
    ];
    // Over "le 3 mal": their centres (0.215, 0.295, 0.375) lie within it; "1908"'s (0.455) not.
    let page = part(
        PieceRef::page(1),
        &model,
        &[theirs(1, None, None, [0.17, 0.09, 0.24, 0.04], "le 3 mai")],
        None,
    );
    document(Task::TextExtraction, src, vec![page])
}

#[test]
fn a_region_with_text_takes_the_place_of_the_words_beneath_it() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let doc = written_over(&dir);

    let alto = text(&run(ExportFormat::Alto, &doc));
    assert!(!alto.contains("CONTENT=\"mal\""), "{alto}");
    assert!(alto.contains("CONTENT=\"mai\""), "{alto}");
    assert!(alto.contains("CONTENT=\"Dakar,\"") && alto.contains("CONTENT=\"1908\""));
    assert_eq!(alto.matches("CONTENT=\"le\"").count(), 1, "{alto}");

    let files = exporter(ExportFormat::PageXml)
        .unwrap_or_else(|| panic!("no PAGE XML exporter"))
        .export_files(&doc)
        .unwrap_or_else(|e| panic!("{e}"));
    let page = text(&files[0].bytes);
    page_xml::valid(&page);
    assert!(!page.contains(">mal<"), "{page}");
    assert!(page.contains("<Unicode>Dakar, 1908</Unicode>"), "{page}");
    assert!(page.contains("its text in place of the model's words within it"));

    // The text layer sets each text once: the model's line without the words beneath, then the
    // researcher's.
    let pages = crate::searchable_pdf::texts_by_page(&doc);
    let texts: Vec<&str> = pages[&1].iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, ["Dakar, 1908", "Le Gouverneur", "le 3 mai"]);
    let layer = crate::searchable_pdf::text_layer(&pages[&1], 595.0, 842.0);
    assert!(!layer.contains("mal"), "{layer}");
    let bytes = run(ExportFormat::SearchablePdf, &doc);
    if let Some(keep) = std::env::var_os("KALAMU_KEEP_PDF") {
        let _ = std::fs::write(keep, &bytes);
    }
    let out = lopdf::Document::load_mem(&bytes).unwrap_or_else(|e| panic!("{e}"));
    let found = out.extract_text(&[1]).unwrap_or_default();
    assert!(
        found.contains("le 3 mai") && !found.contains("mal"),
        "{found:?}"
    );

    // The part keeps the model's words: only the formats that place text leave them out.
    assert_eq!(doc.parts[0].regions[0].lines[0].words.len(), 5);
}

/// A region drawn over the middle of a line cuts it in two in the text layer whichever way the
/// line reads: neither piece runs across the region (#650).
#[test]
fn a_line_is_cut_around_a_drawn_region_whichever_way_it_reads() {
    // The words in the order they are read, each with its place from the left.
    let layer =
        |words: &[(f32, &str)], over: [f32; 4], theirs_says: &str| -> Vec<(String, f32, f32)> {
            let words: Vec<TextWord> = words
                .iter()
                .map(|(x, text)| word(*x, 0.1, 0.07, text, Some(0.9)))
                .collect();
            let left = words.iter().map(|w| w.x).fold(f32::MAX, f32::min);
            let right = words.iter().map(|w| w.x + w.width).fold(f32::MIN, f32::max);
            let line = TextLine {
                x: left,
                y: 0.1,
                width: right - left,
                height: 0.02,
                words,
            };
            let drawn = [theirs(1, None, None, over, theirs_says)];
            let page = part(PieceRef::page(1), &[placed(vec![line])], &drawn, None);
            let src = source("lettre.pdf", InputKind::Pdf);
            let doc = document(Task::TextExtraction, src, vec![page]);
            crate::searchable_pdf::texts_by_page(&doc)[&1]
                .iter()
                .flat_map(|region| {
                    if region.lines.is_empty() {
                        vec![(region.text.clone(), region.x, region.x + region.width)]
                    } else {
                        let placed = |l: &TextLine| (l.text(), l.x, l.x + l.width);
                        region.lines.iter().map(placed).collect()
                    }
                })
                .collect()
        };
    let says = |set: &[(String, f32, f32)]| -> Vec<String> {
        set.iter().map(|(text, ..)| text.clone()).collect()
    };
    let clear_of = |set: &[(String, f32, f32)], over: [f32; 4]| {
        let centre = over[0] + over[2] / 2.0;
        set.iter()
            .filter(|(_, left, right)| *left < centre && centre < *right)
            .count()
    };

    // From the left: "Dakar | le 3 mal | 1908".
    let over = [0.17, 0.09, 0.24, 0.04];
    let french = [
        (0.1, "Dakar"),
        (0.18, "le"),
        (0.26, "3"),
        (0.34, "mal"),
        (0.42, "1908"),
    ];
    let set = layer(&french, over, "le 3 mai");
    assert_eq!(says(&set), ["Dakar", "1908", "le 3 mai"]);
    assert_eq!(
        clear_of(&set, over),
        1,
        "the region's own text alone: {set:?}"
    );

    // From the right, the same line in Arabic: "Bamako" at the right end, "1908" at the left.
    let arabic = [
        (0.42, "باماكو"),
        (0.34, "في"),
        (0.26, "3"),
        (0.18, "مال"),
        (0.1, "1908"),
    ];
    let set = layer(&arabic, over, "في 3 مايو");
    assert_eq!(says(&set), ["باماكو", "1908", "في 3 مايو"]);
    assert_eq!(
        clear_of(&set, over),
        1,
        "the region's own text alone: {set:?}"
    );

    // Both ways on one line: two Latin names, read from the left, among Arabic words, the region
    // over the second of them.
    let over = [0.33, 0.09, 0.09, 0.04];
    let both = [
        (0.5, "وصلت"),
        (0.26, "UNESCO"),
        (0.34, "Parls"),
        (0.18, "إلى"),
        (0.1, "باماكو"),
    ];
    let set = layer(&both, over, "Paris");
    assert_eq!(
        clear_of(&set, over),
        1,
        "the region's own text alone: {set:?}"
    );
    let mut said = says(&set).join(" ");
    for name in ["وصلت", "UNESCO", "إلى باماكو", "Paris"] {
        assert!(said.contains(name), "{name} in {said}");
        said = said.replacen(name, "", 1);
    }
    assert!(said.trim().is_empty(), "each word once: {said}");
}
