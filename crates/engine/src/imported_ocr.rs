//! Placed OCR/HTR extractions imported from PAGE XML or ALTO XML (#699): files looked at
//! offline before importing, turned into a finished text-extraction job with regions, reading
//! order and provenance (never fabricating a model or provider), and optionally paired with
//! scans or a PDF now or later. No provider is asked anything and nothing leaves this computer.

use std::path::{Path, PathBuf};

use kalamu_core::ocr_xml::{OcrXmlDocument, OcrXmlPreview, OcrXmlRefused};
use kalamu_core::ordered::PageFile;
use kalamu_core::{
    CacheKey, FailureReason, ImportedOcr, InputKind, Job, JobId, JobSettings, JobStatus,
    LanguageChoice, OutputSettings, PieceRef, PieceState, PieceStatus, ProcessOutput, ScanDoubt,
    Setup, SourceFile, SourceId, StoreError, StoredResult, Task, Timestamp,
};
use kalamu_media::{MediaError, ocr_xml};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::setup::build_job;
use crate::{Engine, EngineError};

/// A PAGE XML or ALTO XML file as shown to the researcher before importing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct OcrXmlLook {
    pub path: String,
    pub file_name: String,
    pub found: OcrXmlFound,
    /// Scan or PDF found beside this XML file (matched by `imageFilename` or stem), if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub scan: Option<ScanLook>,
}

/// What a file given as PAGE or ALTO XML turned out to be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[ts(export)]
pub enum OcrXmlFound {
    /// Valid PAGE XML or ALTO XML ready to import.
    Parsed { preview: Box<OcrXmlPreview> },
    /// Malformed or unsupported XML naming the offending element and line.
    Refused(OcrXmlRefused),
    /// A file that could not be opened on disk.
    Unreadable { reason: FailureReason },
}

/// A scan, PDF, or ordered image set that may pair with an imported PAGE/ALTO XML extraction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct ScanLook {
    pub paths: Vec<String>,
    pub file_name: String,
    pub kind: InputKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub page_count: Option<u32>,
    /// Page-count or aspect-ratio mismatches detected against the XML's pages.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[ts(optional, as = "Option<Vec<ScanDoubt>>")]
    pub doubts: Vec<ScanDoubt>,
}

impl ScanLook {
    /// The scan paired with an imported OCR source, checked against the source's XML pages.
    pub fn paired_with(source: &SourceFile) -> Option<Self> {
        let imported = source.imported_ocr.as_deref()?;
        let scan = imported.scan.as_deref()?;
        Some(Self::of(scan, &imported.page_dimensions()))
    }

    pub(crate) fn of(scan: &SourceFile, xml_pages: &[(u32, u32)]) -> Self {
        let paths = if scan.is_page_set() {
            scan.pages.iter().map(|p| p.path.clone()).collect()
        } else {
            vec![scan.path.clone()]
        };
        let measured = ocr_xml::measure_scan_pages(scan);
        let doubts = ScanDoubt::check(xml_pages, measured.as_deref());
        Self {
            paths,
            file_name: scan.file_name.clone(),
            kind: scan.kind,
            page_count: scan
                .page_count
                .or(Some(measured.as_ref().map_or(1, Vec::len) as u32)),
            doubts,
        }
    }
}

/// An imported OCR source of a job with the scan or PDF paired with it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[ts(export)]
pub struct PairedScan {
    pub source_id: SourceId,
    pub scan: ScanLook,
}

/// One document to build from one or more PAGE/ALTO XML files.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlDocumentImport {
    /// Document name when combining multiple XML files; blank uses the first file's name.
    #[serde(default)]
    #[ts(optional)]
    pub name: Option<String>,
    /// One multi-page ALTO XML file, or 1..N single-page PAGE/ALTO XML files in page order.
    pub files: Vec<String>,
    /// Optional paired scan/PDF path(s): one PDF/image, or one image per page.
    #[serde(default)]
    #[ts(optional, as = "Option<Vec<String>>")]
    pub scan_paths: Vec<String>,
}

