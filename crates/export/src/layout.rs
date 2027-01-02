//! What ALTO and PAGE XML share: the pages a document's regions are written on, each measured in
//! the pixels of the image its positions refer to, the lines a block is written as, and XML
//! escaping.
//!
//! The text is the corrected view, decided before an exporter sees it: where the researcher
//! corrected a page whose engine placed each word, the engine lays the corrected words back onto
//! the words' places; where it could not, or the engine placed no word, the corrected text is one
//! block over the page (`kalamu_engine`'s export document). Both formats write the regions they
//! are given as they are.
//!
//! Positions are in pixels: those of the image for an image source, and for a PDF those of the
//! page drawn as Tesseract read it, at the resolution its result records (300 dpi, or less for
//! a very large page; 300 for results read before it was recorded). A page split into halves is
//! put back together, as in the searchable PDF.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use kalamu_core::{
    ExportDocument, ExportError, InputKind, PieceRef, Preparation, TextLine, TextRegion,
};

use crate::geometry::{BlockMarks, Drawn, PageGeometry, by_page};
use crate::searchable_pdf::pdf_page_sizes_at;

/// PDF pages are measured as drawn at this resolution when their result records none: what
/// every page was drawn at before the resolution was recorded, and what a model reading the PDF
/// itself is measured at.
pub(crate) const PDF_DPI: f32 = 300.0;

/// A page whose regions are written.
pub(crate) struct LaidPage {
    pub number: u32,
    /// The researcher's label of the page (#52), written beside its number, never in place of
    /// an identifier.
    pub label: Option<String>,
    /// Width and height in pixels, whole numbers.
    pub width: f32,
    pub height: f32,
    /// The quarter turns clockwise it was given before it was read (#53), its text running along
    /// the page once turned.
    pub turns: u8,
    /// The model's regions on the whole page, in reading order, with the researcher's boxes;
    /// none for a page read without text.
    pub regions: Vec<TextRegion>,
    /// Whose each of `regions`' boxes is, one for each.
    pub marks: Vec<BlockMarks>,
    /// The researcher's own regions, after the model's.
    pub drawn: Vec<Drawn>,
    /// When the researcher last placed a box on the page.
    pub changed: Option<kalamu_core::Timestamp>,
    /// For a PDF page, the resolution it is measured at.
    pub dpi: Option<f32>,
}

/// A document's pages as ALTO and PAGE XML write them.
pub(crate) struct Layout {
    pub pages: Vec<LaidPage>,
    /// Each PDF page's resolution, where its result records one.
    dpi: BTreeMap<u32, f32>,
    read: BTreeSet<u32>,
}

/// An error writing `format`.
pub(crate) fn error(format: &'static str) -> impl Fn(&dyn std::fmt::Display) -> ExportError {
    move |message| ExportError::Write {
        format,
        message: message.to_string(),
    }
}

impl Layout {
    /// The pages of `doc` to write in `format`: for a PDF every page read, a page that held no
    /// text included; for images, each page with text, measured in its own file. An error when
    /// the model reported no positions at all.
    pub(crate) fn of(doc: &ExportDocument, format: &'static str) -> Result<Self, ExportError> {
        let fail = error(format);
        let mut by_page = by_page(doc);
        if by_page.is_empty() {
            return Err(fail(&format!(
                "this model reported no text positions; choose Tesseract or Mistral OCR for {format}"
            )));
        }
        let layout_source = doc.layout_source();
        let dpi = page_resolutions(doc);
        let read = read_pages(doc);
        let sizes: Vec<(u32, (f32, f32), Option<f32>)> = match layout_source.kind {
            InputKind::Pdf => pdf_page_sizes_at(&layout_source.path, &fail)?
                .iter()
                .filter(|(n, _)| read.contains(n))
                .map(|&(n, (w, h))| {
                    let dpi = dpi.get(&n).copied().unwrap_or(PDF_DPI);
                    let px = |points: f32| (points / 72.0 * dpi).round();
                    (n, (px(w), px(h)), Some(dpi))
                })
                .collect(),
            // Each page measured in its own file: one image, whose pages may differ when it is a
            // TIFF, or a document of images, whose pages are files of their own sizes.
            InputKind::Image => {
                let mut measured: HashMap<&str, Vec<(f32, f32)>> = HashMap::new();
                let mut sizes = Vec::new();
                for &n in by_page.keys() {
                    let (path, frame) = layout_source
                        .page_file(n)
                        .map_or((layout_source.path.as_str(), n), |(p, frame)| {
                            (p.path.as_str(), frame)
                        });
                    if !measured.contains_key(path) {
                        measured.insert(path, image_sizes(path).map_err(|e| fail(&e))?);
                    }
                    let size = measured
                        .get(path)
                        .and_then(|sizes| sizes.get(frame.checked_sub(1)? as usize))
                        .ok_or_else(|| fail(&format!("{path} has no page {frame}")))?;
                    sizes.push((n, *size, None));
                }
                sizes
            }
            InputKind::OcrXml => {
                let imported = layout_source
                    .imported_ocr
                    .as_deref()
                    .ok_or(ExportError::Unsupported(format))?;
                let mut sizes = Vec::new();
                for page in &imported.pages {
                    if read.contains(&page.number) || by_page.contains_key(&page.number) {
                        sizes.push((
                            page.number,
                            (page.width.max(1) as f32, page.height.max(1) as f32),
                            page.dpi,
                        ));
                    }
                }
                sizes
            }
            _ => return Err(ExportError::Unsupported(format)),
        };
        let pages = sizes
            .into_iter()
            .map(|(number, (width, height), dpi)| {
                let PageGeometry {
                    regions,
                    marks,
                    drawn,
                    changed,
                } = by_page.remove(&number).unwrap_or_default();
                LaidPage {
                    number,
                    label: layout_source.page_label(&PieceRef::Page { number, half: None }),
                    width: width.round(),
                    height: height.round(),
                    turns: layout_source.preparation(number).map_or(0, |p| p.turns % 4),
                    regions,
                    marks,
                    drawn,
                    changed,
                    dpi,
                }
            })
            .collect();
        Ok(Self { pages, dpi, read })
    }

