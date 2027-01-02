//! What is kept of imported PAGE or ALTO XML files once they become a placed extraction job, and
//! of the optional scan/PDF paired with them (#699).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{OcrXmlDocument, OcrXmlFormat, OcrXmlMatter, OcrXmlNote};
use crate::{SourceFile, Timestamp};

/// An [`OcrXmlNote`] as kept on a stored source or provenance record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlCount {
    pub about: OcrXmlMatter,
    pub count: u32,
}

/// Metadata retained for each imported XML page (kept immutable with the job so unpaired ALTO and
/// PAGE XML exports know page pixel dimensions and labels without a paired scan).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportedOcrPage {
    /// 1-based page number in the imported document.
    pub number: u32,
    pub width: u32,
    pub height: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub dpi: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub image_filename: Option<String>,
    /// File name of the XML file this page came from (useful when multiple single-page XML files
    /// were combined into one ordered document).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub source_file: Option<String>,
    pub regions: u32,
    pub lines: u32,
    pub words: u32,
}

impl Eq for ImportedOcrPage {}

/// Placed extraction imported from PAGE XML or ALTO XML, as kept on [`SourceFile::imported_ocr`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportedOcr {
    pub format: OcrXmlFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub schema_version: Option<String>,
    pub imported_at: Timestamp,
    /// Creator or tool metadata reported in the XML (`<Creator>` / `<Processing>`), if present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub creator: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub created: Option<String>,
    pub pages: Vec<ImportedOcrPage>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<OcrXmlCount>>")]
    pub notes: Vec<OcrXmlCount>,
    /// The scan, PDF, or ordered image document paired with this imported extraction, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scan: Option<Box<SourceFile>>,
}

impl ImportedOcr {
    pub fn total_regions(&self) -> u32 {
        self.pages.iter().map(|p| p.regions).sum()
    }

    pub fn total_lines(&self) -> u32 {
        self.pages.iter().map(|p| p.lines).sum()
    }

    pub fn page_dimensions(&self) -> Vec<(u32, u32)> {
        self.pages.iter().map(|p| (p.width, p.height)).collect()
    }

    /// Builds an [`ImportedOcr`] record from one or more parsed XML documents combined in order.
    pub fn from_documents(
        docs: &[(String, &OcrXmlDocument)],
        at: Timestamp,
        scan: Option<Box<SourceFile>>,
    ) -> Option<Self> {
        let first = docs.first()?.1;
        let mut pages = Vec::new();
        let mut note_totals = std::collections::BTreeMap::<OcrXmlMatter, u32>::new();
        let mut number = 0u32;
        for (file_name, doc) in docs {
            for p in &doc.pages {
                number += 1;
                pages.push(ImportedOcrPage {
                    number,
                    width: p.width,
                    height: p.height,
                    dpi: p.dpi,
                    label: p.label.clone(),
                    image_filename: p.image_filename.clone(),
                    source_file: Some(file_name.clone()),
                    regions: p.region_count,
                    lines: p.line_count,
                    words: p.word_count,
                });
            }
            for OcrXmlNote { about, count, .. } in &doc.notes {
                *note_totals.entry(*about).or_insert(0) += *count;
            }
        }
        Some(Self {
            format: first.format,
            schema_version: first.schema_version.clone(),
            imported_at: at,
            creator: docs.iter().find_map(|(_, d)| d.creator.clone()),
            created: docs.iter().find_map(|(_, d)| d.created.clone()),
            pages,
            notes: note_totals
                .into_iter()
                .map(|(about, count)| OcrXmlCount { about, count })
                .collect(),
            scan,
        })
    }
}

/// Warnings raised when checking a scan or PDF paired with imported PAGE/ALTO XML. The researcher
/// is told clearly and may still pair if they choose; coordinates are never silently distorted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum ScanDoubt {
    /// The XML and the paired scan/PDF have different numbers of pages.
    PageCount { xml_pages: u32, scan_pages: u32 },
    /// A page's aspect ratio differs noticeably between the XML and the paired scan/PDF.
    Dimensions {
        page: u32,
        xml_width: u32,
        xml_height: u32,
        scan_width: u32,
        scan_height: u32,
    },
    /// The paired scan or PDF could not be measured, so dimensions were not checked.
    Unmeasured,
}

/// Relative aspect-ratio difference above which a page is flagged as mismatched (5%).
const ASPECT_TOLERANCE: f64 = 0.05;

impl ScanDoubt {
    /// Compares XML page dimensions against paired scan/PDF page dimensions.
    pub fn check(xml_pages: &[(u32, u32)], scan_pages: Option<&[(u32, u32)]>) -> Vec<Self> {
        let Some(scan_pages) = scan_pages else {
            return vec![Self::Unmeasured];
        };
        if scan_pages.is_empty() {
            return vec![Self::Unmeasured];
        }
        let mut out = Vec::new();
        if xml_pages.len() != scan_pages.len() {
            out.push(Self::PageCount {
                xml_pages: xml_pages.len() as u32,
                scan_pages: scan_pages.len() as u32,
            });
        }
        for (i, (&(xw, xh), &(sw, sh))) in xml_pages.iter().zip(scan_pages.iter()).enumerate() {
            if xw == 0 || xh == 0 || sw == 0 || sh == 0 {
                continue;
            }
            let xml_aspect = f64::from(xw) / f64::from(xh);
            let scan_aspect = f64::from(sw) / f64::from(sh);
            let diff = (xml_aspect - scan_aspect).abs() / xml_aspect.max(scan_aspect);
            if diff > ASPECT_TOLERANCE {
                out.push(Self::Dimensions {
                    page: (i + 1) as u32,
                    xml_width: xw,
                    xml_height: xh,
                    scan_width: sw,
                    scan_height: sh,
                });
            }
        }
        out
    }
}
