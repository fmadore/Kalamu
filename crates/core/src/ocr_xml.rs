//! PAGE XML (2013 and 2019 schemas) and ALTO XML (v2–v4) read offline as placed extractions
//! (#699): Kraken / eScriptorium, Transkribus, or digital libraries (Gallica, e-rara, Chronicling
//! America).
//!
//! Coordinates are normalised to fractions (0 to 1) of each page's own width and height, measured
//! from its top-left corner, matching [`crate::TextRegion`]. Reading order, per-word confidence,
//! page labels (`PRINTED_IMG_NR` / `MetadataItem`), creator/tool metadata and script direction
//! are preserved; unavoidable format losses (curved baselines or non-rectangular polygons
//! simplified to rectangles, line-level text without word boxes, non-pixel measurement units) are
//! recorded transparently as [`OcrXmlNote`]s rather than dropped silently.
//!
//! Malformed XML, unsupported root elements, missing or non-positive page dimensions, or
//! malformed coordinates return [`OcrXmlRefused`] naming the offending element and 1-based line.

mod alto;
mod imported;
mod page;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

use std::collections::BTreeMap;
use std::fmt;

use quick_xml::NsReader;
use quick_xml::events::{BytesStart, Event};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::alphabets::{Alphabet, main_alphabet};
use crate::direction::{line_right_to_left, places, right_to_left};
use crate::text_reading::{self, TextReading};
use crate::{LanguageCode, TextLine, TextRegion, TextWord};

pub use imported::{ImportedOcr, ImportedOcrPage, OcrXmlCount, ScanDoubt};

/// Which XML standard an imported extraction came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum OcrXmlFormat {
    PageXml,
    AltoXml,
}

impl OcrXmlFormat {
    /// The name the format goes by.
    pub fn name(self) -> &'static str {
        match self {
            Self::PageXml => "PAGE XML",
            Self::AltoXml => "ALTO XML",
        }
    }
}

/// What an [`OcrXmlNote`] reports about an imported file. None keeps a file from being imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum OcrXmlMatter {
    /// Non-rectangular polygons simplified to axis-aligned bounding boxes.
    PolygonsSimplified,
    /// Baselines present in the XML were omitted because Kalamu stores rectangular boxes.
    BaselinesOmitted,
    /// Lines carried text without word-level boxes; words were spaced along each line's box.
    WordsEstimated,
    /// Regions carried block-level text with no `<TextLine>` elements.
    RegionOnlyText,
    /// ALTO used non-pixel units (`mm10` or `inch1200`); normalised to page fractions.
    NonPixelUnits,
    /// Pages held no text regions or text.
    EmptyPages,
}

/// A warning or format-loss note recorded while reading a PAGE or ALTO XML file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlNote {
    pub about: OcrXmlMatter,
    /// How many elements (or pages, for `EmptyPages` / `NonPixelUnits`) it applies to.
    pub count: u32,
    /// First affected page numbers (1-based), up to a few examples.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<u32>>")]
    pub pages: Vec<u32>,
}

/// Why a file given as PAGE or ALTO XML could not be read: names the element and 1-based line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlRefused {
    /// 1-based line number in the XML file where reading failed.
    pub line: u32,
    /// Local name of the offending XML element, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub element: Option<String>,
    pub message: String,
}

impl OcrXmlRefused {
    pub(crate) fn at(
        bytes: &[u8],
        byte_offset: u64,
        element: Option<&str>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            line: line_number(bytes, byte_offset),
            element: element.map(str::to_string),
            message: message.into(),
        }
    }
}

impl fmt::Display for OcrXmlRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.element {
            Some(el) => write!(f, "line {} (<{el}>): {}", self.line, self.message),
            None => write!(f, "line {}: {}", self.line, self.message),
        }
    }
}

impl std::error::Error for OcrXmlRefused {}