    /// Whether any page has a block the model placed whole, whose lines are estimated.
    pub(crate) fn estimated(&self) -> bool {
        self.pages.iter().any(LaidPage::estimated)
    }

    /// When the researcher last placed a box in the document; none where they placed none.
    pub(crate) fn changed(&self) -> Option<kalamu_core::Timestamp> {
        self.pages.iter().filter_map(|p| p.changed).max()
    }

    /// The note on how PDF pages are measured: `; PDF pages measured at 300 dpi`, or, where
    /// some were drawn smaller, each other resolution with its pages.
    pub(crate) fn measured(&self) -> String {
        let mut others: BTreeMap<String, Vec<u32>> = BTreeMap::new();
        for &page in &self.read {
            let value = self.dpi.get(&page).copied().unwrap_or(PDF_DPI);
            if (value - PDF_DPI).abs() > f32::EPSILON {
                others.entry(written(value)).or_default().push(page);
            }
        }
        let mut note = format!("; PDF pages measured at {} dpi", written(PDF_DPI));
        for (value, pages) in others {
            let pages: Vec<String> = pages.iter().map(u32::to_string).collect();
            let label = if pages.len() == 1 { "page" } else { "pages" };
            note.push_str(&format!(", {label} {} at {value} dpi", pages.join(", ")));
        }
        note
    }
}

impl LaidPage {
    /// The lines block `b` of the model's is written as, and whether they are estimated: the
    /// engine's own; for a block placed whole, the lines its shape on this page holds
    /// ([`TextRegion::estimated_lines`]), the same the review draws; or those the review drew,
    /// written into the block to keep a box the researcher gave one of them.
    pub(crate) fn lines(&self, b: usize) -> (Vec<TextLine>, bool) {
        let Some(region) = self.regions.get(b) else {
            return (Vec::new(), false);
        };
        if region.lines.is_empty() {
            (self.estimate(region), true)
        } else {
            let estimated = self.marks.get(b).is_some_and(|m| m.estimated);
            (region.lines.clone(), estimated)
        }
    }

    /// The lines a block placed whole holds on this page: one of the model's, or a region of the
    /// researcher's own. On a page turned before it was read they are estimated along the page as
    /// it was read, then put back where they lie on this one.
    pub(crate) fn estimate(&self, region: &TextRegion) -> Vec<TextLine> {
        let aspect = self.height / self.width;
        if self.turns == 0 {
            return region.estimated_lines(aspect);
        }
        let turned_back = |region: &TextRegion, turns: u8| {
            let by = Preparation {
                turns,
                ..Preparation::default()
            };
            region.onto_photograph(None, Some(&by))
        };
        // Turned back by what is left of a whole turn, the region lies as it was read.
        let mut read = turned_back(region, 4 - self.turns);
        read.lines = read.estimated_lines(match self.turns {
            2 => aspect,
            _ => aspect.recip(),
        });
        turned_back(&read, self.turns).lines
    }

    /// The marks of block `b`, none where the researcher had no hand in it.
    pub(crate) fn marks(&self, b: usize) -> Option<&BlockMarks> {
        self.marks.get(b)
    }

    /// Whether a block the model placed whole is on the page, its lines estimated.
    pub(crate) fn estimated(&self) -> bool {
        self.regions
            .iter()
            .zip(&self.marks)
            .any(|(r, m)| r.lines.is_empty() || m.estimated)
    }

