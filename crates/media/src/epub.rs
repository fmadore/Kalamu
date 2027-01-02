//! EPUB books (`.epub`, EPUB 2 and EPUB 3) read chapter by chapter in memory (#590).
//!
//! Nothing is unpacked on disk. Spine items are read in reading order with their table-of-contents
//! titles (from the EPUB 3 nav document or EPUB 2 NCX, falling back to each chapter's first
//! heading), keeping tables and footnotes (`[^1]`) and counting unread pictures across the book.

use std::collections::HashMap;

use kalamu_core::PieceRef;
use quick_xml::Reader;
use quick_xml::events::Event;

use crate::html;
use crate::written::Unread;
use crate::written::xml::{attribute, words};
use crate::written::zipped::Zipped;

/// One readable chapter of an EPUB book, numbered from 1 in reading order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EpubChapter {
    pub(crate) number: u32,
    pub(crate) title: Option<String>,
    pub(crate) text: String,
}

/// An EPUB book read into its chapters and its count of unread pictures.
pub(crate) struct EpubBook {
    pub(crate) chapters: Vec<EpubChapter>,
    pub(crate) unread: Unread,
}

impl EpubBook {
    /// Full text of the book, chapters introduced by `--- Chapter N: Title ---` markers when
    /// there is more than one chapter.
    pub(crate) fn text(&self) -> String {
        if self.chapters.len() == 1 {
            return self.chapters[0].text.clone();
        }
        let mut out = String::new();
        for chapter in &self.chapters {
            if !out.is_empty() {
                out.push_str("\n\n");
            }
            let piece = PieceRef::chapter(chapter.number, chapter.title.clone());
            out.push_str(&format!("--- {} ---\n\n{}", piece.label(), chapter.text));
        }
        out
    }

    /// Each chapter with its [`PieceRef::Chapter`].
    pub(crate) fn parts(&self) -> Vec<(PieceRef, String)> {
        self.chapters
            .iter()
            .map(|c| (PieceRef::chapter(c.number, c.title.clone()), c.text.clone()))
            .collect()
    }
}

/// Reads an EPUB archive from `bytes`, strictly in memory.
pub(crate) fn read(bytes: &[u8]) -> Result<EpubBook, String> {
    let mut zip = Zipped::of(bytes)?;
    if let Some(enc) = zip.part("META-INF/encryption.xml")?
        && is_drm_encrypted(&enc)
    {
        return Err("it is protected by DRM or encryption".to_string());
    }
    let container = zip
        .part("META-INF/container.xml")?
        .ok_or("it holds no EPUB container")?;
    let opf_path = rootfile_path(&container).ok_or("it names no EPUB package")?;
    let opf_bytes = zip
        .part(&opf_path)?
        .ok_or("the EPUB package it names is missing")?;
    let opf_dir = parent_dir(&opf_path);
    let package = parse_opf(&opf_bytes)?;

    let titles = toc_titles(&mut zip, &opf_dir, &package)?;
    let mut chapters = Vec::new();
    let mut unread = Unread::default();
    let only_one_spine = package.spine.len() == 1;

    for idref in &package.spine {
        let Some(item) = package.manifest.get(idref) else {
            continue;
        };
        if !only_one_spine && item.is_nav {
            continue;
        }
        if !item.is_html() {
            continue;
        }
        let full_path = resolve_path(&opf_dir, &item.href);
        let Some(part_bytes) = zip.part(&full_path)? else {
            continue;
        };
        let chapter = html::read_chapter(&part_bytes)?;
        unread += chapter.written.unread;
        let text = chapter.written.text();
        if text.trim().is_empty() {
            continue;
        }
        let key = full_path.to_ascii_lowercase();
        let title = titles
            .get(&key)
            .cloned()
            .or(chapter.heading)
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty());
        chapters.push(EpubChapter {
            number: chapters.len() as u32 + 1,
            title,
            text,
        });
    }
    if chapters.is_empty() {
        return Err("it holds no readable chapters".to_string());
    }
    Ok(EpubBook { chapters, unread })
}

struct ManifestItem {
    href: String,
    media_type: String,
    is_nav: bool,
}

impl ManifestItem {
    fn is_html(&self) -> bool {
        let mt = self.media_type.to_ascii_lowercase();
        if mt == "application/xhtml+xml" || mt == "text/html" {
            return true;
        }
        let lower = self.href.to_ascii_lowercase();
        lower.ends_with(".xhtml") || lower.ends_with(".html") || lower.ends_with(".htm")
    }
}

struct Package {
    manifest: HashMap<String, ManifestItem>,
    spine: Vec<String>,
    ncx_id: Option<String>,
}