/// One page parsed from a PAGE or ALTO XML file.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrXmlPage {
    /// 1-based page number within this file.
    pub number: u32,
    /// Page width in the XML's coordinate units (rounded to at least 1).
    pub width: u32,
    /// Page height in the XML's coordinate units (rounded to at least 1).
    pub height: u32,
    /// Resolution reported by the XML, when given (`imageXResolution` in PAGE XML, or `inch1200`).
    pub dpi: Option<f32>,
    /// Printed page number or label (`PRINTED_IMG_NR` in ALTO, `MetadataItem name="page label"` in PAGE).
    pub label: Option<String>,
    /// Source image or PDF filename named by the XML (`imageFilename` / `sourceImageInformation/fileName`).
    pub image_filename: Option<String>,
    /// Explicit reading direction reported by the XML, if any (`left-to-right`, `right-to-left`, …).
    pub reading_direction: Option<String>,
    /// Full page text: regions separated by blank lines, lines by `\n`.
    pub text: String,
    /// Placed text regions in reading order, coordinates in [0, 1] fractions.
    pub regions: Vec<TextRegion>,
    pub region_count: u32,
    pub line_count: u32,
    pub word_count: u32,
}

/// A parsed PAGE or ALTO XML file.
#[derive(Debug, Clone, PartialEq)]
pub struct OcrXmlDocument {
    pub format: OcrXmlFormat,
    /// Detected schema/version tag (e.g. `"2019-07-15"`, `"2013-07-15"`, `"v4"`, `"v3"`, `"v2"`).
    pub schema_version: Option<String>,
    pub read_as: TextReading,
    /// Creator or tool reported in `<Metadata>/<Creator>` or ALTO `<Processing>/<OCRProcessing>`.
    pub creator: Option<String>,
    /// Creation timestamp string from `<Metadata>/<Created>` or ALTO `<processingDateTime>`.
    pub created: Option<String>,
    /// Languages declared inside the XML (ISO codes, deduplicated).
    pub languages: Vec<LanguageCode>,
    /// Whether explicit `<ReadingOrder>` or `readingOrder` custom indices were present.
    pub explicit_reading_order: bool,
    pub pages: Vec<OcrXmlPage>,
    pub notes: Vec<OcrXmlNote>,
}

/// Summary of one page shown in a pre-import preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlPageInfo {
    pub number: u32,
    pub width: u32,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_filename: Option<String>,
    pub regions: u32,
    pub lines: u32,
}

/// What the researcher checks before importing a PAGE or ALTO XML file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlPreview {
    pub format: OcrXmlFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub schema_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created: Option<String>,
    pub pages: u32,
    pub regions: u32,
    pub lines: u32,
    pub words: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub first_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub last_line: Option<String>,
    pub right_to_left: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub script: Option<Alphabet>,
    /// Whether explicit reading order was declared (`"explicit"`) or document order (`"document"`).
    pub reading_order: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<LanguageCode>>")]
    pub languages: Vec<LanguageCode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub image_filenames: Vec<String>,
    pub page_info: Vec<OcrXmlPageInfo>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<OcrXmlNote>>")]
    pub notes: Vec<OcrXmlNote>,
}

impl OcrXmlDocument {
    /// Builds the pre-import preview shown to the researcher.
    pub fn preview(&self) -> OcrXmlPreview {
        let mut regions = 0u32;
        let mut lines = 0u32;
        let mut words = 0u32;
        let mut first_line: Option<String> = None;
        let mut last_line: Option<String> = None;
        let mut all_text = String::new();
        let mut image_filenames: Vec<String> = Vec::new();
        let mut page_info = Vec::with_capacity(self.pages.len());
        let mut explicit_rtl = false;

        for p in &self.pages {
            regions = regions.saturating_add(p.region_count);
            lines = lines.saturating_add(p.line_count);
            words = words.saturating_add(p.word_count);
            if p.reading_direction
                .as_deref()
                .is_some_and(|d| d.eq_ignore_ascii_case("right-to-left"))
            {
                explicit_rtl = true;
            }
            if let Some(name) = &p.image_filename
                && !name.is_empty()
                && !image_filenames.contains(name)
            {
                image_filenames.push(name.clone());
            }
            for line in p.text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                if first_line.is_none() {
                    first_line = Some(line.to_string());
                }
                last_line = Some(line.to_string());
            }
            if !p.text.is_empty() {
                if !all_text.is_empty() {
                    all_text.push('\n');
                }
                all_text.push_str(&p.text);
            }
            page_info.push(OcrXmlPageInfo {
                number: p.number,
                width: p.width,
                height: p.height,
                label: p.label.clone(),
                image_filename: p.image_filename.clone(),
                regions: p.region_count,
                lines: p.line_count,
            });
        }

        let script = main_alphabet(&all_text);
        let rtl = explicit_rtl || right_to_left(&all_text);

