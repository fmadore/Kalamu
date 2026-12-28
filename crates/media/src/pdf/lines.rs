//! A page's text line by line, for what is looked for by its lines: a bibliography's heading.
//! The text a model is sent ([`PdfSource::page_text`]) ends a line only where the file says so
//! outright, and many files move to the next one by its place alone, as LaTeX and Word do. It is
//! also the only text there is of a scan made searchable by OCRmyPDF, which lays its words over
//! the page as a drawing of its own.

use std::collections::BTreeMap;

use lopdf::content::{Content, Operation};
use lopdf::{DEFAULT_MAX_DECOMPRESSED_SIZE, Dictionary, Document, Encoding, Object};

use super::PdfSource;

/// How far text may stand from its line, in shares of its own height, and be on it still: an
/// exponent, or the figure of a note.
const SAME_LINE: f32 = 0.7;
/// A gap between two strings, in thousandths of the text's height, read as a space.
const WORD_GAP: f32 = 180.0;
/// Drawings within drawings are read this deep, and so many of them on a page: a file can name
/// one from within itself.
const DEEPEST: u32 = 4;
const MOST_DRAWINGS: u32 = 200;

impl PdfSource {
    /// The lines of a page in the order its file writes them, words the file does not say how
    /// to read left out; empty for a page without text.
    pub fn page_lines(&self, number: u32) -> String {
        let (Ok(id), Ok(dict)) = (self.page_id(number), self.page_dict(number)) else {
            return String::new();
        };
        let limit = DEFAULT_MAX_DECOMPRESSED_SIZE;
        let content = self.doc.get_page_content_with_limit(id, limit);
        let resources = dict.get(b"Resources").ok();
        let resources = resources.and_then(|r| self.resolve_dict(r));
        let mut page = Page {
            pdf: self,
            placed: vec![IDENTITY],
            last: None,
            text: String::new(),
            drawings: MOST_DRAWINGS,
        };
        page.reads(&content.unwrap_or_default(), resources, 0);
        page.text
    }
}

/// A transformation as PDF writes it: `[a b c d e f]`.
type Matrix = [f32; 6];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// `m`, then `n`.
fn after(m: Matrix, n: Matrix) -> Matrix {
    [
        m[0] * n[0] + m[1] * n[2],
        m[0] * n[1] + m[1] * n[3],
        m[2] * n[0] + m[3] * n[2],
        m[2] * n[1] + m[3] * n[3],
        m[4] * n[0] + m[5] * n[2] + n[4],
        m[4] * n[1] + m[5] * n[3] + n[5],
    ]
}

fn matrix(numbers: &[Object]) -> Option<Matrix> {
    let mut matrix = IDENTITY;
    for (at, value) in matrix.iter_mut().enumerate() {
        *value = numbers.get(at)?.as_float().ok()?;
    }
    Some(matrix)
}

/// A page being read, and what its drawings write on it.
struct Page<'a> {
    pdf: &'a PdfSource,
    /// The page's own transformation, one for each state saved.
    placed: Vec<Matrix>,
    /// The direction and the height across it of the line written last.
    last: Option<([f32; 2], f32)>,
    text: String,
    /// How many more drawings may be read.
    drawings: u32,
}

/// How a stream writes its next words: in what font, how large, from where.
struct Writing<'a> {
    encodings: BTreeMap<&'a [u8], Encoding<'a>>,
    font: Option<Vec<u8>>,
    size: f32,
    leading: f32,
    /// Where the line begins.
    line: Matrix,
}

impl Writing<'_> {
    fn moves(&mut self, right: Option<f32>, up: Option<f32>) {
        let by = [1.0, 0.0, 0.0, 1.0, right.unwrap_or(0.0), up.unwrap_or(0.0)];
        self.line = after(by, self.line);
    }
}