/// Checks `META-INF/encryption.xml` for real content encryption (ignoring standard font obfuscation).
fn is_drm_encrypted(xml: &[u8]) -> bool {
    let mut reader = Reader::from_reader(xml);
    let mut in_encrypted_data = false;
    let mut saw_encrypted = false;
    let mut is_font_obfuscation = false;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.local_name();
                if name.as_ref() == "EncryptedData" {
                    in_encrypted_data = true;
                    saw_encrypted = true;
                    is_font_obfuscation = false;
                } else if in_encrypted_data
                    && name.as_ref() == "EncryptionMethod"
                    && let Some(alg) = attribute(&e, "Algorithm")
                    && is_font_algorithm(&alg)
                {
                    is_font_obfuscation = true;
                }
            }
            Ok(Event::Empty(e)) => {
                if in_encrypted_data
                    && e.local_name().as_ref() == "EncryptionMethod"
                    && let Some(alg) = attribute(&e, "Algorithm")
                    && is_font_algorithm(&alg)
                {
                    is_font_obfuscation = true;
                }
            }
            Ok(Event::End(e)) if e.local_name().as_ref() == "EncryptedData" => {
                if saw_encrypted && !is_font_obfuscation {
                    return true;
                }
                in_encrypted_data = false;
            }
            Ok(Event::Eof) | Err(_) => return false,
            _ => {}
        }
    }
}

fn is_font_algorithm(alg: &str) -> bool {
    alg.eq_ignore_ascii_case("http://www.idpf.org/2008/embedding")
        || alg.eq_ignore_ascii_case("http://ns.adobe.com/pdf/enc#RC")
}

fn rootfile_path(container_xml: &[u8]) -> Option<String> {
    let mut reader = Reader::from_reader(container_xml);
    let mut fallback = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e) | Event::Empty(e)) if e.local_name().as_ref() == "rootfile" => {
                if let Some(path) = attribute(&e, "full-path") {
                    if attribute(&e, "media-type")
                        .as_deref()
                        .is_some_and(|m| m.eq_ignore_ascii_case("application/oebps-package+xml"))
                    {
                        return Some(percent_decode(&path));
                    }
                    fallback.get_or_insert_with(|| percent_decode(&path));
                }
            }
            Ok(Event::Eof) | Err(_) => return fallback,
            _ => {}
        }
    }
}

fn parse_opf(xml: &[u8]) -> Result<Package, String> {
    let mut reader = Reader::from_reader(xml);
    let mut manifest = HashMap::new();
    let mut spine = Vec::new();
    let mut ncx_id = None;
    loop {
        match reader.read_event().map_err(|e| e.to_string())? {
            Event::Start(e) | Event::Empty(e) => match e.local_name().as_ref() {
                "item" => {
                    if let (Some(id), Some(href)) = (attribute(&e, "id"), attribute(&e, "href")) {
                        let media_type = attribute(&e, "media-type").unwrap_or_default();
                        let is_nav = attribute(&e, "properties").is_some_and(|p| {
                            p.split_whitespace()
                                .any(|tok| tok.eq_ignore_ascii_case("nav"))
                        });
                        manifest.insert(
                            id,
                            ManifestItem {
                                href: percent_decode(&href),
                                media_type,
                                is_nav,
                            },
                        );
                    }
                }
                "spine" => {
                    ncx_id = attribute(&e, "toc");
                }
                "itemref" => {
                    if let Some(idref) = attribute(&e, "idref") {
                        spine.push(idref);
                    }
                }
                _ => {}
            },
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(Package {
        manifest,
        spine,
        ncx_id,
    })
}

/// Maps normalized lowercase zip paths -> chapter title from EPUB 3 nav or EPUB 2 NCX.
fn toc_titles(
    zip: &mut Zipped<'_>,
    opf_dir: &str,
    package: &Package,
) -> Result<HashMap<String, String>, String> {
    let mut titles = HashMap::new();
    // 1. EPUB 3 navigation document.
    if let Some(nav) = package.manifest.values().find(|item| item.is_nav) {
        let nav_path = resolve_path(opf_dir, &nav.href);
        let nav_dir = parent_dir(&nav_path);
        if let Some(bytes) = zip.part(&nav_path)? {
            for (href, label) in html::read_epub_nav(&bytes) {
                let target = strip_fragment(&href);
                if !target.is_empty() {
                    let full = resolve_path(&nav_dir, &percent_decode(target));
                    titles.entry(full.to_ascii_lowercase()).or_insert(label);
                }
            }
        }
    }
    if !titles.is_empty() {
        return Ok(titles);
    }
    // 2. EPUB 2 NCX fallback.
    let ncx = package
        .ncx_id
        .as_deref()
        .and_then(|id| package.manifest.get(id))
        .or_else(|| {
            package.manifest.values().find(|i| {
                i.media_type
                    .eq_ignore_ascii_case("application/x-dtbncx+xml")
            })
        });
    if let Some(ncx) = ncx {
        let ncx_path = resolve_path(opf_dir, &ncx.href);
        let ncx_dir = parent_dir(&ncx_path);
        if let Some(bytes) = zip.part(&ncx_path)? {
            for (src, label) in parse_ncx(&bytes) {
                let target = strip_fragment(&src);
                if !target.is_empty() {
                    let full = resolve_path(&ncx_dir, &percent_decode(target));
                    titles.entry(full.to_ascii_lowercase()).or_insert(label);
                }
            }
        }
    }
    Ok(titles)
}

fn parse_ncx(xml: &[u8]) -> Vec<(String, String)> {
    let mut reader = Reader::from_reader(xml);
    let mut out = Vec::new();
    let mut in_label = false;
    let mut in_text = false;
    let mut label = String::new();
    let mut current_label: Option<String> = None;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                "navLabel" => {
                    in_label = true;
                    label.clear();
                }
                "text" if in_label => in_text = true,
                "content" => {
                    if let (Some(src), Some(title)) = (attribute(&e, "src"), current_label.take()) {
                        out.push((src, title));
                    }
                }
                _ => {}
            },
            Ok(Event::Empty(e)) if e.local_name().as_ref() == "content" => {
                if let (Some(src), Some(title)) = (attribute(&e, "src"), current_label.take()) {
                    out.push((src, title));
                }
            }
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                "text" => in_text = false,
                "navLabel" => {
                    in_label = false;
                    let cleaned = label.split_whitespace().collect::<Vec<_>>().join(" ");
                    if !cleaned.is_empty() {
                        current_label = Some(cleaned);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            Ok(event) if in_text => {
                if let Some(w) = words(&event) {
                    label.push_str(&w);
                }
            }
            _ => {}
        }
    }
    out
}

fn parent_dir(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, _)) => dir.to_string(),
        None => String::new(),
    }
}