        OcrXmlPreview {
            format: self.format,
            schema_version: self.schema_version.clone(),
            creator: self.creator.clone(),
            created: self.created.clone(),
            pages: self.pages.len() as u32,
            regions,
            lines,
            words,
            first_line,
            last_line,
            right_to_left: rtl,
            script,
            reading_order: if self.explicit_reading_order {
                "explicit".into()
            } else {
                "document".into()
            },
            languages: self.languages.clone(),
            image_filenames,
            page_info,
            notes: self.notes.clone(),
        }
    }
}

/// Reads a PAGE XML (2013 / 2019) or ALTO XML (v2–v4) file from its raw bytes.
pub fn read(bytes: &[u8]) -> Result<OcrXmlDocument, OcrXmlRefused> {
    if bytes.is_empty() {
        return Err(OcrXmlRefused {
            line: 1,
            element: None,
            message: "the file is empty".into(),
        });
    }
    let read_as = text_reading::reading(bytes);
    let decoded = text_reading::read_as(bytes, read_as);
    let xml = decoded.as_bytes();
    let (root_name, root_ns) = sniff_root(xml)?;
    let mut doc = match root_name.as_str() {
        "PcGts" => page::parse(xml, root_ns.as_deref())?,
        "alto" | "ALTO" => alto::parse(xml, root_ns.as_deref())?,
        other => {
            return Err(OcrXmlRefused {
                line: 1,
                element: Some(other.to_string()),
                message: format!("not a PAGE XML or ALTO XML file (root element is <{other}>)"),
            });
        }
    };
    doc.read_as = read_as;
    Ok(doc)
}

/// Finds the root element's local name and namespace URI, failing on malformed XML.
fn sniff_root(xml: &[u8]) -> Result<(String, Option<String>), OcrXmlRefused> {
    let mut reader = NsReader::from_reader(xml);
    loop {
        let pos = reader.buffer_position();
        match reader.read_resolved_event() {
            Ok((ns, Event::Start(e))) | Ok((ns, Event::Empty(e))) => {
                let name = e.local_name().as_ref().to_string();
                let uri = match ns {
                    quick_xml::name::ResolveResult::Bound(n) => Some(n.as_ref().to_string()),
                    quick_xml::name::ResolveResult::Unbound
                    | quick_xml::name::ResolveResult::Unknown(_) => None,
                };
                return Ok((name, uri));
            }
            Ok((_, Event::Eof)) => {
                return Err(OcrXmlRefused::at(
                    xml,
                    pos,
                    None,
                    "no XML root element found",
                ));
            }
            Ok(_) => {}
            Err(e) => {
                return Err(OcrXmlRefused::at(
                    xml,
                    reader.error_position(),
                    None,
                    format!("malformed XML: {e}"),
                ));
            }
        }
    }
}

/// 1-based line number for `byte_offset` inside `bytes`.
pub(crate) fn line_number(bytes: &[u8], byte_offset: u64) -> u32 {
    let end = (byte_offset as usize).min(bytes.len());
    let newlines = bytes[..end].iter().filter(|&&b| b == b'\n').count();
    (newlines + 1).min(u32::MAX as usize) as u32
}