/// PAGE/ALTO XML documents to import as one finished placed-extraction job.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct OcrXmlImport {
    /// Job name; blank uses the first document's stem.
    pub name: String,
    pub documents: Vec<OcrXmlDocumentImport>,
    /// Languages chosen by the researcher; otherwise those declared in the XML files.
    #[serde(default)]
    #[ts(optional)]
    pub languages: Option<LanguageChoice>,
}

impl Engine {
    /// Inspects PAGE/ALTO XML files offline without storing anything, returning each file's
    /// preview (or element/line error) and any scan/PDF matched beside it.
    pub fn look_at_ocr_xml(&self, paths: &[impl AsRef<Path>]) -> Vec<OcrXmlLook> {
        paths
            .iter()
            .map(|p| self.look_at_one_ocr_xml(p.as_ref()))
            .collect()
    }

    fn look_at_one_ocr_xml(&self, path: &Path) -> OcrXmlLook {
        let mut scan = None;
        let found = match ocr_xml::open(path) {
            Ok((_, doc)) => {
                let preview = doc.preview();
                let xml_dims: Vec<(u32, u32)> =
                    doc.pages.iter().map(|p| (p.width, p.height)).collect();
                let beside = ocr_xml::scans_beside(&[path], &preview.image_filenames);
                if !beside.is_empty() {
                    scan = self.look_at_scan(&beside, &xml_dims).ok();
                }
                OcrXmlFound::Parsed {
                    preview: Box::new(preview),
                }
            }
            Err(MediaError::OcrXml(refused)) => OcrXmlFound::Refused(refused),
            Err(e) => OcrXmlFound::Unreadable { reason: e.reason() },
        };
        OcrXmlLook {
            path: path.display().to_string(),
            file_name: file_name(path),
            found,
            scan,
        }
    }

    /// Inspects candidate scan/PDF file(s) for pairing with XML pages of dimensions `xml_pages`.
    pub fn look_at_scan(
        &self,
        paths: &[impl AsRef<Path>],
        xml_pages: &[(u32, u32)],
    ) -> Result<ScanLook, EngineError> {
        let scan = self.build_scan_source(paths, None, &[])?;
        Ok(ScanLook::of(&scan, xml_pages))
    }