impl<'a> Page<'a> {
    fn reads(&mut self, content: &[u8], resources: Option<&'a Dictionary>, deep: u32) {
        let Ok(content) = Content::decode(content) else {
            return;
        };
        let named = |kind: &[u8]| {
            resources
                .and_then(|r| r.get(kind).ok())
                .and_then(|d| self.pdf.resolve_dict(d))
        };
        let encodings = named(b"Font")
            .into_iter()
            .flat_map(Dictionary::iter)
            .filter_map(|(name, font)| {
                let font = self.pdf.resolve_dict(font)?;
                let encoding = font.get_font_encoding(&self.pdf.doc).ok()?;
                Some((name.as_slice(), encoding))
            })
            .collect();
        let drawings = named(b"XObject");
        let mut writing = Writing {
            encodings,
            font: None,
            size: 1.0,
            leading: 0.0,
            line: IDENTITY,
        };
        let saved = self.placed.len();
        for operation in &content.operations {
            if operation.operator == "Do" {
                let name = operation.operands.first().and_then(|o| o.as_name().ok());
                if let (Some(name), Some(drawings)) = (name, drawings) {
                    self.draws(drawings, name, deep);
                }
            } else {
                self.does(operation, &mut writing);
            }
        }
        self.placed.truncate(saved.max(1));
    }

    /// Reads what a drawing writes, an image nothing.
    fn draws(&mut self, drawings: &'a Dictionary, name: &[u8], deep: u32) {
        if deep >= DEEPEST || self.drawings == 0 {
            return;
        }
        let Some(form) = drawings
            .get_deref(name, &self.pdf.doc)
            .and_then(Object::as_stream)
            .ok()
            .filter(|s| {
                let kind = s.dict.get(b"Subtype").and_then(Object::as_name);
                kind.is_ok_and(|kind| kind == b"Form")
            })
        else {
            return;
        };
        self.drawings -= 1;
        let content = form.decompressed_content_with_limit(DEFAULT_MAX_DECOMPRESSED_SIZE);
        let content = content.unwrap_or_else(|_| form.content.clone());
        let resources = form.dict.get(b"Resources").ok();
        let resources = resources.and_then(|r| self.pdf.resolve_dict(r));
        let own = form.dict.get(b"Matrix").and_then(Object::as_array).ok();
        let own = own.and_then(|m| matrix(m)).unwrap_or(IDENTITY);
        self.placed.push(after(own, self.page()));
        self.reads(&content, resources, deep + 1);
        self.placed.pop();
    }

    fn does(&mut self, operation: &Operation, writing: &mut Writing) {
        let given = &operation.operands;
        let number = |at: usize| given.get(at).and_then(|o| o.as_float().ok());
        match operation.operator.as_str() {
            "q" => self.placed.push(self.page()),
            "Q" if self.placed.len() > 1 => {
                self.placed.pop();
            }
            "cm" => {
                if let (Some(matrix), Some(placed)) = (matrix(given), self.placed.last_mut()) {
                    *placed = after(matrix, *placed);
                }
            }
            "BT" => writing.line = IDENTITY,
            "Tf" => {
                writing.font = given.first().and_then(|o| o.as_name().ok()).map(Vec::from);
                writing.size = number(1).unwrap_or(1.0);
            }
            "TL" => writing.leading = number(0).unwrap_or(0.0),
            "Tm" => writing.line = matrix(given).unwrap_or(writing.line),
            "Td" => writing.moves(number(0), number(1)),
            "TD" => {
                writing.leading = -number(1).unwrap_or(0.0);
                writing.moves(number(0), number(1));
            }
            "T*" => writing.moves(None, Some(-writing.leading)),
            "Tj" | "TJ" => self.writes(given, writing),
            "'" => {
                writing.moves(None, Some(-writing.leading));
                self.writes(given, writing);
            }
            "\"" => {
                writing.moves(None, Some(-writing.leading));
                self.writes(given.get(2..).unwrap_or(&[]), writing);
            }
            _ => {}
        }
    }

    fn page(&self) -> Matrix {
        self.placed.last().copied().unwrap_or(IDENTITY)
    }

    fn writes(&mut self, words: &[Object], writing: &Writing) {
        let mut written = String::new();
        let font = writing.font.as_deref();
        if let Some(encoding) = font.and_then(|f| writing.encodings.get(f)) {
            spell(encoding, words, &mut written);
        }
        if written.trim().is_empty() {
            // A blank keeps two words apart, and moves to no line.
            self.text.push_str(&written);
            return;
        }
        let at = after(writing.line, self.page());
        let long = at[0].hypot(at[1]).max(f32::EPSILON);
        let along = [at[0] / long, at[1] / long];
        let across = at[5] * along[0] - at[4] * along[1];
        let height = (writing.size * at[2].hypot(at[3])).abs().max(1.0);
        let same = self.last.is_some_and(|(before, there)| {
            let turned = (before[0] - along[0]).abs() + (before[1] - along[1]).abs();
            turned < 0.01 && (there - across).abs() < height * SAME_LINE
        });
        if !same && !self.text.is_empty() && !self.text.ends_with('\n') {
            self.text.push('\n');
        }
        self.last = Some((along, across));
        self.text.push_str(&written);
    }
}