/// Reads an attribute by local name (case-sensitive), unescaping XML entities.
pub(crate) fn attr(
    e: &BytesStart<'_>,
    name: &str,
    xml: &[u8],
    pos: u64,
    element: &str,
) -> Result<Option<String>, OcrXmlRefused> {
    for item in e.attributes() {
        let a = item.map_err(|err| {
            OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("malformed attribute: {err}"),
            )
        })?;
        if a.key.local_name().as_ref() == name {
            let value = a
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|err| {
                    OcrXmlRefused::at(
                        xml,
                        pos,
                        Some(element),
                        format!("invalid entity in attribute {name}: {err}"),
                    )
                })?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

/// Reads an attribute matching `name` ASCII case-insensitively.
pub(crate) fn attr_ci(
    e: &BytesStart<'_>,
    name: &str,
    xml: &[u8],
    pos: u64,
    element: &str,
) -> Result<Option<String>, OcrXmlRefused> {
    for item in e.attributes() {
        let a = item.map_err(|err| {
            OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("malformed attribute: {err}"),
            )
        })?;
        if a.key.local_name().as_ref().eq_ignore_ascii_case(name) {
            let value = a
                .normalized_value(quick_xml::XmlVersion::Implicit1_0)
                .map_err(|err| {
                    OcrXmlRefused::at(
                        xml,
                        pos,
                        Some(element),
                        format!("invalid entity in attribute {name}: {err}"),
                    )
                })?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

/// Extracts text content from `Text`, `CData`, or `GeneralRef` XML events.
pub(crate) fn event_text(
    event: &Event<'_>,
    xml: &[u8],
    pos: u64,
    element: &str,
) -> Result<Option<String>, OcrXmlRefused> {
    match event {
        Event::Text(t) => Ok(Some(t.xml10_content().into_owned())),
        Event::CData(t) => Ok(Some(t.xml10_content().into_owned())),
        Event::GeneralRef(r) => match r.resolve_char_ref() {
            Ok(Some(c)) => Ok(Some(c.to_string())),
            Ok(None) => match quick_xml::escape::resolve_predefined_entity(r) {
                Some(s) => Ok(Some(s.to_string())),
                None => Err(OcrXmlRefused::at(
                    xml,
                    pos,
                    Some(element),
                    format!("unknown XML entity &{};", r.as_ref()),
                )),
            },
            Err(e) => Err(OcrXmlRefused::at(
                xml,
                pos,
                Some(element),
                format!("invalid XML character reference: {e}"),
            )),
        },
        _ => Ok(None),
    }
}

/// Clamps and normalises a box `(x, y, w, h)` in page units to fractions `[0, 1]`.
pub(crate) fn norm_box(x: f64, y: f64, w: f64, h: f64, pw: f64, ph: f64) -> (f32, f32, f32, f32) {
    let x0 = (x / pw).clamp(0.0, 1.0);
    let y0 = (y / ph).clamp(0.0, 1.0);
    let x1 = ((x + w.max(0.0)) / pw).clamp(x0, 1.0);
    let y1 = ((y + h.max(0.0)) / ph).clamp(y0, 1.0);
    (x0 as f32, y0 as f32, (x1 - x0) as f32, (y1 - y0) as f32)
}

/// Union bounding box of non-empty normalised rectangles `(x, y, w, h)`.
pub(crate) fn union_boxes(
    boxes: impl IntoIterator<Item = (f32, f32, f32, f32)>,
) -> Option<(f32, f32, f32, f32)> {
    let mut iter = boxes.into_iter();
    let (mut min_x, mut min_y, w0, h0) = iter.next()?;
    let mut max_x = min_x + w0;
    let mut max_y = min_y + h0;
    for (x, y, w, h) in iter {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x + w);
        max_y = max_y.max(y + h);
    }
    Some((
        min_x.clamp(0.0, 1.0),
        min_y.clamp(0.0, 1.0),
        (max_x - min_x).clamp(0.0, 1.0),
        (max_y - min_y).clamp(0.0, 1.0),
    ))
}

/// Splits line-level text into [`TextWord`]s spaced proportionally across a line's box, respecting
/// right-to-left scripts (`Arabic`, `Hebrew`, …) via [`crate::direction`].
pub(crate) fn words_along_line(
    text: &str,
    box_norm: (f32, f32, f32, f32),
    confidence: Option<f32>,
    block_rtl: bool,
) -> Vec<TextWord> {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return Vec::new();
    }
    let (lx, ly, lw, lh) = box_norm;
    let joined = tokens.join(" ");
    let total_chars = joined.chars().count().max(1);
    let unit = lw / total_chars as f32;
    let rtl = line_right_to_left(&joined, block_rtl);
    let visual = places(&joined, rtl);
    let mut read = 0usize;
    tokens
        .into_iter()
        .map(|tok| {
            let count = tok.chars().count();
            let left = visual[read..read + count]
                .iter()
                .min()
                .copied()
                .unwrap_or(0);
            read += count + 1;
            TextWord {
                x: (lx + left as f32 * unit).clamp(0.0, 1.0),
                y: ly,
                width: (count as f32 * unit).min(1.0 - (lx + left as f32 * unit).clamp(0.0, 1.0)),
                height: lh,
                text: tok.to_string(),
                confidence,
            }
        })
        .collect()
}

/// Normalises a language attribute (`deu`, `fr`, `ar`, `en-US`, `French`, …) into a
/// [`LanguageCode`] when recognisable as an ISO-like tag.
pub(crate) fn clean_language(raw: &str) -> Option<LanguageCode> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    // Common PAGE XML English language names (`primaryLanguage="French"`).
    let mapped = match lower.as_str() {
        "english" | "eng" => "en",
        "french" | "fra" | "fre" => "fr",
        "german" | "deu" | "ger" => "de",
        "arabic" | "ara" => "ar",
        "hebrew" | "heb" => "he",
        "spanish" | "spa" => "es",
        "italian" | "ita" => "it",
        "portuguese" | "por" => "pt",
        "latin" | "lat" => "la",
        "dutch" | "nld" | "dut" => "nl",
        "russian" | "rus" => "ru",
        "greek" | "ell" | "gre" => "el",
        "turkish" | "tur" => "tr",
        "persian" | "fas" | "per" => "fa",
        "urdu" | "urd" => "ur",
        "swahili" | "swa" => "sw",
        "hausa" | "hau" => "ha",
        "wolof" | "wol" => "wo",
        "yoruba" | "yor" => "yo",
        other => {
            // Keep standard 2–3 letter ISO tag (with optional script/region subtag).
            let mut parts = other.split(['-', '_']);
            let primary = parts.next()?;
            if matches!(primary.len(), 2 | 3)
                && primary.chars().all(|c| c.is_ascii_alphabetic())
                && parts.all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric()))
            {
                other
            } else {
                return None;
            }
        }
    };
    Some(LanguageCode::new(mapped))
}

