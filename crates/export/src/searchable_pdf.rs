//! The original PDF with an invisible text layer, so it can be searched and its text copied.
//!
//! Only models that report where text sits can feed it: Tesseract, line by line, and Mistral
//! OCR, at paragraph level. Text is set invisibly (render mode 3) over where it was read: each
//! line over its own box when the engine placed lines, otherwise the block's words spread over
//! as many lines as fit its shape; each line is stretched to its box's width. The researcher's
//! boxes are in the regions already; a region of their own with text is set over its box the
//! same way, after the model's, so what they wrote there is found too ([`crate::geometry`]).
//! A PDF has no place to say whose a box is: ALTO and PAGE XML say it.
//!
//! The font is a glyph-less Type0 font, as in Tesseract's PDF output: two-byte codes equal to
//! Unicode code points, a ToUnicode map that says so, and a fixed advance, so any script stays
//! searchable and line widths are exact. An Arabic or Hebrew line is set as it is seen, from its
//! last word to its first, since that is how a PDF holds it and every reader puts it back in the
//! order read ([`kalamu_core::direction`]). The source is read from disk; nothing else in it
//! changes.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use kalamu_core::direction::{as_seen, line_right_to_left, right_to_left};
use kalamu_core::fingerprint::sha256_hex;
use kalamu_core::{
    ExportDocument, ExportError, ExportFormat, Exporter, InputKind, SourceFile, Task, TextRegion,
};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};

pub struct SearchablePdfExporter;

