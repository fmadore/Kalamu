//! PAGE XML and ALTO XML files opened offline to be imported as placed extractions (#699):
//! read once for their content and SHA-256 fingerprint, combined into ordered multi-page
//! documents when several single-page XML files belong to one document, and matched with scans
//! or PDFs beside them.

use std::path::{Path, PathBuf};

use kalamu_core::ocr_xml::{self, OcrXmlDocument};
use kalamu_core::ordered::{self, PageFile};
use kalamu_core::{InputKind, SourceFile, SourceId};
use sha2::{Digest, Sha256};

use crate::expand::is_a_programs;
use crate::{ImageSource, MediaError, PdfSource, modified_ms};

/// Opens one PAGE XML or ALTO XML file as a source alongside its parsed extraction.
pub fn open(path: &Path) -> Result<(SourceFile, OcrXmlDocument), MediaError> {
    let read_err = |e: std::io::Error| MediaError::Read {
        path: path.display().to_string(),
        message: e.to_string(),
    };
    let metadata = std::fs::metadata(path).map_err(read_err)?;
    let bytes = std::fs::read(path).map_err(read_err)?;
    let doc = ocr_xml::read(&bytes)?;
    let page_count = Some(doc.pages.len() as u32);
    let source = SourceFile {
        id: SourceId::new(),
        path: path.display().to_string(),
        file_name: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        sha256: hex::encode(Sha256::digest(&bytes)),
        size_bytes: bytes.len() as u64,
        modified_ms: modified_ms(&metadata),
        kind: InputKind::OcrXml,
        page_count,
        duration_ms: None,
        split_spreads: false,
        even_out_volume: false,
        dense_pages: None,
        title: None,
        derived_from: None,
        pages: Vec::new(),
        prepared: Vec::new(),
        origin_sha256: None,
        origin_path: None,
        chosen_pages: Vec::new(),
        imported: None,
        imported_ocr: None,
        read_as: Some(doc.read_as),
    };
    Ok((source, doc))
}

/// Builds a [`PageFile`] representing one XML file inside a combined multi-file XML document.
pub fn xml_page_file(source: &SourceFile, doc: &OcrXmlDocument) -> PageFile {
    PageFile {
        id: ordered::page_id(&source.path, &source.sha256),
        path: source.path.clone(),
        file_name: source.file_name.clone(),
        sha256: source.sha256.clone(),
        size_bytes: source.size_bytes,
        modified_ms: source.modified_ms,
        frames: (doc.pages.len() as u32).max(1),
        label: doc.pages.first().and_then(|p| p.label.clone()),
        origin: None,
    }
}

/// Finds a scan, PDF, or per-page image files beside one or more XML files, matching first by
/// `imageFilename` attributes recorded in the XML (stripping `#page=N` for PDFs) and falling
/// back to files in the same folder with the XML file's stem.
pub fn scans_beside(xml_paths: &[&Path], image_filenames: &[String]) -> Vec<PathBuf> {
    let Some(first) = xml_paths.first() else {
        return Vec::new();
    };
    let folder = first
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut candidates: Vec<PathBuf> = std::fs::read_dir(folder)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| !is_a_programs(&entry.file_name().to_string_lossy()))
        .map(|entry| entry.path())
        .filter(|p| {
            p.is_file()
                && matches!(
                    InputKind::from_path(p),
                    Some(InputKind::Pdf | InputKind::Image)
                )
        })
        .collect();
    candidates.sort();

    // 1. Match explicit imageFilename values from the XML (including `foo.pdf#page=1`).
    let mut matched: Vec<PathBuf> = Vec::new();
    for raw in image_filenames {
        let stripped = raw.split('#').next().unwrap_or(raw).trim();
        let base = Path::new(stripped)
            .file_name()
            .map(|n| n.to_string_lossy().to_lowercase());
        let Some(base) = base else { continue };
        if let Some(found) = candidates.iter().find(|c| {
            c.file_name()
                .is_some_and(|n| n.to_string_lossy().to_lowercase() == base)
        }) && !matched.contains(found)
        {
            matched.push(found.clone());
        }
    }
    if !matched.is_empty() {
        return matched;
    }

    // 2. Fall back to matching the stem of each XML file (stripping `.alto` / `.page` / `.pNNNN.page`).
    for xml in xml_paths {
        let stems = xml_stems(xml);
        if let Some(found) = stems.iter().find_map(|wanted| {
            candidates.iter().find(|c| {
                c.file_stem()
                    .is_some_and(|s| s.to_string_lossy().to_lowercase() == *wanted)
            })
        }) && !matched.contains(found)
        {
            matched.push(found.clone());
        }
    }
    matched
}