    /// Imports PAGE/ALTO XML files as one finished placed-extraction job. All or none: a file
    /// that cannot be read refuses the import, naming the file, element and line.
    pub fn import_ocr_xml(&self, new: OcrXmlImport) -> Result<Job, EngineError> {
        if new.documents.is_empty() || new.documents.iter().any(|d| d.files.is_empty()) {
            return Err(EngineError::EmptyJob);
        }
        let now = Timestamp::now();
        let mut sources: Vec<SourceFile> = Vec::with_capacity(new.documents.len());
        let mut doc_pages: Vec<Vec<kalamu_core::OcrXmlPage>> =
            Vec::with_capacity(new.documents.len());
        let mut detected_languages = Vec::new();

        for doc_req in &new.documents {
            let mut opened: Vec<(SourceFile, OcrXmlDocument)> =
                Vec::with_capacity(doc_req.files.len());
            for file in &doc_req.files {
                let path = Path::new(file);
                let (src, doc) = ocr_xml::open(path).map_err(|e| match e {
                    MediaError::OcrXml(refused) => EngineError::OcrXml {
                        file: file_name(path),
                        refused,
                    },
                    other => other.into(),
                })?;
                for lang in &doc.languages {
                    if !detected_languages.contains(lang) {
                        detected_languages.push(lang.clone());
                    }
                }
                opened.push((src, doc));
            }

            let explicit_name = doc_req
                .name
                .as_deref()
                .map(str::trim)
                .filter(|n| !n.is_empty());
            let mut source = if opened.len() == 1 {
                let mut only = opened[0].0.clone();
                if let Some(custom) = explicit_name {
                    only.file_name = kalamu_core::ordered::file_name_of(custom);
                }
                only
            } else {
                let page_files: Vec<PageFile> = opened
                    .iter()
                    .map(|(src, doc)| ocr_xml::xml_page_file(src, doc))
                    .collect();
                let doc_name = explicit_name
                    .map(str::to_string)
                    .unwrap_or_else(|| xml_doc_stem(&opened[0].0.file_name));
                SourceFile::ocr_xml_document(&doc_name, page_files)
            };

            let all_image_names: Vec<String> = opened
                .iter()
                .flat_map(|(_, doc)| doc.pages.iter().filter_map(|p| p.image_filename.clone()))
                .collect();
            let scan = if doc_req.scan_paths.is_empty() {
                None
            } else {
                let scan_refs: Vec<&Path> = doc_req.scan_paths.iter().map(Path::new).collect();
                Some(Box::new(self.build_scan_source(
                    &scan_refs,
                    Some(&source.file_name),
                    &all_image_names,
                )?))
            };

            let pairs: Vec<(String, &OcrXmlDocument)> = opened
                .iter()
                .map(|(src, doc)| (src.file_name.clone(), doc))
                .collect();
            let imported_ocr =
                ImportedOcr::from_documents(&pairs, now, scan).ok_or(EngineError::EmptyJob)?;
            source.page_count = Some(imported_ocr.pages.len() as u32);
            source.imported_ocr = Some(Box::new(imported_ocr));

            let mut pages = Vec::new();
            let mut page_num = 0u32;
            for (_, doc) in opened {
                for mut p in doc.pages {
                    page_num += 1;
                    p.number = page_num;
                    pages.push(p);
                }
            }
            sources.push(source);
            doc_pages.push(pages);
        }

        let languages = new.languages.unwrap_or(if detected_languages.is_empty() {
            LanguageChoice::Auto
        } else {
            LanguageChoice::Explicit(detected_languages)
        });
        let name = Some(new.name.trim()).filter(|n| !n.is_empty());
        let name = name.map_or_else(|| xml_doc_stem(&sources[0].file_name), str::to_string);
        let mut job = build_job(
            name,
            Task::TextExtraction,
            sources,
            vec![Setup::imported()],
            JobSettings {
                languages,
                ..JobSettings::default()
            },
            OutputSettings::default(),
        );
        job.status = JobStatus::Completed;
        self.settle_labels(&mut job, None)?;

        let (mut pieces, mut results) = (Vec::new(), Vec::new());
        for (source, pages) in job.sources.iter().zip(doc_pages) {
            for (index, page) in (0u32..).zip(pages) {
                let piece = PieceRef::Page {
                    number: page.number,
                    half: None,
                };
                let key = CacheKey::imported(job.id, source.id, &piece);
                pieces.push(PieceState {
                    job_id: job.id,
                    setup_id: job.setups[0].id,
                    source_id: source.id,
                    index,
                    piece,
                    status: PieceStatus::Done,
                    cache_key: Some(key.0.clone()),
                    error: None,
                    reason: None,
                    attempts: 0,
                    updated_at: now,
                    alone: false,
                });
                results.push(StoredResult {
                    cache_key: key.0,
                    provider: job.setups[0].provider.clone(),
                    model: String::new(),
                    output: ProcessOutput {
                        text: page.text,
                        regions: page.regions,
                        ..ProcessOutput::default()
                    },
                    request: Vec::new(),
                    cost_usd: None,
                    duration_ms: 0,
                    created_at: now,
                    read_on: None,
                });
            }
        }
        self.store.create_finished_job(&job, &pieces, &results)?;
        Ok(job)
    }