const FONT: &[u8] = b"KalamuText";
/// The fixed advance of every code, in thousandths of the font size.
const ADVANCE: f32 = 0.5;
const INHERITED: &[&[u8]] = &[b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

fn error(message: impl std::fmt::Display) -> ExportError {
    ExportError::Write {
        format: "searchable PDF",
        message: message.to_string(),
    }
}

impl Exporter for SearchablePdfExporter {
    fn format(&self) -> ExportFormat {
        ExportFormat::SearchablePdf
    }

    fn supports(&self, task: Task) -> bool {
        matches!(task, Task::TextExtraction | Task::TextCorrection)
    }

    fn export(&self, doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let layout_source = doc.layout_source();
        if self.format().needs_pdf_source() && layout_source.kind != InputKind::Pdf {
            return Err(ExportError::Unsupported(
                "Searchable PDF (from a PDF source)",
            ));
        }
        let pages = texts_by_page(doc);
        if pages.is_empty() {
            return Err(error(
                "this model reported no text positions; choose Tesseract or Mistral OCR for a \
                 searchable PDF",
            ));
        }
        let mut pdf = {
            // The file's bytes are let go once read into the document: a large scan is then
            // held once, not twice, while its text layer is written.
            let bytes = as_read(layout_source)?;
            Document::load_mem(&bytes).map_err(error)?
        };
        let font = add_font(&mut pdf);
        let ids = pdf.get_pages();
        for (number, regions) in pages {
            let Some(&page_id) = ids.get(&number) else {
                continue;
            };
            add_text_layer(&mut pdf, page_id, &regions, font)?;
        }
        let mut out = Vec::new();
        pdf.save_to(&mut out).map_err(error)?;
        Ok(out)
    }
}

/// The PDF as it was read. What a program adds at the end of the file when a note or a
/// highlight is saved in it is left out; a PDF changed in any other way is refused, since its
/// pages may no longer be those the text was read from.
fn as_read(source: &SourceFile) -> Result<Vec<u8>, ExportError> {
    let mut bytes = std::fs::read(&source.path).map_err(error)?;
    let read = usize::try_from(source.size_bytes).unwrap_or(usize::MAX);
    if read < bytes.len() && sha256_hex(&bytes[..read]) == source.sha256 {
        bytes.truncate(read);
        return Ok(bytes);
    }
    if sha256_hex(&bytes) == source.sha256 {
        return Ok(bytes);
    }
    Err(error(
        "the PDF has changed since its text was read, so the text may no longer lie where it was \
         read. Put the file back as it was, or start a new job with it",
    ))
}

/// What each page's text layer sets, on the whole page; only pages with text.
pub(crate) fn texts_by_page(doc: &ExportDocument) -> BTreeMap<u32, Vec<TextRegion>> {
    crate::geometry::by_page(doc)
        .into_iter()
        .map(|(number, page)| (number, page.texts()))
        .filter(|(_, texts)| !texts.is_empty())
        .collect()
}

/// A page number with its displayed width and height.
pub(crate) type PageSize = (u32, (f32, f32));

/// Each page's displayed width and height in points, after `/Rotate`, by page number.
fn pdf_page_sizes(bytes: &[u8]) -> Result<Vec<PageSize>, ExportError> {
    let pdf = Document::load_mem(bytes).map_err(error)?;
    let mut sizes = Vec::new();
    for (number, id) in pdf.get_pages() {
        let page = effective_page(&pdf, id)?;
        let Some(page_box) = page_box(&pdf, &page) else {
            continue;
        };
        let rotate = page.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
        let (_, width, height) = display_space(page_box, rotate);
        sizes.push((number, (width, height)));
    }
    Ok(sizes)
}

/// The PDF last measured: its path, its length and when it was last written, and its pages'
/// sizes.
type Measured = (String, (u64, SystemTime), Arc<Vec<PageSize>>);

/// The sizes of the PDF last measured, kept for the next format written from the same file.
static MEASURED: Mutex<Option<Measured>> = Mutex::new(None);

/// [`pdf_page_sizes`] of the file at `path`, read and parsed once for the formats written one
/// after the other from the same document (ALTO, then PAGE XML): the last file's sizes are
/// kept, and given again while the file's length and time of writing stand. A file that cannot
/// be read is `fail`'s error, in the words of the format being written.
pub(crate) fn pdf_page_sizes_at(
    path: &str,
    fail: &dyn Fn(&dyn std::fmt::Display) -> ExportError,
) -> Result<Arc<Vec<PageSize>>, ExportError> {
    sizes_kept_in(&MEASURED, path, fail)
}

/// [`pdf_page_sizes_at`], with the place the last file's sizes are kept.
fn sizes_kept_in(
    kept: &Mutex<Option<Measured>>,
    path: &str,
    fail: &dyn Fn(&dyn std::fmt::Display) -> ExportError,
) -> Result<Arc<Vec<PageSize>>, ExportError> {
    let about = std::fs::metadata(path).map_err(|e| fail(&e))?;
    // Where the system does not say when a file was written, nothing is kept.
    let stamp = about.modified().ok().map(|at| (about.len(), at));
    let mut measured = kept.lock().unwrap_or_else(|p| p.into_inner());
    if let (Some(stamp), Some((of, at, sizes))) = (stamp, measured.as_ref())
        && of == path
        && *at == stamp
    {
        return Ok(Arc::clone(sizes));
    }
    let bytes = std::fs::read(path).map_err(|e| fail(&e))?;
    let sizes = Arc::new(pdf_page_sizes(&bytes)?);
    *measured = stamp.map(|stamp| (path.to_string(), stamp, Arc::clone(&sizes)));
    Ok(sizes)
}

/// The glyph-less Unicode font, added once and shared by every page.
fn add_font(pdf: &mut Document) -> ObjectId {
    let cmap = b"/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n\
/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n\
/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n\
1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n\
1 beginbfrange\n<0000> <FFFF> <0000>\nendbfrange\n\
endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
    let to_unicode = pdf.add_object(Stream::new(dictionary! {}, cmap.to_vec()));
    let descriptor = pdf.add_object(dictionary! {
        "Type" => "FontDescriptor",
        "FontName" => Object::Name(FONT.to_vec()),
        "Flags" => 5,
        "FontBBox" => vec![0.into(), 0.into(), 500.into(), 1000.into()],
        "ItalicAngle" => 0,
        "Ascent" => 1000,
        "Descent" => 0,
        "CapHeight" => 1000,
        "StemV" => 80,
    });
    let cid_font = pdf.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "CIDFontType2",
        "BaseFont" => Object::Name(FONT.to_vec()),
        "CIDSystemInfo" => dictionary! {
            "Registry" => Object::string_literal("Adobe"),
            "Ordering" => Object::string_literal("Identity"),
            "Supplement" => 0,
        },
        "FontDescriptor" => descriptor,
        "DW" => (ADVANCE * 1000.0) as i64,
        "CIDToGIDMap" => "Identity",
    });
    pdf.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type0",
        "BaseFont" => Object::Name(FONT.to_vec()),
        "Encoding" => "Identity-H",
        "DescendantFonts" => vec![cid_font.into()],
        "ToUnicode" => to_unicode,
    })
}