fn strip_fragment(href: &str) -> &str {
    href.split('#').next().unwrap_or(href)
}

fn resolve_path(base_dir: &str, href: &str) -> String {
    let combined = if base_dir.is_empty() || href.starts_with('/') {
        href.trim_start_matches('/').to_string()
    } else {
        format!("{base_dir}/{href}")
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in combined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

fn percent_decode(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(b) = u8::from_str_radix(hex_str, 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A valid EPUB 3 archive with the given `(title, body_html)` chapters, for tests here and in
/// other crates.
#[cfg(any(test, feature = "test-support"))]
pub fn sample_epub(chapters: &[(&str, &str)]) -> Vec<u8> {
    use quick_xml::escape::escape;
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let _ = zip.start_file("mimetype", stored);
    let _ = zip.write_all(b"application/epub+zip");

    let container = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;
    let _ = zip.start_file("META-INF/container.xml", deflated);
    let _ = zip.write_all(container.as_bytes());

    let mut manifest = String::from(
        r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
    );
    let mut spine = String::new();
    let mut nav_items = String::new();
    for (idx, (title, body)) in chapters.iter().enumerate() {
        let n = idx + 1;
        let href = format!("ch{n}.xhtml");
        manifest.push_str(&format!(
            r#"<item id="ch{n}" href="{href}" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="ch{n}"/>"#));
        nav_items.push_str(&format!(
            r#"<li><a href="{href}">{}</a></li>"#,
            escape(*title)
        ));
        let xhtml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>{}</title></head>
<body><h1>{}</h1>{body}</body>
</html>"#,
            escape(*title),
            escape(*title)
        );
        let _ = zip.start_file(format!("OEBPS/{href}"), deflated);
        let _ = zip.write_all(xhtml.as_bytes());
    }
    let nav = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<body><nav epub:type="toc"><ol>{nav_items}</ol></nav></body>
</html>"#
    );
    let _ = zip.start_file("OEBPS/nav.xhtml", deflated);
    let _ = zip.write_all(nav.as_bytes());

    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Sample</dc:title></metadata>
  <manifest>{manifest}</manifest>
  <spine>{spine}</spine>
</package>"#
    );
    let _ = zip.start_file("OEBPS/content.opf", deflated);
    let _ = zip.write_all(opf.as_bytes());

    zip.finish().map(|c| c.into_inner()).unwrap_or_default()
}

#[cfg(test)]
mod tests;