/// The words an operator writes: its strings, a wide gap between two of them read as a space.
fn spell(encoding: &Encoding, words: &[Object], into: &mut String) {
    for word in words {
        match word {
            Object::String(bytes, _) => {
                into.push_str(&Document::decode_text(encoding, bytes).unwrap_or_default());
            }
            Object::Array(words) => spell(encoding, words, into),
            Object::Integer(_) | Object::Real(_)
                if word.as_float().is_ok_and(|gap| gap < -WORD_GAP) && !into.ends_with(' ') =>
            {
                into.push(' ');
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use lopdf::{Dictionary, Document, Stream, dictionary};

    use crate::pdf::PdfSource;

    /// A page that writes `content`, and draws `drawn` as `/OCR`.
    fn page(content: &str, drawn: &str) -> PdfSource {
        let mut doc = Document::with_version("1.5");
        let font = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
            "Encoding" => "WinAnsiEncoding",
        });
        let fonts = dictionary! { "Font" => dictionary! { "F1" => font } };
        let form = dictionary! {
            "Type" => "XObject", "Subtype" => "Form", "Resources" => fonts.clone(),
        };
        let form = doc.add_object(Stream::new(form, drawn.as_bytes().to_vec()));
        let mut resources: Dictionary = fonts;
        resources.set("XObject", dictionary! { "OCR" => form });
        let content = doc.add_object(Stream::new(dictionary! {}, content.as_bytes().to_vec()));
        let pages = doc.new_object_id();
        let page = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages, "Contents" => content, "Resources" => resources,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
        });
        doc.objects.insert(
            pages,
            dictionary! { "Type" => "Pages", "Kids" => vec![page.into()], "Count" => 1 }.into(),
        );
        let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages });
        doc.trailer.set("Root", catalog);
        let mut bytes = Vec::new();
        doc.save_to(&mut bytes).unwrap_or_default();
        PdfSource::from_bytes(&bytes).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn a_line_ends_where_the_next_is_written_lower() {
        // As LaTeX writes a page: one block of text, each line placed from the last.
        let content = "BT /F1 12 Tf 72 700 Td [(the)-333(petition)]TJ 0 -24 Td (References) Tj \
                       0 -24 Td (Diallo, A.) Tj 60 0 Td ( 2019) Tj 5 4 Td /F1 7 Tf (a) Tj ET";
        assert_eq!(
            page(content, "").page_lines(1),
            "the petition\nReferences\nDiallo, A. 2019a"
        );
        // As a word processor does: each run placed on the page, and what turns the page over.
        let content = "q 1 0 0 -1 0 842 cm BT /F1 1 Tf 12 0 0 -12 72 100 Tm (Works) Tj ET \
                       BT /F1 1 Tf 12 0 0 -12 110 100 Tm ( cited) Tj ET \
                       BT /F1 1 Tf 12 0 0 -12 72 130 Tm (Kon\\351, S.) Tj ET Q";
        assert_eq!(page(content, "").page_lines(1), "Works cited\nKoné, S.");
    }

    #[test]
    fn a_scan_made_searchable_has_its_text() {
        // OCRmyPDF lays the words it read in a drawing of its own, over the page's image.
        let words = "BT 3 Tr /F1 10 Tf 1 0 0 1 72 700 Tm (Bibliographie) Tj \
                     1 0 0 1 72 680 Tm (Diallo, Archives et memoire, Dakar, 2019) Tj ET";
        let scan = page("q 1 0 0 1 0 0 cm /OCR Do Q", words);
        let read = "Bibliographie\nDiallo, Archives et memoire, Dakar, 2019";
        assert_eq!(scan.page_lines(1), read);
        assert_eq!(scan.page_text(1).ok().as_deref(), Some(read));
        assert!(scan.has_text(1));
        assert_eq!(page("", "").page_lines(1), "");
        // A drawing that draws itself is read once for each time it may be.
        assert_eq!(page("/OCR Do", "/OCR Do").page_lines(1), "");
    }
}