/// The page dictionary with inherited attributes filled in.
fn effective_page(pdf: &Document, page_id: ObjectId) -> Result<Dictionary, ExportError> {
    let mut page = pdf.get_dictionary(page_id).map_err(error)?.clone();
    let mut parent = page.get(b"Parent").and_then(Object::as_reference).ok();
    let mut seen = BTreeSet::new();
    while let Some(id) = parent {
        if !seen.insert(id) {
            break;
        }
        let Ok(node) = pdf.get_dictionary(id) else {
            break;
        };
        for key in INHERITED {
            if !page.has(key)
                && let Ok(value) = node.get(key)
            {
                page.set(key.to_vec(), value.clone());
            }
        }
        parent = node.get(b"Parent").and_then(Object::as_reference).ok();
    }
    Ok(page)
}

fn resolve<'a>(pdf: &'a Document, value: &'a Object) -> &'a Object {
    match value {
        Object::Reference(id) => pdf.get_object(*id).unwrap_or(value),
        other => other,
    }
}

/// `[x0, y0, x1, y1]` of the visible area.
fn page_box(pdf: &Document, page: &Dictionary) -> Option<[f32; 4]> {
    let value = page
        .get(b"CropBox")
        .or_else(|_| page.get(b"MediaBox"))
        .ok()?;
    let array = resolve(pdf, value).as_array().ok()?;
    let mut v = [0f32; 4];
    for (i, n) in array.iter().take(4).enumerate() {
        v[i] = resolve(pdf, n).as_float().ok()?;
    }
    Some([
        v[0].min(v[2]),
        v[1].min(v[3]),
        v[0].max(v[2]),
        v[1].max(v[3]),
    ])
}

/// The matrix from display space (origin at the bottom left of the page as shown, after
/// `/Rotate`) to the page's own space, and the displayed width and height.
fn display_space(page_box: [f32; 4], rotate: i64) -> ([f32; 6], f32, f32) {
    let [x0, y0, x1, y1] = page_box;
    let (w, h) = (x1 - x0, y1 - y0);
    match rotate.rem_euclid(360) {
        90 => ([0.0, 1.0, -1.0, 0.0, x1, y0], h, w),
        180 => ([-1.0, 0.0, 0.0, -1.0, x1, y1], w, h),
        270 => ([0.0, -1.0, 1.0, 0.0, x0, y1], h, w),
        _ => ([1.0, 0.0, 0.0, 1.0, x0, y0], w, h),
    }
}

/// A line of text as two-byte codes, one per Unicode code point in the Basic Multilingual Plane
/// (anything beyond becomes the replacement character).
fn hex(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 4 + 2);
    out.push('<');
    for c in text.chars() {
        let code = u32::from(c);
        let code = if code <= 0xFFFF { code } else { 0xFFFD };
        let _ = write!(out, "{code:04X}");
    }
    out.push('>');
    out
}

/// The block's words over `lines` lines of about equal length.
fn wrap(text: &str, lines: usize) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let total: usize = words.iter().map(|w| w.chars().count() + 1).sum();
    let target = total.div_ceil(lines.max(1));
    let mut out = vec![String::new()];
    for word in words {
        let current = out.last_mut().map_or(0, |l| l.chars().count());
        if current > 0 && current + word.chars().count() > target && out.len() < lines {
            out.push(String::new());
        }
        if let Some(line) = out.last_mut() {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
    }
    out.retain(|l| !l.is_empty());
    out
}

/// The content stream that sets `regions` invisibly on a page `width` × `height` (display
/// space, points).
pub(crate) fn text_layer(regions: &[TextRegion], width: f32, height: f32) -> String {
    // A region whose lines were placed is set line by line, each over its own box; with whether
    // the region reads right to left.
    let placed: Vec<(TextRegion, bool)> = regions
        .iter()
        .flat_map(|r| {
            let block = right_to_left(&r.text);
            if r.lines.is_empty() {
                vec![(r.clone(), block)]
            } else {
                r.lines
                    .iter()
                    .map(|l| TextRegion::block(l.x, l.y, l.width, l.height, l.text()))
                    .map(|line| (line, block))
                    .collect()
            }
        })
        .collect();
    let mut s = String::from("BT\n3 Tr\n");
    for (r, block) in &placed {
        let (box_w, box_h) = (r.width * width, r.height * height);
        let chars = r.text.chars().count().max(1) as f32;
        if box_w <= 0.0 || box_h <= 0.0 {
            continue;
        }
        // As many lines as make the characters roughly as wide as they are tall.
        let lines = ((chars * ADVANCE * box_h / box_w).sqrt().round() as usize).max(1);
        let lines = wrap(&r.text, lines);
        if lines.is_empty() {
            continue;
        }
        let size = box_h / lines.len() as f32;
        let top = height - r.y * height;
        let _ = writeln!(s, "/{} {size:.2} Tf", String::from_utf8_lossy(FONT));
        for (i, line) in lines.iter().enumerate() {
            let n = line.chars().count().max(1) as f32;
            let scale = 100.0 * box_w / (n * ADVANCE * size);
            let baseline = top - size * (i as f32 + 0.8);
            let _ = writeln!(
                s,
                "{scale:.1} Tz 1 0 0 1 {:.2} {baseline:.2} Tm {} Tj",
                r.x * width,
                hex(&as_seen(line, line_right_to_left(line, *block)))
            );
        }
    }
    s.push_str("ET\n");
    s
}