/// Measures each page's displayed `(width, height)` for a paired PDF, single image, multi-page
/// TIFF, or ordered image document, for dimension/aspect-ratio verification against XML pages.
pub fn measure_scan_pages(source: &SourceFile) -> Option<Vec<(u32, u32)>> {
    if source.is_page_set() {
        let mut out = Vec::new();
        for page in &source.pages {
            let image = ImageSource::open(Path::new(&page.path)).ok()?;
            for frame in 1..=page.frames.max(1) {
                let sizes = image.read_sizes(frame)?;
                let (w, h) = *sizes.first()?;
                out.push((w, h));
            }
        }
        return Some(out);
    }
    match source.kind {
        InputKind::Pdf => {
            let pdf = PdfSource::open(Path::new(&source.path)).ok()?;
            let mut out = Vec::with_capacity(pdf.page_count() as usize);
            for n in 1..=pdf.page_count() {
                let (w, h) = pdf.display_size(n)?;
                // Convert points to whole pixels at 300 dpi (aspect ratio is identical at any dpi).
                out.push((
                    ((w / 72.0) * 300.0).round().max(1.0) as u32,
                    ((h / 72.0) * 300.0).round().max(1.0) as u32,
                ));
            }
            Some(out)
        }
        InputKind::Image => {
            let image = ImageSource::open(Path::new(&source.path)).ok()?;
            let mut out = Vec::with_capacity(image.page_count() as usize);
            for frame in 1..=image.page_count() {
                let sizes = image.read_sizes(frame)?;
                let (w, h) = *sizes.first()?;
                out.push((w, h));
            }
            Some(out)
        }
        _ => None,
    }
}

/// Candidate stems for an XML file: e.g. `letter.p0001.page.xml` -> `["letter.p0001.page", "letter.p0001", "letter"]`,
/// `letter.alto.xml` -> `["letter.alto", "letter"]`.
fn xml_stems(path: &Path) -> Vec<String> {
    let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().to_lowercase()) else {
        return Vec::new();
    };
    let mut out = vec![stem.clone()];
    for suffix in [".alto", ".page"] {
        if let Some(short) = stem.strip_suffix(suffix)
            && !short.is_empty()
        {
            out.push(short.to_string());
            // Strip `.p0001` page suffix written by Kalamu's own PAGE exporter.
            if let Some((base, num)) = short.rsplit_once(".p")
                && !base.is_empty()
                && !num.is_empty()
                && num.chars().all(|c| c.is_ascii_digit())
            {
                out.push(base.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use kalamu_core::OcrXmlFormat;

    const PAGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<PcGts xmlns="http://schema.primaresearch.org/PAGE/gts/pagecontent/2019-07-15">
  <Page imageFilename="letter.pdf#page=1" imageWidth="1000" imageHeight="1500">
    <TextRegion id="r1"><Coords points="10,10 900,10 900,100 10,100"/>
      <TextLine id="l1"><Coords points="10,10 900,10 900,50 10,50"/>
        <TextEquiv><Unicode>Bonjour</Unicode></TextEquiv>
      </TextLine>
    </TextRegion>
  </Page>
</PcGts>"#;

    #[test]
    fn opens_page_xml_and_finds_paired_pdf_beside_it() {
        let dir = tempfile::tempdir().unwrap();
        let xml_path = dir.path().join("letter.p0001.page.xml");
        let pdf_path = dir.path().join("letter.pdf");
        std::fs::write(&xml_path, PAGE).unwrap();
        std::fs::write(&pdf_path, b"%PDF-1.4").unwrap();

        let (source, doc) = open(&xml_path).unwrap();
        assert_eq!(source.kind, InputKind::OcrXml);
        assert_eq!(source.page_count, Some(1));
        assert_eq!(doc.format, OcrXmlFormat::PageXml);

        let preview = doc.preview();
        let found = scans_beside(&[xml_path.as_path()], &preview.image_filenames);
        assert_eq!(found, vec![pdf_path]);
    }
}