    /// Whether the researcher placed any box on the page.
    pub(crate) fn researcher(&self) -> bool {
        !self.drawn.is_empty()
            || self
                .marks
                .iter()
                .any(|m| m.block.is_some() || !m.lines.is_empty() || !m.words.is_empty())
    }
}

/// The pages read, a page that held no text included; not those a sample left out.
fn read_pages(doc: &ExportDocument) -> BTreeSet<u32> {
    doc.parts
        .iter()
        .filter_map(|p| match p.piece {
            PieceRef::Page { number, .. } => Some(number),
            _ => None,
        })
        .collect()
}

/// The resolution each page was drawn at, where its result records one; for a page split into
/// halves, that of its first half.
fn page_resolutions(doc: &ExportDocument) -> BTreeMap<u32, f32> {
    let mut dpi = BTreeMap::new();
    for part in &doc.parts {
        if let (PieceRef::Page { number, .. }, Some(drawn)) = (&part.piece, part.drawn_dpi) {
            dpi.entry(*number).or_insert(drawn);
        }
    }
    dpi
}

/// A resolution as written: two decimals at most, `300` rather than `300.00`.
pub(crate) fn written(dpi: f32) -> String {
    let text = format!("{dpi:.2}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The width and height of each page of an image as a model is shown it: a TIFF's pages as
/// stored, each of its own size, and any other image's one page after its EXIF orientation.
fn image_sizes(path: &str) -> Result<Vec<(f32, f32)>, Box<dyn std::error::Error>> {
    use image::ImageDecoder;
    let reader = image::ImageReader::open(path)?.with_guessed_format()?;
    if reader.format() == Some(image::ImageFormat::Tiff) {
        let mut decoder = tiff::decoder::Decoder::new(reader.into_inner())?;
        let mut sizes = Vec::new();
        loop {
            let (w, h) = decoder.dimensions()?;
            sizes.push((w as f32, h as f32));
            if !decoder.more_images() {
                return Ok(sizes);
            }
            decoder.next_image()?;
        }
    }
    let mut decoder = reader.into_decoder()?;
    let (w, h) = decoder.dimensions();
    let turned = decoder.orientation().is_ok_and(|o| {
        use image::metadata::Orientation::*;
        matches!(o, Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH)
    });
    Ok(vec![if turned {
        (h as f32, w as f32)
    } else {
        (w as f32, h as f32)
    }])
}

/// Text escaped for an XML attribute: line breaks and tabs become spaces, and characters XML
/// 1.0 forbids are dropped.
pub(crate) fn esc(text: &str) -> String {
    escape(text, false)
}

/// Text escaped for an XML element's content: line breaks are kept (`\r\n` and `\r` as `\n`),
/// and characters XML 1.0 forbids are dropped.
pub(crate) fn esc_content(text: &str) -> String {
    escape(&text.replace("\r\n", "\n"), true)
}

/// Whether XML 1.0 may hold `c`: not a control character but a tab or a line's end (a form feed
/// between two pages of a text file is one), nor the two code points that are no character.
pub(crate) fn xml_allows(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r') || !((c as u32) < 0x20 || matches!(c, '\u{FFFE}' | '\u{FFFF}'))
}

fn escape(text: &str, content: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' | '\t' if content => out.push(c),
            '\r' if content => out.push('\n'),
            '\t' | '\n' | '\r' => out.push(' '),
            c if !xml_allows(c) => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A photograph turned before it was read: a block's first line lies where its reading began.
    #[test]
    fn lines_run_along_the_page_as_it_was_read() {
        let block = TextRegion::block(0.25, 0.25, 0.5, 0.5, "Dakar\nKita");
        for (turns, first) in [
            (0, [0.25, 0.25, 0.5, 0.25]),
            (1, [0.25, 0.25, 0.25, 0.5]),
            (2, [0.25, 0.5, 0.5, 0.25]),
            (3, [0.5, 0.25, 0.25, 0.5]),
        ] {
            let page = LaidPage {
                number: 1,
                label: None,
                width: 1_200.0,
                height: 800.0,
                turns,
                regions: vec![block.clone()],
                marks: vec![BlockMarks::default()],
                drawn: Vec::new(),
                changed: None,
                dpi: None,
            };
            let (lines, estimated) = page.lines(0);
            assert!(estimated);
            let words: Vec<String> = lines.iter().map(TextLine::text).collect();
            assert_eq!(words, ["Dakar", "Kita"]);
            let l = &lines[0];
            assert_eq!(
                [l.x, l.y, l.width, l.height],
                first,
                "{turns} quarter turns"
            );
        }
    }

    #[test]
    fn text_is_escaped_for_xml() {
        assert_eq!(esc("a < b & \"c\"\u{1}"), "a &lt; b &amp; &quot;c&quot;");
        assert_eq!(esc("a\nb"), "a b");
        assert_eq!(esc_content("a\r\nb\u{FFFF}\u{0}"), "a\nb");
    }
}