fn add_text_layer(
    pdf: &mut Document,
    page_id: ObjectId,
    regions: &[TextRegion],
    font: ObjectId,
) -> Result<(), ExportError> {
    let page = effective_page(pdf, page_id)?;
    let page_box = page_box(pdf, &page).ok_or_else(|| error("a page has no size"))?;
    let rotate = page.get(b"Rotate").and_then(Object::as_i64).unwrap_or(0);
    let (m, width, height) = display_space(page_box, rotate);

    // Resources: a copy for this page alone, with the font added.
    let mut resources = match page.get(b"Resources") {
        Ok(value) => resolve(pdf, value).as_dict().cloned().unwrap_or_default(),
        Err(_) => Dictionary::new(),
    };
    let mut fonts = match resources.get(b"Font") {
        Ok(value) => resolve(pdf, value).as_dict().cloned().unwrap_or_default(),
        Err(_) => Dictionary::new(),
    };
    fonts.set(FONT.to_vec(), font);
    resources.set("Font", fonts);

    // The existing content is wrapped in q … Q, so whatever state it leaves cannot shift the
    // text layer drawn after it.
    let layer = format!(
        "q\n{:.4} {:.4} {:.4} {:.4} {:.2} {:.2} cm\n{}Q\n",
        m[0],
        m[1],
        m[2],
        m[3],
        m[4],
        m[5],
        text_layer(regions, width, height)
    );
    let save = pdf.add_object(Stream::new(dictionary! {}, b"q\n".to_vec()));
    let restore = pdf.add_object(Stream::new(dictionary! {}, b"Q\n".to_vec()));
    let layer = pdf.add_object(Stream::new(dictionary! {}, layer.into_bytes()));
    let mut contents = vec![Object::Reference(save)];
    if let Ok(drawn) = page.get(b"Contents") {
        // The page's content: one stream, a list of them, or a reference to that list, which a
        // list may not hold.
        match resolve(pdf, drawn) {
            Object::Array(items) => contents.extend(items.iter().cloned()),
            _ => contents.push(drawn.clone()),
        }
    }
    contents.push(Object::Reference(restore));
    contents.push(Object::Reference(layer));
    let page = pdf
        .get_object_mut(page_id)
        .and_then(Object::as_dict_mut)
        .map_err(error)?;
    page.set("Contents", contents);
    page.set("Resources", resources);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A PDF of one page per size, in points.
    fn pdf_of(path: &std::path::Path, sizes: &[(i64, i64)]) {
        let mut pdf = Document::with_version("1.7");
        let pages = pdf.new_object_id();
        let kids: Vec<Object> = sizes
            .iter()
            .map(|&(w, h)| {
                pdf.add_object(dictionary! {
                    "Type" => "Page",
                    "Parent" => pages,
                    "MediaBox" => vec![0.into(), 0.into(), w.into(), h.into()],
                })
                .into()
            })
            .collect();
        pdf.objects.insert(
            pages,
            Object::Dictionary(dictionary! {
                "Type" => "Pages",
                "Kids" => kids,
                "Count" => i64::try_from(sizes.len()).unwrap_or(0),
            }),
        );
        let catalog = pdf.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        pdf.trailer.set("Root", catalog);
        pdf.save(path).unwrap_or_else(|e| panic!("{e}"));
    }

    #[test]
    fn a_pdf_is_measured_once_for_the_formats_written_from_it_until_it_changes() {
        let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let path = dir.path().join("registre.pdf");
        pdf_of(&path, &[(600, 800), (800, 600)]);
        let at = path.display().to_string();
        let kept = Mutex::new(None);
        let fail = |e: &dyn std::fmt::Display| error(e.to_string());

        let first = sizes_kept_in(&kept, &at, &fail).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(*first, vec![(1, (600.0, 800.0)), (2, (800.0, 600.0))]);
        let again = sizes_kept_in(&kept, &at, &fail).unwrap_or_else(|e| panic!("{e}"));
        assert!(Arc::ptr_eq(&first, &again), "the file is not read twice");

        // The file written again, with another page: its length differs, and it is read again.
        pdf_of(&path, &[(600, 800), (800, 600), (500, 500)]);
        let changed = sizes_kept_in(&kept, &at, &fail).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(changed.len(), 3);

        // Another file takes its place; a file that is not there is the format's own error.
        let other = dir.path().join("lettre.pdf");
        pdf_of(&other, &[(300, 400)]);
        let other = sizes_kept_in(&kept, &other.display().to_string(), &fail)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(*other, vec![(1, (300.0, 400.0))]);
        let missing = dir.path().join("absent.pdf").display().to_string();
        assert!(matches!(
            sizes_kept_in(&kept, &missing, &fail),
            Err(ExportError::Write { .. })
        ));
    }

    #[test]
    fn text_becomes_unicode_codes_and_lines_fit_their_box() {
        assert_eq!(hex("Aé"), "<004100E9>");
        assert_eq!(hex("ب"), "<0628>");
        assert_eq!(hex("😀"), "<FFFD>");
        let lines = wrap("Bamako le trois mai mil neuf cent cinquante-sept", 3);
        assert_eq!(lines.len(), 3);
        assert_eq!(
            lines.join(" "),
            "Bamako le trois mai mil neuf cent cinquante-sept"
        );
    }

    #[test]
    fn rotated_pages_map_display_space_back_to_the_page() {
        let (m, w, h) = display_space([0.0, 0.0, 600.0, 800.0], 90);
        assert_eq!((w, h), (800.0, 600.0));
        // The display's bottom-left corner is the page's bottom-right.
        assert_eq!((m[4], m[5]), (600.0, 0.0));
        let (_, w, h) = display_space([0.0, 0.0, 600.0, 800.0], 0);
        assert_eq!((w, h), (600.0, 800.0));
    }

    #[test]
    fn the_layer_is_invisible_text_inside_each_box() {
        let layer = text_layer(
            &[TextRegion::block(
                0.1,
                0.1,
                0.8,
                0.05,
                "Dakar, le 3 mai 1957",
            )],
            600.0,
            800.0,
        );
        assert!(layer.starts_with("BT\n3 Tr\n"));
        assert!(layer.contains(" Tf\n"));
        assert!(layer.contains("1 0 0 1 60.00 "));
        assert!(layer.ends_with("ET\n"));
    }

    #[test]
    fn placed_lines_are_each_set_over_their_own_box() {
        let word = |x: f32, y: f32, text: &str| kalamu_core::TextWord {
            x,
            y,
            width: 0.1,
            height: 0.02,
            text: text.into(),
            confidence: None,
        };
        let line = |x: f32, y: f32, words: Vec<kalamu_core::TextWord>| kalamu_core::TextLine {
            x,
            y,
            width: 0.3,
            height: 0.02,
            words,
        };
        let region = TextRegion {
            lines: vec![
                line(
                    0.1,
                    0.1,
                    vec![word(0.1, 0.1, "Dakar,"), word(0.25, 0.1, "le")],
                ),
                line(0.2, 0.5, vec![word(0.2, 0.5, "1957")]),
            ],
            ..TextRegion::block(0.1, 0.1, 0.5, 0.42, "Dakar, le\n1957")
        };
        let layer = text_layer(&[region], 600.0, 800.0);
        // One text line per placed line, each starting at its own left edge.
        assert_eq!(layer.matches(" Tm ").count(), 2);
        assert!(layer.contains("1 0 0 1 60.00 "));
        assert!(layer.contains("1 0 0 1 120.00 "));
    }

    #[test]
    fn empty_or_whitespace_regions_do_not_emit_infinite_font_size() {
        let layer = text_layer(
            &[
                TextRegion::block(0.1, 0.1, 0.8, 0.05, ""),
                TextRegion::block(0.1, 0.2, 0.8, 0.05, "   \t\n  "),
                TextRegion::block(0.1, 0.3, 0.8, 0.05, "Dakar"),
            ],
            600.0,
            800.0,
        );
        assert!(!layer.contains("inf"), "{layer}");
        assert!(!layer.contains("NaN"), "{layer}");
        assert_eq!(layer.matches(" Tf\n").count(), 1);
    }
}