    /// Pairs a scan, PDF, or ordered set of images with an imported PAGE/ALTO XML source in
    /// `job`, or removes the pairing when `scan_paths` is `None` or empty. Keeps original text
    /// and regions immutable; pauses any cloud jobs if a kept-here project holds either file.
    pub fn pair_scan(
        &self,
        job: JobId,
        source: SourceId,
        scan_paths: Option<&[PathBuf]>,
    ) -> Result<Option<ScanLook>, EngineError> {
        let found = self.store.job(job)?;
        let target = found
            .source(source)
            .ok_or(EngineError::Store(StoreError::NotFound))?;
        let Some(imported) = target.imported_ocr.as_deref() else {
            return Err(EngineError::NotImportedOcr(target.file_name.clone()));
        };
        let xml_dims = imported.page_dimensions();
        let image_names: Vec<String> = imported
            .pages
            .iter()
            .filter_map(|p| p.image_filename.clone())
            .collect();
        let scan = match scan_paths {
            Some(paths) if !paths.is_empty() => {
                Some(self.build_scan_source(paths, Some(&target.file_name), &image_names)?)
            }
            _ => None,
        };
        self.store.set_scan(job, source, scan.as_ref())?;
        if scan.is_some() {
            self.pause_kept_jobs();
        }
        Ok(scan.map(|s| ScanLook::of(&s, &xml_dims)))
    }

    /// All imported PAGE/ALTO XML sources in `job` that currently have a paired scan/PDF.
    pub fn paired_scans(&self, job: JobId) -> Result<Vec<PairedScan>, EngineError> {
        let job = self.store.job(job)?;
        let paired = job.sources.iter().filter_map(|source| {
            Some(PairedScan {
                source_id: source.id,
                scan: ScanLook::paired_with(source)?,
            })
        });
        Ok(paired.collect())
    }

    /// Validates and inspects one PDF/image or multiple images into a paired scan `SourceFile`.
    /// When multiple images are provided and their basenames match the XML's `imageFilename`
    /// list, they are ordered to match the XML pages automatically.
    fn build_scan_source(
        &self,
        paths: &[impl AsRef<Path>],
        doc_name: Option<&str>,
        xml_image_names: &[String],
    ) -> Result<SourceFile, EngineError> {
        if paths.is_empty() {
            return Err(EngineError::EmptyJob);
        }
        if paths.len() == 1 {
            let path = paths[0].as_ref();
            if !is_scan(InputKind::from_path(path)) {
                return Err(EngineError::NotAScan(file_name(path)));
            }
            return Ok(kalamu_media::inspect(path, None)?);
        }
        let mut inspected: Vec<SourceFile> = Vec::with_capacity(paths.len());
        for p in paths {
            let path = p.as_ref();
            if InputKind::from_path(path) != Some(InputKind::Image) {
                return Err(EngineError::NotAScan(file_name(path)));
            }
            inspected.push(kalamu_media::inspect(path, None)?);
        }
        // Reorder multiple scans to match XML `imageFilename`s if every filename matches uniquely.
        if !xml_image_names.is_empty() {
            let mut matched: Vec<SourceFile> = Vec::with_capacity(inspected.len());
            let mut remaining = inspected.clone();
            for raw in xml_image_names {
                let stripped = raw.split('#').next().unwrap_or(raw).trim();
                let base = Path::new(stripped)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_lowercase());
                if let Some(base) = base
                    && let Some(pos) = remaining
                        .iter()
                        .position(|s| s.file_name.to_lowercase() == base)
                {
                    matched.push(remaining.remove(pos));
                }
            }
            if !matched.is_empty() && remaining.is_empty() {
                inspected = matched;
            }
        }
        let pages: Vec<PageFile> = inspected.iter().filter_map(PageFile::of).collect();
        let name = doc_name
            .map(str::to_string)
            .unwrap_or_else(|| xml_doc_stem(&inspected[0].file_name));
        Ok(SourceFile::image_document(&name, pages))
    }
}

fn is_scan(kind: Option<InputKind>) -> bool {
    matches!(kind, Some(InputKind::Pdf | InputKind::Image))
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn xml_doc_stem(file_name: &str) -> String {
    let mut stem = crate::source_stem(file_name, "document");
    for suffix in [".alto", ".page"] {
        if let Some(short) = stem.strip_suffix(suffix)
            && !short.is_empty()
        {
            stem = short.to_string();
        }
    }
    stem
}