/// Collects [`OcrXmlNote`]s deduplicated by [`OcrXmlMatter`].
#[derive(Default)]
pub(crate) struct NoteBook {
    entries: BTreeMap<OcrXmlMatter, (u32, Vec<u32>)>,
}

impl NoteBook {
    pub(crate) fn add(&mut self, about: OcrXmlMatter, page: u32) {
        let entry = self.entries.entry(about).or_insert((0, Vec::new()));
        entry.0 = entry.0.saturating_add(1);
        if page > 0 && entry.1.len() < 8 && !entry.1.contains(&page) {
            entry.1.push(page);
        }
    }

    pub(crate) fn finish(self) -> Vec<OcrXmlNote> {
        self.entries
            .into_iter()
            .map(|(about, (count, pages))| OcrXmlNote {
                about,
                count,
                pages,
            })
            .collect()
    }
}

/// Builds a normalised [`TextLine`] from explicit words (or line-only text when no words were
/// placed in XML).
pub(crate) fn build_line(
    box_norm: Option<(f32, f32, f32, f32)>,
    words: Vec<TextWord>,
    line_text: Option<&str>,
    line_conf: Option<f32>,
    block_rtl: bool,
    notes: &mut NoteBook,
    page_number: u32,
) -> Option<TextLine> {
    if !words.is_empty() {
        let (x, y, width, height) = box_norm
            .or_else(|| union_boxes(words.iter().map(|w| (w.x, w.y, w.width, w.height))))
            .unwrap_or((0.0, 0.0, 1.0, 0.05));
        return Some(TextLine {
            x,
            y,
            width,
            height,
            words,
        });
    }
    let text = line_text?.trim();
    if text.is_empty() {
        return None;
    }
    let rect = box_norm.unwrap_or((0.0, 0.0, 1.0, 0.05));
    notes.add(OcrXmlMatter::WordsEstimated, page_number);
    let words = words_along_line(text, rect, line_conf, block_rtl);
    Some(TextLine {
        x: rect.0,
        y: rect.1,
        width: rect.2,
        height: rect.3,
        words,
    })
}

/// Builds a [`TextRegion`] from parsed lines (or block-level text when no lines exist).
pub(crate) fn build_region(
    box_norm: Option<(f32, f32, f32, f32)>,
    lines: Vec<TextLine>,
    region_text: Option<&str>,
    notes: &mut NoteBook,
    page_number: u32,
) -> Option<TextRegion> {
    if !lines.is_empty() {
        let (x, y, width, height) = box_norm
            .or_else(|| union_boxes(lines.iter().map(|l| (l.x, l.y, l.width, l.height))))
            .unwrap_or((0.0, 0.0, 1.0, 1.0));
        let text = lines
            .iter()
            .map(TextLine::text)
            .filter(|t| !t.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        if text.is_empty() {
            return None;
        }
        return Some(TextRegion {
            x,
            y,
            width,
            height,
            text,
            lines,
        });
    }
    let text = region_text?.trim();
    if text.is_empty() {
        return None;
    }
    notes.add(OcrXmlMatter::RegionOnlyText, page_number);
    let (x, y, width, height) = box_norm.unwrap_or((0.0, 0.0, 1.0, 1.0));
    Some(TextRegion::block(x, y, width, height, text))
}
