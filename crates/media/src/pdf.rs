use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kalamu_core::PageHalf;
use lopdf::{Dictionary, Document, Object, ObjectId};

use crate::MediaError;
use crate::region::region_box;

mod lines;

/// Page attributes a page inherits from its ancestors in the page tree when it does not set
/// them itself (PDF 1.7, 7.7.3.4).
const INHERITED: &[&[u8]] = &[b"Resources", b"MediaBox", b"CropBox", b"Rotate"];

/// Keys not copied into a single-page PDF: they point back into the rest of the document (links,
/// article threads, the page tree), and the model does not need them.
const SKIPPED: &[&[u8]] = &[b"Parent", b"P", b"Annots", b"B", b"StructParents", b"Dest"];

/// A PDF parsed once; pages are cut out on demand.
pub struct PdfSource {
    doc: Document,
    pages: BTreeMap<u32, ObjectId>,
    /// The file, when opened from one, for sending the whole document (summaries).
    path: Option<std::path::PathBuf>,
}

impl PdfSource {
    pub fn open(path: &Path) -> Result<Self, MediaError> {
        let bytes = std::fs::read(path).map_err(|e| MediaError::Read {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let mut pdf = Self::from_bytes(&bytes)?;
        pdf.path = Some(path.to_path_buf());
        Ok(pdf)
    }

    /// The whole file as it is, for providers that read a complete document.
    pub fn whole(&self) -> Result<Vec<u8>, MediaError> {
        let path = self
            .path
            .as_ref()
            .ok_or_else(|| MediaError::Pdf("not opened from a file".into()))?;
        std::fs::read(path).map_err(|e| MediaError::Read {
            path: path.display().to_string(),
            message: e.to_string(),
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self, MediaError> {
        let doc = Document::load_mem(bytes).map_err(|e| match e {
            lopdf::Error::Decryption(_) | lopdf::Error::InvalidPassword => MediaError::Encrypted,
            other => MediaError::Pdf(other.to_string()),
        })?;
        if doc.is_encrypted() {
            return Err(MediaError::Encrypted);
        }
        let pages = doc.get_pages();
        Ok(Self {
            doc,
            pages,
            path: None,
        })
    }

    pub fn page_count(&self) -> u32 {
        self.pages.len() as u32
    }

    fn page_id(&self, number: u32) -> Result<ObjectId, MediaError> {
        self.pages
            .get(&number)
            .copied()
            .ok_or_else(|| MediaError::NoSuchPage(number.to_string()))
    }

    /// The page dictionary with inherited attributes filled in.
    fn page_dict(&self, number: u32) -> Result<Dictionary, MediaError> {
        let id = self.page_id(number)?;
        let mut page = self
            .doc
            .get_dictionary(id)
            .map_err(|e| MediaError::Pdf(e.to_string()))?
            .clone();
        let mut parent = page.get(b"Parent").and_then(Object::as_reference).ok();
        let mut seen = BTreeSet::new();
        while let Some(pid) = parent {
            if !seen.insert(pid) {
                break;
            }
            let Ok(node) = self.doc.get_dictionary(pid) else {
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

    /// `[x0, y0, x1, y1]` of the visible area, in points.
    fn page_box(&self, page: &Dictionary) -> Option<[f32; 4]> {
        let value = page
            .get(b"CropBox")
            .or_else(|_| page.get(b"MediaBox"))
            .ok()?;
        let value = match value {
            Object::Reference(id) => self.doc.get_object(*id).ok()?,
            other => other,
        };
        let array = value.as_array().ok()?;
        let mut out = [0f32; 4];
        for (i, v) in array.iter().take(4).enumerate() {
            out[i] = v.as_float().ok()?;
        }
        Some([
            out[0].min(out[2]),
            out[1].min(out[3]),
            out[0].max(out[2]),
            out[1].max(out[3]),
        ])
    }

    fn rotation(page: &Dictionary) -> i64 {
        page.get(b"Rotate")
            .and_then(Object::as_i64)
            .map(|r| r.rem_euclid(360))
            .unwrap_or(0)
    }

    /// Width and height as displayed, after rotation, in points.
    pub fn display_size(&self, number: u32) -> Option<(f32, f32)> {
        let page = self.page_dict(number).ok()?;
        let [x0, y0, x1, y1] = self.page_box(&page)?;
        let (w, h) = (x1 - x0, y1 - y0);
        Some(if Self::rotation(&page) % 180 == 90 {
            (h, w)
        } else {
            (w, h)
        })
    }

    /// Wider than tall by enough to be two pages side by side.
    pub fn is_spread(&self, number: u32) -> bool {
        self.display_size(number)
            .is_some_and(|(w, h)| h > 0.0 && w / h > crate::checks::SPREAD_RATIO)
    }

    /// The highest image resolution on the page, in dots per inch, from image sizes only.
    pub fn image_dpi(&self, number: u32) -> Option<u32> {
        let page = self.page_dict(number).ok()?;
        let (width_pt, _) = self.display_size(number)?;
        let resources = self.resolve_dict(page.get(b"Resources").ok()?)?;
        let xobjects = self.resolve_dict(resources.get(b"XObject").ok()?)?;
        let mut widest = 0i64;
        for (_, value) in xobjects.iter() {
            let Ok(id) = value.as_reference() else {
                continue;
            };
            let Ok(Object::Stream(stream)) = self.doc.get_object(id) else {
                continue;
            };
            let is_image = stream
                .dict
                .get(b"Subtype")
                .and_then(Object::as_name)
                .is_ok_and(|n| n == b"Image");
            if is_image {
                let w = stream
                    .dict
                    .get(b"Width")
                    .and_then(Object::as_i64)
                    .unwrap_or(0);
                widest = widest.max(w);
            }
        }
        (widest > 0 && width_pt > 0.0).then_some((widest as f32 / (width_pt / 72.0)) as u32)
    }

    /// The text layer of one page, as the PDF stores it; empty for a scan without one.
    pub fn page_text(&self, number: u32) -> Result<String, MediaError> {
        self.page_id(number)?;
        let text = self.doc.extract_text(&[number]);
        // The words a scan was given may lie in a drawing over it (OCRmyPDF).
        if text.as_ref().is_ok_and(|t| t.trim().is_empty()) {
            return Ok(self.page_lines(number).trim().to_string());
        }
        text.map(|t| t.trim().to_string())
            .map_err(|e| MediaError::Pdf(e.to_string()))
    }

    /// Whether the page already carries extractable text.
    pub fn has_text(&self, number: u32) -> bool {
        self.page_text(number)
            .is_ok_and(|t| t.chars().filter(|c| c.is_alphanumeric()).count() > 40)
    }

    /// Whether the page draws many vector paths (typical of fonts converted to outlines / letters
    /// drawn as shapes rather than a text layer, #480). A plain border or simple table grid stays
    /// well below these counts.
    pub(crate) fn has_drawn_text_shapes(&self, number: u32) -> bool {
        let Ok(page_id) = self.page_id(number) else {
            return false;
        };
        let bytes = self.doc.get_page_content(page_id);
        let Ok(content) = lopdf::content::Content::decode(&bytes) else {
            return false;
        };
        let mut path_ops = 0usize;
        let mut paint_ops = 0usize;
        for op in &content.operations {
            match op.operator.as_str() {
                "m" | "l" | "c" | "v" | "y" => path_ops += 1,
                "f" | "f*" | "F" | "B" | "B*" | "S" | "s" => paint_ops += 1,
                _ => {}
            }
            if path_ops >= 120 && paint_ops >= 15 {
                return true;
            }
        }
        false
    }

    /// How many pages carry a text layer of small print in columns (more than
    /// [`kalamu_core::DENSE_PAGE_WORDS`] words, a newspaper's), counted on the first pages, as
    /// the input checks sample them, and scaled to the whole document.
    pub fn dense_pages(&self) -> u32 {
        let pages = self.page_count();
        let sampled = pages.min(crate::checks::SAMPLE);
        if sampled == 0 {
            return 0;
        }
        let dense = (1..=sampled)
            .filter(|&n| {
                self.doc.extract_text(&[n]).is_ok_and(|t| {
                    t.split_whitespace()
                        .filter(|w| w.chars().any(char::is_alphanumeric))
                        .count()
                        > kalamu_core::DENSE_PAGE_WORDS
                })
            })
            .count() as u32;
        (f64::from(dense) * f64::from(pages) / f64::from(sampled)).round() as u32
    }

    fn resolve_dict<'a>(&'a self, value: &'a Object) -> Option<&'a Dictionary> {
        match value {
            Object::Dictionary(d) => Some(d),
            Object::Reference(id) => self.doc.get_dictionary(*id).ok(),
            _ => None,
        }
    }

    /// A standalone PDF holding whole pages `first..=last`, in order, for a model that reads
    /// several pages in one call.
    pub fn pages_pdf(&self, first: u32, last: u32) -> Result<Vec<u8>, MediaError> {
        if first > last {
            return Err(MediaError::NoSuchPage(format!("{first}-{last}")));
        }
        let pages: Vec<_> = (first..=last).map(|number| (number, None)).collect();
        self.chosen_pages_pdf(&pages)
    }

    /// A standalone PDF holding the given pages, or halves of spreads, in the order given: a
    /// document unit's pages, which need not follow each other (an article continued on page
    /// 8). The same page may come twice, as its two halves.
    pub fn chosen_pages_pdf(
        &self,
        chosen: &[(u32, Option<PageHalf>)],
    ) -> Result<Vec<u8>, MediaError> {
        if chosen.is_empty() {
            return Err(MediaError::NoSuchPage(String::new()));
        }
        let mut pages = Vec::new();
        for &(number, half) in chosen {
            let page_id = self.page_id(number)?;
            let mut page = self.page_dict(number)?;
            for key in SKIPPED {
                page.remove(key);
            }
            if let Some(half) = half
                && let Some(bounds) = self.page_box(&page)
            {
                let cut = half_box(bounds, Self::rotation(&page), half);
                let array =
                    Object::Array(cut.iter().map(|v| Object::Real(f64::from(*v))).collect());
                page.set("MediaBox", array.clone());
                page.set("CropBox", array);
            }
            pages.push((page_id, page));
        }
        let ids: BTreeSet<ObjectId> = pages.iter().map(|(id, _)| *id).collect();
        let mut keep = BTreeSet::new();
        let mut stack: Vec<ObjectId> = Vec::new();
        for (_, page) in &pages {
            collect_refs(&Object::Dictionary(page.clone()), &mut stack);
        }
        while let Some(id) = stack.pop() {
            if ids.contains(&id) || !keep.insert(id) {
                continue;
            }
            if let Ok(object) = self.doc.get_object(id) {
                collect_refs(object, &mut stack);
            }
        }
        let mut out = Document::with_version(self.doc.version.clone());
        for id in &keep {
            if let Ok(object) = self.doc.get_object(*id) {
                out.objects.insert(*id, strip(object.clone()));
            }
        }
        out.max_id = self.doc.max_id;
        let pages_id = out.new_object_id();
        let count = pages.len() as i64;
        let mut kids = Vec::new();
        let mut placed = BTreeSet::new();
        for (page_id, mut page) in pages {
            page.set("Parent", Object::Reference(pages_id));
            // The second half of a spread is a second page object over the same contents.
            let id = if placed.insert(page_id) {
                page_id
            } else {
                out.new_object_id()
            };
            out.objects.insert(id, Object::Dictionary(page));
            kids.push(Object::Reference(id));
        }
        out.objects.insert(
            pages_id,
            Object::Dictionary(Dictionary::from_iter([
                ("Type", Object::Name(b"Pages".to_vec())),
                ("Kids", Object::Array(kids)),
                ("Count", Object::Integer(count)),
            ])),
        );
        let catalog_id = out.add_object(Dictionary::from_iter([
            ("Type", Object::Name(b"Catalog".to_vec())),
            ("Pages", Object::Reference(pages_id)),
        ]));
        out.trailer.set("Root", Object::Reference(catalog_id));
        let mut bytes = Vec::new();
        out.save_to(&mut bytes)
            .map_err(|e| MediaError::Pdf(e.to_string()))?;
        Ok(bytes)
    }

    /// A standalone PDF holding one page, or one half of a spread.
    pub fn page_pdf(&self, number: u32, half: Option<PageHalf>) -> Result<Vec<u8>, MediaError> {
        self.one_page_pdf(number, half, None)
            .map(|(bytes, _)| bytes)
    }

    /// A standalone PDF holding the part of a page, or of one half of a spread, that the
    /// fractions `[left, top, right, bottom]` of it as shown cover: its boxes narrowed to that
    /// part, as a half's are, so it is drawn alone. Returns it with the part's width and height
    /// in points, as shown.
    pub(crate) fn region_pdf(
        &self,
        number: u32,
        half: Option<PageHalf>,
        fractions: [f32; 4],
    ) -> Result<(Vec<u8>, (f32, f32)), MediaError> {
        let (bytes, cut) = self.one_page_pdf(number, half, Some(fractions))?;
        let [x0, y0, x1, y1] =
            cut.ok_or_else(|| MediaError::Pdf("the page has no size to cut a region from".into()))?;
        let (w, h) = (x1 - x0, y1 - y0);
        let rotation = Self::rotation(&self.page_dict(number)?);
        Ok((bytes, if rotation % 180 == 90 { (h, w) } else { (w, h) }))
    }

    /// One page, cut to a half and then to a region of what remains when asked; returns the
    /// box it was cut to, if any.
    fn one_page_pdf(
        &self,
        number: u32,
        half: Option<PageHalf>,
        region: Option<[f32; 4]>,
    ) -> Result<(Vec<u8>, Option<[f32; 4]>), MediaError> {
        let page_id = self.page_id(number)?;
        let mut page = self.page_dict(number)?;
        for key in SKIPPED {
            page.remove(key);
        }

        // Everything the page refers to, transitively, except back-references into the tree.
        let mut keep = BTreeSet::new();
        let mut stack: Vec<ObjectId> = Vec::new();
        collect_refs(&Object::Dictionary(page.clone()), &mut stack);
        while let Some(id) = stack.pop() {
            if id == page_id || !keep.insert(id) {
                continue;
            }
            if let Ok(object) = self.doc.get_object(id) {
                collect_refs(object, &mut stack);
            }
        }

        let mut out = Document::with_version(self.doc.version.clone());
        for id in &keep {
            if let Ok(object) = self.doc.get_object(*id) {
                out.objects.insert(*id, strip(object.clone()));
            }
        }
        out.max_id = self.doc.max_id;
        let pages_id = out.new_object_id();

        let rotation = Self::rotation(&page);
        let cut = self.page_box(&page).and_then(|bounds| {
            let bounds = half.map_or(bounds, |half| half_box(bounds, rotation, half));
            let bounds = region.map_or(bounds, |r| region_box(bounds, rotation, r));
            (half.is_some() || region.is_some()).then_some(bounds)
        });
        if let Some(cut) = cut {
            let array = Object::Array(cut.iter().map(|v| Object::Real(f64::from(*v))).collect());
            page.set("MediaBox", array.clone());
            page.set("CropBox", array);
        }
        page.set("Parent", Object::Reference(pages_id));
        out.objects.insert(page_id, Object::Dictionary(page));
        out.objects.insert(
            pages_id,
            Object::Dictionary(Dictionary::from_iter([
                ("Type", Object::Name(b"Pages".to_vec())),
                ("Kids", Object::Array(vec![Object::Reference(page_id)])),
                ("Count", Object::Integer(1)),
            ])),
        );
        let catalog_id = out.add_object(Dictionary::from_iter([
            ("Type", Object::Name(b"Catalog".to_vec())),
            ("Pages", Object::Reference(pages_id)),
        ]));
        out.trailer.set("Root", Object::Reference(catalog_id));
        let mut bytes = Vec::new();
        out.save_to(&mut bytes)
            .map_err(|e| MediaError::Pdf(e.to_string()))?;
        Ok((bytes, cut))
    }
}

/// Removes back-references from copied objects so they cannot pull in other pages.
fn strip(object: Object) -> Object {
    match object {
        Object::Dictionary(mut d) => {
            d.remove(b"Parent");
            d.remove(b"P");
            Object::Dictionary(d)
        }
        other => other,
    }
}

fn collect_refs(object: &Object, out: &mut Vec<ObjectId>) {
    match object {
        Object::Reference(id) => out.push(*id),
        Object::Array(items) => items.iter().for_each(|o| collect_refs(o, out)),
        Object::Dictionary(d) => {
            for (key, value) in d.iter() {
                if !SKIPPED.contains(&key.as_slice()) {
                    collect_refs(value, out);
                }
            }
        }
        Object::Stream(s) => {
            for (key, value) in s.dict.iter() {
                if !SKIPPED.contains(&key.as_slice()) {
                    collect_refs(value, out);
                }
            }
        }
        _ => {}
    }
}

/// The half of a page box that appears on the given side of the screen, given the page's
/// rotation (clockwise, in degrees).
fn half_box([x0, y0, x1, y1]: [f32; 4], rotation: i64, half: PageHalf) -> [f32; 4] {
    let (xm, ym) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let left = half == PageHalf::Left;
    match (rotation, left) {
        (90, true) | (270, false) => [x0, y0, x1, ym],
        (90, false) | (270, true) => [x0, ym, x1, y1],
        (180, true) => [xm, y0, x1, y1],
        (180, false) => [x0, y0, xm, y1],
        (_, true) => [x0, y0, xm, y1],
        (_, false) => [xm, y0, x1, y1],
    }
}

/// A small PDF with the given page sizes, for tests here and in other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_pdf(pages: &[(f32, f32)], text: bool) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{Stream, dictionary};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let font_id = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let resources_id = doc.add_object(dictionary! {
        "Font" => dictionary! { "F1" => font_id },
    });
    let mut kids = Vec::new();
    for (i, (w, h)) in pages.iter().enumerate() {
        let mut ops = Vec::new();
        if text {
            ops = vec![
                Operation::new("BT", vec![]),
                Operation::new("Tf", vec!["F1".into(), 12.into()]),
                Operation::new("Td", vec![72.into(), 720.into()]),
                Operation::new(
                    "Tj",
                    vec![Object::string_literal(format!(
                        "Page {} of the Bulletin de l'Afrique occidentale francaise, Dakar.",
                        i + 1
                    ))],
                ),
                Operation::new("ET", vec![]),
            ];
        }
        let content = Content { operations: ops };
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            content.encode().unwrap_or_default(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(f64::from(*w)), Object::Real(f64::from(*h))],
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    // Resources on the tree node, inherited by every page.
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

/// A PDF of scanned pages, for tests here and in other crates: each a picture filling its page,
/// a tenth of an inch to 15 pixels, with the `/Rotate` given.
#[cfg(any(test, feature = "test-support"))]
pub fn scanned_pdf(pages: &[(image::GrayImage, i64)]) -> Vec<u8> {
    use lopdf::content::{Content, Operation};
    use lopdf::{Stream, dictionary};

    let mut doc = Document::with_version("1.5");
    let pages_id = doc.new_object_id();
    let mut kids = Vec::new();
    for (picture, rotate) in pages {
        let (w, h) = picture.dimensions();
        let mut jpeg = Vec::new();
        let _ =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 85).encode_image(picture);
        let picture_id = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(w),
                "Height" => i64::from(h), "ColorSpace" => "DeviceGray", "BitsPerComponent" => 8,
                "Filter" => "DCTDecode",
            },
            jpeg,
        ));
        let (w, h) = (f64::from(w) * 0.48, f64::from(h) * 0.48);
        let content = Content {
            operations: vec![
                Operation::new("cm", [w, 0.0, 0.0, h, 0.0, 0.0].map(Object::Real).to_vec()),
                Operation::new("Do", vec!["Scan".into()]),
            ],
        };
        let content_id = doc.add_object(Stream::new(
            dictionary! {},
            content.encode().unwrap_or_default(),
        ));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(w), Object::Real(h)],
            "Rotate" => *rotate,
            "Resources" => dictionary! { "XObject" => dictionary! { "Scan" => picture_id } },
            "Contents" => content_id,
        });
        kids.push(Object::Reference(page_id));
    }
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages", "Kids" => kids, "Count" => pages.len() as i64,
        }),
    );
    let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog_id);
    let mut out = Vec::new();
    let _ = doc.save_to(&mut out);
    out
}
